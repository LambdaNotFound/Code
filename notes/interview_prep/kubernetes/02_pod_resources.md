# 2. Pods and resources

A pod is a group of containers that are scheduled together and share a network. The request decides where it can go. The limit decides when it is slowed down or killed.

## What is in a pod

- **Main container:** your service.
- **Init containers:** run in order and finish before the main container starts. Good for downloading weights or waiting for something.
- **Sidecar:** an init container with `restartPolicy: Always`. It starts first and stops last, which suits proxies and logging. Stable since 1.33.

Containers in one pod share an IP and reach each other on `localhost`. To share files, they must mount the same volume.

Pods are disposable. If a container crashes, the kubelet restarts it in place, with the same IP and volumes. If the pod is gone, the new pod has a new name and a new IP.

## Requests and limits

| | Request | Limit |
|---|---|---|
| Who uses it | The scheduler, when it looks for a node | The kernel, while the container runs |
| CPU above it | Fine, if the node has spare CPU | Slowed down. Latency goes up with **no error** |
| Memory above it | Evicted first when the node runs low | Killed: `OOMKilled`, exit code 137 |

Three common traps:

- The scheduler adds up requests. It does not look at real use. If requests are too big, an idle node still takes no new pods.
- If you set a limit but no request, the request becomes equal to the limit.
- Latency from a CPU limit never shows up in logs. If p99 gets worse while average CPU is low, check the throttling count first (`container_cpu_cfs_throttled_periods_total`).

## QoS and eviction

When a node runs low on memory or disk, the kubelet removes pods. How you wrote requests and limits decides the order:

- **BestEffort:** nothing is set. Goes first.
- **Burstable:** some are set, or the request is below the limit. Pods that use more than their request go first.
- **Guaranteed:** CPU and memory are both set, and request equals limit. Goes last.

Model servers should be Guaranteed. A restart means loading the weights again, which costs too much.

## Config and secrets

You can use a ConfigMap or Secret in two ways, and they update differently:

- **Environment variable:** read once at start. It changes only when the pod restarts.
- **Mounted file:** the file updates after a short delay, but your program must read it again. A `subPath` mount never updates.

So “I changed the ConfigMap and nothing happened” is usually not a bug. Most teams put a hash of the config in a pod annotation, so a config change starts a normal rollout.

A Secret is only base64, not encryption. Anyone who can read the Secret sees the plain text. See [chapter 7](07_access.md).

## PID 1 and signals

To stop a container, the kubelet sends SIGTERM to process 1 inside it. It waits for the grace period (30 seconds by default) and then sends SIGKILL.

Process 1 has no default signal handling. If your program does not handle SIGTERM itself, the signal is ignored and every stop wastes 30 seconds. Starting with `sh -c "..."` has the same problem, because the shell does not pass the signal on. Write `exec ...` instead.

## For inference

- `memory` means host memory, **not GPU memory**. There is no limit to set for GPU memory. By default one container gets a whole card. See [chapter 8](08_scheduling_gpu.md).
- Engines with several processes pass data through `/dev/shm`, which is very small by default. The usual fix is an emptyDir with `medium: Memory`. It counts toward the memory limit.
- Weights go into host memory first and then to the GPU. So size the memory request by the model, not like a normal Go service.

## Hands-on

```bash
kubectl apply -f - <<'EOF'
apiVersion: v1
kind: Pod
metadata: {name: burn}
spec:
  containers:
  - name: main
    image: python:3.12-alpine
    command: [python3, -c, "while True: pass"]
    resources:
      requests: {cpu: 100m, memory: 64Mi}
      limits: {cpu: 200m, memory: 64Mi}
EOF
kubectl exec burn -- cat /sys/fs/cgroup/cpu.stat      # look at nr_throttled twice, 10 seconds apart
kubectl get pod burn -o jsonpath='{.status.qosClass}'
```

Then do two more things:

1. Change the command to `x = bytearray(200 << 20)`. See how it dies and what `Last State` says in `kubectl describe`.
2. Start a pod that only runs `time.sleep(86400)` and time `kubectl delete pod`. Then add `signal.signal(signal.SIGTERM, lambda *_: sys.exit(0))` and try again.

<details>
<summary>What happened in my run</summary>

- `burn` was throttled in 347 of 347 scheduling periods, and the logs showed nothing.
- The pod without a SIGTERM handler took 30.5 seconds to delete. With that one line, it took 0.6 seconds.

</details>

## Check yourself

- From a pod's YAML, say its QoS class, whether it can be throttled, and what happens if it uses too much memory.
- A node uses only 20% of its CPU, but a new pod gets `Insufficient cpu`. Why?
- Take one real service of yours. Which program is process 1, and what does it do on SIGTERM? Go and look. Don't guess.

## Read next

- [Resource Management for Pods and Containers](https://kubernetes.io/docs/concepts/configuration/manage-resources-containers/), up to the end of “How Kubernetes applies resource requests and limits”.
- [Pod QoS Classes](https://kubernetes.io/docs/concepts/workloads/pods/pod-qos/).
- [Sidecar Containers](https://kubernetes.io/docs/concepts/workloads/pods/sidecar-containers/), only the first half.

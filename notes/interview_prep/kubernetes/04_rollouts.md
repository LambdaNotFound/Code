# 4. Rollouts that drop nothing

A rollout can drop requests at two moments: a new pod gets traffic before it is ready, or an old pod is killed while it still has requests. Probes fix the first. Graceful shutdown fixes the second.

In a normal service a request takes milliseconds, so you may never notice. A model server streams a reply for seconds or minutes, and it takes minutes to start. Both moments get much longer.

## What a rolling update does

When you change the pod template, the Deployment gets a new ReplicaSet. The controller grows the new one and shrinks the old one. Two settings control the pace:

- **maxSurge:** how many extra pods are allowed. 25% by default.
- **maxUnavailable:** how many pods may be missing. 25% by default.

If the new version does not start, the rollout **stops** and the old pods keep serving. After `progressDeadlineSeconds` (10 minutes by default) the Deployment is marked as failed. It does **not roll back by itself**. You run `kubectl rollout undo`, or your release system does.

## Three probes

| Probe | Question | If it fails |
|---|---|---|
| startup | Has it finished starting? | Restarts the container after too many failures. The other two wait until it passes |
| readiness | Can it take traffic now? | Removed from the Service, **not restarted** |
| liveness | Is it stuck so that only a restart helps? | Restarts the container |

- If loading the model takes minutes, give that time to the startup probe. Don't stretch the liveness interval.
- A liveness probe should not check other services, or how busy the pod is. If it does, overload causes restarts, the remaining pods get busier, and they fall one after another.
- If you are not sure, leave liveness out. When the process crashes, the kubelet restarts it anyway.

## What happens when a pod stops

When the delete starts, **two things run at the same time**. Neither waits for the other:

```text
Line 1, kubelet on that node:         preStop  ->  SIGTERM  ->  grace period  ->  SIGKILL
Line 2, control plane and all nodes:  endpoint marked not ready  ->  each node updates its rules
```

If the program closes its port on SIGTERM while line 2 is still running, new requests are refused. So wait a little before you stop:

1. **preStop waits a few seconds**, so every node learns to stop sending traffic. `sleep` is a built-in action, so it works even when the image has no shell.
2. **After SIGTERM, take no new requests and finish the current ones.**
3. **Make the grace period long enough:** the preStop time plus the longest reply. The clock starts at the delete, so preStop is included.

## PodDisruptionBudget

To upgrade a node, you run `kubectl drain`, which moves its pods away. A PodDisruptionBudget (PDB) sets how many pods must stay. If there are not enough, the drain waits.

It only covers planned evictions. It does not cover a node that dies, or a rolling update. If you write “at least 3” and there are only 3, the drain **waits forever**. Add one replica, or write `maxUnavailable: 1`.

## For inference

- **The extra pod needs a GPU too.** With `maxSurge: 1, maxUnavailable: 0` and all GPUs in use, the new pod stays Pending and the rollout is stuck. Either keep one GPU free, or accept `maxUnavailable: 1` and lose one pod of capacity during the rollout.
- A new pod has an empty prefix cache, so it is slower at first. If you replace too many at once, the p99 time to first token jumps.
- If one start takes 3 minutes, replacing 20 replicas one by one takes 1 hour [COMPUTED]. Count rollout speed in your capacity plan.

## Hands-on

[labs/model.yaml](labs/model.yaml) is a fake vLLM with good settings: 10 seconds to load, about 4 seconds per reply, 10 seconds of preStop and a 60-second grace period. [labs/stream_load.py](labs/stream_load.py) keeps sending streaming requests and counts the broken ones.

```bash
docker build -t fake-vllm:lab . && kind load docker-image fake-vllm:lab --name lab
kubectl create configmap load --from-file=stream_load.py
kubectl apply -f model.yaml -f client.yaml
kubectl rollout status deploy/model
kubectl exec client -- python3 /load/stream_load.py http://model 60 &
sleep 5; kubectl rollout restart deploy/model; wait
```

First confirm 0 failures. Then break one thing at a time and compare: remove preStop; set the grace period to 1 second and remove preStop; remove both probes.

<details>
<summary>What happened in my run</summary>

10 streams at a time for 50 to 60 seconds, with one rolling update in the middle:

| Change | Failed / total | How they failed |
|---|---|---|
| None | 0 / 150 | |
| No preStop | 1 / 151 | Connection refused |
| Grace period of 1 second, no preStop | 11 / 150 | Stream cut in the middle |
| No startup or readiness probe | 260 / 370 | Connection refused |

Removing preStop broke only 1 request, because this cluster is small and its rules update fast. With many nodes this window is longer. Don't leave preStop out because your laptop shows only 1 failure.

</details>

**A trap:** the fake vLLM has its own `--startup-duration` option, but it only makes the health check return 503. Requests still get answers. If you use it to test “no probes”, you see 0 failures. That is why the [Dockerfile](labs/Dockerfile) here opens the port only after loading ends.

## Check yourself

- You ran all four rows of the table yourself, and you can explain why each one fails that way.
- Draw the two lines of a pod stopping, and say which gap preStop covers.
- The longest reply takes 3 minutes and preStop takes 15 seconds. What is the smallest safe grace period?
- Release a version whose image does not exist. Show that the old version is fine, then roll back.

## Read next

- [Termination of Pods](https://kubernetes.io/docs/concepts/workloads/pods/pod-termination/), the most important page for this chapter.
- [Liveness, Readiness, and Startup Probes](https://kubernetes.io/docs/concepts/workloads/pods/probes/).
- [Pods And Endpoints Termination Flow](https://kubernetes.io/docs/tutorials/services/pods-and-endpoint-termination-flow/), a tutorial you can follow.
- [Disruptions](https://kubernetes.io/docs/concepts/workloads/pods/disruptions/), about PDBs.

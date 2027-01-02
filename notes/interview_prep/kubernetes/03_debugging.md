# 3. Debugging

A pod passes five gates between creation and its first request. Find the gate where it is stuck, then think about the cause.

On-call work and interviews both test this. The common mistake is to read the logs first. In half of these problems the container never started, so there are no logs.

## Five gates

| Gate | Look at | When it fails | Common causes |
|---|---|---|---|
| 1. Schedule | Is `NODE` set? | `Pending` | Request too big, taint, not enough GPUs, PVC not bound |
| 2. Image | Events | `ImagePullBackOff` | Wrong tag, no permission, big image still loading |
| 3. Start | Exit code, `logs --previous` | `CrashLoopBackOff`, `CreateContainerConfigError` | Program crashed, ConfigMap missing, OOM |
| 4. Ready | `READY` is `0/1` | `Running` but not ready | Readiness probe fails |
| 5. Traffic | EndpointSlice | All pods ready, requests still fail | Selector or port does not match, NetworkPolicy |

For the first three gates, the events at the bottom of `kubectl describe pod` usually give the answer.

## Commands, in order

```bash
kubectl get pod -o wide                         # which gate?
kubectl describe pod POD                        # events are at the bottom
kubectl logs POD --previous                     # logs from before the last crash
kubectl get endpointslices -l kubernetes.io/service-name=SVC
kubectl debug -it POD --image=busybox:1.37 --target=CONTAINER
```

The last command adds a temporary container to a running pod. Use it when the image has no shell. Most Go parts of an inference stack are like that.

Events are kept for only 1 hour by default. When something breaks in production, save the events first, then look for the cause.

## Exit codes

- **137** = 128 + 9, killed by SIGKILL. Check `Reason`. If it says `OOMKilled`, it was memory. If not, the grace period probably ran out.
- **143** = 128 + 15, stopped after SIGTERM. This is a normal stop.
- **1, 2 and similar:** the program ended by itself. Read the logs.
- **0 but in CrashLoop:** the program finished normally, but a Deployment wants it to run forever.

## Two states that lie

- **Pending with no events at all:** the problem is not resources. The scheduler is not working, or `schedulerName` is wrong.
- **Running and READY 1/1:** a container with no readiness probe counts as ready the moment it starts. `Running` only says that the process exists, not that it can serve.

## Hands-on

[labs/broken.yaml](labs/broken.yaml) has six broken apps. Each one is broken in a different place.

```bash
kubectl apply -f broken.yaml
kubectl -n broken get pod,svc
```

Take 20 minutes. Write one line for each: which gate, what cause, and which command showed it. `f` looks healthy. Its problem is that the Service does not answer.

<details>
<summary>Answers. Open them when you are done</summary>

| App | State | Cause |
|---|---|---|
| a | `ImagePullBackOff` | Two digits in the image tag are swapped. It should be 1.37 |
| b | `CrashLoopBackOff` | The model file does not exist. `logs` shows it |
| c | `CrashLoopBackOff` | Needs 200 MB, and the limit is 64Mi. `describe` shows `OOMKilled`, 137 |
| d | `Pending` | Asks for 500 CPUs. It should be `500m` |
| e | `CreateContainerConfigError` | The ConfigMap `e-config` does not exist |
| f | `Running`, but no endpoints | The Service selects `f-web`, and the pod's label is `f` |

In `get pod`, `c` looks the same as `b`: both are `CrashLoopBackOff`. Only `describe` tells them apart.

</details>

When you are done, ask Claude for six new ones without telling you what it broke. Then do it again.

## Check yourself

- Get five of six right, each within 5 minutes, with a first command that points the right way.
- Name the five gates from memory. For each one, give an example that you have seen at work or could see.

## Read next

- [Debug Pods](https://kubernetes.io/docs/tasks/debug/debug-application/debug-pods/) and [Debug Services](https://kubernetes.io/docs/tasks/debug/debug-application/debug-service/). The second one checks a Service step by step. Type along with it once.
- [Debug Running Pods](https://kubernetes.io/docs/tasks/debug/debug-application/debug-running-pod/), only the part on ephemeral containers.

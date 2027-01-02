# 6. Storage and stateful programs

A container's file system disappears with the container. Anything you want to keep goes in a volume, and each kind of volume has its own lifetime.

You don't need to go deep here. Most of an inference platform is stateless. Only one question really matters: where do you keep tens of gigabytes of weights?

## How long a volume lives

| Type | Lifetime | Use it for |
|---|---|---|
| emptyDir | As long as the pod. It survives a container restart | Temporary files, `/dev/shm`, sharing inside a pod |
| PersistentVolumeClaim | Independent of the pod | Databases, shared weights |
| hostPath | As long as the node | System components. Avoid it in apps: it ties you to one node and is a security risk |
| image | Read-only, same as the image | Mounting a model as an image. Stable since 1.36 |

## PV, PVC and StorageClass

- A **PVC** is a request: “I want 100 GB, read and write”.
- A **PV** is the real disk.
- A **StorageClass** says how to create disks automatically. With it, writing a PVC gives you a PV.

One point about scheduling: a cloud disk belongs to one zone. If the disk was created in zone A, the pod can only run in zone A. When a pod is Pending and the event says `volume node affinity conflict`, this is the reason.

## StatefulSet, DaemonSet, Job

- **StatefulSet:** each pod has a fixed name (`kv-0`, `kv-1`), a fixed DNS name and its own disk. Pods start and update in order. Use it for databases and for programs that must know “which number am I?”.
- **DaemonSet:** one pod per node. Logging, monitoring and the GPU device plugin work this way.
- **Job:** runs to the end, and retries on failure. Use it for batch inference and evals.

## For inference: where to keep weights

| Place | Good | Cost |
|---|---|---|
| Inside the image | The version is tied to the code | An image of tens of gigabytes, pulled on every new node |
| Shared file system (a ReadWriteMany PVC) | One copy, mount and use | Many replicas starting together fight for bandwidth |
| Object storage, streamed to the GPU at start | Fast, uses no local disk | Needs a special loader |
| A cache on each node's local disk | The second start is fast | Something must fill it and clean it |

Your choice sets the cold start time. That sets how much spare capacity you need in [chapter 9](09_autoscaling.md).

## Hands-on

Write a StatefulSet with 2 replicas. Use `volumeClaimTemplates` to give each one 10Mi, and start it with `date >> /data/starts; sleep 1d`. Then:

1. Delete `kv-0`. What is the new pod called, and how many lines are in `/data/starts`?
2. Run `nslookup kv-0.kv` from `kv-1`. Did the IP change?
3. Delete the whole StatefulSet. Are the PVCs still there?

<details>
<summary>What happened in my run</summary>

`kv-0` came back as `kv-0`, and its file had two lines. Its IP changed from `.27` to `.28`. The name and the disk are fixed, but the IP is not, so connect by DNS name. After the StatefulSet was deleted, the PVCs were still there. You delete them yourself.

</details>

## Check yourself

- Why does a model server usually run as a Deployment and not a StatefulSet? When is that wrong?
- A model is 140 GB, 20 replicas start together, and shared storage gives 10 GB/s. How long does loading take? How can you shorten it?

## Read next

- [Volumes](https://kubernetes.io/docs/concepts/storage/volumes/), only the four types in the table above.
- [StatefulSets](https://kubernetes.io/docs/concepts/workloads/controllers/statefulset/), up to “Deployment and Scaling Guarantees”.

# 8. Scheduling and GPUs

For each pod, the scheduler does two steps. It removes the nodes that cannot take the pod, then scores the rest and picks the best. To the scheduler, a GPU is only a number on a node.

For a platform job, this is the most valuable chapter. Ten free GPUs that cannot hold one 4-GPU pod is an everyday problem in a GPU cluster.

## Two steps: filter and score

- **Filter:** does the request fit? Does the pod tolerate the taints? Does affinity match? Is the disk in this zone?
- **Score:** by default, it prefers **emptier** nodes and spreads the load. That is good for CPU services and bad for GPUs.

The result is just a `nodeName` on the pod. Nothing is promised after that. If a better node appears later, the scheduler does not move the pod.

## Saying what you need

| Setting | Direction | Example |
|---|---|---|
| nodeSelector, node affinity | Pod chooses nodes | Only nodes with an H100 |
| taint plus toleration | Node keeps pods out | GPU nodes refuse normal pods |
| pod anti-affinity | Pod avoids pods | Two replicas never on one node |
| topology spread | Even across zones | About the same number in each of three zones |

A toleration means “may go there”, not “must go there”. To keep GPU pods on GPU nodes, you need both the taint and a nodeSelector.

## How a GPU becomes a number

NVIDIA's **device plugin** is a DaemonSet. It counts the GPUs on a node and tells the kubelet. The kubelet writes `nvidia.com/gpu: 8` in the node's status. A pod asks for GPUs in its `limits`.

This model is very simple, so it has limits:

- Whole numbers only, with no overbooking.
- One GPU goes to one container.
- It knows nothing about the model, the memory, or how GPUs are connected. To tell them apart, you label the nodes.

## Fragmentation

Three nodes have 4 GPUs each. Three pods arrive that need 1 GPU each. Default scoring spreads them over the three nodes, so each node has 3 left. Now 9 GPUs are free, but a pod that needs 4 fits nowhere.

Fixes:

1. Change the scoring to `MostAllocated`. It fills one node before it uses the next.
2. Separate big and small jobs: one group of nodes for each.
3. Let a big job with high priority push small ones out (preemption).
4. Move small jobs together from time to time. For model servers this is costly, because they must load again.

## Priority and preemption

A PriorityClass gives a pod a number. When a high-priority pod does not fit, the scheduler removes lower ones to make room.

A common setup: live inference is high, batch jobs are low. Batch jobs use the idle GPUs and leave when traffic comes. A removed pod still goes through the shutdown in chapter 4, so freeing a GPU can take a full grace period.

## Sharing one GPU

| Way | Isolation | Good for |
|---|---|---|
| time-slicing | None. Pods fight for GPU memory | Development |
| MPS | Limits each user's memory and compute | A few small models |
| MIG | Split in hardware, no effect on each other | Supported GPUs (A100, H100 and others), in fixed sizes |

Big models don't need these. One GPU is often not enough for them.

## DRA: the next way to ask

Dynamic Resource Allocation is stable since 1.34. It turns a GPU from “a number” into “an object with properties”. It works much like asking for a disk:

- **ResourceSlice:** the driver reports which devices a node has, their model and their memory.
- **DeviceClass:** a type of device that the admin defines.
- **ResourceClaim:** the pod's request. It can have conditions, such as “more than 40 GB of memory”.

The work is split clearly too: the scheduler **chooses**, and the driver on the node **connects**. Both ways exist today, and most older clusters still use the device plugin.

## All pods of a group, or none

If a model needs two nodes, one replica is a group of pods. If only half of them start, they hold GPUs and do nothing. If two groups each get half, they wait for each other forever.

- **LeaderWorkerSet:** treats a group of pods as one replica. They are created, updated and restarted together. This is the standard way to run a model on several nodes.
- **Kueue:** a queue in front of the scheduler. It lets a whole group in only when there is enough quota, and teams can lend quota to each other.
- **Built-in gang scheduling:** beta since 1.37 and off by default. It is enough to know that it exists.

## Hands-on

kind has no GPU. But to the scheduler a GPU is only a number, so you can write a fake one.

```bash
for n in lab-worker lab-worker2 lab-worker3; do
  kubectl patch node $n --subresource=status --type=json \
    -p '[{"op":"add","path":"/status/capacity/nvidia.com~1gpu","value":"4"}]'
done
kubectl get nodes -o custom-columns='NODE:.metadata.name,GPU:.status.allocatable.nvidia\.com/gpu'
```

1. **Fragmentation:** start `small` with 3 replicas and 1 GPU each. Then start `big`, which needs 4. Where did `small` go, and what do the events of `big` say?
2. **Preemption:** create a PriorityClass with `value: 100000` for `big`. Who gets pushed out?
3. **Taint:** add `nvidia.com/gpu=present:NoSchedule` to all three nodes. Where does a pod without a toleration go? Remove the taint after.
4. **DRA:** run `kubectl apply -f dra.yaml`. [This file](labs/dra.yaml) describes the devices of two nodes by hand: an A10 with 24Gi and an H100 with 80Gi. The pod asks for more than 40Gi. See which node it gets, then see why it does not start.

<details>
<summary>What happened in my run</summary>

1. The three `small` pods were on three different nodes. `big` stayed Pending with `3 Insufficient nvidia.com/gpu`, while 9 GPUs in the cluster were free.
2. `big` started after a few seconds. The `small` pod on `lab-worker2` got a `Preempted` event and was created again on another node.
4. The pod went to the node with the H100, and the claim was `allocated,reserved`. Then the kubelet said `DRA driver gpu.example.com is not registered`. This shows the split: the scheduler chose, and the driver should connect, but there is no driver here.

</details>

I did not run LeaderWorkerSet, Kueue or a real GPU driver.

## Check yourself

- Draw 3 nodes with 4 GPUs each. Explain why 9 free GPUs cannot hold one 4-GPU pod. Give two fixes and the cost of each.
- The scheduler placed a pod, and later a better node becomes free. What happens?
- A 45-minute mock: design a GPU job scheduler. Cover fragmentation, priority, group scheduling and quotas.

## Read next

- [Kubernetes Scheduler](https://kubernetes.io/docs/concepts/scheduling-eviction/kube-scheduler/), [Taints and Tolerations](https://kubernetes.io/docs/concepts/scheduling-eviction/taint-and-toleration/) and [Resource Bin Packing](https://kubernetes.io/docs/concepts/scheduling-eviction/resource-bin-packing/).
- [Schedule GPUs](https://kubernetes.io/docs/tasks/manage-gpus/scheduling-gpus/), very short.
- [Understanding DRA](https://cncf.io/blog/2026/07/01/understanding-dynamic-resource-allocation-in-kubernetes), a CNCF blog post with four examples on real GPUs.
- [LeaderWorkerSet overview](https://lws.sigs.k8s.io/docs/overview/).
- If you have time: [Scaling Kubernetes to 7,500 nodes](https://openai.com/index/scaling-kubernetes-to-7500-nodes/) by OpenAI, on group scheduling, team taints and GPU health checks. It is from 2021. The methods still apply, but some tool names have changed.

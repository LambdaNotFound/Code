# 8. 调度和 GPU

Scheduler 对每个 pod 做两步：先去掉不能放的机器，再给剩下的打分，选最高的。对它来说，一张 GPU 只是机器上的一个整数。

这一章在平台岗里最值钱。10 张空着的卡放不下一个要 4 张的 pod，是 GPU 集群每天都有的问题。

## 两步：过滤和打分

- **过滤**：request 放得下吗？taint 能容忍吗？affinity 满足吗？盘在这个可用区吗？
- **打分**：默认偏向**空的**机器，把负载摊开。对 CPU 服务是好事，对 GPU 正好相反。

选好后只是在 pod 上写一个 `nodeName`，不预留、不承诺。之后机器变了，scheduler 也不会把 pod 搬走。

## 说出你的要求

| 写法 | 方向 | 例子 |
|---|---|---|
| nodeSelector、node affinity | pod 挑机器 | 只去 H100 的机器 |
| taint 加 toleration | 机器挡 pod | GPU 机器不收普通 pod |
| pod anti-affinity | pod 躲开 pod | 两个 replica 不在同一台 |
| topology spread | 按可用区摊匀 | 三个区各放差不多一样多 |

toleration 只是“允许去”，不是“一定去”。要把 GPU pod 固定在 GPU 机器上，taint 和 nodeSelector 都要写。

## GPU 怎么变成一个数字

NVIDIA 的 **device plugin** 是一个 DaemonSet。它数出机器上有几张卡，告诉 kubelet，kubelet 写进 node 的 status：`nvidia.com/gpu: 8`。pod 在 `limits` 里写要几张。

这个模型很简单，所以限制也多：

- 只能是整数，不能超卖。
- 一张卡只给一个容器。
- 不知道型号、显存、卡和卡之间怎么连。要区分只能靠给机器打 label。

## 碎片

三台机器各 4 张卡，来了三个只要 1 张的 pod。默认打分把它们摊到三台上，每台剩 3 张。现在空着 9 张，要 4 张的 pod 却一个也放不下。

办法：

1. 打分换成 `MostAllocated`，先填满一台再用下一台。
2. 大小任务分开：小的去一组机器，大的去另一组。
3. 高优先级的大任务把小任务挤走（抢占）。
4. 定期把小任务搬到一起。模型服务搬家要重新加载，代价高。

## 优先级和抢占

PriorityClass 给 pod 一个数字。高的放不下时，scheduler 会赶走低的，给它腾地方。

常见用法：在线推理高，批量任务低。平时批量任务吃掉空闲的卡，流量来了让出来。被赶走的 pod 照样走第 4 章的退出流程，所以腾一张卡最慢要等一个宽限期。

## 一张卡给几个人用

| 办法 | 隔离 | 适合 |
|---|---|---|
| time-slicing | 没有，显存互相抢 | 开发环境 |
| MPS | 限制每个人的显存和算力 | 几个小模型 |
| MIG | 硬件切开，互不影响 | 支持的型号（A100、H100 等），切法固定 |

大模型用不上这些：一张卡往往还不够。

## DRA：下一代的写法

Dynamic Resource Allocation 从 1.34 起稳定。它把 GPU 从“一个数字”变成“有属性的对象”，用法和申请盘很像：

- **ResourceSlice**：驱动上报，这台机器有哪些设备、什么型号、多少显存。
- **DeviceClass**：管理员定的一类设备。
- **ResourceClaim**：pod 的申请，可以写条件：“显存大于 40 GB”。

分工也清楚了：scheduler 负责**选**，机器上的驱动负责**接好**。现在两种写法并存，老集群多半还是 device plugin。

## 一组 pod 要么全上，要么都不上

一个模型大到要两台机器，一个 replica 就是一组 pod。一次只上一半，占着卡又不能用；两组各上一半，就互相等死。

- **LeaderWorkerSet**：把一组 pod 当成一个 replica，一起建、一起更新、一起重启。多机推理的标准写法。
- **Kueue**：在 scheduler 前面排队。额度够了才整组放行，额度可以在团队之间借。
- **内置的 gang scheduling**：1.37 起是 beta，默认关着。知道有它就行。

## 动手

kind 没有 GPU，但对 scheduler 来说那只是一个数字，所以可以写一个假的。

```bash
for n in lab-worker lab-worker2 lab-worker3; do
  kubectl patch node $n --subresource=status --type=json \
    -p '[{"op":"add","path":"/status/capacity/nvidia.com~1gpu","value":"4"}]'
done
kubectl get nodes -o custom-columns='NODE:.metadata.name,GPU:.status.allocatable.nvidia\.com/gpu'
```

1. **碎片**：起一个 3 个 replica、各 1 张卡的 `small`，再起一个要 4 张的 `big`。看 `small` 在哪，`big` 的事件写了什么。
2. **抢占**：建一个 `value: 100000` 的 PriorityClass 给 `big`，看谁被赶走。
3. **taint**：给三台机器加 `nvidia.com/gpu=present:NoSchedule`，看不带 toleration 的 pod 去哪。做完去掉。
4. **DRA**：`kubectl apply -f dra.yaml`。[这个文件](labs/dra.yaml)手写了两台机器的设备：一张 24Gi 的 A10，一张 80Gi 的 H100。pod 要“大于 40Gi”的。看它去了哪台，然后看它为什么起不来。

<details>
<summary>我跑出来的结果</summary>

1. 三个 `small` 各在一台机器上。`big` 一直 Pending，事件是 `3 Insufficient nvidia.com/gpu`，而集群里空着 9 张。
2. 几秒后 `big` 起来了，`lab-worker2` 上的 `small` 收到 `Preempted` 事件，在别的机器上重建。
4. pod 被分到有 H100 的机器，claim 是 `allocated,reserved`。然后 kubelet 报 `DRA driver gpu.example.com is not registered`。正好看出分工：选是 scheduler 做的，接是驱动做的，而这里没有驱动。

</details>

LeaderWorkerSet、Kueue 和真的 GPU 驱动我没有跑。

## 过关

- 画出 3 台机器、每台 4 张卡，讲清楚 9 张空闲为什么放不下 1 个要 4 张的 pod，给出两个办法和各自的代价。
- 能回答：scheduler 放了一个 pod 之后，有更合适的机器空出来，会怎样？
- 45 分钟的 mock：设计一个 GPU job scheduler。要讲到碎片、优先级、整组调度、配额。

## 读什么

- [Kubernetes Scheduler](https://kubernetes.io/docs/concepts/scheduling-eviction/kube-scheduler/)、[Taints and Tolerations](https://kubernetes.io/docs/concepts/scheduling-eviction/taint-and-toleration/)、[Resource Bin Packing](https://kubernetes.io/docs/concepts/scheduling-eviction/resource-bin-packing/)。
- [Schedule GPUs](https://kubernetes.io/docs/tasks/manage-gpus/scheduling-gpus/)，很短。
- [Understanding DRA](https://cncf.io/blog/2026/07/01/understanding-dynamic-resource-allocation-in-kubernetes)，CNCF 博客，四个真 GPU 上的例子。
- [LeaderWorkerSet overview](https://lws.sigs.k8s.io/docs/overview/)。
- 有余力：OpenAI 的 [Scaling Kubernetes to 7,500 nodes](https://openai.com/index/scaling-kubernetes-to-7500-nodes/)，讲整组调度、团队 taint 和 GPU 健康检查。2021 年的文章，做法还适用，工具名有些换了。

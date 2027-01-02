# 9. 扩缩容

扩缩容是两层循环：HPA 决定要几个 pod，node autoscaler 决定要几台机器。每一层都有延迟，加起来就是你要提前留的空闲容量。

选对信号比调参数重要。信号选错了，参数怎么调都不对。

## HPA 怎么算

每 15 秒算一次：

```text
想要的 replica 数 = 向上取整( 现在的 replica 数 x 现在的值 / 目标值 )
```

3 个 replica，平均 CPU 90%，目标 60%：3 × 90 / 60 = 4.5，变成 5 个。差距在 10% 以内就不动。写了几个指标时，取算出来最大的那个。

CPU 的百分比是**相对 request** 的，不是相对机器。没写 request，HPA 就算不出来，什么都不做。

## 选什么信号

好信号有两个条件：负载变大它就变大；**加了 replica，它会降下来**。

- **CPU**：对普通 Go 服务可以，对 GPU 服务没用，瓶颈不在 CPU。
- **GPU 利用率**：一个用户就能让它到 100%，说明不了还能不能接活。
- **排队数**：有排队才开始扩，已经晚了。一扩好它就接近 0，又想缩回去。
- **正在跑的加上排队的**：这是总需求，不会因为扩了就归零。除以每个 replica 能同时跑几个，就是要几个 replica。

第二个条件我用实验看过：让每个 pod 都死循环烧 CPU，指标永远是 200%，HPA 就从 1 一路加到上限 5。加 replica 降不下来的指标，结果一定是顶到上限。

## 快扩慢缩

- 扩容默认不等，但有限速：每 15 秒最多翻一倍或加 4 个，取大的那个。
- 缩容默认看过去 5 分钟里的最大值，用来防抖。
- 缩容就是停 pod，第 4 章的退出流程一样要有，否则每次缩容都在切断请求。
- 缩掉一个 replica，也丢掉了它的 prefix cache。

## KEDA 和缩到 0

HPA 直接能用的只有 CPU 和内存，别的指标要有人接给它。**KEDA** 就做这件事，接 Prometheus、Kafka 之类的来源，并负责 0 和 1 之间的切换。1.37 起 HPA 自己也能把 `minReplicas` 设成 0，但要用自定义或外部指标。

缩到 0 省钱，代价是第一个请求要等完整的冷启动。适合内部的、不常用的模型。

## 机器也要扩

pod 放不下就 Pending，node autoscaler（Cluster Autoscaler 或 Karpenter）看到后去找云厂商要机器。它只看 request，不看实际用量。

GPU 机器经常要不到。所以很多团队提前占着机器，上面放低优先级的“占位 pod”，真的任务来了把它挤走。

## 冷启动要多少空闲容量

把每一段加起来：

```text
发现（抓指标 + HPA 周期）+ 要机器 + 拉镜像 + 加载权重 + ready
```

这段时间里新容量是 0，流量却在涨。所以：

```text
空闲容量 >= 流量每秒涨多少 x 上面的总秒数
```

冷启动 3 分钟、流量 20 秒翻倍，任何扩缩容都来不及。只能靠平时留的空闲、短队列和主动丢请求。

## 动手

先装 [KEDA](https://keda.sh/docs/2.21/deploy/)。[labs/autoscale.yaml](labs/autoscale.yaml) 里有 Prometheus 和 ScaledObject，每个 replica 最多同时跑 32 个，目标定在 24。

```bash
kubectl apply -f autoscale.yaml
kubectl get hpa -w                 # 另一个窗口
kubectl exec client -- python3 /load/stream_load.py http://model 60 120
kubectl exec client -- python3 /load/stream_load.py http://model 90 8     # 看缩容有没有切断请求
```

先手算：120 个并发，应该扩到几个？从流量到来，到新 pod ready，要几秒？写下来再跑。

然后把 query 改成只看 `vllm:num_requests_waiting`，再跑一次，比较两条曲线。

<details>
<summary>我跑出来的结果</summary>

- 120 / 24 = 5 个，和手算一样。
- 流量到来后约 14 秒，HPA 才看到 120；约 27 秒，5 个全部 ready，其中 10 秒是假的加载时间。真模型把这 10 秒换成几分钟。
- 从 5 个缩回 1 个的过程中，144 个流式请求 0 个被切断。
- 只看排队数：同样一直是 120 个并发，21 秒扩到 4 个，40 秒缩到 3 个，55 秒缩到 2 个。负载没变，replica 数自己在抖。（缩容窗口我设成 30 秒，默认 5 分钟会抖得慢一些。）
- KEDA 和 Prometheus 不在同一个 namespace，地址要写成 `prometheus.default`。

我用的是从源码编译的 KEDA 2.21.2，装好后 API server 一直说它的指标接口不可用，重启 API server 才好。你用官方安装包多半遇不到。遇到了先看 `kubectl get apiservice | grep external`。

</details>

## 过关

- 先手算再实验，差得多时能说出差在哪一段。
- 能说出为什么不按 GPU 利用率扩容，为什么只看排队数会来回抖。
- 给你启动时间、每个 replica 的并发、流量涨速，能算出平时要留几个空闲 replica。

## 读什么

- [Horizontal Pod Autoscaling](https://kubernetes.io/docs/concepts/workloads/autoscaling/horizontal-pod-autoscale/)，重点是 “Algorithm details”。
- [Node Autoscaling](https://kubernetes.io/docs/concepts/cluster-administration/node-autoscaling/)。
- [KEDA Prometheus scaler](https://keda.sh/docs/2.21/scalers/prometheus/)。
- 入门指南的 [Part 7](../inference_infrastructure_guide.md#7-autoscaling-and-cold-starts)。

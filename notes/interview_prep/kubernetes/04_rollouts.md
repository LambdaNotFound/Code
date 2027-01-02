# 4. 不丢请求的发布

发布丢请求只有两个时刻：新 pod 还没好就收到流量，旧 pod 还有请求就被杀掉。probe 管第一个，优雅退出管第二个。

普通服务的请求几毫秒就结束，出错也看不见。模型服务的回复要流式输出几秒到几分钟，启动又要几分钟，两个时刻都被放大了。

## 滚动更新在做什么

改 Deployment 的 pod 模板，会多出一个新的 ReplicaSet。controller 一边放大新的，一边缩小旧的，两个参数管节奏：

- **maxSurge**：最多可以多出几个 pod。默认 25%。
- **maxUnavailable**：最多可以少几个。默认 25%。

新版本起不来时，滚动更新会**停住**，旧 pod 继续服务。等 `progressDeadlineSeconds`（默认 10 分钟）过去，Deployment 标记为失败，但**不会自动回滚**。要你自己 `kubectl rollout undo`，或者让发布系统来做。

## 三种 probe

| Probe | 回答的问题 | 没过会怎样 |
|---|---|---|
| startup | 启动完了吗？ | 超过次数就重启容器。没过之前，另外两个不跑 |
| readiness | 现在能收流量吗？ | 从 Service 里摘掉，**不重启** |
| liveness | 是不是死锁了，只能重启？ | 重启容器 |

- 加载模型要几分钟，用 startup probe 给足时间，不要把 liveness 的间隔调长。
- liveness 不要检查下游，也不要检查“忙不忙”。否则一过载就重启，剩下的 pod 更忙，连锁倒下。
- 没把握就不写 liveness。进程自己崩了，kubelet 本来就会重启它。

## 停一个 pod 时发生什么

删除一开始，**两条线同时走**，谁也不等谁：

```text
线 1，那台机器的 kubelet：   preStop  ->  SIGTERM  ->  等宽限期  ->  SIGKILL
线 2，控制平面和各台机器：   endpoint 标记为不 ready  ->  每台机器更新转发规则
```

如果程序一收到 SIGTERM 就关端口，而线 2 还没走完，这段时间的新请求会被拒绝。所以要先等一会儿再停：

1. **preStop 等几秒**，让所有机器都知道别再发流量过来。`sleep` 是内置的动作，镜像里没有 shell 也能用。
2. **收到 SIGTERM 后不接新请求，把手上的做完。**
3. **宽限期要够长**：preStop 的时间，加上最长的一次回复。宽限期从删除开始算，preStop 也算在里面。

## PodDisruptionBudget

升级机器时会 `kubectl drain`，把上面的 pod 赶走。PodDisruptionBudget（PDB）规定最少要留几个，不够就先不赶。

它只管主动的驱逐，不管机器突然宕机，也不管滚动更新。写成“最少 3 个”而一共就 3 个，drain 会**永远卡住**。要么多一个 replica，要么写 `maxUnavailable: 1`。

## 在 inference 里

- **多出来的那个 pod 也要 GPU。** `maxSurge: 1, maxUnavailable: 0` 在 GPU 全满时，新 pod 会一直 Pending，发布卡住。要么留一张空闲的卡，要么接受 `maxUnavailable: 1`，发布期间少一份容量。
- 新 pod 的 prefix cache 是空的，刚 ready 时比旧的慢。一次换太多，p99 首 token 延迟会跳一下。
- 一次 3 分钟的启动，20 个 replica 一个一个换要 1 小时 [COMPUTED]。发布速度也要算进容量规划。

## 动手

[labs/model.yaml](labs/model.yaml) 是一份配好的假 vLLM：加载 10 秒，每个回复约 4 秒，preStop 10 秒，宽限期 60 秒。[labs/stream_load.py](labs/stream_load.py) 持续发流式请求，数断了几个。

```bash
docker build -t fake-vllm:lab . && kind load docker-image fake-vllm:lab --name lab
kubectl create configmap load --from-file=stream_load.py
kubectl apply -f model.yaml -f client.yaml
kubectl rollout status deploy/model
kubectl exec client -- python3 /load/stream_load.py http://model 60 &
sleep 5; kubectl rollout restart deploy/model; wait
```

先确认 0 失败，再每次只弄坏一处，对比失败数：去掉 preStop；宽限期改成 1 秒并去掉 preStop；去掉两个 probe。

<details>
<summary>我跑出来的结果</summary>

10 个并发，压 50 到 60 秒，中间滚动更新一次：

| 改动 | 失败 / 总数 | 怎么失败的 |
|---|---|---|
| 不改 | 0 / 150 | |
| 去掉 preStop | 1 / 151 | 连接被拒绝 |
| 宽限期 1 秒，去掉 preStop | 11 / 150 | 流到一半断开 |
| 去掉 startup 和 readiness probe | 260 / 370 | 连接被拒绝 |

去掉 preStop 只错了 1 个，因为集群小，转发规则更新得快。机器多的时候这段时间更长，不要因为本地只错 1 个就不写。

</details>

**一个坑**：假 vLLM 自带的 `--startup-duration` 只让健康检查返回 503，请求照样回答。用它做“去掉 probe”的对比，失败数会是 0。所以这里的 [Dockerfile](labs/Dockerfile) 让端口在加载完之后才打开。

## 过关

- 四行对比表是你自己跑出来的，并能解释每一行为什么会那样失败。
- 能画出停 pod 时的两条线，说出 preStop 补的是哪一段。
- 能算：最长回复 3 分钟，preStop 15 秒，宽限期至少写多少？
- 发一个镜像不存在的版本，证明旧版本没受影响，再回滚。

## 读什么

- [Termination of Pods](https://kubernetes.io/docs/concepts/workloads/pods/pod-termination/)，这一章最重要的一页。
- [Liveness, Readiness, and Startup Probes](https://kubernetes.io/docs/concepts/workloads/pods/probes/)。
- [Pods And Endpoints Termination Flow](https://kubernetes.io/docs/tutorials/services/pods-and-endpoint-termination-flow/)，可以跟着做的教程。
- [Disruptions](https://kubernetes.io/docs/concepts/workloads/pods/disruptions/)，讲 PDB。

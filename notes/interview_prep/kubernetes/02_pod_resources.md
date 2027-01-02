# 2. Pod 和资源

Pod 是一组一起调度、共用网络的容器。request 决定它能放在哪，limit 决定它什么时候被掐住或杀掉。

## Pod 里有什么

- **主容器**：你的服务。
- **init 容器**：按顺序跑完，主容器才启动。适合下载权重、等依赖。
- **sidecar**：带 `restartPolicy: Always` 的 init 容器。它先起、后停，适合代理和日志。1.33 起稳定。

同一个 pod 里的容器共用一个 IP，用 `localhost` 互相访问，文件要靠挂同一个 volume 才能共享。

pod 是一次性的。容器崩了，kubelet 在原地重启它，IP 和 volume 都不变。pod 没了，新 pod 是另一个名字、另一个 IP。

## request 和 limit

| | request | limit |
|---|---|---|
| 谁用它 | scheduler 找机器时用 | 内核运行时强制执行 |
| CPU 超了 | 没关系，有空闲就能用 | 被限速，延迟变高，**没有报错** |
| 内存超了 | 机器缺内存时先被驱逐 | 被杀掉，`OOMKilled`，退出码 137 |

三个常见的坑：

- scheduler 只看 request 的总和，不看实际用量。request 写大了，机器闲着也放不下新 pod。
- 只写 limit 不写 request，request 会自动等于 limit。
- CPU limit 造成的延迟不会出现在日志里。p99 变差而 CPU 平均值不高时，先看限速次数（`container_cpu_cfs_throttled_periods_total`）。

## QoS 和驱逐

机器的内存或磁盘不够时，kubelet 会主动赶走 pod。request 和 limit 的写法决定了顺序：

- **BestEffort**：什么都没写。最先走。
- **Burstable**：写了一部分，或者 request 小于 limit。超过 request 的先走。
- **Guaranteed**：CPU 和内存都写了，而且 request 等于 limit。最后走。

模型服务器应该是 Guaranteed：重启一次要重新加载权重，代价太大。

## 配置和密钥

ConfigMap 和 Secret 有两种用法，更新时的表现不同：

- **环境变量**：启动时读一次，改了不会变，要重启 pod。
- **挂成文件**：改了以后文件会慢慢更新，但程序要自己重新读。用 `subPath` 挂的不更新。

所以“改了 ConfigMap 没反应”通常不是故障。多数团队把配置的 hash 写进 pod 的 annotation，配置一变就触发一次正常发布。

Secret 只是 base64，不是加密。能读 Secret 的人就能看到明文，见[第 7 章](07_access.md)。

## PID 1 和信号

停一个容器时，kubelet 给里面的 1 号进程发 SIGTERM，等宽限期（默认 30 秒）过完再发 SIGKILL。

1 号进程没有默认的信号处理。程序没有自己注册 SIGTERM，信号就被忽略，每次停止都白等 30 秒。用 `sh -c "..."` 启动也一样，shell 不会把信号转给子进程，要写成 `exec ...`。

## 在 inference 里

- `memory` 管的是主机内存，**不管显存**。显存没有 limit 可写，一张卡默认整张给一个容器，见[第 8 章](08_scheduling_gpu.md)。
- 多进程的推理引擎用 `/dev/shm` 传数据，容器里默认很小。通常挂一个 `medium: Memory` 的 emptyDir，它算进内存 limit。
- 权重先读进内存再进显存，所以内存 request 要按模型大小留，不能照普通 Go 服务估。

## 动手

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
kubectl exec burn -- cat /sys/fs/cgroup/cpu.stat      # 隔 10 秒看两次 nr_throttled
kubectl get pod burn -o jsonpath='{.status.qosClass}'
```

再做两件事：

1. 把命令改成 `x = bytearray(200 << 20)`，看它怎么死，`kubectl describe` 里的 `Last State` 写了什么。
2. 起一个只有 `time.sleep(86400)` 的 pod，`time kubectl delete pod` 看要多久。给它加一行 `signal.signal(signal.SIGTERM, lambda *_: sys.exit(0))` 再试。

<details>
<summary>我跑出来的结果</summary>

- `burn` 的 347 个调度周期里，347 个都被限速，而日志里什么都没有。
- 没处理 SIGTERM 的 pod，删掉它用了 30.5 秒。加上那一行，0.6 秒。

</details>

## 过关

- 给一个 pod 的 YAML，能说出它的 QoS、会不会被限速、内存超了会怎样。
- 能回答：为什么机器 CPU 只用了 20%，新 pod 却 `Insufficient cpu`？
- 你手上的一个真实服务：它的 1 号进程是谁，收到 SIGTERM 会做什么？去看一眼，不要猜。

## 读什么

- [Resource Management for Pods and Containers](https://kubernetes.io/docs/concepts/configuration/manage-resources-containers/)，读到 “How Kubernetes applies resource requests and limits” 那节结束。
- [Pod QoS Classes](https://kubernetes.io/docs/concepts/workloads/pods/pod-qos/)。
- [Sidecar Containers](https://kubernetes.io/docs/concepts/workloads/pods/sidecar-containers/)，只读前半页。

# 3. 排障

一个 pod 从创建到收流量要过五关。先找出卡在哪一关，再去想原因。

面试和值班都考这个。大多数人的错误是一上来就看日志，而有一半的问题里容器根本没起来，没有日志。

## 五关

| 关 | 看什么 | 没过的样子 | 常见原因 |
|---|---|---|---|
| 1. 调度 | `NODE` 有没有值 | `Pending` | request 太大、taint、GPU 不够、PVC 没绑上 |
| 2. 镜像 | 事件 | `ImagePullBackOff` | tag 写错、没有权限、镜像太大还在拉 |
| 3. 启动 | 退出码、`logs --previous` | `CrashLoopBackOff`、`CreateContainerConfigError` | 程序崩了、缺 ConfigMap、OOM |
| 4. 就绪 | `READY` 是 `0/1` | `Running` 但不 ready | readiness probe 没过 |
| 5. 流量 | EndpointSlice | 全部 ready，请求还是失败 | selector 或端口对不上、NetworkPolicy |

前三关看 `kubectl describe pod` 最下面的事件，基本就有答案。

## 命令顺序

```bash
kubectl get pod -o wide                         # 卡在哪一关
kubectl describe pod POD                        # 事件在最下面
kubectl logs POD --previous                     # 上一次崩溃前的日志
kubectl get endpointslices -l kubernetes.io/service-name=SVC
kubectl debug -it POD --image=busybox:1.37 --target=CONTAINER
```

最后一条往运行中的 pod 里加一个临时容器，适合镜像里没有 shell 的服务。推理相关的 Go 组件大多是这种镜像。

事件默认只保留 1 小时。线上出事先把事件存下来，再慢慢查。

## 退出码

- **137** = 128 + 9，被 SIGKILL。看 `Reason`：写着 `OOMKilled` 就是内存，否则多半是宽限期到了还没退出。
- **143** = 128 + 15，收到 SIGTERM 后退出，正常停止。
- **1、2 之类**：程序自己退的，看日志。
- **0 却在 CrashLoop**：程序正常结束了，但 Deployment 要它一直跑。

## 两个骗人的状态

- **Pending 而且没有任何事件**：不是资源不够，是 scheduler 没在工作，或者 `schedulerName` 写错了。
- **Running 而且 READY 是 1/1**：没写 readiness probe 的容器，一启动就算 ready。`Running` 只说明进程在，不说明能服务。

## 动手

[labs/broken.yaml](labs/broken.yaml) 里有六个坏掉的应用，每个坏在不同的地方。

```bash
kubectl apply -f broken.yaml
kubectl -n broken get pod,svc
```

限时 20 分钟，每个写一行：卡在第几关，原因是什么，用哪条命令看出来的。`f` 看起来是好的，它的问题是 Service 访问不通。

<details>
<summary>答案，做完再看</summary>

| 应用 | 状态 | 原因 |
|---|---|---|
| a | `ImagePullBackOff` | 镜像 tag 写反了，应该是 1.37 |
| b | `CrashLoopBackOff` | 模型文件不存在，`logs` 里有 |
| c | `CrashLoopBackOff` | 要 200 MB，limit 是 64Mi。`describe` 里是 `OOMKilled`，137 |
| d | `Pending` | 要 500 个 CPU，应该是 `500m` |
| e | `CreateContainerConfigError` | ConfigMap `e-config` 不存在 |
| f | `Running`，但没有 endpoint | Service 的 selector 是 `f-web`，pod 的 label 是 `f` |

`c` 在 `get pod` 里和 `b` 一样是 `CrashLoopBackOff`，只有 `describe` 能分开。

</details>

做完后让 Claude 出六个新的，不告诉你改了什么，再来一次。

## 过关

- 六个里对五个，每个 5 分钟以内，而且第一条命令就选对了方向。
- 能把五关背出来，并给每一关说一个你在工作里见过或可能见到的例子。

## 读什么

- [Debug Pods](https://kubernetes.io/docs/tasks/debug/debug-application/debug-pods/) 和 [Debug Services](https://kubernetes.io/docs/tasks/debug/debug-application/debug-service/)。第二篇一步一步排查 Service，值得跟着敲一遍。
- [Debug Running Pods](https://kubernetes.io/docs/tasks/debug/debug-application/debug-running-pod/)，只看临时容器那节。

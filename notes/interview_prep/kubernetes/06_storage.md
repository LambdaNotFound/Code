# 6. 存储和有状态的程序

容器的文件系统跟着容器一起消失。要留下的东西，得放进 volume，而 volume 各有各的寿命。

这一章不用做深。inference 平台大多无状态，真正要想清楚的只有一件事：几十 GB 的权重放哪里。

## volume 能活多久

| 类型 | 寿命 | 用来 |
|---|---|---|
| emptyDir | 跟 pod 一样久，容器重启还在 | 临时文件、`/dev/shm`、pod 内共享 |
| PersistentVolumeClaim | 跟 pod 无关 | 数据库、共享的权重 |
| hostPath | 跟机器一样久 | 系统组件用，业务少碰：绑死在一台机器上，还有安全风险 |
| image | 只读，跟镜像一样 | 把模型当镜像挂进来，1.36 起稳定 |

## PV、PVC、StorageClass

- **PVC** 是申请：“我要 100 GB，能读写”。
- **PV** 是真的那块盘。
- **StorageClass** 说明怎么自动造盘。有了它，写 PVC 就会自动有 PV。

和调度有关的一点：云盘属于某个可用区。盘建在 A 区，pod 就只能去 A 区。一个 Pending 的 pod，事件里写着 `volume node affinity conflict`，就是这个。

## StatefulSet、DaemonSet、Job

- **StatefulSet**：每个 pod 有固定的名字（`kv-0`、`kv-1`）、固定的 DNS 和自己的盘。按顺序起、按顺序更新。给数据库和需要知道“我是第几个”的程序用。
- **DaemonSet**：每台机器一个。日志、监控、GPU 的 device plugin 都是它。
- **Job**：跑完就结束，失败会重试。批量推理、跑 eval 用它。

## 在 inference 里：权重放哪里

| 放法 | 好处 | 代价 |
|---|---|---|
| 打进镜像 | 版本和代码绑在一起 | 镜像几十 GB，每台新机器都要拉 |
| 共享文件系统（ReadWriteMany 的 PVC） | 只存一份，挂上就能用 | 很多 replica 一起启动时会抢带宽 |
| 对象存储，启动时流式读进显存 | 快，不占本地盘 | 要用专门的加载器 |
| 每台机器的本地盘做缓存 | 第二次启动很快 | 要有东西负责预热和清理 |

选哪个，决定了冷启动要多久，也就决定了[第 9 章](09_autoscaling.md)里要留多少空闲容量。

## 动手

写一个 2 个 replica 的 StatefulSet，用 `volumeClaimTemplates` 各要 10Mi，启动命令是 `date >> /data/starts; sleep 1d`。然后：

1. 删掉 `kv-0`，看回来的 pod 叫什么，`/data/starts` 里有几行。
2. 从 `kv-1` 里 `nslookup kv-0.kv`，看 IP 变了没有。
3. 删掉整个 StatefulSet，看 PVC 还在不在。

<details>
<summary>我跑出来的结果</summary>

`kv-0` 回来后还叫 `kv-0`，文件里有两行，IP 从 `.27` 变成 `.28`。名字和盘是固定的，IP 不是，所以要用 DNS 名字连。StatefulSet 删掉后 PVC 还在，要自己删。

</details>

## 过关

- 能回答：为什么模型服务一般用 Deployment，不用 StatefulSet？什么时候例外？
- 一个 140 GB 的模型，20 个 replica 同时启动，共享存储的带宽是 10 GB/s。加载要多久？怎么缩短？

## 读什么

- [Volumes](https://kubernetes.io/docs/concepts/storage/volumes/)，只看上面表里的四种。
- [StatefulSets](https://kubernetes.io/docs/concepts/workloads/controllers/statefulset/)，读到 “Deployment and Scaling Guarantees” 为止。

# 11. 运维和规模

前面十章讲一个集群怎么工作。这一章讲它怎么坏、怎么升级，以及机器多了以后先撑不住的是哪里。

笔记本上练不出这一章，只能先知道有哪些问题，再去工作里找机会碰。

## 怎么把东西送进集群

- **Kustomize** 在基础 YAML 上打补丁，**Helm** 用模板加参数。选一个，团队统一就好。
- **Argo CD** 把 Git 当成想要的状态，不断比较集群和 Git，不一样就改。又是第 1 章的循环。

用了 GitOps 以后，手动 `kubectl edit` 会被改回去。线上紧急修改也要走 Git，或者先暂停同步。

HPA 和 GitOps 会抢同一个字段：Git 里写了 `replicas: 3`，HPA 扩到 8，下一次同步又变回 3。用了 HPA，就不要在 Git 里写 `replicas`。

## 一台机器没了

1. kubelet 停止汇报，约 50 秒后机器变成 `NotReady`，上面的 pod 从 Service 里摘掉。
2. 默认再等 5 分钟，pod 才被赶走，在别处重建。

所以一台机器突然宕机，你有**将近 6 分钟少一份容量**，这段时间不会自动补。重要的服务要多留 replica，分在不同机器上，或者把 `tolerationSeconds` 调短。

## 升级

- 顺序：先控制平面，再每台机器。kubelet 可以比 API server 旧，最多 3 个小版本，不能更新。
- 每台机器：cordon（不再放新 pod）、drain（赶走旧的）、升级、放回来。
- drain 卡住，十有八九是 PDB 不允许，见[第 4 章](04_rollouts.md)。
- 升级前查有没有用到要删掉的旧 API 版本。

GPU 机器的 drain 特别慢：每个 replica 都要在别处先加载好。几百台机器，一次升级可能要几天。

## 看什么

| 看 | 回答什么 |
|---|---|
| 四个黄金信号：延迟、流量、错误、饱和度 | 用户有没有感觉到 |
| Pending 的 pod 数和等了多久 | 容量够不够 |
| 每个容器的重启次数、OOM 次数 | 谁不稳定 |
| GPU 的错误（Xid）、温度、ECC | 哪张卡要坏了 |
| API server 的延迟和 429 | 控制平面撑不撑得住 |

GPU 坏得比 CPU 频繁得多。大集群会自动检查每台机器，有问题就先 cordon，再重启或换掉。

## 规模大了先坏什么

官方支持到 5,000 台机器、15 万个 pod、每台 110 个 pod。在那之前先遇到的通常是 API server 和 etcd：

- 每台机器上的 agent 都 watch 同一种对象，一次变化要推几千份。
- 有人写了个循环，不停 `list` 所有 pod。
- 事件太多，把 etcd 写满。

办法是少 watch、用本地缓存、把事件放进单独的 etcd，再不行就拆集群。很多公司的做法是多个中等大小的集群，坏一个只影响一部分。

## 动手

1. `docker stop lab-worker3`，开着 `kubectl get node,pod -o wide -w`，记下 `NotReady` 和 pod 被赶走各用了多久。做完 `docker start lab-worker3`。
2. 给 `model` 建一个 `--min-available=3` 的 PDB（一共就 3 个），再 `kubectl drain` 一台机器，看它卡在哪。改成 `--max-unavailable=1` 再来。

<details>
<summary>我跑出来的结果</summary>

49 秒后机器变成 `NotReady`。又过了 5 分钟，到 350 秒，pod 才开始在别处重建，360 秒时 ready。旧 pod 一直显示 `Terminating`，因为没有 kubelet 来确认它停了。

`min-available=3` 时，`ALLOWED DISRUPTIONS` 是 0，drain 一直重试，不会自己结束。

</details>

## 过关

- 一台 8 张卡的机器突然掉线，能按时间顺序讲出接下来 10 分钟发生什么。
- 能说出一次 500 台 GPU 机器的升级，你会怎么分批，什么情况下停下来。
- 你工作里的集群：谁负责升级，上一次出事是什么原因？去问一个人，写半页。

## 读什么

- [Safely Drain a Node](https://kubernetes.io/docs/tasks/administer-cluster/safely-drain-node/)。
- [Nodes](https://kubernetes.io/docs/concepts/architecture/nodes/)，看 heartbeat 和 node controller 两节。
- [Considerations for large clusters](https://kubernetes.io/docs/setup/best-practices/cluster-large/)。
- [Version Skew Policy](https://kubernetes.io/releases/version-skew-policy/)，当手册查。

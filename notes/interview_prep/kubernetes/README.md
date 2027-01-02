# 系统学 Kubernetes

给已经会用 Deployment、配过 pod 环境的 backend 工程师。目标是从“用 Kubernetes”走到“在 Kubernetes 上造东西”，重点是 inference 平台要用的部分。

**主线只有一句**：Kubernetes 是一个数据库，加上一群把现实改成记录里那样的循环。第 1 章讲这件事，后面十章都是它的例子。

## 第一部分：核心模型

1. [控制循环](01_control_loop.md)：一条记录怎么变成进程，哪个组件挂了会少什么
2. [Pod 和资源](02_pod_resources.md)：request、limit、QoS、信号
3. [排障](03_debugging.md)：五关，先找卡在哪

## 第二部分：把服务跑好

4. [不丢请求的发布](04_rollouts.md)：probe、preStop、优雅退出、PDB
5. [网络](05_networking.md)：Service、长连接、Gateway API
6. [存储和有状态的程序](06_storage.md)：volume、StatefulSet、权重放哪里
7. [权限和隔离](07_access.md)：RBAC、配额、多租户

## 第三部分：造平台

8. [调度和 GPU](08_scheduling_gpu.md)：碎片、抢占、DRA、整组调度
9. [扩缩容](09_autoscaling.md)：选信号、算空闲容量、冷启动
10. [CRD 和 operator](10_operators.md)：写一个自己的循环
11. [运维和规模](11_operations.md)：机器宕机、升级、什么先坏

## 怎么用

每章先讲概念，最后固定三段：**动手**、**过关**、**读什么**。

- 先写下猜测，再跑实验。猜错的地方才是要学的。
- 过关题要说出声。说不出来就回去看，不要往下走。
- 已经会的章，直接做“过关”。全对就跳过，时间给第 8 到 10 章。

**时间**，和[周计划](../ai_engineer_prep_plan.md)对齐：

| 章 | 小时 | 哪一周 |
|---|---|---|
| 1、2、3 | 6 | 第 1 周 |
| 5 | 1.5 | 第 2 周 |
| 4、6 | 5 | 第 4 周 |
| 7、8 | 5 | 第 6 周 |
| 10 | 5 | 第 7 周 |
| 9 | 5 | 第 8 周 |
| 11 | 1.5 | 第 10 周 |

一共 29 小时 [COMPUTED]。小时数是估的，做完第一部分再调。第 5 章排在第 4 章前面也可以：它只用到第 4 章实验里的 `model.yaml`，不用先学发布。

## 环境

Docker、[kind](https://kind.sigs.k8s.io/docs/user/quick-start/)、kubectl，第 10 章还要 Go 和 [Kubebuilder](https://book.kubebuilder.io/quick-start)。给 Docker 留 8 GB 内存。文件都在 [labs/](labs/)。

| 文件 | 章 |
|---|---|
| [kind.yaml](labs/kind.yaml) | 全部 |
| [broken.yaml](labs/broken.yaml) | 3 |
| [Dockerfile](labs/Dockerfile)、[model.yaml](labs/model.yaml)、[client.yaml](labs/client.yaml)、[stream_load.py](labs/stream_load.py) | 4、5、9 |
| [dra.yaml](labs/dra.yaml) | 8，要 Kubernetes 1.34 以上 |
| [autoscale.yaml](labs/autoscale.yaml) | 9，要先装 KEDA |

## 哪些跑过，哪些没有

2027-01-02 在一个 4 节点的 kind 集群上跑的，Kubernetes 1.34.0。文档是同一天按 1.38 版打开核对的。

- **跑过**：第 1 到 11 章“动手”里写了结果的每一项。
- **没跑过**：NetworkPolicy（机器内核缺模块）、LeaderWorkerSet、Kueue、真的 GPU 和 DRA 驱动、真的 vLLM。
- 假 vLLM 是从 v1.2.0 的源码编译的，不是官方镜像，因为那台机器拉不到。行为应该一样，没有对比过。
- 所有数字来自一台 4 核的机器，只能比较“改之前和之后”，不能当性能数据讲。

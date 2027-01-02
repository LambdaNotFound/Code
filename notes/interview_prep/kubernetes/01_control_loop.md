# 1. 控制循环

Kubernetes 是一个数据库，加上一群盯着它的循环。你写下想要的状态，每个循环负责把自己那一小块现实改成那样。

后面每一章都是这句话的一个例子：发布、调度、扩缩容、operator，都是“读想要的状态，看现在的状态，改一步”。

## 一个 Deployment 怎么变成进程

`kubectl apply` 只做了一件事：往 API server 写一条记录。剩下的是接力，每一棒只看自己关心的那种对象。

```mermaid
flowchart LR
    you["你：kubectl apply"] --> api["API server<br/>存进 etcd"]
    api --> dc["Deployment controller<br/>建 ReplicaSet"]
    dc --> rc["ReplicaSet controller<br/>建 3 个 Pod 对象"]
    rc --> sch["Scheduler<br/>给每个 Pod 填上 node"]
    sch --> kl["那台机器上的 kubelet<br/>起容器，回报状态"]
```

图里的箭头是先后顺序，不是调用关系。这些组件互相不说话，全部只和 API server 说话。所以任何一个挂掉，别的照常工作，只是它那一棒没人接。

## 谁负责什么

| 组件 | 做什么 | 挂了会怎样 |
|---|---|---|
| API server | 唯一的入口：认证、校验、读写、推送变化 | 什么都改不了，已经在跑的容器继续跑 |
| etcd | 存所有对象 | 同上，数据丢了就要从备份恢复 |
| controller manager | 内置的几十个循环：Deployment、ReplicaSet、Job、node 健康 | pod 死了没人补 |
| scheduler | 给没有 node 的 pod 选一台机器 | 新 pod 一直 Pending |
| kubelet | 每台机器一个，起停容器，跑 probe，回报状态 | 这台机器变成 NotReady |
| kube-proxy | 每台机器一个，写 Service 的转发规则 | 旧规则还在，新变化不生效 |

前四个叫控制平面（control plane），后两个在每台机器上。

## spec、status 和 watch

- **spec** 是你想要的，**status** 是系统看到的。两者不一致是常态，不是故障。
- controller 不轮询。它先把对象全部列一遍存在本地，再 **watch**：API server 有变化就推过来。断线后从上次的 `resourceVersion` 接着收。
- 收到变化后，controller 不看“发生了什么事”，而是重新比较 spec 和现状。这叫 **level-triggered**：漏掉一个事件也没关系，下次比较会补上。

你熟的类比：事件只是“去看一眼”的提醒，真相永远在数据库里。

## label 和 owner

两种关系，别混：

- **label 加 selector** 决定“谁归我管”。ReplicaSet 靠 label 数自己有几个 pod，Service 靠 label 找后端。
- **ownerReference** 决定“我没了，谁跟着删”。删掉 Deployment，它的 ReplicaSet 和 Pod 会被垃圾回收。

改掉一个运行中 pod 的 label，ReplicaSet 就不认它了，会再建一个补上，而旧的那个还活着。线上可以用这招把一个有问题的 pod 摘出来慢慢查。

## 动手

先起集群，后面十章都用它。配置在 [labs/kind.yaml](labs/kind.yaml)，1 个控制平面加 3 台 worker。

```bash
cd labs
kind create cluster --name lab --config kind.yaml
kubectl create deployment web --image=busybox:1.37 --replicas=3 -- sleep 1d
kubectl get deploy,rs,pod -o wide
kubectl get events --sort-by=.lastTimestamp
```

然后关掉一个组件，看少了哪一棒。**先写下猜测再跑。**

```bash
M=/etc/kubernetes/manifests
docker exec lab-control-plane mv $M/kube-controller-manager.yaml /root/
sleep 15
kubectl delete pod -l app=web          # 会有新 pod 吗？
kubectl create deployment late --image=busybox:1.37 -- sleep 1d
kubectl get deploy,rs,pod              # late 有 ReplicaSet 吗？
docker exec lab-control-plane mv /root/kube-controller-manager.yaml $M/
```

再对 `kube-scheduler.yaml` 做一遍，`kubectl run x --image=busybox:1.37 -- sleep 1d`，看 pod 的事件。

<details>
<summary>我跑出来的结果</summary>

- 关掉 controller manager：三个 pod 删掉后没有补上，`late` 连 ReplicaSet 都没有。`web` 还显示 `3/3`，因为更新 status 的循环也停了。放回去后，30 秒内全部补齐。
- 关掉 scheduler：pod 一直 Pending，而且**一条事件都没有**。正常的“资源不够”会有 `FailedScheduling` 事件。没有事件，说明根本没人在看它。

</details>

## 过关

- 不看图，3 分钟讲完从 `kubectl apply` 到进程起来的每一步，并说出每一步写了哪个对象。
- 能回答：controller manager 停 10 分钟，线上流量会断吗？哪些事会停？
- 能回答：为什么 `kubectl get deploy` 显示 `3/3` 不一定是真的？

## 读什么

- [Kubernetes Components](https://kubernetes.io/docs/concepts/overview/components/)，[Controllers](https://kubernetes.io/docs/concepts/architecture/controller/)。官方文档，很短，英文简单。
- [Are they loops or events?](https://speakerdeck.com/thockin/kubernetes-controllers-are-they-loops-or-events) Tim Hockin 的幻灯片，讲清楚为什么是 level-triggered。
- 有余力：[API Concepts](https://kubernetes.io/docs/reference/using-api/api-concepts/) 里讲 watch 的一节。

# 10. CRD 和 operator

CRD 给 Kubernetes 加一种新对象，controller 是盯着它的循环。两个合起来叫 operator，就是把运维步骤写成第 1 章那样的循环。

这是“用 Kubernetes”和“在 Kubernetes 上造东西”的分界线。

## 先问：真的需要吗

Helm 能装好的东西不要写 operator。值得写的情况：装完以后还有事要**一直做**，比如看状态、按顺序升级、失败了换一个。模型发布平台就是：拉权重、预热、灰度、出错回滚，每一步都要等结果。

## CRD

CRD 定义新对象有哪些字段。装好以后，`kubectl get modeldeployment` 就能用，权限、watch、校验都是现成的。

- 简单的校验写在字段上（最小值、必填），API server 直接拒绝不合格的。
- 跨字段的规则用 CEL。还不够，再写 admission webhook。webhook 挂了会挡住所有相关请求，所以放最后。

## Reconcile 的规矩

controller 的核心是一个函数：给你一个对象的名字，把现实改成它的 spec。

```go
func (r *Reconciler) Reconcile(ctx context.Context, req ctrl.Request) (ctrl.Result, error) {
	var md servingv1.ModelDeployment
	if err := r.Get(ctx, req.NamespacedName, &md); err != nil {
		return ctrl.Result{}, client.IgnoreNotFound(err) // deleted: nothing to do
	}
	// 1. 建或改 Deployment 和 Service，让它们符合 md.Spec
	// 2. 看它们现在怎么样，写进 md.Status
	return ctrl.Result{}, nil // 返回 error 会自动退避重试
}
```

- **幂等**：它随时会被再叫一次，次数不由你定。跑十遍和跑一遍结果要一样。
- **不问“发生了什么”**：参数里只有名字，没有事件类型，是故意的。每次都从头比较。
- **不在里面睡觉等**：没好就返回，等下一次变化再来，或者用 `RequeueAfter` 约个时间。
- **spec 归用户，status 归 controller**。controller 不改 spec。

## 归属和清理

- 给子对象设 ownerReference，父对象删掉时，Kubernetes 自动删掉它们。不用写代码。
- 集群**外面**的东西（云上的盘、DNS 记录）它管不了，要用 **finalizer**：删除先停在“正在删”，你清理完、把 finalizer 拿掉，对象才真的消失。
- 对象一直卡在 `Terminating`，多半是负责那个 finalizer 的 controller 没在跑。

## status 怎么写

用 `conditions`：类型、是否为真、原因、给人看的一句话。再加 `observedGeneration`，说明这个状态对应第几版 spec。没有它，用户分不清“新版本好了”和“还没开始看新版本”。

## 两个 controller 同时跑

- 生产上跑两个副本，用 **leader election** 保证只有一个在干活。
- 就算这样，写对象时也可能和别人撞上。每次写入都带着 `resourceVersion`，旧了就返回 409。不用处理，返回错误，下一次重来就好。

## 动手

用 Kubebuilder 写一个 `ModelDeployment`：spec 有模型名、镜像、replica 数；controller 建 Deployment 和 Service；status 写 ready 的数量和一个 `Ready` condition。

```bash
mkdir model-operator && cd model-operator
kubebuilder init --domain example.com --repo example.com/model-operator
kubebuilder create api --group serving --version v1alpha1 --kind ModelDeployment
# 改 api/v1alpha1/modeldeployment_types.go 和 internal/controller/ 里的 Reconcile
make generate manifests install run
```

改了 types 之后一定要跑 `make generate`，不然编译不过。

先写五个测试场景，再写代码：新建、手动删掉 Deployment、换成不存在的镜像、同一个对象 reconcile 两次、删掉 `ModelDeployment`。

<details>
<summary>我写了一个最小的版本，五个场景的结果</summary>

我只用约 80 行验证这个练习做得出来，没有放进 repo，免得你照抄。

- 新建：Deployment 和 Service 都有了，`Ready` 是 `True`。
- 手动删掉 Deployment：5 秒内补回来。
- 换成不存在的镜像：旧的 2 个 pod 继续跑。超过期限后 status 写着 `ProgressDeadlineExceeded`，并说明是哪个 ReplicaSet。
- 一次完整过程里 reconcile 跑了 17 次：1 次新建，1 次更新，15 次什么都没改。这就是为什么要幂等。
- 删掉 `ModelDeployment`：Deployment 和 Service 自动消失，没写一行清理代码。

</details>

## 过关

- 五个场景都过，并且写成自动测试，放进 CI。
- 能回答：为什么 Reconcile 的参数里没有“这是新建还是删除”？
- 能回答：controller 停了一小时，期间用户改了三次 spec，回来后会怎样？
- 看一眼 controller 的日志：没人动的时候，它不应该一直在更新对象。一直更新说明它在和默认值打架。

## 读什么

- [Kubebuilder Quick Start](https://book.kubebuilder.io/quick-start) 和 [Good Practices](https://book.kubebuilder.io/reference/good-practices)。
- [Operator pattern](https://kubernetes.io/docs/concepts/extend-kubernetes/operator/)、[Finalizers](https://kubernetes.io/docs/concepts/overview/working-with-objects/finalizers/)，都很短。

# 7. 权限和隔离

每个动作都是一次 API 请求，RBAC 决定谁能发。每份资源都可以设上限，ResourceQuota 决定一个团队最多占多少。

平台岗要懂这一章，因为平台是给很多团队共用的。面试常问的是多租户：一个团队怎么不影响另一个。

## 一次请求过三道门

1. **认证**：你是谁？人用证书或公司登录，pod 用 ServiceAccount。
2. **授权（RBAC）**：你能不能对这种对象做这个动作？
3. **准入（admission）**：请求合不合规矩？可以改它，也可以拒绝它。配额、默认值、安全规则都在这里，你也能加自己的 webhook。

## RBAC

四种对象，两两一对：

- **Role** 列出能做什么，只管一个 namespace。**ClusterRole** 管整个集群。
- **RoleBinding** 和 **ClusterRoleBinding** 把 Role 交给某个人、组或 ServiceAccount。

只有允许，没有禁止。没写就是不行。

**最容易漏的一点**：能在一个 namespace 里创建 pod，就等于能读这个 namespace 里所有的 Secret，因为 pod 可以把 Secret 挂进来。所以“给他部署权限，但不给他看密钥”单靠 RBAC 做不到。

## namespace 隔离了什么

| | 默认隔离吗 | 要加什么 |
|---|---|---|
| 名字 | 是 | |
| 权限 | 可以按 namespace 给 | RBAC |
| CPU、内存、GPU | 否 | ResourceQuota |
| 网络 | 否，所有 pod 互通 | NetworkPolicy |
| 内核、机器 | 否，可能在同一台机器上 | 单独的 node，或者单独的集群 |

- **ResourceQuota**：GPU 要写成 `requests.nvidia.com/gpu: "8"`。超了以后 Deployment 能建，pod 建不出来，错误在 **ReplicaSet** 的事件里，不在 pod 上。
- **NetworkPolicy**：一个 pod 没被任何 policy 选中，就全部放行。一旦选中，没写的就拒绝。要网络插件支持才有效，不支持时**不报错**。

## 在 inference 里

- GPU 是最贵的资源，没有配额的集群，第一个团队会占满。
- ResourceQuota 是硬上限：你的额度没用完，别人也借不走。要能借、能还、能排队，用 [Kueue](https://kueue.sigs.k8s.io/docs/overview/)，见[第 8 章](08_scheduling_gpu.md)。
- 集群配额管的是“几张卡”，管不了“每分钟多少 token”。后者在 gateway 上做，是第 9 周的主线。

## 动手

建一个 `team-a` namespace，里面放：一个 ServiceAccount `deployer`；一个只能 get、list、watch、create、patch Deployment 的 Role 和绑定；一个 GPU 上限为 2 的 ResourceQuota。

先写下五个猜测，再验证：

```bash
S=system:serviceaccount:team-a:deployer
kubectl auth can-i create deployments -n team-a --as=$S
kubectl auth can-i create deployments -n default --as=$S
kubectl auth can-i delete deployments -n team-a --as=$S
kubectl auth can-i create pods -n team-a --as=$S
kubectl auth can-i get secrets -n team-a --as=$S
```

做完第 8 章的假 GPU 后，在 `team-a` 里起一个 3 个 replica、每个 1 张卡的 Deployment，找到报错在哪个对象上。

<details>
<summary>我跑出来的结果</summary>

- 五个答案：yes、no、no、no、no。但它能建 Deployment，所以仍然能让一个 pod 挂上 Secret。
- 3 个 replica 只起来 2 个。`kubectl describe rs` 里写着 `exceeded quota: gpu`，pod 列表里什么错都没有。
- NetworkPolicy 我没有验证成：我用的机器内核缺模块，规则没生效，而且没有任何报错。你自己跑时，先证明“不该通的真的不通”。

</details>

## 过关

- 能回答：一个团队说“我的 Deployment 建好了，但只有两个 pod”，第一条命令是什么？
- 能说出两个团队共用一个集群时，默认没有隔离的三样东西，和各自的补法。

## 读什么

- [Using RBAC Authorization](https://kubernetes.io/docs/reference/access-authn-authz/rbac/)，读到 “Aggregated ClusterRoles” 为止。
- [RBAC Good Practices](https://kubernetes.io/docs/concepts/security/rbac-good-practices/)，重点看 “Privilege escalation risks”。
- [Multi-tenancy](https://kubernetes.io/docs/concepts/security/multi-tenancy/)，面试前再读一遍。

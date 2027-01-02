# 7. Access and isolation

Every action is an API request, and RBAC decides who may send it. Every resource can have a cap, and ResourceQuota decides how much one team can use.

Platform engineers need this chapter because many teams share one platform. The usual interview question is about many tenants: how do you stop one team from hurting another?

## Three doors for each request

1. **Authentication:** who are you? People use a certificate or the company login. Pods use a ServiceAccount.
2. **Authorization (RBAC):** may you do this action on this kind of object?
3. **Admission:** does the request follow the rules? This step can change it or refuse it. Quotas, defaults and security rules live here, and you can add your own webhook.

## RBAC

Four objects, in two pairs:

- A **Role** lists what is allowed in one namespace. A **ClusterRole** does it for the whole cluster.
- A **RoleBinding** or **ClusterRoleBinding** gives that role to a person, a group or a ServiceAccount.

There are only “allow” rules, and no “deny” rules. What is not written is not allowed.

**The point people miss:** if you can create pods in a namespace, you can read every Secret in it, because a pod can mount any of them. So RBAC alone cannot do “let them deploy, but hide the secrets”.

## What a namespace isolates

| | Isolated by default? | What to add |
|---|---|---|
| Names | Yes | |
| Permissions | Can be given per namespace | RBAC |
| CPU, memory, GPU | No | ResourceQuota |
| Network | No, all pods can talk to each other | NetworkPolicy |
| Kernel, node | No, they may share a node | Separate nodes, or a separate cluster |

- **ResourceQuota:** for GPUs, write `requests.nvidia.com/gpu: "8"`. Above the quota, the Deployment is created but its pods are not. The error is in the events of the **ReplicaSet**, not on a pod.
- **NetworkPolicy:** if no policy selects a pod, everything is allowed. Once one does, anything not written is blocked. It only works if the network plugin supports it. If not, you get **no error**.

## For inference

- GPUs are the most expensive resource. Without quotas, the first team takes them all.
- ResourceQuota is a hard cap. If you don't use your share, nobody else can borrow it. To borrow, return and queue, use [Kueue](https://kueue.sigs.k8s.io/docs/overview/). See [chapter 8](08_scheduling_gpu.md).
- A cluster quota can say “how many GPUs”. It cannot say “how many tokens per minute”. The gateway does that, and it is the week 9 project.

## Hands-on

Create a `team-a` namespace with three things: a ServiceAccount called `deployer`; a Role that may only get, list, watch, create and patch Deployments, with its binding; and a ResourceQuota of 2 GPUs.

Write down five guesses, then check them:

```bash
S=system:serviceaccount:team-a:deployer
kubectl auth can-i create deployments -n team-a --as=$S
kubectl auth can-i create deployments -n default --as=$S
kubectl auth can-i delete deployments -n team-a --as=$S
kubectl auth can-i create pods -n team-a --as=$S
kubectl auth can-i get secrets -n team-a --as=$S
```

After you make the fake GPUs in chapter 8, start a Deployment in `team-a` with 3 replicas and 1 GPU each. Find the object that holds the error.

<details>
<summary>What happened in my run</summary>

- The five answers: yes, no, no, no, no. But `deployer` can create a Deployment, so it can still make a pod that mounts a Secret.
- Only 2 of 3 replicas started. `kubectl describe rs` said `exceeded quota: gpu`. The pod list showed no error at all.
- I could not confirm NetworkPolicy. My machine's kernel lacks a module, so the rules had no effect, and nothing reported an error. When you run it, first prove that blocked traffic is really blocked.

</details>

## Check yourself

- A team says “my Deployment is there, but it has only two pods”. What is your first command?
- Two teams share a cluster. Name three things that are not isolated by default, and the fix for each.

## Read next

- [Using RBAC Authorization](https://kubernetes.io/docs/reference/access-authn-authz/rbac/), up to “Aggregated ClusterRoles”.
- [RBAC Good Practices](https://kubernetes.io/docs/concepts/security/rbac-good-practices/), mainly “Privilege escalation risks”.
- [Multi-tenancy](https://kubernetes.io/docs/concepts/security/multi-tenancy/). Read it again before an interview.

# 11. Operations and scale

The first ten chapters explain how a cluster works. This one explains how it breaks, how to upgrade it, and what fails first when it gets big.

You can't practise most of this on a laptop. Learn what the problems are, then look for chances to meet them at work.

## Getting things into the cluster

- **Kustomize** patches base YAML. **Helm** uses templates with values. Pick one for the whole team.
- **Argo CD** treats Git as the wanted state. It keeps comparing the cluster with Git and fixes differences. It is the loop from chapter 1 again.

With GitOps, a manual `kubectl edit` gets undone. An urgent production fix goes through Git too, or you pause the sync first.

The HPA and GitOps can fight over one field. Git says `replicas: 3`, the HPA scales to 8, and the next sync sets it back to 3. If you use an HPA, leave `replicas` out of Git.

## When a node dies

1. The kubelet stops reporting. After about 50 seconds the node becomes `NotReady`, and its pods leave the Service.
2. By default, it takes 5 more minutes before the pods are evicted and created somewhere else.

So when a node dies suddenly, you run with less capacity for **almost 6 minutes**, and nothing fills the gap. For important services, keep extra replicas on different nodes, or make `tolerationSeconds` shorter.

## Upgrades

- Order: the control plane first, then the nodes one by one. A kubelet may be up to 3 minor versions older than the API server, and never newer.
- For each node: cordon (no new pods), drain (move the old ones), upgrade, and put it back.
- If a drain is stuck, the reason is almost always a PDB. See [chapter 4](04_rollouts.md).
- Before you upgrade, check whether you use an API version that will be removed.

Draining a GPU node is very slow, because each replica must load somewhere else first. With hundreds of nodes, one upgrade can take days.

## What to watch

| Watch | It answers |
|---|---|
| The four golden signals: latency, traffic, errors, saturation | Do users notice? |
| Number of Pending pods, and how long they wait | Is there enough capacity? |
| Restarts and OOM kills per container | What is unstable? |
| GPU errors (Xid), temperature, ECC | Which GPU is about to fail? |
| API server latency and 429s | Is the control plane coping? |

GPUs fail much more often than CPUs. Large clusters check every node automatically. A bad node is cordoned first, then restarted or replaced.

## What breaks first at scale

The official limits are 5,000 nodes, 150,000 pods and 110 pods per node. Before you get there, the API server and etcd usually hit problems:

- An agent on every node watches the same kind of object. One change is sent thousands of times.
- Someone wrote a loop that keeps listing all pods.
- Too many events fill up etcd.

The fixes: watch less, use a local cache, and keep events in their own etcd. If that is not enough, split the cluster. Many companies run several medium clusters, so one failure affects only a part.

## Hands-on

1. Run `docker stop lab-worker3` with `kubectl get node,pod -o wide -w` open. Write down how long `NotReady` takes, and how long the eviction takes. Run `docker start lab-worker3` after.
2. Create a PDB for `model` with `--min-available=3` (there are only 3 pods). Then `kubectl drain` a node and see where it gets stuck. Change it to `--max-unavailable=1` and try again.

<details>
<summary>What happened in my run</summary>

The node became `NotReady` after 49 seconds. About 5 minutes later, at 350 seconds, new pods were created on other nodes. They were ready at 360 seconds. The old pods kept showing `Terminating`, because no kubelet was there to confirm that they had stopped.

With `min-available=3`, `ALLOWED DISRUPTIONS` was 0. The drain kept retrying and never ended by itself.

</details>

## Check yourself

- A node with 8 GPUs goes offline. Tell the story of the next 10 minutes, in order.
- You must upgrade 500 GPU nodes. How do you split the work, and what makes you stop?
- The cluster at your work: who upgrades it, and what caused the last incident? Ask someone, and write half a page.

## Read next

- [Safely Drain a Node](https://kubernetes.io/docs/tasks/administer-cluster/safely-drain-node/).
- [Nodes](https://kubernetes.io/docs/concepts/architecture/nodes/), the parts on heartbeats and the node controller.
- [Considerations for large clusters](https://kubernetes.io/docs/setup/best-practices/cluster-large/).
- [Version Skew Policy](https://kubernetes.io/releases/version-skew-policy/). Use it to look things up.

# 1. The control loop

Kubernetes is a database plus a set of loops that watch it. You write down the state you want. Each loop changes its own small part of the world to match.

Every later chapter is an example of this. Rollouts, scheduling, autoscaling and operators all do the same thing: read the wanted state, look at the current state, and take one step.

## How a Deployment becomes a process

`kubectl apply` does one thing: it writes a record to the API server. The rest is a relay race. Each runner looks only at its own kind of object.

```mermaid
flowchart LR
    you["You: kubectl apply"] --> api["API server<br/>saves to etcd"]
    api --> dc["Deployment controller<br/>creates a ReplicaSet"]
    dc --> rc["ReplicaSet controller<br/>creates 3 Pod objects"]
    rc --> sch["Scheduler<br/>picks a node for each Pod"]
    sch --> kl["kubelet on that node<br/>starts containers, reports status"]
```

The arrows show order, not calls. These parts never talk to each other. They only talk to the API server. So when one dies, the others keep working, and only its own step stops.

## Who does what

| Part | What it does | If it dies |
|---|---|---|
| API server | The only entrance: checks, reads, writes and pushes changes | You can change nothing. Running containers keep running |
| etcd | Stores every object | The same. If the data is lost, you restore a backup |
| controller manager | Dozens of built-in loops: Deployment, ReplicaSet, Job, node health | Dead pods are not replaced |
| scheduler | Picks a node for each pod that has none | New pods stay Pending |
| kubelet | One per node. Starts and stops containers, runs probes, reports status | The node becomes NotReady |
| kube-proxy | One per node. Writes the forwarding rules for Services | Old rules stay. New changes have no effect |

The first four are the **control plane**. The last two run on every node.

## spec, status and watch

- **spec** is what you want. **status** is what the system sees. It is normal for them to differ for a while.
- A controller does not poll. It lists all objects once and keeps a local copy. Then it **watches**: the API server pushes each change. After a broken connection, it continues from the last `resourceVersion`.
- When a change arrives, the controller does not ask “what happened?”. It compares spec with reality again. This is called **level-triggered**. Missing one event is fine, because the next comparison catches it.

Think of it this way: an event only says “go and look”. The truth is always in the database.

## Labels and owners

These are two different links. Don't mix them up.

- **Labels plus a selector** decide “who do I manage?”. A ReplicaSet counts its pods by label. A Service finds its backends by label.
- **ownerReference** decides “who is deleted with me?”. Delete a Deployment, and garbage collection removes its ReplicaSets and Pods.

If you change the label on a running pod, the ReplicaSet no longer counts it and creates a new one. The old pod stays alive. In production, this is a good way to take a bad pod out of service and study it.

## Hands-on

Start the cluster first. All the other chapters use it. The config is [labs/kind.yaml](labs/kind.yaml): one control plane node and three workers.

```bash
cd labs
kind create cluster --name lab --config kind.yaml
kubectl create deployment web --image=busybox:1.37 --replicas=3 -- sleep 1d
kubectl get deploy,rs,pod -o wide
kubectl get events --sort-by=.lastTimestamp
```

Then turn off one part and see which step stops. **Write down your guess first.**

```bash
M=/etc/kubernetes/manifests
docker exec lab-control-plane mv $M/kube-controller-manager.yaml /root/
sleep 15
kubectl delete pod -l app=web          # will new pods appear?
kubectl create deployment late --image=busybox:1.37 -- sleep 1d
kubectl get deploy,rs,pod              # does late have a ReplicaSet?
docker exec lab-control-plane mv /root/kube-controller-manager.yaml $M/
```

Do the same with `kube-scheduler.yaml`. Run `kubectl run x --image=busybox:1.37 -- sleep 1d` and look at the pod's events.

<details>
<summary>What happened in my run</summary>

- Controller manager off: the three deleted pods were not replaced, and `late` did not even get a ReplicaSet. `web` still showed `3/3`, because the loop that updates status had stopped too. After I put it back, everything was fixed within 30 seconds.
- Scheduler off: the pod stayed Pending with **no events at all**. A normal “not enough resources” case has a `FailedScheduling` event. No events means nobody is looking at the pod.

</details>

## Check yourself

- Without the diagram, explain every step from `kubectl apply` to a running process in 3 minutes. Name the object that each step writes.
- The controller manager is down for 10 minutes. Does live traffic stop? What does stop?
- Why can `kubectl get deploy` show `3/3` when it is not true?

## Read next

- [Kubernetes Components](https://kubernetes.io/docs/concepts/overview/components/) and [Controllers](https://kubernetes.io/docs/concepts/architecture/controller/). Official docs, short, in simple English.
- [Are they loops or events?](https://speakerdeck.com/thockin/kubernetes-controllers-are-they-loops-or-events) Slides by Tim Hockin on why controllers are level-triggered.
- If you have time: the part on watches in [API Concepts](https://kubernetes.io/docs/reference/using-api/api-concepts/).

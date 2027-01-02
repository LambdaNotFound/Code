# 9. Autoscaling

Autoscaling is two loops. The HPA decides how many pods you need, and the node autoscaler decides how many machines. Each loop has a delay. Together, the delays set how much spare capacity you must keep.

Choosing the right signal matters more than tuning. With the wrong signal, no setting helps.

## How the HPA calculates

It runs every 15 seconds:

```text
wanted replicas = round up( current replicas x current value / target value )
```

With 3 replicas, 90% average CPU and a 60% target: 3 × 90 / 60 = 4.5, so you get 5. If the difference is within 10%, nothing changes. With several metrics, the largest result wins.

The CPU percentage is **relative to the request**, not to the machine. Without a request, the HPA cannot calculate and does nothing.

## Choosing a signal

A good signal does two things. It goes up when load goes up, and **it goes down when you add replicas**.

- **CPU:** fine for a normal Go service. Useless for a GPU service, because CPU is not the limit there.
- **GPU utilization:** one user can push it to 100%. It does not tell you whether there is room for more.
- **Queue length:** it reacts only when people already wait, which is late. After a scale-up it drops to about 0, and then you shrink again.
- **Running plus waiting requests:** this is the total demand, and it does not go to zero after you scale. Divide it by how many requests one replica can run, and you have the number of replicas.

I tested the second rule. When every pod burns CPU in an endless loop, the metric is always 200%, and the HPA goes from 1 all the way to the maximum of 5. If more replicas cannot lower a metric, it always ends at the maximum.

## Scale up fast, scale down slowly

- Scaling up does not wait by default, but it has a speed limit: every 15 seconds it can double the pods or add 4, whichever is more.
- Scaling down uses the highest result from the past 5 minutes by default, so the count does not jump around.
- Scaling down means stopping pods. You still need the shutdown steps from chapter 4, or each scale-down cuts requests.
- When you remove a replica, you also lose its prefix cache.

## KEDA and scaling to zero

By itself, the HPA can only read CPU and memory. Something must feed it other metrics. **KEDA** does this: it reads Prometheus, Kafka and other sources, and it handles the step between 0 and 1. Since 1.37 the HPA can also set `minReplicas` to 0, but only with custom or external metrics.

Scaling to zero saves money. The cost is that the first request waits for a full cold start. It suits internal models that are rarely used.

## Nodes must scale too

When a pod does not fit, it is Pending. The node autoscaler (Cluster Autoscaler or Karpenter) sees it and asks the cloud provider for a machine. It looks at requests, not real use.

GPU machines are often not available. So many teams hold machines in advance and fill them with low-priority placeholder pods. When real work arrives, it pushes them out.

## How much spare capacity a cold start needs

Add up every step:

```text
notice (metric scrape + HPA period) + get a node + pull the image + load weights + ready
```

During this time you gain no new capacity, but traffic keeps growing. So:

```text
spare capacity >= traffic growth per second x total seconds above
```

If a cold start takes 3 minutes and traffic doubles in 20 seconds, no autoscaler is fast enough. Only spare capacity, a short queue and load shedding can help.

## Hands-on

Install [KEDA](https://keda.sh/docs/2.21/deploy/) first. [labs/autoscale.yaml](labs/autoscale.yaml) has Prometheus and a ScaledObject. Each replica runs up to 32 requests at once, and the target is 24.

```bash
kubectl apply -f autoscale.yaml
kubectl get hpa -w                 # in another window
kubectl exec client -- python3 /load/stream_load.py http://model 60 120
kubectl exec client -- python3 /load/stream_load.py http://model 90 8     # does the scale-down cut requests?
```

Calculate first. With 120 requests at once, how many replicas should you get? How many seconds pass from the first traffic to the new pods being ready? Write it down, then run it.

Then change the query to use only `vllm:num_requests_waiting`, run it again, and compare the two curves.

<details>
<summary>What happened in my run</summary>

- 120 / 24 = 5 replicas, the same as by hand.
- The HPA saw 120 about 14 seconds after the traffic started. All 5 were ready at about 27 seconds. 10 of those seconds are the fake load time. For a real model, those 10 seconds become minutes.
- While it shrank from 5 back to 1, 0 of 144 streaming requests were cut.
- Queue length only: with the same steady 120 requests, it grew to 4 at 21 seconds, dropped to 3 at 40 seconds and to 2 at 55 seconds. The load did not change. The replica count moved by itself. (I set the scale-down window to 30 seconds. With the default 5 minutes it moves more slowly.)
- KEDA and Prometheus are in different namespaces, so the address must be `prometheus.default`.

I used KEDA 2.21.2 built from source. After the install, the API server kept saying that KEDA's metrics API was not available, until I restarted the API server. You probably won't see this with the official package. If you do, start with `kubectl get apiservice | grep external`.

</details>

## Check yourself

- Calculate first, then test. If the two are far apart, say which step explains it.
- Explain why you don't scale on GPU utilization, and why queue length alone makes the count move up and down.
- Given the start time, the requests per replica and the growth of traffic, calculate how many spare replicas to keep.

## Read next

- [Horizontal Pod Autoscaling](https://kubernetes.io/docs/concepts/workloads/autoscaling/horizontal-pod-autoscale/), mainly “Algorithm details”.
- [Node Autoscaling](https://kubernetes.io/docs/concepts/cluster-administration/node-autoscaling/).
- [KEDA Prometheus scaler](https://keda.sh/docs/2.21/scalers/prometheus/).
- [Part 7](../inference_infrastructure_guide.md#7-autoscaling-and-cold-starts) of the inference guide.

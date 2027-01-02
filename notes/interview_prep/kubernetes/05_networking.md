# 5. Networking

A Service is not a proxy process. It is a set of forwarding rules on every node. It picks a random pod **when a connection opens**, and every request on that connection goes to the same pod.

This one fact explains most of the uneven load in gRPC, keep-alive and streaming services.

## How a request reaches a pod

```mermaid
flowchart LR
    c["Client pod"] -->|"① DNS: model?"| d["CoreDNS"]
    d -->|"② virtual IP"| c
    c -->|"③ connect to virtual IP"| r["Rules on this node<br/>pick a random endpoint"]
    r --> p1["pod 1"]
    r --> p2["pod 2"]
    s["EndpointSlice<br/>all ready pods"] -.->|"kube-proxy writes rules"| r
```

- Each pod has its own IP, and any two pods can reach each other directly. The network plugin (CNI) does this.
- A Service's IP is virtual. No machine owns it. kube-proxy uses iptables or nftables to rewrite it to a pod's IP. The IPVS mode is deprecated.

## EndpointSlice decides who gets traffic

A Service picks pods with a selector. A controller writes the result to an EndpointSlice: each pod's IP, and whether it is ready now. A rollout, a scale-up or a failed readiness probe all end as one update here.

So when “the Service does not work”, look here first:

- The list is empty: the selector does not match, or no pod is ready.
- There are IPs but you cannot connect: the port is wrong, or a NetworkPolicy blocks it.

## DNS

- Inside one namespace, `model` is enough. From another namespace, write `model.other-namespace`. The full name is `model.ns.svc.cluster.local`.
- A **headless Service** (`clusterIP: None`) has no virtual IP. DNS returns the IPs of all its pods. Use it when the client wants to choose a pod itself.

Forgetting the namespace is a very common mistake. I made it in the chapter 9 lab: KEDA runs in another namespace and could not find `prometheus`. `prometheus.default` fixed it.

## Long connections

HTTP/1.1 keep-alive, HTTP/2, gRPC and WebSocket all reuse connections. A connection stays on one pod. After a scale-up, the new pods get no traffic from old connections.

Three fixes, cheapest first:

1. The client reconnects from time to time, or limits how long a connection lives.
2. The client uses a headless Service to get all the IPs, and takes turns itself.
3. Put a proxy that understands HTTP in front (Envoy, a service mesh). It splits traffic by request.

## Getting in from outside

| Way | What it is |
|---|---|
| NodePort | Opens the same port on every node. For debugging |
| LoadBalancer | Asks the cloud provider for a layer 4 load balancer |
| Ingress | Forwards by host and path. The API is frozen and gets no new features |
| **Gateway API** | The successor to Ingress. The platform team owns the Gateway, and each product team owns its HTTPRoutes |

Learn the Gateway API first. Read about Ingress when you meet an older cluster.

## For inference

A Service picks a pod at random. But model requests can differ in size by a thousand times, and each replica has a different cache. So random is a bad choice. [Part 6](../inference_infrastructure_guide.md#6-routing-why-round-robin-fails) of the inference guide explains why.

The Kubernetes answer is **InferencePool**. Like a Service, it selects a group of pods. But it leaves the choice of pod to an outside program, called the Endpoint Picker. Envoy asks it once for every request. The llm-d Router is an Endpoint Picker.

## Hands-on

Use `model` and `client` from chapter 4. The first argument decides between one shared connection and a new one each time:

```bash
cat > conn.py <<'EOF'
import http.client, json, sys
body = json.dumps({"model": "demo", "max_tokens": 1,
                   "messages": [{"role": "user", "content": "hi"}]})
conn = http.client.HTTPConnection("model", 80)
for _ in range(30):
    if sys.argv[1] == "new":
        conn = http.client.HTTPConnection("model", 80)
    conn.request("POST", "/v1/chat/completions", body, {"Content-Type": "application/json"})
    conn.getresponse().read()
EOF
kubectl exec -i client -- python3 - one < conn.py
for p in $(kubectl get pod -l app=model -o name); do
  kubectl get --raw /api/v1/namespaces/default/pods/${p#pod/}:8000/proxy/metrics |
    grep ^vllm:request_success_total
done
```

Guess how many requests each of the three pods got, then look. Run it again with `new`.

One more: keep `kubectl get endpointslices -w` open, do a rolling update in another window, and watch the IPs come and go.

<details>
<summary>What happened in my run</summary>

- One connection: 30 / 0 / 0.
- A new connection each time: 13 / 9 / 8. It is random, so it is not even.

</details>

## Check yourself

- A gRPC service grows from 3 to 6 replicas, and the three new ones get no traffic. Why, and how do you fix it?
- A Service does not work. Check DNS, EndpointSlice, port and NetworkPolicy, in that order, and name the command for each step.
- How are an InferencePool and a Service alike, and how do they differ?

## Read next

- [Service](https://kubernetes.io/docs/concepts/services-networking/service/), up to “Headless Services”.
- [Load balancing long-lived connections](https://learnkube.com/kubernetes-long-lived-connections), the core of this chapter, with clear pictures.
- [Gateway API](https://kubernetes.io/docs/concepts/services-networking/gateway/), short.
- If you have time: [Virtual IPs and Service Proxies](https://kubernetes.io/docs/reference/networking/virtual-ips/).

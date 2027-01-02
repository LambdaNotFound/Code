# 5. 网络

Service 不是一个代理进程，是每台机器上的一组转发规则。它在**建立连接时**随机选一个 pod，之后这条连接上的所有请求都去同一个地方。

这一个事实解释了大部分 gRPC、keep-alive 和流式服务的负载不均。

## 一个请求怎么到 pod

```mermaid
flowchart LR
    c["客户端 pod"] -->|"1. 问 DNS：model"| d["CoreDNS"]
    d -->|"2. 虚拟 IP"| c
    c -->|"3. 连虚拟 IP"| r["本机的转发规则<br/>随机选一个 endpoint"]
    r --> p1["pod 1"]
    r --> p2["pod 2"]
    s["EndpointSlice<br/>所有 ready 的 pod"] -.->|"kube-proxy 写规则"| r
```

- 每个 pod 有自己的 IP，任何两个 pod 可以直接互通。这是网络插件（CNI）负责的。
- Service 的 IP 是虚拟的，没有哪台机器真的拥有它。kube-proxy 用 iptables 或 nftables 把它改写成某个 pod 的 IP。IPVS 模式已经弃用。

## EndpointSlice 决定谁收流量

Service 用 selector 选 pod，controller 把结果写进 EndpointSlice：每个 pod 的 IP，加上它现在是不是 ready。发布、扩缩容、readiness probe 失败，最后都体现为这里的一次更新。

所以“Service 不通”先看它：

- 列表是空的：selector 对不上，或者没有一个 pod ready。
- 有 IP 但连不上：端口写错，或者被 NetworkPolicy 挡住。

## DNS

- 同一个 namespace 写 `model` 就行。跨 namespace 要写 `model.别的namespace`，全名是 `model.ns.svc.cluster.local`。
- **headless Service**（`clusterIP: None`）没有虚拟 IP，DNS 直接返回所有 pod 的 IP。客户端想自己选 pod 时用它。

跨 namespace 忘了写后缀是很常见的错。第 9 章的实验里我自己就踩了一次：KEDA 在另一个 namespace，找不到 `prometheus`，改成 `prometheus.default` 才好。

## 长连接

HTTP/1.1 keep-alive、HTTP/2、gRPC、WebSocket 都会复用连接。一条连接固定在一个 pod 上，扩容出来的新 pod 收不到老连接的流量。

三种办法，按代价排：

1. 客户端定期断开重连，或者限制一条连接用多久。
2. 客户端用 headless Service 拿到所有 IP，自己轮流发。
3. 在前面放一个懂 HTTP 的代理（Envoy、service mesh），按请求分。

## 从集群外进来

| 方式 | 是什么 |
|---|---|
| NodePort | 每台机器开同一个端口。调试用 |
| LoadBalancer | 让云厂商建一个四层负载均衡 |
| Ingress | 按域名和路径转发。API 已经冻结，不再加功能 |
| **Gateway API** | Ingress 的后继者。平台团队管 Gateway，业务团队管自己的 HTTPRoute |

新东西从 Gateway API 学起，遇到老集群再看 Ingress。

## 在 inference 里

Service 随机选 pod，而模型请求的大小差上千倍，每个 replica 的 cache 又不一样，所以随机选很差。原因见入门指南的 [Part 6](../inference_infrastructure_guide.md#6-routing-why-round-robin-fails)。

Kubernetes 的做法是 **InferencePool**：它像 Service 一样选出一组 pod，但把“选哪一个”交给外面的程序，叫 Endpoint Picker。Envoy 每收到一个请求就问它一次。llm-d Router 就是一个 Endpoint Picker。

## 动手

用第 4 章的 `model` 和 `client`。第一个参数决定用一条连接还是每次新建：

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

猜三个 pod 各收到几个，再看。然后用 `new` 跑一次。

再做一个：`kubectl get endpointslices -w` 开着，另一个窗口做滚动更新，看 IP 怎么进出。

<details>
<summary>我跑出来的结果</summary>

- 一条连接：30 / 0 / 0。
- 每次新建：13 / 9 / 8。随机，所以不平均。

</details>

## 过关

- 能回答：gRPC 服务从 3 个扩到 6 个 replica，新的三个没有流量，为什么，怎么改？
- Service 不通，能按 DNS、EndpointSlice、端口、NetworkPolicy 的顺序查，每步说出命令。
- 能说清 InferencePool 和 Service 哪里一样，哪里不一样。

## 读什么

- [Service](https://kubernetes.io/docs/concepts/services-networking/service/)，读到 “Headless Services” 为止。
- [Load balancing long-lived connections](https://learnkube.com/kubernetes-long-lived-connections)，这一章的核心，图很清楚。
- [Gateway API](https://kubernetes.io/docs/concepts/services-networking/gateway/)，短。
- 有余力：[Virtual IPs and Service Proxies](https://kubernetes.io/docs/reference/networking/virtual-ips/)。

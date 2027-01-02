# Inference infrastructure from zero

For backend engineers who know queues, caches and load balancers but have never served a model. Sources opened on January 1, 2027.

**The main idea:** an LLM server is a stateful service with a small, very expensive memory. Almost every hard problem in this field comes from that one fact.

**If you read only one other thing:** [Inference Engineering](https://www.baseten.co/inference-engineering/) by Philip Kiely. It is a full book, free online, with short chapters. Read [2.2 (how inference works)](https://www.baseten.co/inference-engineering/book/02-models/llm-inference-mechanics/) first, because every other chapter depends on it.

**How to use this guide**

- Parts 1 to 5 explain one GPU. Parts 6 to 9 explain a fleet. Part 10 is hands-on.
- The [10-week plan](ai_engineer_prep_plan.md) says which part and lab to do in which week.
- Each part ends with one English source to read next.
- “Ceiling” means my own math from public specs. Real systems are slower.

## 1. The whole picture

A request passes through four systems. You already know how to build most of them.

*Diagram: the router decides where a request runs, and the engine decides when. This is the path of one request through a fleet.*

```mermaid
flowchart TB
    app["Your app"] --> gw["<b>Gateway</b><br/>Who are you?<br/>How many tokens may you use?"]
    gw --> router["<b>Router</b><br/>Which replica has a short queue<br/>and already holds this prompt in its cache?"]
    subgraph fleet["Replicas"]
        r1["<b>Replica 1</b><br/>Engine: queue and batches<br/>GPU memory: weights<br/>and KV cache, almost full"]
        r2["<b>Replica 2</b><br/>Engine: queue and batches<br/>GPU memory: weights<br/>and KV cache, half full"]
        r3["<b>Replica 3</b><br/>Engine: queue and batches<br/>GPU memory: weights<br/>and KV cache, just started"]
    end
    router --> r1 & r2 & r3
    scaler["<b>Autoscaler</b><br/>Watches requests waiting and KV cache use.<br/>A new replica needs minutes, not seconds."]
    scaler -. "add or remove" .-> fleet
```

- **Gateway (网关):** checks who you are and how much you may use.
- **Router (路由):** picks which copy of the model gets the request.
- **Replica (副本):** one running copy of the model, on one or more GPUs. The program inside is an **inference engine (推理引擎)**, such as vLLM, SGLang or TensorRT-LLM.
- **Autoscaler (自动扩缩容):** adds and removes replicas.

What changes when the server behind them is an LLM:

| Normal web service | LLM service |
| --- | --- |
| Requests cost about the same | One prompt has 50 tokens, the next has 50,000 |
| A reply takes milliseconds | A reply streams for seconds or minutes |
| Servers hold no state | Each replica holds a cache that saves real GPU time |
| CPU is the usual limit | GPU memory is the usual limit |
| A new server is ready in seconds | A new replica is ready in minutes |

The field has two layers. The **engine layer** makes one GPU fast (CUDA, kernels). The **platform layer** makes the fleet fast, cheap and fair (gateway, router, autoscaler, quotas). This guide teaches the platform layer, plus the engine knowledge you need to make good platform decisions.

**Read next:** [What is inference engineering?](https://newsletter.pragmaticengineer.com/p/what-is-inference-engineering?triedRedirect=true) A wide, easy overview.

## 2. One request: prefill and decode

A **token (词元)** is a word or a piece of a word. A model does one thing: it reads tokens and predicts the next one. So every request has two phases.

1. **Prefill (预填充):** the model reads the whole prompt in one pass. Many tokens run in parallel, so the limit is compute.
2. **Decode (解码):** the model writes one token per step. Each step needs the token before it, so steps cannot run in parallel. The limit is memory bandwidth (显存带宽).

*Diagram: one request is a wait, one big read, then one token at a time. Not to scale.*

```text
<---------TTFT--------->        <ITL>
[ Queue ][   Prefill   ]|   |   |   |   |   |   |   |   |
         limit: compute   decode: each | is one token
                          limit: memory bandwidth

KV cache this request holds in GPU memory
                                        #################
                        #################################
                #########################################
         ################################################
---------------------------------------------------------> time
                              request ends, memory is free
```

Users feel the two phases as two different numbers:

- **TTFT (time to first token, 首 token 延迟):** the wait before the first word appears. It is queue time plus prefill time.
- **ITL (inter-token latency, token 间延迟):** the gap between words. Its average over one reply is called **TPOT** (time per output token).

**Why is decode limited by memory?** For every step, the GPU reads all the model weights from its memory. Take a model with 8 billion parameters at 2 bytes each, on an H100 GPU:

```
weights          = 8 billion x 2 bytes   = 16 GB
memory bandwidth = 3,350 GB per second
one step         = 16 / 3,350            = 4.8 ms
one user         = about 210 tokens per second (ceiling)
```

The math units sit almost idle during that step. That waste is why batching works, as Part 4 shows.

Prefill is the opposite. Its cost grows with prompt length:

```
prefill work  = 2 x parameters x prompt tokens
2,000 tokens  = 2 x 8e9 x 2,000 / 989e12  = about 0.03 s (ceiling)
20,000 tokens =                             about 0.3 s
```

**Read next:** [Kiely 2.2](https://www.baseten.co/inference-engineering/book/02-models/llm-inference-mechanics/). If the word “transformer” is new to you, watch [3Blue1Brown’s visual introduction](https://www.3blue1brown.com/lessons/gpt) first.

## 3. The KV cache: the number that runs everything

To write a new token, the model looks back at every earlier token. Doing that from zero at each step would repeat the same work again and again. So the engine saves two vectors per token, a **key** and a **value**. That store is the **KV cache (KV 缓存)**. It is memoization (记忆化), and by default it lives in GPU memory.

Its size is easy to calculate:

```
bytes per token = 2 x layers x KV heads x head size x bytes per number

Llama 3.1 8B    = 2 x 32 x 8 x 128 x 2  = 131,072 bytes = 128 KiB
```

Now see how many conversations fit on one 80 GB H100:

```
memory we allow the engine (90%)     72 GB
minus weights                       -16 GB
left for KV cache                    56 GB
56 GB / 131,072 bytes              = 427,000 tokens
at 2,000 tokens per conversation   = about 210 conversations (ceiling)
```

**This is the most useful picture in the guide: GPU memory is a pool of token slots.** Admission control (准入控制) is about slots in that pool, not about requests per second.

Three facts to remember:

- **Blocks, not big arrays.** Early engines reserved the maximum length for each request and wasted 60% to 80% of this memory. vLLM splits it into small fixed blocks, like pages in an operating system, and wastes under 4%. This idea is called **PagedAttention** ([source](https://vllm.ai/blog/2023-06-20-vllm)).
- **Preemption (抢占).** When the pool is full, vLLM can push out a running request and compute it again later. The user sees a pause. Put an alert on it.
- **The formula has limits.** It fits standard attention. Some newer models mix in other attention types, so check the model’s config and the engine’s startup log.

**Read next:** [the vLLM launch post](https://vllm.ai/blog/2023-06-20-vllm). It is short and has good pictures.

## 4. Batching: how one GPU serves many people

Reading the weights costs 4.8 ms whether one user or sixty need the next token. So the engine runs many conversations in the same step. This is **batching (批处理)**.

```
step time = (weights + conversations x KV cache of each) / memory bandwidth
```

Same 8B model, same H100, 2,000 tokens per conversation. All numbers are ceilings. The price assumes $3 per GPU hour.

| Conversations | Step time | Speed per user | Total output | Cost per 1M output tokens |
| --- | --- | --- | --- | --- |
| 1 | 4.9 ms | 206 tokens/s | 206 tokens/s | $4.05 |
| 8 | 5.4 ms | 185 tokens/s | 1,481 tokens/s | $0.56 |
| 64 | 9.8 ms | 102 tokens/s | 6,541 tokens/s | $0.13 |
| 200 | 20.4 ms | 49 tokens/s | 9,791 tokens/s | $0.09 |

From 1 to 64 conversations, total output grows 32 times and each user gets half the speed. This is the basic trade in the whole field: **latency against cost**. Note the last row too. Three times more users gives only 1.5 times more output.

**Static and continuous batching.** Replies have different lengths. Say four requests need 10, 50, 100 and 400 tokens.

- **Static batching (静态批处理)** starts them together and waits for the longest. The batch holds 4 slots for 400 steps, which is 1,600 slots. Only 560 do useful work, so 65% is wasted.
- **Continuous batching (连续批处理)** decides again at every step. When one request ends, a waiting one takes its slot.

*Diagram: continuous batching fills a slot as soon as it is free. Eight requests on four slots, static and continuous.*

```text
Static: short requests finish, and their slots stay empty
Slot 1  [=A==]....................................
Slot 2  [====B=====]..............................
Slot 3  [=======C========]........................
Slot 4  [===================D====================]
        (. = empty: E, F, G and H wait until D ends)

Continuous: the next request takes the free slot
Slot 1  [=A==][=======E========][=======H========]
Slot 2  [====B=====][=============F==============]
Slot 3  [=======C========][==========G===========]
Slot 4  [===================D====================]

time    ----------------------------------------->
```

The idea comes from the [Orca paper](https://www.usenix.org/conference/osdi22/presentation/yu) (2022). Anyscale later measured up to 23 times more throughput than simple static batching, using continuous batching together with PagedAttention.

**Chunked prefill (分块预填充).** A very long prompt can block a step and freeze everyone else’s output. So the engine cuts long prompts into chunks and mixes them with decode steps. vLLM does this by default. Its setting `max_num_batched_tokens` is the control: a smaller value gives smoother output, and a larger value gives a faster first token.

**Read next:** [Anyscale on continuous batching](https://anyscale.com/blog/continuous-batching-llm-inference). Then, when you want the real code path, [Inside vLLM](https://vllm.ai/blog/2025-09-05-anatomy-of-vllm), which is much harder.

## 5. What to measure

| Metric | What it tells you | Main cause when it is bad |
| --- | --- | --- |
| TTFT | How long before the first word | Queue, or long prompts with no cache hit |
| ITL / TPOT | How smooth the stream is | Batch too large, or prefill blocking decode |
| Throughput (吞吐) | Tokens per second for the whole replica | Batch too small |
| **Goodput (有效吞吐)** | Requests per second that meet your SLO | Any of the above |

Goodput is the one to optimize. A system that finishes 10 requests per second, but only 3 inside the latency target, has a goodput of 3.

Two rules:

- Never report a latency number without the input length, the output length and the load. Without them it means nothing.
- Report p50 and p99. An average hides the long prompts.

In vLLM, start with these [metrics](https://docs.vllm.ai/en/stable/usage/metrics/):

```
vllm:num_requests_running
vllm:num_requests_waiting
vllm:kv_cache_usage_perc            (1 means 100%)
vllm:num_preemptions
vllm:prefix_cache_hits  /  vllm:prefix_cache_queries
vllm:time_to_first_token_seconds
vllm:inter_token_latency_seconds
```

**Read next:** [Kiely 1.4](https://www.baseten.co/inference-engineering/book/01-prerequisites/measuring-latency-and-throughput/), then the goodput section of the [DistServe post](https://haoailab.com/blogs/distserve/).

## 6. Routing: why round robin fails

If two prompts start with the same tokens, the KV cache for that shared start is the same. So the engine keeps it and skips that part of prefill. This is **prefix caching (前缀缓存)**. System prompts, chat history and shared documents all benefit.

Two rules decide whether it hits:

- It matches **only from the start**, and stops at the first different token. A timestamp at the top of a prompt kills the whole hit.
- It works on full blocks, 16 tokens each by default in vLLM. Each block’s hash includes the hash of the block before it, like a chain.

Here is the problem. **The cache lives inside one replica.** Round robin sends the next message of a chat to a replica that has never seen it, and that replica does the whole prefill again.

I wrote a toy router to show the effect. It has 4 replicas and 40 customers, and each customer has a 6,000-token shared prompt. The code is at the end of this guide. TTFT in seconds:

| Routing policy | Cache hit | p99, even traffic | p99, one big customer |
| --- | --- | --- | --- |
| Random | 30% | 5.3 | 19.6 |
| Shortest wait | 30% | 1.8 | 4.0 |
| Sticky (hash of the customer) | 100% | 0.4 | 291 |
| **Wait + prefill time** | 100% | 0.4 | 0.4 |

The cache hit column is for even traffic. What the table teaches:

- **Looking only at load** is not enough, because it ignores the cache.
- **Looking only at the cache** works until one customer gets big. Then one replica burns while three sit idle. This is a hot spot (热点).
- **Estimating the full cost** wins both times. For each replica, add the queue wait to the prefill that is not cached, then pick the lowest. The big customer spreads to more replicas by itself.

Real systems show the same order. The llm-d project tested 8 vLLM replicas on 16 H100 GPUs, with long shared prompts. The p90 TTFT was 92.6 s with random routing, 94.9 s with load only, 31.1 s with a guess about the cache, and 0.54 s with exact cache information. This is the project’s own test, on traffic that suits it well.

**How a real router is built.** [llm-d Router](https://github.com/llm-d/llm-d-router) is open source and written in Go. An Envoy proxy receives the request and asks a service called the **Endpoint Picker** where to send it. The picker works in three stages:

1. **Filter:** remove replicas that cannot serve this request.
2. **Score:** rate the rest, for example by cached prefix and by queue length.
3. **Pick:** choose the highest score.

**A security note.** A cache hit is faster, so an attacker can guess what another tenant has sent by measuring time. vLLM lets you set a `cache_salt` per request, so only requests with the same salt share cache ([source](https://docs.vllm.ai/en/stable/design/prefix_caching/)).

**Read next:** [KV-cache wins you can see](https://llm-d.ai/blog/kvcache-wins-you-can-see), from the llm-d team.

## 7. Autoscaling and cold starts

**Do not scale on GPU utilization.** It tells you the GPU is active, not how much work it is doing. One user can keep it “busy”. Use signals that come from the engine:

| Signal | Good for | A starting point |
| --- | --- | --- |
| Requests waiting | Throughput and cost | Google suggests a target of 3 to 5, then tune |
| Requests running (batch size) | Strict latency | A little below the maximum you find in a load test |
| KV cache used | Long prompts and long chats | OpenShift AI’s llm-d autoscaler calls a replica full at 80% |

**Cold start (冷启动)** is the harder half. A new replica must get a GPU, pull a large image, load the weights and start the engine. Two measured examples:

- Llama 3 8B, 15 GB: 66 s until vLLM was ready with the normal loader on a cloud SSD, and 23 s with a streaming loader from S3 ([NVIDIA](https://developer.nvidia.com/blog/reducing-cold-start-latency-for-llm-inference-with-nvidia-runai-model-streamer)).
- A 554 GiB model on shared storage: the weights took 76 minutes to load. A better loader and better file layout cut that to 5.3 minutes ([NVIDIA Dynamo docs](https://docs.nvidia.com/dynamo/kubernetes/model-deployment/model-loading/fast-model-loading)).

So scaling out cannot save you from a 30-second spike. What can:

- Keep some spare capacity, and scale up before you are full.
- Scale down slowly. A new replica also starts with an empty prefix cache, so it is slow at first.
- Queue for a short time, then shed load (丢弃负载), starting with batch jobs.
- Drain (排空) a replica before you stop it. Some streams last minutes.

**Read next:** [Kiely 7.2](https://www.baseten.co/inference-engineering/book/07-production/autoscaling/), then [Google’s autoscaling guide](https://docs.cloud.google.com/kubernetes-engine/docs/best-practices/machine-learning/inference/autoscaling).

## 8. Quotas and fairness

**Requests per minute is the wrong unit.** One request can be 1,000 times bigger than another. Count tokens, and count input, cached input and output separately, because they cost you different amounts.

But there is a catch: **you do not know the output length when the request arrives.** Two designs exist:

- **Count after.** Add the real usage when the reply ends. It is simple, but the request that crosses the limit still finishes, and many requests at once can go far over.
- **Reserve, then settle (预扣再结算).** Charge an estimate at the start and correct it at the end, like a hotel holding money on your card. It is stricter, but it needs a rule for streams that break halfway.

You can see both designs in one real product in the [agentgateway rate limit docs](https://agentgateway.dev/docs/kubernetes/latest/llm/rate-limit/).

**Quotas are not fairness (公平性).** A quota can block a customer while GPUs sit idle. Inside the limit, one customer can still fill the queue. The **Virtual Token Counter** fixes this. The scheduler counts the tokens each customer has received and serves the customer with the lowest count first. A customer who was idle gets their count raised when they return, so they cannot save up credit and then flood the system.

**Read next:** the introduction of [Fairness in Serving Large Language Models](https://arxiv.org/html/2401.00588v2). Skip the proofs.

## 9. Five techniques to know by name

You do not need to build these yet. You need to know when each one is the right answer.

| Technique | What it does | Use it when | Be careful |
| --- | --- | --- | --- |
| Quantization (量化) | Stores numbers in fewer bits | Almost always worth testing. Kiely gives 30% to 50% better performance per step down | Test quality on your own task |
| Speculative decoding (投机解码) | A small model guesses several tokens, and the big model checks them in one pass | Load is low and text is predictable, such as code | Does not help TTFT. Turn it off at high load |
| Tensor parallelism (张量并行) | Splits one model over several GPUs | The model does not fit on one GPU | One replica may be a group of pods. Kubernetes has [LeaderWorkerSet](https://lws.sigs.k8s.io/docs/overview/) for this |
| KV offload (KV 卸载) | Moves cold cache to CPU memory or SSD | Users come back to long chats | Loading must be faster than computing again |
| PD disaggregation (PD 分离) | Runs prefill and decode on different GPUs and sends the cache over the network | Very large models, long prompts, heavy traffic | Most teams do not need it |

On the last one, Kiely gives a clear test. Use it only with at least 100 million tokens a day, a model of at least 100 billion parameters, and long prompts. Below that, just add replicas.

**Read next:** [Kiely 5.5](https://www.baseten.co/inference-engineering/book/05-techniques/disaggregation/). For a real system at large scale, read the abstract of [Mooncake](https://www.usenix.org/conference/fast25/presentation/qin), which serves the Kimi chatbot.

## 10. Four labs, in order

### Lab 1. Calculate by hand (no GPU)

Qwen3-1.7B has 28 layers, 8 KV heads and a head size of 128, at 2 bytes per number. How many bytes does one token need? How many 1,152-token requests fit in 8.6 GiB?

**You pass when** you get 112 KiB per token and about 70 requests without looking back at Part 3.

### Lab 2. Change the toy router (Go, no GPU)

Run the code at the end of this guide. Then make two changes, and guess each result before you run it:

1. Set `cacheSlots` to 6, so the fleet can no longer hold every prefix.
2. Real routers see old data. Let the router see queue lengths that refresh only once per second.

**You pass when** you can explain these results. In change 1, with the big customer, sticky routing reaches a p99 of about 1,600 s and wait + prefill stays near 2 s. In change 2, with even traffic, the p99 of “shortest wait” goes from 1.8 s to about 5.3 s, as bad as random. Every request in that second runs to the same replica. This is the herd effect (羊群效应).

### Lab 3. Load test a real engine (one NVIDIA GPU, 16 GB)

On Windows, use WSL2, because vLLM runs only on Linux. Three things to check first:

- Install the NVIDIA driver **in Windows only**. Do not install a Linux display driver inside WSL ([NVIDIA](https://docs.nvidia.com/cuda//wsl-user-guide/index.html)). vLLM’s current packages use CUDA 13, which needs driver 580 or newer.
- WSL gets half of your system memory by default ([Microsoft](https://learn.microsoft.com/windows/wsl/wsl-config)). With 16 GB of RAM that is 8 GB, so start with a small model.
- You need Python 3.11 to 3.14.

Install vLLM and start the server:

```bash
uv venv --python 3.12 --seed --managed-python
source .venv/bin/activate
uv pip install vllm --torch-backend=auto
vllm download-kernels
vllm serve Qwen/Qwen3-1.7B --max-model-len 4096 --gpu-memory-utilization 0.8
```

In a second terminal, use the same environment and raise the load step by step:

```bash
for c in 1 8 32 64 128; do
  vllm bench serve --model Qwen/Qwen3-1.7B \
    --dataset-name random --random-input-len 1024 --random-output-len 128 \
    --ignore-eos --num-prompts $((c * 10)) --max-concurrency $c --seed $c
done
```

The seed changes each time so that old prompts in the prefix cache do not make later runs look fast.

**Before you run it, write down two guesses:**

- One user cannot pass about 210 tokens per second on an RTX 4080 (716.8 GB/s of bandwidth, 3.4 GB of weights).
- The KV cache holds roughly 80,000 tokens, or about 70 of these requests. I assumed 1 GiB for everything else the engine needs, so compare this with the startup log.

**You pass when** you can draw total tokens per second and p99 TTFT against concurrency, point at the knee (拐点), and say what ran out there.

Then measure prefix caching. Use `--dataset-name prefix_repetition` and compare few prefixes with many.

### Lab 4. Run a real router on a laptop (no GPU)

llm-d Router has a local setup that runs in Docker with a fake vLLM. You need Docker, kind, kubectl, Go 1.25 or newer, and Make 4 or newer. The `make` that comes with macOS is too old.

```bash
git clone https://github.com/llm-d/llm-d-router
cd llm-d-router
make env-dev-kind
```

Follow [DEVELOPMENT.md](https://github.com/llm-d/llm-d-router/blob/main/DEVELOPMENT.md) to send a test request. Then find the code that scores replicas and compare it with your toy.

**You pass when** you can write a small scorer of your own and show that it changes where requests go.

## 11. Check yourself

Answer out loud first, then open each one.

<details>
<summary>Why does each user's stream get slower when more users arrive?</summary>

Every step must also read the KV cache of every conversation in the batch. More conversations means more bytes per step, so each step takes longer.

</details>

<details>
<summary>GPU utilization is 100%. Do you need more replicas?</summary>

You cannot tell. One user can keep a GPU active. Look at requests waiting, KV cache use and p99 TTFT.

</details>

<details>
<summary>TTFT is bad but ITL is fine. Where do you look?</summary>

At the queue and at prefill: requests waiting, prompt length, prefix cache hit rate, and whether the router breaks the cache.

</details>

<details>
<summary>ITL has sudden spikes. What are two likely causes?</summary>

A long prefill is blocking decode, or the KV cache is full and the engine is preempting requests.

</details>

<details>
<summary>Why not send every customer to a fixed replica?</summary>

One big customer makes a hot spot while other replicas sit idle. Add the wait and the uncached prefill, and pick the lowest total.

</details>

<details>
<summary>Traffic doubles in 20 seconds. Will the autoscaler save you?</summary>

No. A new replica takes longer than that to load. You need spare capacity, a short queue and load shedding.

</details>

<details>
<summary>Why can't you charge the exact token count when a request arrives?</summary>

The output length is unknown until the reply ends. Reserve an estimate, then settle.

</details>

<details>
<summary>Your team wants to split prefill and decode onto different GPUs. What do you ask?</summary>

How many tokens per day, how big is the model, and how long are the prompts? If any answer is small, add replicas and fix cache routing first.

</details>

## 12. Reading list, in order

| Order | Source | Level | Why |
| --- | --- | --- | --- |
| 1 | [Kiely, Inference Engineering](https://www.baseten.co/inference-engineering/): 2.2, 1.4, 5.3, 7.2 | Easy | The best single source. Short chapters, and it covers the platform side |
| 2 | [vLLM launch post](https://vllm.ai/blog/2023-06-20-vllm) | Easy | The memory idea behind modern engines |
| 3 | [Anyscale on continuous batching](https://anyscale.com/blog/continuous-batching-llm-inference) | Easy | The clearest pictures of batching. The numbers are from 2023 |
| 4 | [KV-cache wins you can see](https://llm-d.ai/blog/kvcache-wins-you-can-see) | Medium | Routing, with a real benchmark |
| 5 | [Gateway API Inference Extension, CNCF](https://cncf.io/blog/2025/04/21/deep-dive-into-the-gateway-api-inference-extension) | Medium | How Kubernetes sees the problem. Some names have changed since 2025 |
| 6 | [DistServe post](https://haoailab.com/blogs/distserve/) | Medium | Goodput, and why prefill and decode hurt each other |
| 7 | [Scaling book, part 7](https://jax-ml.github.io/scaling-book/inference) | Hard | The math in Parts 2 to 4, done fully. It uses TPUs, but the ideas are the same |
| 8 | [Inside vLLM](https://vllm.ai/blog/2025-09-05-anatomy-of-vllm) | Hard | How the engine’s scheduler and cache really work |
| 9 | [Sarathi-Serve](https://arxiv.org/html/2403.02310v3) | Hard | The paper behind chunked prefill |

## What I checked and what I did not

- **Ran:** the toy router, with five different random seeds. The big gaps stayed the same each time.
- **Did not run:** Labs 3 and 4. I had no GPU. The commands come from the official docs (vLLM 0.36.0, and llm-d Router’s main branch), so check them again if something fails.
- **Not independent:** benchmark numbers from llm-d, NVIDIA and Anyscale are their own tests.
- **Simplified:** my ceilings ignore network time, scheduling and software overhead. The toy ignores decode, so use it to compare policies, not to plan capacity.

## Code: the toy router

Save it as `main.go` and run `go run main.go`. It uses only the standard library and needs Go 1.22 or newer.

```go
// Toy LLM router: the same traffic, four routing policies.
package main

import (
	"fmt"
	"hash/fnv"
	"math/rand"
	"slices"
)

const (
	replicas    = 4
	customers   = 40      // small customers, all equally busy
	smallRate   = 5.0     // requests/s from all small customers together
	prefixTok   = 6000.0  // shared prompt start, one per customer
	newTok      = 1500.0  // fresh tokens in each request
	prefillRate = 10000.0 // tokens/s per replica (made up)
	cacheSlots  = 12      // prefixes one replica can hold
	simSeconds  = 3600.0  // one hour of traffic
)

type replica struct {
	freeAt float64 // when its prefill queue is empty
	cache  []int   // customer IDs, least recently used first
}

func (r *replica) has(c int) bool           { return slices.Contains(r.cache, c) }
func (r *replica) wait(now float64) float64 { return max(0, r.freeAt-now) }

// prefill returns the seconds of prefill work for one request.
func (r *replica) prefill(c int) float64 {
	if r.has(c) {
		return newTok / prefillRate
	}
	return (prefixTok + newTok) / prefillRate
}

// touch marks c as just used and evicts the oldest prefix if needed.
func (r *replica) touch(c int) {
	if i := slices.Index(r.cache, c); i >= 0 {
		r.cache = slices.Delete(r.cache, i, i+1)
	} else if len(r.cache) == cacheSlots {
		r.cache = slices.Delete(r.cache, 0, 1)
	}
	r.cache = append(r.cache, c)
}

func cheapest(rs []*replica, cost func(*replica) float64) *replica {
	best := rs[0]
	for _, r := range rs[1:] {
		if cost(r) < cost(best) {
			best = r
		}
	}
	return best
}

func pick(policy string, rs []*replica, c int, now float64, rng *rand.Rand) *replica {
	switch policy {
	case "random":
		return rs[rng.Intn(len(rs))]
	case "least wait":
		return cheapest(rs, func(r *replica) float64 { return r.wait(now) })
	case "sticky hash":
		h := fnv.New32a()
		fmt.Fprint(h, "customer-", c)
		return rs[h.Sum32()%uint32(len(rs))]
	default: // "wait + prefill"
		return cheapest(rs, func(r *replica) float64 { return r.wait(now) + r.prefill(c) })
	}
}

func run(policy string, bigRate float64) {
	traffic, rng := rand.New(rand.NewSource(1)), rand.New(rand.NewSource(2))
	rs := make([]*replica, replicas)
	for i := range rs {
		rs[i] = &replica{}
	}
	total := smallRate + bigRate
	var ttft []float64
	hits := 0
	for now := 0.0; now < simSeconds; now += traffic.ExpFloat64() / total {
		c := 1 + traffic.Intn(customers)
		if traffic.Float64() < bigRate/total {
			c = 0 // the big customer
		}
		r := pick(policy, rs, c, now, rng)
		if r.has(c) {
			hits++
		}
		t := r.wait(now) + r.prefill(c)
		r.freeAt = now + t
		r.touch(c)
		ttft = append(ttft, t)
	}
	slices.Sort(ttft)
	n := len(ttft)
	fmt.Printf("  %-15s hit %3.0f%%   TTFT p50 %7.2fs   p99 %7.2fs\n",
		policy, 100*float64(hits)/float64(n), ttft[n/2], ttft[n*99/100])
}

func main() {
	for _, bigRate := range []float64{0, 6} {
		fmt.Printf("big customer sends %.0f requests/s\n", bigRate)
		for _, p := range []string{"random", "least wait", "sticky hash", "wait + prefill"} {
			run(p, bigRate)
		}
	}
}
```

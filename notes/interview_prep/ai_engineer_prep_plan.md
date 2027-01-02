# AI Engineer interview prep plan

Source: a 1point3acres post, <https://www.1point3acres.com/home/thread/1198103> (a 2026 job search story, in Chinese). First comes a summary of the post. Then come the differences between that case and mine. Last is a 12-week plan for my background, aimed at inference platform roles.

Tags: `[KNOWN]` a known fact, `[INFERRED]` my conclusion, `[COMPUTED]` calculated, `[COMMON]` common knowledge in the field.

## Summary of the post

**Background:** the author is an experienced backend engineer who applied for senior and staff roles, mostly staff. There were two kinds of roles: backend roles at AI companies (frontier labs, Harvey, Perplexity), and AI engineer roles at bigger tech companies (Google, Netflix, Meta, Figma, Datadog, Databricks).

**Timeline:** the author started applying in April 2026 and interviewed from April to July. That gave one offer, which they turned down (it needed a move to New York, for about the same pay). In September they got an interview at their dream company. They finished it in October and November and got the offer.

**Funnel** (the post has a Sankey chart made with SankeyMATIC) [KNOWN]:

| Stage | Count | What ended here |
|---|---|---|
| Applied | 22 | 3 rejected on the resume (Top AI Frontier A, Nvidia, Reddit), 5 with no reply (Netflix, Meta, Cognition, Robinhood, OpenRouter) |
| HR round | 14 | 3 rejected by the recruiter (Sierra, Decagon, Vercel) |
| Tech screening | 11 | 3 failed (Google, Perplexity, Scale AI), 1 withdrawn (Stripe) |
| Onsite | 7 | 5 failed (Top AI Frontier B, Harvey, Glean, Figma, Databricks) |
| Offer | 2 | Top AI Frontier C (accepted), Datadog (declined) |

**Why interviews failed.** This is more useful than the questions themselves:
- The HR screen can fail you too (Sierra, Decagon, Vercel).
- Some tech screens ask behavioral questions (Google).
- Harvey failed on the project deep dive. The design was too complex and did not fit their culture.
- Glean failed on system design. The requirements were hard to understand and took a long time to clear up, and the remaining rounds were cancelled.
- Figma has three system design rounds. One of them is about designing an XML schema.
- Databricks added two ML design rounds late, and still said no after the reference calls.
- Datadog moved the author to a general backend role after one LLM system design round.
- At two frontier labs, HR and the hiring committee took 2 to 3 extra weeks. The one that made an offer lowered the level from staff to senior.

### How the author prepared (about 2.5 months)

1. **First 1.5 months:** learn AI basics and get back into coding. Read books, watch Hung-yi Lee's lectures, and do one or two LeetCode problems a day (easy to medium).
2. **Next month:** prepare system design. Finish all of HelloInterview's system design material and practise 20 problems. Do one Hack2Hire problem a day. In spare moments, watch videos on how LLMs work.
3. **After interviews started:** only practise reported interview questions, from the forum, Hack2Hire and ShowOffer.

### Resources in the post

- **Books**
  - *AI Engineering* by Chip Huyen [KNOWN]. The author recommends it strongly. It covers pre-training, post-training, evaluation, RAG and inference well.
  - *Build a Large Language Model (From Scratch)* by Sebastian Raschka [KNOWN]. You don't need to read every detail. Build along once, to understand self-attention and why optimizations like PagedAttention exist.
- **Videos** (all in Chinese)
  - Hung-yi Lee, a professor at National Taiwan University [KNOWN], explains new AI topics in a simple way.
  - Programmer Lao Wang explains how LLMs work, in short videos.
  - ShowOffer covers system design. One of its videos on how inference works is very good.
- **Paid platforms**
  - Hack2Hire: real questions split into parts 1, 2 and 3, in the same form as real interviews.
  - HelloInterview: real system design questions to practise.
- **Using AI**
  - Coding: give interview reports to Claude or ChatGPT. Ask for a problem and test cases, and practise the corner cases.
  - System design: paste the question with the ShowOffer and HelloInterview answers, discuss them with the AI, and keep one clean design in Notion for review.

## Reasons not to copy it

**How the post differs from my case**

- **Level:** the author aimed at staff. I aim at Senior. Senior rounds care more about getting one solution right and explaining it clearly. They need no cross-team technical strategy [INFERRED].
- **Role:** the author applied for backend roles at AI companies and AI engineer roles at bigger ones. I aim at the inference platform: routing, autoscaling, quotas and serving. I don't prepare CUDA, kernels or engine internals.
- **Starting point:** the author began with AI basics and coding practice. I have experience with high-traffic backend services, so the weight goes to Kubernetes and real GPU serving numbers.
- **One sample:** 2 offers from 22 applications, plus survivorship bias, does not prove that any method works [INFERRED].

**One term in the post:** its “page attention” means PagedAttention, which vLLM uses [KNOWN]. Inference optimizations like this come up often in LLM system design [COMMON]. They are in weeks 1 to 3.

**What job descriptions ask for.** On January 1, 2027, I read 7 public job descriptions for inference platform roles. 2 of them were already closed. The sample is small, so it only shows a direction.

- At least 4 name Kubernetes, and 1 of those wants experience at production scale. At least 4 mention routing or load balancing.
- Autoscaling, quotas, metering and p99 latency come up again and again. These are old backend problems in a new place.
- 5 name a language. All 5 accept Python, and 3 accept Go.
- None has fine-tuning or RAG as a main requirement.

**The first version (LLM application roles): what stays and what goes**

| First version | Now | Why |
|---|---|---|
| 1–2 Evals, calibration, CI gate | Cut | Most valuable for LLM application roles, but not for platform roles. My existing LLM projects go in the deep dive |
| 3–4 RAG, agents | Cut | Platform roles don't test them [INFERRED] |
| 5 Attention by hand | Cut | Understanding the KV cache and batching is enough. No training code needed |
| 6 LoRA | Cut | The same reason. It was also first on the list to drop |
| 7 Inference serving | Moved up to week 3 | Every later week uses the numbers it measures |
| 8–10 Mocks, deep dive, full loop | Kept, moved to weeks 10–12 | The questions become platform questions |

To apply for LLM application roles as well, do weeks 1 and 2 of [the first version](https://github.com/LambdaNotFound/Code/blob/7b2f00b/notes/interview_prep/ai_engineer_prep_plan.md). Those two weeks on evals give the most for the time.

**Why 10 weeks became 12**

The 10-week plan touched Kubernetes in only 4 places, for about 16 hours, and only as far as making things work. Learning it properly takes 29 hours [COMPUTED], which is 13 more. See [the Kubernetes book](kubernetes/README.md).

- **What is new:** all of week 1 goes to the core model and debugging. All of week 6 goes to GPU scheduling. The old plan had none of that, and it is an everyday problem on an inference platform.
- **What gives way:** the end date moves from 03-14 to 03-28. Routing, quotas and mocks are not cut, because job descriptions keep asking for them.
- **If it must end in 10 weeks:** only read GPU scheduling (week 6) and the operator (week 7), and skip their labs. The cost is high. Those two are the best proof that I have built on Kubernetes.

**Arguments against the new plan**

- A kind cluster on a laptop is not Kubernetes at production scale. Say so in the interview. Only work experience can close this gap. See “Projects to ask for at work”.
- Weeks 4 to 9 mostly run on a fake vLLM. It can show that “A is better than B” and that no requests are dropped. It cannot show real latency. Week 3 makes this gap smaller by tuning the fake with real GPU numbers.
- With one graphics card, I can only read about inference on several GPUs and prefill/decode disaggregation.
- There are fewer platform roles than LLM application roles [INFERRED]. Aiming at one kind of role means fewer chances.
- I set the pass checks for each week. They are not an industry standard.

## 12-week plan

**Assumptions. Change them here**

| Item | Value now |
|---|---|
| Time per week | 10 hours: 4 sessions of 1.5 hours, and 1 of 4 hours |
| Total | 120 hours |
| Dates | Starts Monday 2027-01-04, ends 2027-03-28 |
| Level and role | Senior, platform layer of an inference platform or AI infrastructure team |
| Hardware | A computer that runs Docker, and an NVIDIA card with 16 GB of memory |

The same total at a different pace [COMPUTED]:

| Per week | Weeks | Ends |
|---|---|---|
| 6 hours | 20 | 2027-05-23 |
| 8 hours | 15 | 2027-04-18 |
| 15 hours | 8 | 2027-02-28 |

**How to split 10 hours** (week 1 is different, see below)

| Part | Hours | How |
|---|---|---|
| Main project | 5 | The output of the week. This includes reading, up to 1.5 hours |
| Mock | 2 | 45 minutes on the clock, then a review, then redo the weakest part |
| Coding | 2 | One practical problem from zero in Python, 60 minutes. Then review 2 problems with `spaced_repetition/` |
| Deep dive and behavioral | 1 | From the question list below. In weeks 2 to 9, write 2 answers a week and say them out loud |

### The main project: a small inference platform

Create a new repo and write the platform part in Go. First measure real numbers on a real graphics card. Then build a cluster of fake vLLM replicas and add one layer a week: rollouts, routing, GPU scheduling, an operator, autoscaling and quotas.

- **What to read:** [Inference infrastructure from zero](inference_infrastructure_guide.md), called “the inference guide” below. The ideas are there. This plan only says when to read each part and how far to go.
- **Kubernetes:** [Kubernetes from use to build](kubernetes/README.md), written as “K8s chapter N” below. Each chapter has labs and checks.
- **The fake vLLM:** [llm-d-inference-sim](https://github.com/llm-d/llm-d-inference-sim). It needs no GPU and copies vLLM's API and metrics. You can set the time to first token, the number of requests at once and the start time [KNOWN].

Use only public models and data. Never put any company's code, numbers or data in it.

| Week | Dates | Topic | K8s | Mock |
|---|---|---|---|---|
| 1 | 01/04–01/10 | The Kubernetes core and debugging | 1, 2, 3 | None. Do a cold coding test |
| 2 | 01/11–01/17 | Inference basics | 5 | Distributed rate limiter. Write down your starting level |
| 3 | 01/18–01/24 | Load test vLLM on a real GPU | | LLM inference API: batching, queues, GPU utilization |
| 4 | 01/25–01/31 | Rollouts on Kubernetes that drop nothing | 4, 6 | Metrics monitoring |
| 5 | 02/01–02/07 | Cache-aware routing | | Routing LLM requests across regions |
| 6 | 02/08–02/14 | GPU scheduling and many tenants | 7, 8 | GPU job scheduler |
| 7 | 02/15–02/21 | Write a Kubernetes operator | 10 | Model release platform: release, canary, rollback |
| 8 | 02/22–02/28 | Autoscaling and cold starts | 9 | Redo the weakest mock so far |
| 9 | 03/01–03/07 | Quotas, fairness and billing | | LLM gateway for many tenants |
| 10 | 03/08–03/14 | Mock week | 11 | Three: a full inference platform, a classic backend question, and the weakest one again |
| 11 | 03/15–03/21 | Finish the deep dive | | A real person hears the 15-minute version and asks questions |
| 12 | 03/22–03/28 | Full interview loop | | All five rounds count |

### Week 1, day by day

Kubernetes takes 6 hours. The most important habit this week: write down your guess before you run a lab.

| When | What | Hours |
|---|---|---|
| Weekday 1 | [K8s chapter 1](kubernetes/01_control_loop.md): start the cluster, turn off the controller manager and the scheduler, and see which step stops | 1.5 |
| Weekday 2 | [K8s chapter 2](kubernetes/02_pod_resources.md): three labs on CPU throttling, OOM and SIGTERM. Check one service at work: which program is process 1? | 1.5 |
| Weekday 3 | Cold test in Python: 2 new medium problems, 35 minutes each | 1.5 |
| Weekday 4 | [K8s chapter 3](kubernetes/03_debugging.md): six broken apps in 20 minutes, then check the answers | 1.5 |
| Weekend | K8s chapter 3: ask Claude for six new broken apps and do it again, then answer the checks of chapters 1 to 3 out loud (1.5). Inference guide, Parts 1 to 3 and [Lab 1](inference_infrastructure_guide.md#lab-1-calculate-by-hand-no-gpu) (1.5). Write a thread-safe token bucket (1) | 4 |

Pass check: fix five of six broken pods, each within 5 minutes. Without a diagram, explain in 3 minutes how a Deployment becomes a process. Pass Lab 1.

If you answer all the checks of chapters 1 and 2 right away, you already know them from work. Use the time you save to start Lab 2.

### Each week: output and pass check

**Week 2: Inference basics**
- Output: [Lab 2](inference_infrastructure_guide.md#lab-2-change-the-toy-router-go-no-gpu) of the inference guide. Put 3 fake vLLM replicas on kind behind one Service, and do the long connection lab in [K8s chapter 5](kubernetes/05_networking.md).
- Pass check: pass Lab 2. Explain “why a Service spreads load unevenly” (chapter 5) and “why round robin fails” (Lab 2) as two different problems.
- Read: inference guide, Parts 4 to 6.

**Week 3: Load test vLLM on a real GPU**
- Output: [Lab 3](inference_infrastructure_guide.md#lab-3-load-test-a-real-engine-one-nvidia-gpu-16-gb) of the inference guide, with your guesses written first. Then put the measured numbers into the fake vLLM's latency settings. All later weeks use this config.
- Pass check: pass Lab 3. With 1 and 32 requests at once, the time between tokens on the fake vLLM is within 20% of the real one. Write down the metrics that differ more, and don't draw conclusions from them later.
- Read: inference guide, Part 5. Inference Engineering, section 7.2.

**Week 4: Rollouts on Kubernetes that drop nothing**
- Output: the four-row table in [K8s chapter 4](kubernetes/04_rollouts.md), from your own config. Prometheus collects queue length, KV cache use and p99 TTFT. Read chapter 6 quickly and decide where to keep the weights.
- Pass check: do a rolling update under load with 0 failed streaming requests. For each thing you break, show the number of failures and explain it.
- Note: with `--startup-duration`, the fake vLLM still answers requests while it “loads”. If you use it to test “no readiness probe”, you see 0 failures. Use the version in [labs/Dockerfile](kubernetes/labs/Dockerfile).

**Week 5: Cache-aware routing**
- Output: [Lab 4](inference_infrastructure_guide.md#lab-4-run-a-real-router-on-a-laptop-no-gpu) of the inference guide. Turn on the KV cache simulation and write your own scorer for the llm-d Router. For load, use a few dozen customers, each with a long prefix of its own. One of them sends half the traffic.
- Pass check: with the same load, compare the cache hit rate and p99 TTFT with prefix scoring on and off, and explain the difference. The big customer does not overload one replica while others are idle.
- Read: inference guide, Part 6. “KV-cache wins you can see”.

**Week 6: GPU scheduling and many tenants**
- Output: the four labs in [K8s chapter 8](kubernetes/08_scheduling_gpu.md): fragmentation, preemption, taints and DRA by hand. Then RBAC and the GPU quota in chapter 7.
- Pass check: answer the checks of both chapters out loud. Draw why 9 free GPUs cannot hold a pod that needs 4, and give two fixes with their costs.
- There is no real GPU cluster, so this covers only the scheduler. You can only read about drivers, MIG and broken cards.

**Week 7: Write a Kubernetes operator**
- Output: a `ModelDeployment` made with Kubebuilder. You give a model name and a number of replicas. The controller creates the Deployment and Service, and writes to status whether it is ready. The test cases are in [K8s chapter 10](kubernetes/10_operators.md).
- Pass check: delete the Deployment by hand, and it comes back. Release a version that can never start: the old version keeps serving, and status gives the reason. Reconcile the same object twice, and the result is the same. The tests run in CI.

**Week 8: Autoscaling and cold starts**
- Output: KEDA scales on running plus waiting requests. Start from [labs/autoscale.yaml](kubernetes/labs/autoscale.yaml). Traffic grows 10 times in 20 seconds. Draw three lines: requests, replicas and p99 TTFT.
- Pass check: first calculate how much spare capacity covers a cold start, then test it. If the two are far apart, say why. Scaling down cuts 0 streaming requests. Explain why you don't scale on GPU utilization, and why queue length alone makes the count jump up and down.
- Read: [K8s chapter 9](kubernetes/09_autoscaling.md). Inference guide, Part 7.

**Week 9: Quotas, fairness and billing**
- Output: a gateway in Go in front of the router. It limits by tokens: it reserves at the start of a request and settles at the end. Each tenant has its own queue. Each request writes one usage record.
- Pass check: tenant A sends 10 times its quota, and tenant B's p99 TTFT changes by less than 10%. Kill one gateway during a load test. No request is billed twice, and you can list the ones that were missed.
- Read: inference guide, Part 8.

**Week 10: Mock week**
- Output: pause the main project. Do three full mocks and write a one-page review of each. Read [K8s chapter 11](kubernetes/11_operations.md) and do the dead node lab.
- Pass check: at least two mocks reach senior level. In the inference platform mock, calculate from one GPU's throughput how many GPUs you need.
- Read: notes from earlier mocks, and the checks in each K8s chapter.

**Week 11: Finish the deep dive**
- Output: a 3-minute version, a 15-minute version, and the README of the main project.
- Pass check: there is only one architecture diagram. You answer each of the 14 questions below within 90 seconds. You know where each number comes from, a real GPU or the simulator.
- Read: `notes/project_rules/behavioral_question_v1.md`.

**Week 12: Full interview loop**
- Output: five rounds in one week: two Python coding rounds, system design for an inference platform, a classic system design, and a deep dive with behavioral questions.
- Pass check: no round is below senior level. List the top 3 things still to fix.
- Read: interview reports for a company, once you have one in mind.

### How to do a mock

- Run `claude --agent system-design-coach` in the [system-design](https://github.com/LambdaNotFound/system-design) repo. For the LLM gateway, use `agentic-system-design-coach`, which has that question in its list.
- Hello Interview has articles on the rate limiter and metrics monitoring to compare with. The other platform questions have no standard answer. Ask the coach to score you at senior level, then use [Part 11](inference_infrastructure_guide.md#11-check-yourself) of the inference guide to see what you missed.
- The [ChatGPT design](https://github.com/LambdaNotFound/system-design/blob/main/design_docs/chatgpt/rfc.md) treats the model server as given. The inference platform mock is about what is inside it: batching, the KV cache and autoscaling.
- Don't read the answer first, and don't run `/new-design` first. If you do, the mock score means nothing.

### Coding: Go for the project, Python for interviews

- **Python for interviews:** all 5 job descriptions above that name a language accept Python, and only 3 accept Go. Some companies require Python in the coding round. Practising only Go closes the door to some roles.
- **Go for the project:** the llm-d Router and Kubernetes operators belong to the Go world, and Go is my strongest language. Load test scripts and charts give some Python practice on the side.
- **No Rust:** 12 weeks is not enough to reach interview level, and few roles ask for it [INFERRED].
- When you schedule an interview, ask which languages are allowed. Use Go when you can.

**Cold test:** in week 1. If you fail one of the two problems, add 1 hour of coding from week 2 and take it from the main project.

**One practical problem a week.** Write it from zero, without AI. Be ready to explain how it stays safe under concurrency and how you would test it:

| Week | Problem |
|---|---|
| 1 | Thread-safe token bucket |
| 2 | Micro-batcher: send a batch after N items or T milliseconds |
| 3 | HTTP client with timeouts, retries and a limit on requests at once |
| 4 | LRU cache with TTL, then make it safe for concurrent use |
| 5 | Restart 1,000 machines in batches, at most K at a time, and stop on failure |
| 6 | Task scheduler: priorities, cancel, graceful shutdown |
| 7 | Fair queue for many tenants |
| 8 | Proxy for streaming replies that cancels the upstream call when the client leaves |

For an AI coding round, use `ai_coding_practice/`, but only after a company says it has one. Some companies ban AI in onsite interviews, so practise without it by default.

### Setup

- A kind cluster with Prometheus, KEDA and a few fake vLLM replicas. Give Docker 8 GB of memory [INFERRED]. Turn the cluster off while you load test the real GPU.
- Week 3 needs an NVIDIA card. Lab 3 of the inference guide lists the traps with WSL2, drivers and Python versions. Without a card, rent one by the hour.
- The KV cache simulation in the fake vLLM needs an extra tokenizer service [KNOWN]. Start with the llm-d Router's own `KV_CACHE_ENABLED=true VLLM_REPLICA_COUNT_D=3 make env-dev-kind`. Don't build it yourself.

### Deep dive questions

Questions 1 to 6 are about a high-traffic backend service in production. Questions 7 to 12 are about the main project. Question 13 is about an earlier LLM project. The last column says which week's lab gives you the evidence.

| # | The interviewer asks | A good answer has | Week |
|---|---|---|---|
| 1 | Traffic doubles. What breaks first? | Where the limit is, how much room is left, and how you measured it | 8 |
| 2 | How did you bring p99 down? | Latency split by stage, with numbers before and after | 3 |
| 3 | What if the cache hit rate suddenly drops? | How much more traffic the backend gets, how you protect it, and how this compares with a prefix cache | 5 |
| 4 | A service you call gets slow but does not fail. What do you do? | Timeouts, a retry budget, a circuit breaker and load shedding | 9 |
| 5 | How do you release without dropping requests? | Canary, connection draining and rollback conditions | 4, 7 |
| 6 | What if one big customer fills the capacity? | Limits, fair queues and isolation, with the cost of each | 9 |
| 7 | Why does round robin fail? | The KV cache lives on a replica, and request sizes differ a lot | 2, 5 |
| 8 | How many people can this GPU serve? | Calculate first, then measure, and explain the gap | 3 |
| 9 | GPU utilization is 100%. Do you add machines? | Look at queue length, KV cache and p99 TTFT, not utilization | 3, 8 |
| 10 | A replica dies in the middle of a streaming reply. What now? | What happens to tokens already sent, whether you can retry, and how you bill | 4, 9 |
| 11 | You don't know how long the output is. How do you limit and bill? | Reserve and then settle. After a crash, is it better to charge too little or too much? | 9 |
| 12 | Your platform runs on a simulator. Which results don't count? | Which ones you checked on a real GPU, and which you did not | 3 |
| 13 | The LLM service goes down, or the provider changes the model version. What then? | Timeouts, a fallback, fixed versions, and a fixed test set that runs on a schedule | You know this. Just explain it clearly |
| 14 | If you started again, what would you change first? | One specific regret, and the experiment you have done since | 2–9 |

### If you fall behind

Cut in this order. Never cut the mocks, the real GPU numbers in week 3, or the routing in week 5:

1. K8s chapters 6, 7 and 11. Only answer the checks, and skip the labs
2. Billing in week 9. Keep only the limits and fairness
3. The operator in week 7. Only read the Kubebuilder example until you can explain reconcile
4. The calculation in week 8. Keep only the experiment

Check once at the end of week 5. If your mocks are still below senior level, make week 6 a mock week.

**If you have extra time:** send a small PR to llm-d. Pick a `good first issue` that nobody has taken, and comment `/assign` on it. Whether it gets merged is not up to me, so it is not a pass check.

### Projects to ask for at work

Some things you can't learn on a laptop, only at work. In order of value for a platform role:

1. **Own a service with low latency and high traffic:** its SLO, capacity planning, load tests and on-call. Focus on p99, not the average.
2. **Traffic control:** rate limits, quotas, load shedding, load balancing and moving traffic between regions. This is the daily work of an inference platform.
3. **Kubernetes:** start with your own service's rollouts, probes and autoscaling, then try to write a controller or operator. Only editing YAML does not count.
4. **Model serving:** even a very small model that you host yourself counts, if you own its deployment, monitoring and cost. Only calling an outside API does not.
5. **Machine cost:** utilization, idle capacity and cost per request. GPUs are best, but it is a good story without them too.

Keep three things from each project: numbers before and after, a design doc with the trade-offs, and a review of one real incident. Before you contribute to open source, ask about the rules.

### Resources

Checked on January 1, 2027. All of them opened. The reading list on how inference works is in [Part 12](inference_infrastructure_guide.md#12-reading-list-in-order) of the inference guide. The Kubernetes reading is at the end of each chapter. Neither is repeated here.

| Resource | Weeks | Notes |
|---|---|---|
| [Kubernetes from use to build](kubernetes/README.md) | 1, 2, 4, 6–8, 10 | 11 chapters, each with labs |
| [llm-d-inference-sim](https://github.com/llm-d/llm-d-inference-sim) | 2, 4–9 | Read `docs/latency-simulation.md` first |
| [llm-d Router](https://github.com/llm-d/llm-d-router) | 5 | Read `DEVELOPMENT.md`. Scorers are in `pkg/epp/framework/plugins/scheduling/scorer/` |
| [vLLM's KEDA example](https://docs.vllm.ai/projects/production-stack/en/latest/use_cases/autoscaling-keda.html) | 8 | It needs 2 GPUs. With the fake vLLM it needs none |
| [Distributed Rate Limiter](https://www.hellointerview.com/learn/system-design/problem-breakdowns/distributed-rate-limiter), [Metrics Monitoring](https://www.hellointerview.com/learn/system-design/problem-breakdowns/metrics-monitoring) | Mocks | Hello Interview, paid |

Chapter 9 of *AI Engineering* covers inference optimization. Use it as a second source. You don't need to read the whole book.

### Tracking progress

Draw your own funnel with SankeyMATIC (<https://sankeymatic.com/build>). Write one flow per line, like `Applied [14] HR Round`. Set a node's color with `:HR Round #3b6fd8`.

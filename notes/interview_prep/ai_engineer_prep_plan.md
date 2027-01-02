# AI Engineer 面试准备计划

来源：1point3acres 帖子 <https://www.1point3acres.com/home/thread/1198103>（2026 年的求职复盘）。下面先总结原帖，再说它和我的情况差在哪，最后是按我的背景、对准 inference platform 岗位改的 10 周计划。

标签含义：`[KNOWN]` 已知事实，`[INFERRED]` 推断，`[COMPUTED]` 计算得出，`[COMMON]` 业内常识。

## 原帖总结

**背景**：楼主是有经验的 backend 工程师，senior 和 staff 都投，以 staff 为主。投了两类岗位：AI 公司的 backend 岗（frontier lab、Harvey、Perplexity），和大厂的 AI engineer 岗（Google、Netflix、Meta、Figma、Datadog、Databricks）。

**时间线**：2026/04 开始投简历，04 到 07 月面试，拿到一个 offer 但没去（要搬去纽约，薪资差不多）。09 月拿到 dream company 的面试，10 到 11 月面完拿到 offer。

**漏斗**（原帖用 SankeyMATIC 画的 Sankey 图）[KNOWN]：

| 阶段 | 数量 | 在这一步结束的 |
|---|---|---|
| Applied | 22 | 简历被拒 3（Top AI Frontier A、Nvidia、Reddit），没有回音 5（Netflix、Meta、Cognition、Robinhood、OpenRouter） |
| HR Round | 14 | recruiter 拒 3（Sierra、Decagon、Vercel） |
| Tech Screening | 11 | 挂 3（Google、Perplexity、Scale AI），主动退出 1（Stripe） |
| Onsite | 7 | 挂 5（Top AI Frontier B、Harvey、Glean、Figma、Databricks） |
| Offer | 2 | Top AI Frontier C（接了），Datadog（没接） |

**挂人的原因**，比题目本身更值得看：
- HR screen 也会挂人（Sierra、Decagon、Vercel）。
- 有的 tech screen 会考 BQ（Google）。
- Harvey 挂在 project deep dive：设计过度复杂，不符合他们的 culture。
- Glean 挂在 SD：需求本身难理解，花了很多时间问清楚需求，剩下的轮次直接被取消。
- Figma 的 SD 有三轮，其中一轮考设计 XML schema。
- Databricks 临时加了两轮 ML design，加完 reference call 后还是被拒。
- Datadog 面完一轮 LLM system design 就被转去一般 backend 岗。
- 两家 frontier lab 被 HR 和 HC 拖了 2 到 3 周，其中拿 offer 的那家把 staff 降成了 senior。

### 原帖的准备流程（约 2.5 个月）

1. **第 1.5 个月**：补 AI 知识，恢复 coding 手感。读书，看李宏毅的课，每天刷一两题 LeetCode（easy 到 medium）。
2. **第 1 个月**：准备 system design。学完 HelloInterview 的全部 SD 资料，练 20 题；每天做一题 Hack2Hire；碎片时间看程序员老王讲 LLM 原理。
3. **开始面试后**：只刷面经，来源是地里面经、Hack2Hire 和 ShowOffer。

### 资源

- **书**
  - 《AI Engineering》，作者 Chip Huyen [KNOWN]。楼主强推，pre-training、post-training、evaluation、RAG、inference 都讲得很扎实。
  - 《Build a Large Language Model (From Scratch)》，作者 Sebastian Raschka [KNOWN]。不用细读，跟着动手 build 一遍，用来理解 self-attention 和 PagedAttention 这类优化为什么存在。
- **视频**
  - 李宏毅（原帖写成"李弘毅"）[KNOWN]，台大教授，用浅显的方式讲 AI 前沿知识。
  - 程序员老王，适合碎片时间看，讲 LLM 原理。
  - ShowOffer，讲 system design，其中有一部讲 inference 原理的视频很干货。
- **付费平台**
  - Hack2Hire：真题按 part 1/2/3 分段，和正式面试的形式一样。
  - HelloInterview：有 SD 真题可以练。
- **AI 用法**
  - Coding：把面经喂给 Claude 或 ChatGPT，让它出题和写 test case，练各种 corner case。
  - SD：把题目和 ShowOffer、HelloInterview 的参考答案贴给 AI 一起讨论，整理成一套 design 存进 Notion 复习。

## 照搬之前先看的反对意见

**原帖和我的情况差在哪**

- **级别不同**：楼主以 staff 为主，我的目标是 Senior。Senior 轮次更看重把一个方案做对、讲清楚，不需要准备跨团队技术战略那类内容 [INFERRED]。
- **岗位不同**：楼主投的是 AI 公司的 backend 岗和大厂的 AI engineer 岗。我对准的是 inference platform：routing、autoscaling、quota、serving 这一层。不准备 CUDA、kernel 和推理引擎内部开发。
- **起点不同**：楼主从补 AI 知识和恢复 coding 手感开始。我有高流量 backend 服务的经验，重点放在 Kubernetes 和真实的 GPU serving 数字。
- **只是一个样本**：22 投 2 中，加上幸存者偏差，说明不了哪种方法有效 [INFERRED]。

**原帖里的一个词**：原帖写的 "page attention" 指 vLLM 用的 PagedAttention [KNOWN]。这类 inference 优化在 LLM SD 里是高频考点 [COMMON]，放在第 1、2 周。

**岗位描述在要什么**：2027-01-01 读了 7 个公开的 inference 平台类岗位描述，其中 2 个已经关闭。样本小，只能看方向。

- 至少 4 个点名 Kubernetes，其中 1 个要求有生产规模的经验。至少 4 个写了 routing 或 load balancing。
- autoscaling、quota、metering、p99 延迟反复出现，正好是 backend 的老问题换了个场景。
- 写了语言的有 5 个：5 个都收 Python，3 个收 Go。
- 没有一个把 fine-tuning 或 RAG 当主要要求。

**上一版的 10 周，哪些留哪些换**

| 上一版 | 现在 | 理由 |
|---|---|---|
| 1–2 Eval、校准、CI gate | 删 | 对 LLM 应用岗最值钱，对平台岗不是。已有的 LLM 项目在 deep dive 里讲 |
| 3–4 RAG、agent | 删 | 平台岗不考 [INFERRED] |
| 5 手写 attention | 删 | 看懂 KV cache 和 batching 就够，不用写训练代码 |
| 6 LoRA | 删 | 同上，而且原来就排在最先砍的位置 |
| 7 Inference serving | 提前到第 2 周 | 后面每一周都要用它测出来的数字 |
| 8–10 Mock、deep dive、全流程 | 留 | 题目换成平台题 |

想同时投 LLM 应用岗，就看[上一版计划](https://github.com/LambdaNotFound/Code/blob/7b2f00b/notes/interview_prep/ai_engineer_prep_plan.md)的第 1、2 周：只补 eval 这两周，性价比最高。

**对新计划本身的反对意见**

- 笔记本上的 kind 集群不等于生产规模的 Kubernetes。面试时要直说，这一条只能靠工作经验补，见"工作里争取什么项目"。
- 第 3 到 7 周大多跑在假的 vLLM 上。它能证明"方案 A 比 B 好"和"没有丢请求"，不能证明真实延迟。第 2 周用真 GPU 的数字去校准它，就是为了缩小这个差距。
- 只有一张显卡，多卡推理和 prefill/decode 分离只能读，不能做。
- 平台岗比 LLM 应用岗少 [INFERRED]，对准一类岗位就要接受机会变少。
- 每周的"过关标准"是我定的门槛，不是行业标准。

## 10 周计划

**假设，改这里就行**

| 项 | 现在的值 |
|---|---|
| 每周时间 | 10 小时：4 次 1.5 小时，加 1 次 4 小时 |
| 总量 | 100 小时 |
| 开始 | 2027-01-04（周一），到 2027-03-14 结束 |
| 级别和岗位 | Senior；inference platform / AI infrastructure 的平台层 |
| 设备 | 一台能跑 Docker 的电脑，一张 16GB 显存的 NVIDIA 显卡 |

总量不变时，换一个每周时间 [COMPUTED]：

| 每周 | 周数 | 结束 |
|---|---|---|
| 6 小时 | 17 | 2027-05-02 |
| 8 小时 | 13 | 2027-04-04 |
| 15 小时 | 7 | 2027-02-21 |

**每周 10 小时怎么分**

| 内容 | 小时 | 做法 |
|---|---|---|
| 主线项目 | 5 | 当周的产出。读书算在里面，最多 1.5 小时 |
| Mock | 2 | 45 分钟限时，剩下的时间复盘，再重做最弱的一段 |
| Coding | 2 | 用 Python 从零写一道实用题，60 分钟；剩下的时间用 `spaced_repetition/` 复习 2 题 |
| Deep dive 和 BQ | 1 | 下面的追问清单，第 1 到 7 周每周写好 2 题并说出来 |

总时间没变。Coding 从 1 小时加到 2 小时，从主线里扣，因为要换成 Python，还要练并发。

### 主线：一个小型 inference platform

建一个新 repo，用 Go 写平台的部分。先在一张真显卡上测出数字，再用假的 vLLM 搭一个多 replica 的集群，一周加一层：发布、routing、operator、autoscaling、quota。

- **读什么**：[Inference infrastructure from zero](inference_infrastructure_guide.md)，下面叫"入门指南"。原理都在那里，这里只写什么时候读、做到什么程度。
- **假的 vLLM**：[llm-d-inference-sim](https://github.com/llm-d/llm-d-inference-sim)。不要 GPU，API 和 metrics 照着 vLLM 做，首 token 延迟、并发上限、启动时间都能设 [KNOWN]。

只用公开的模型和数据，不放任何公司的代码、数字或数据。

| 周 | 日期 | 主题 | Mock |
|---|---|---|---|
| 1 | 01/04–01/10 | 推理基础，Kubernetes 起步 | Distributed rate limiter，记下起点 |
| 2 | 01/11–01/17 | 真显卡上压测 vLLM | LLM 推理 API：batching、排队、GPU 利用率 |
| 3 | 01/18–01/24 | 在 Kubernetes 上发布不丢请求 | Metrics monitoring |
| 4 | 01/25–01/31 | 看 cache 的 routing | 多 region 的 LLM 请求 routing |
| 5 | 02/01–02/07 | 写一个 Kubernetes operator | 模型发布平台：上线、灰度、回滚 |
| 6 | 02/08–02/14 | Autoscaling 和冷启动 | GPU job scheduler |
| 7 | 02/15–02/21 | Quota、公平、计费 | 多租户 LLM gateway |
| 8 | 02/22–02/28 | Mock 周 | 三场：完整的 inference 平台、一道经典 backend 题、重做最弱的一场 |
| 9 | 03/01–03/07 | Deep dive 定稿 | 找真人听 15 分钟版本并追问 |
| 10 | 03/08–03/14 | 全流程模拟 | 五轮都算 |

### 每周的产出和过关标准

**第 1 周：推理基础，Kubernetes 起步**
- 产出：入门指南的 [Lab 1](inference_infrastructure_guide.md#lab-1-calculate-by-hand-no-gpu) 和 [Lab 2](inference_infrastructure_guide.md#lab-2-change-the-toy-router-go-no-gpu)。用 kind 起一个集群，放 3 个假 vLLM，前面一个 Service。
- 过关：两个 lab 都过。能在 5 分钟内找出一个起不来的 pod 为什么起不来。能说清 Deployment、ReplicaSet、Pod、Service 各管什么。
- 读：入门指南 Part 1 到 6；Kubernetes 官方的 Basics 教程。

**第 2 周：真显卡上压测 vLLM**
- 产出：入门指南的 [Lab 3](inference_infrastructure_guide.md#lab-3-load-test-a-real-engine-one-nvidia-gpu-16-gb)，包括先写下猜测。再把测到的数字填进假 vLLM 的延迟参数，后面几周都用这份配置。
- 过关：Lab 3 过。并发 1 和 32 时，假 vLLM 的 token 间隔和真机差 20% 以内；差得更多的指标写下来，后面不拿它下结论。
- 读：入门指南 Part 5；Inference Engineering 第 7.2 节。

**第 3 周：在 Kubernetes 上发布不丢请求**
- 产出：给假 vLLM 配 startup 和 readiness probe、preStop、优雅退出，用 2 分钟的假启动时间模拟加载模型。Prometheus 收排队数、KV cache 使用率、p99 TTFT。
- 过关：边压测边滚动更新，流式请求 0 失败。故意去掉 readiness probe，能拿出失败数做对比。
- 读：Kubernetes 文档讲 probe 和 pod 终止的两页。

**第 4 周：看 cache 的 routing**
- 产出：入门指南的 [Lab 4](inference_infrastructure_guide.md#lab-4-run-a-real-router-on-a-laptop-no-gpu)，打开 KV cache 模拟，给 llm-d Router 写一个自己的 scorer。负载用几十个客户，各有自己的长 prefix，其中一个占一半流量。
- 过关：同一份负载，和关掉 prefix 打分的版本比 cache 命中率和 p99 TTFT，能解释差距从哪来。大客户不会把一个 replica 压垮，而别的 replica 闲着。
- 读：入门指南 Part 6；"KV-cache wins you can see"。

**第 5 周：写一个 Kubernetes operator**
- 产出：用 Kubebuilder 写一个 `ModelDeployment`：填模型名和 replica 数，controller 负责建 Deployment 和 Service，把是否 ready 写回 status。
- 过关：手动删掉 Deployment，它会自己补回来。发一个永远起不来的版本，旧版本继续服务，status 写出原因。同一个对象 reconcile 两次，结果不变。测试进 CI。
- 读：Kubebuilder 的 Quick Start 和 Getting Started。

**第 6 周：Autoscaling 和冷启动**
- 产出：KEDA 按 `vllm:num_requests_waiting` 扩缩容。流量在 20 秒内涨到 10 倍，画出排队数、replica 数、p99 TTFT 三条线。
- 过关：先手算要留多少空闲容量才能撑过冷启动，再用实验检查，差得多要说出原因。缩容时 0 个流式请求被切断。能说清为什么不按 GPU 利用率扩容。
- 读：入门指南 Part 7；KEDA 的 Prometheus scaler。

**第 7 周：Quota、公平、计费**
- 产出：用 Go 写一个放在 router 前面的 gateway：按 token 限流，请求来时先预扣、结束后结算；每个租户一个队列；每个请求记一条用量。
- 过关：租户 A 发 10 倍额度的流量，租户 B 的 p99 TTFT 变化在 10% 以内。压测中途杀掉一个 gateway，没有一个请求记两次账，漏记的能列出来。
- 读：入门指南 Part 8。

**第 8 周：Mock 周**
- 产出：主线停一周，做三场完整 mock，每场写一页复盘。
- 过关：至少两场达到 senior。inference 平台那场，能从一张卡的吞吐手算到要多少张卡。
- 读：只看前几周的 mock 记录。

**第 9 周：Deep dive 定稿**
- 产出：3 分钟和 15 分钟两个版本，加上主线 repo 的 README。
- 过关：架构图只有一张；下面 14 个追问每个 90 秒内答完；每个数字都说得出来源，是真机还是模拟。
- 读：`notes/project_rules/behavioral_question_v1.md`。

**第 10 周：全流程模拟**
- 产出：一周五轮：两轮 Python coding、inference 平台 SD、经典 SD、deep dive 加 BQ。
- 过关：没有一轮低于 senior；列出还要补的前 3 项。
- 读：有具体公司后再看它的面经。

### Mock 怎么做

- 在 [system-design](https://github.com/LambdaNotFound/system-design) repo 里跑 `claude --agent system-design-coach`。多租户 LLM gateway 那场用 `agentic-system-design-coach`，它的题目列表里有。
- Rate limiter 和 metrics monitoring 有 Hello Interview 的文章可以对照。其余的平台题没有标准答案，让 coach 按 senior 的要求打分，再拿入门指南的 [Part 11](inference_infrastructure_guide.md#11-check-yourself) 检查漏了什么。
- [ChatGPT 设计](https://github.com/LambdaNotFound/system-design/blob/main/design_docs/chatgpt/rfc.md)把 model server 当成给定的。inference 平台那场要讲它里面：batching、KV cache、autoscaling。
- 题目的答案先别看，也别先跑 `/new-design`，否则 mock 分数没有意义。

### Coding：项目用 Go，面试用 Python

- **面试用 Python**：上面 5 个写了语言的岗位都收 Python，只有 3 个收 Go。有的公司 coding 轮指定用 Python。只练 Go 会自己关掉一部分岗位。
- **项目用 Go**：llm-d Router 和 Kubernetes operator 都是 Go 的生态，这也是我最熟的语言。Python 在压测脚本和画图里顺便练。
- **Rust 不学**：10 周里学不到能面试的程度，换来的岗位也少 [INFERRED]。
- 约面试时先问能用什么语言。能用 Go 就用 Go。

**冷测**：第 1 周用 Python 做 2 道没见过的 medium，每道 35 分钟。有一道没过，coding 再加 1 小时，从主线里扣。

**每周一道实用题**，从零写，不开 AI，写完要能讲并发安全和怎么测：

| 周 | 题 |
|---|---|
| 1 | 线程安全的 token bucket |
| 2 | Micro-batcher：攒够 N 个或等够 T 毫秒就发一批 |
| 3 | 带超时、重试、并发上限的 HTTP client |
| 4 | LRU cache 加 TTL，再支持并发 |
| 5 | 分批重启 1,000 台机器，同时最多 K 台，失败要停 |
| 6 | 任务调度器：优先级、取消、优雅退出 |
| 7 | 多租户公平队列 |
| 8 | 转发流式回复的 proxy，客户端断开要能取消上游 |

AI coding 轮：有公司明说要考，再用 `ai_coding_practice/` 练。有的公司在现场面试里完全禁止用 AI，所以平时按不用 AI 练。

### 环境

- kind 集群加 Prometheus、KEDA 和几个假 vLLM，给 Docker 留 8GB 内存 [INFERRED]。压真机时把集群关掉。
- 第 2 周要一张 NVIDIA 显卡，WSL2、驱动和 Python 版本的坑写在入门指南的 Lab 3。没有显卡就租一台，按小时算。
- 假 vLLM 的 KV cache 模拟要多跑一个 tokenizer 服务 [KNOWN]。先用 llm-d Router 自带的 `KV_CACHE_ENABLED=true VLLM_REPLICA_COUNT_D=3 make env-dev-kind`，别自己拼。

### Deep dive 追问清单

1 到 6 题讲线上的高流量 backend 服务，7 到 12 题讲主线项目，13 题讲做过的 LLM 项目。最后一列是用哪一周的实验来补证据。

| # | 面试官会问 | 好答案要有 | 哪周补 |
|---|---|---|---|
| 1 | 流量翻倍，先坏的是哪里？ | 瓶颈在哪、还剩多少余量、怎么测出来的 | 6 |
| 2 | p99 是怎么压下来的？ | 按阶段拆开的延迟，改之前和之后的数字 | 2 |
| 3 | 缓存命中率突然掉了会怎样？ | 后端会多多少流量、怎么挡，和 prefix cache 的异同 | 4 |
| 4 | 下游变慢但没有挂，怎么办？ | 超时、重试预算、熔断、主动丢请求 | 7 |
| 5 | 怎么发布才不丢请求？ | 灰度、排空连接、回滚条件 | 3、5 |
| 6 | 一个大客户占满了容量呢？ | 限额、公平排队、隔离，和各自的代价 | 7 |
| 7 | 为什么 round robin 不行？ | KV cache 在 replica 上，请求大小差很多 | 1、4 |
| 8 | 这张卡能服务多少人？ | 先手算，再实测，说出差在哪 | 2 |
| 9 | GPU 利用率 100%，要加机器吗？ | 看排队数、KV cache 和 p99 TTFT，不看利用率 | 2、6 |
| 10 | 流式回复到一半，replica 挂了呢？ | 已经发出去的 token 怎么办、能不能重试、怎么计费 | 3、7 |
| 11 | 不知道会输出多长，怎么限流和计费？ | 预扣再结算，宕机时宁可少收还是多收 | 7 |
| 12 | 你的平台跑在模拟器上，哪些结论不算数？ | 哪些在真机上验证过，哪些没有 | 2 |
| 13 | LLM 服务挂了，或者供应商换了模型版本呢？ | 超时、降级、固定版本、定时重跑一份固定的测试集 | 已会，讲清楚就行 |
| 14 | 重来一次先改什么？ | 一个具体的遗憾，和现在补上的实验 | 1–7 |

### 掉队时怎么办

按这个顺序砍。Mock、第 2 周的真机数字和第 4 周的 routing 永远不砍：

1. 第 5 周的 operator，改成只读懂 Kubebuilder 的例子，能讲 reconcile
2. 第 7 周的计费，只留限流和公平
3. 第 6 周的手算，只留实验

第 4 周结束时检查一次：如果 mock 还达不到 senior，第 5 周改成 mock 周。

**有余力再做**：给 llm-d 提一个小 PR。先从 `good first issue` 里挑没人认领的，在 issue 里评论 `/assign`。能不能合并不由我定，所以不算过关标准。

### 工作里争取什么项目

笔记本上补不了的，只能在工作里攒。按对平台岗的价值排：

1. **负责一个低延迟、高流量的服务**：SLO、容量规划、压测、值班都归自己。重点是 p99，不是平均值。
2. **流量治理**：限流、配额、主动丢请求、load balancing、跨 region 切换。inference 平台每天处理的就是这些。
3. **Kubernetes**：从管好自己服务的发布、probe 和扩缩容开始，再争取写一个 controller 或 operator。只改 YAML 不算。
4. **模型上线**：哪怕是很小的自部署模型，只要部署、监控、成本归自己就算。只调外部 API 不算。
5. **机器成本**：利用率、闲置容量、每个请求花多少钱。有 GPU 最好，没有也能讲。

每个项目留三样东西：改之前和之后的数字、一份写了取舍的设计文档、一次真实事故的复盘。对外贡献开源之前，先问清楚相关规定。

### 资源

2027-01-01 核对过，都能查到。推理原理的阅读清单在入门指南的 [Part 12](inference_infrastructure_guide.md#12-reading-list-in-order)，这里不重复。

| 资源 | 用在 | 说明 |
|---|---|---|
| [Kubernetes Basics](https://kubernetes.io/docs/tutorials/kubernetes-basics/) | 1 | 官方教程 |
| [存活、就绪和启动探针](https://kubernetes.io/zh-cn/docs/concepts/configuration/liveness-readiness-startup-probes/)、[Termination of Pods](https://kubernetes.io/docs/concepts/workloads/pods/pod-termination/) | 3 | 官方文档，第一页有中文 |
| [llm-d-inference-sim](https://github.com/llm-d/llm-d-inference-sim) | 1、3–7 | 先看 `docs/latency-simulation.md`；`startup-duration` 模拟加载时间 |
| [llm-d Router](https://github.com/llm-d/llm-d-router) | 4 | 看 `DEVELOPMENT.md`；scorer 在 `pkg/epp/framework/plugins/scheduling/scorer/` |
| [Kubebuilder Quick Start](https://book.kubebuilder.io/quick-start) | 5 | 能在 kind 上跑 |
| [KEDA Prometheus scaler](https://keda.sh/docs/2.21/scalers/prometheus/)、[vLLM 的 KEDA 例子](https://docs.vllm.ai/projects/production-stack/en/latest/use_cases/autoscaling-keda.html) | 6 | 例子要 2 张 GPU，换成假 vLLM 就不用 |
| [Distributed Rate Limiter](https://www.hellointerview.com/learn/system-design/problem-breakdowns/distributed-rate-limiter)、[Metrics Monitoring](https://www.hellointerview.com/learn/system-design/problem-breakdowns/metrics-monitoring) | mock | Hello Interview，付费 |

《AI Engineering》第 9 章讲 inference optimization，可以当第二本参考，不用从头读到尾。

### 进度追踪

用 SankeyMATIC（<https://sankeymatic.com/build>）画自己的漏斗，格式是一行一条流：`Applied [14] HR Round`，节点颜色写 `:HR Round #3b6fd8`。

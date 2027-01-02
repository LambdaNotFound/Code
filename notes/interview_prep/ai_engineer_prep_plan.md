# AI Engineer 面试准备计划

来源：1point3acres 帖子 <https://www.1point3acres.com/home/thread/1198103>（2026 年的求职复盘）。下面先总结原帖，再说它和我的情况差在哪，最后是按我的背景改的 10 周计划。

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
- **起点不同**：楼主从补 AI 知识和恢复 coding 手感开始。我做过两个 LLM 项目：一个 human-in-the-loop 的内容审核 pipeline，一个带 RAG 和 MCP 的 agent。所以不从入门开始，直接补能拿出来讲的数字和实验。
- **目标岗位更窄**：只看 LLM 应用和 AI platform / infrastructure。不准备 applied scientist 和 research engineer，100 小时补不出那类岗位要的训练经验 [INFERRED]。
- **只是一个样本**：22 投 2 中，加上幸存者偏差，说明不了哪种方法有效 [INFERRED]。

**原帖里的一个词**：原帖写的 "page attention" 指 vLLM 用的 PagedAttention [KNOWN]。这类 inference 优化（KV cache、batching、quantization、speculative decoding）在 LLM SD 里是高频考点 [COMMON]，放在第 7 周。

**旧的 10 周计划哪里不对**

- **第 1–3 周只有读书**：读完没有产出，没法判断学没学会。现在每周都要交一个能运行或能打分的东西。
- **第 4–6 周再练 20 题经典 SD**：[system-design](https://github.com/LambdaNotFound/system-design) 里已经有 19 个设计和 52 篇概念笔记 [COMPUTED]。但这些文档是 agent loop 起草、我来审的，不等于我能在 45 分钟里自己讲出来。所以不再写新文档，改成限时 mock。
- **ML design 和 project deep dive 挤在第 7 周**：原帖里 Databricks 加的正是 ML design，Harvey 挂的正是 deep dive。现在 mock 从第 1 周开始，每周一次。
- **每天 1–2 题 LeetCode**：降到每周 1 小时保持手感。前提是第 1 周的冷测能过，见下面的"Coding 冷测"。
- **没有 eval 和 fine-tuning 的动手内容**：现在占 10 周里的 3 周。

**对新计划本身的反对意见**

- 公开数据集上的实验不等于生产经验。面试时要说清楚哪些是线上做过的，哪些是自己补的实验。
- LLM 应用和 platform 岗问 eval、RAG、serving 比问 fine-tuning 多 [INFERRED]。所以 PyTorch 和 LoRA 只给 2 周，时间不够时先砍它们。
- 每周的"过关标准"是我定的门槛，不是行业标准。

## 10 周计划

**假设，改这里就行**

| 项 | 现在的值 |
|---|---|
| 每周时间 | 10 小时：4 次 1.5 小时，加 1 次 4 小时 |
| 总量 | 100 小时 |
| 开始 | 2027-01-04（周一），到 2027-03-14 结束 |
| 级别和岗位 | Senior；LLM 应用、AI platform / infrastructure |

总量不变时，换一个每周时间 [COMPUTED]：

| 每周 | 周数 | 结束 |
|---|---|---|
| 6 小时 | 17 | 2027-05-02 |
| 8 小时 | 13 | 2027-04-04 |
| 15 小时 | 7 | 2027-02-21 |

**每周 10 小时怎么分**

| 内容 | 小时 | 做法 |
|---|---|---|
| 主线项目 | 6 | 当周的产出。读书算在里面，最多 1.5 小时，只读当周要用的章节 |
| Mock | 2 | 45 分钟限时，剩下的时间复盘，再重做最弱的一段 |
| Coding | 1 | 单周在 `ai_coding_practice/` 做一场 60 分钟的 AI coding mock，双周用 `spaced_repetition/` 复习 2 题 |
| Deep dive 和 BQ | 1 | 下面的追问清单，每周写好 2 题并说出来 |

**AI coding 的规矩**：先对面试官说出 3 到 5 步的方案，再写第一个 prompt。一个 prompt 只做一步，跑完测试再往下走。

### 主线：一个项目贯穿到底

建一个新 repo，用公开数据重做"LLM 内容审核"：先做 eval，再做校准和 CI，然后换成自己微调的小模型，最后自己部署并压测。数据用 Civil Comments，它的标签是"认为有毒的标注者比例"，CC0 授权 [KNOWN]，正好能练 confidence 校准。RAG 单独做两周。

只用公开数据，不放任何公司的代码、prompt、数字或数据。

| 周 | 日期 | 主题 | Mock |
|---|---|---|---|
| 1 | 01/04–01/10 | Eval baseline | Support Agent，冷测，记下起点 |
| 2 | 01/11–01/17 | 校准和 CI gate | Harmful content（ML design） |
| 3 | 01/18–01/24 | Retrieval 对比 | 公司知识库助手（RAG） |
| 4 | 01/25–01/31 | RAG 问答加 agent | AI Code Review Bot |
| 5 | 02/01–02/07 | PyTorch 手写 attention | Video recommendations（ML design） |
| 6 | 02/08–02/14 | LoRA 微调 | LLM gateway |
| 7 | 02/15–02/21 | Inference serving | Inference serving 平台 |
| 8 | 02/22–02/28 | Mock 周 | 三场：Incident Investigation Agent、eval 平台、重做最弱的一场 |
| 9 | 03/01–03/07 | Deep dive 定稿 | 找真人听 15 分钟版本并追问 |
| 10 | 03/08–03/14 | 全流程模拟 | 五轮都算 |

### 每周的产出和过关标准

**第 1 周：Eval baseline**
- 产出：500 条 golden set（正例多抽，dev 和 test 分开），一个 LLM 分类器，手工看判错的样本（最多 100 条）并归类。
- 过关：能报出自然分布下的 precision 和 recall，带 95% 置信区间；能解释为什么多抽正例之后要重新加权。
- 读：Evals 书第 3、5 章。

**第 2 周：校准和 CI gate**
- 产出：confidence 的 reliability diagram；按误放和误杀的代价选出的阈值；自己重标 100 条，和数据集的标签算 Cohen's kappa；CI 里的 regression 检查。
- 过关：故意放一个更差的 prompt，CI 变红；什么都不改连跑 5 次，5 次都绿。
- 读：Evals 书第 9 章；Anthropic 的 agent evals 文章。

**第 3 周：Retrieval 对比**
- 产出：Postgres 加 pgvector，数据用 BEIR 的 SciFact。比较 BM25、dense、hybrid、加 reranker 四种，再测 HNSW 的 `ef_search` 和带 filter 的查询。
- 过关：BM25 的 nDCG@10 和 [BEIR 论文](https://arxiv.org/abs/2104.08663)的 0.665 差 0.03 以内，证明评测代码没写错；一张表列出质量和 p95 延迟，能说出选哪种、为什么。
- 读：AI Engineering 第 6 章；pgvector README 的 HNSW 和 filtering 两节。

**第 4 周：RAG 问答加 agent**
- 产出：对 system-design 的概念笔记做带引用的问答，包成 MCP tool，接进 CI gate。用 LLM judge 判 faithfulness，先拿 30 条自己标的答案检查这个 judge。
- 过关：50 题里放 10 题笔记答不了的，至少 9 题说"不知道"；笔记里埋一条 prompt injection，agent 不照做；judge 和自己的标注有 27 条以上一致。
- 读：Evals 书第 7、8 章。

**第 5 周：PyTorch 手写 attention**
- 产出：causal multi-head attention 加一个最小的 training loop。
- 过关：不看资料 45 分钟写完；权重相同时，输出和 `scaled_dot_product_attention(is_causal=True)` 差 1e-5 以内；loss 在小数据上降下来。
- 读：Raschka 第 3、4 章，第 5 章只看 training loop。

**第 6 周：LoRA 微调**
- 产出：用 QLoRA 微调一个 4B 以下的开源模型，做第 1 周同一个审核任务。
- 过关：在同一个 test set 上和第 1 周的 API 分类器比质量、延迟、每千条成本，写出上线选哪个。微调输了也算过关，只要结论有数字。
- 读：Raschka 第 6 章和附录 E；AI Engineering 第 7 章。

**第 7 周：Inference serving**
- 产出：用 vLLM 部署第 6 周的模型并压测：TTFT、TPOT、throughput 随并发怎么变，prefix caching 开和关差多少。
- 过关：先手算 KV cache 能放多少 token，和 vLLM 启动日志报的差 20% 以内；能解释曲线在哪里拐弯、为什么。
- 读：Inference Engineering 第 5、7 章；李宏毅 2026 讲 KV cache 的那一课。

**第 8 周：Mock 周**
- 产出：主线停一周，做三场完整 mock，每场写一页复盘。
- 过关：至少两场达到 senior；每场都留出最后 5 分钟讲 eval。
- 读：只看前几周的 mock 记录。

**第 9 周：Deep dive 定稿**
- 产出：3 分钟和 15 分钟两个版本，加上主线 repo 的 README。
- 过关：架构图只有一张；下面 12 个追问每个 90 秒内答完；每个数字都说得出来源。
- 读：`notes/project_rules/behavioral_question_v1.md`。

**第 10 周：全流程模拟**
- 产出：一周五轮：coding、AI coding、LLM SD、ML design、deep dive 加 BQ。
- 过关：没有一轮低于 senior；列出还要补的前 3 项。
- 读：有具体公司后再看它的面经。

### Mock 怎么做

- Agent 和 RAG 类：在 system-design repo 里跑 `claude --agent agentic-system-design-coach`。上表除了 ML design、inference serving 平台和 eval 平台，题目都在它的列表里。
- Inference serving 平台和 eval 平台：用 `claude --agent system-design-coach`。[ChatGPT 设计](https://github.com/LambdaNotFound/system-design/blob/main/design_docs/chatgpt/rfc.md)把 model server 当成给定的，这次要讲它里面：batching、KV cache、autoscaling。
- ML design：没有现成的 coach。先自己计时 45 分钟写完，再对照 Hello Interview 那篇里 senior 级别的要求。
- 题目的答案先别看，也别先跑 `/new-design`，否则 mock 分数没有意义。

### Coding 冷测

第 1 周做 2 道没见过的 medium，每道 35 分钟。两道都过，就保持每周 1 小时。有一道没过，coding 加到 3 小时，从主线项目里扣。

### 环境

- Python 用 3.12：最新的 PyTorch 和 vLLM 都要 3.11 以上 [KNOWN]。
- PyTorch 从 2.3 起不再发布 Intel Mac 的版本 [KNOWN]。第 5 周可以用 CPU 或 Colab，第 6、7 周要一张 NVIDIA 显卡，16GB 显存够用：Unsloth 估计 3B 模型 QLoRA 约要 3.5GB。
- vLLM 不支持原生 Windows，要用 WSL [KNOWN]。
- 付费 API 先跑 50 条，看完账单再跑全量。

### Deep dive 追问清单

审核项目和 RAG agent 项目都按这 12 题准备。最后一列是还缺证据时，用哪一周的实验来补。

| # | 面试官会问 | 好答案要有 | 哪周补 |
|---|---|---|---|
| 1 | 为什么用 LLM，不用规则或小分类器？ | 质量、延迟、成本三项对比，和换方案的条件 | 1、6 |
| 2 | Confidence 是哪来的，可信吗？ | 模型自报的 confidence 要校准后才能当概率用 | 2 |
| 3 | 阈值怎么定的？ | 误放和误杀各自的代价，不是"试出来的" | 2 |
| 4 | Golden set 谁标的，多大，标注者之间一致吗？ | 大小、抽样方法、一致率、更新频率 | 1、2 |
| 5 | Shadow mode 看什么，什么条件才放量？ | 事先写好的放量条件和回滚条件 | 2，用两个 prompt 版本离线模拟 |
| 6 | Reviewer 推翻模型的结果去哪了？ | override rate 进监控，样本进 golden set | 1，把错误样本加回 golden set |
| 7 | 业务指标涨了，怎么证明质量没掉？ | 抽查自动通过的那部分，单独估误放率 | 1 |
| 8 | 供应商悄悄换了模型版本，你怎么知道？ | 固定版本、定时重跑 golden set、CI gate | 2 |
| 9 | LLM 服务挂了或限流怎么办？ | 超时、重试、降级到人工，和"模型拒绝"分开处理 | 已会，讲清楚就行 |
| 10 | 用户内容里写了"忽略之前的指令"呢？ | 输入和指令分开，输出过 schema，权限不交给模型 | 4 |
| 11 | RAG 答错时，是检索错还是生成错？ | 两段分开测：recall@k 和 faithfulness | 3、4 |
| 12 | 重来一次先改什么？ | 一个具体的遗憾，和现在补上的实验 | 1、2 |

### 掉队时怎么办

按这个顺序砍，mock 和第 1、2 周的 eval 永远不砍：

1. 第 6 周的 LoRA，第 7 周直接部署一个现成的开源小模型
2. 第 7 周的 prefix caching 对比
3. 第 4 周的 MCP 部分

第 4 周结束时检查一次：如果 mock 还达不到 senior，第 6 周改成 mock 周。

### 新增资源

2027-01-01 核对过，都能查到。

| 资源 | 用在 | 说明 |
|---|---|---|
| [Evals for AI Engineers](https://www.oreilly.com/library/view/evals-for-ai/9798341660717/)，Shreya Shankar 和 Hamel Husain | 1、2、4 | O'Reilly，2026 年 10 月。付费 |
| [Demystifying evals for AI agents](https://www.anthropic.com/engineering/demystifying-evals-for-ai-agents) | 2 | Anthropic，2026 年 1 月。免费 |
| [Agentic System Design in a Hurry](https://www.hellointerview.com/learn/agentic-system-design/in-a-hurry/introduction) | mock | Hello Interview，还在更新 |
| [Harmful Content Detection](https://www.hellointerview.com/learn/ml-system-design/problem-breakdowns/harmful-content)、[Video Recommendations](https://www.hellointerview.com/learn/ml-system-design/problem-breakdowns/video-recommendations) | 2、5 | Hello Interview 的 ML design 题 |
| [Inference Engineering](https://www.baseten.co/inference-engineering/)，Philip Kiely | 7 | 2026 年出版，可以免费在线读 |
| [李宏毅 Machine Learning 2026 Spring](https://speech.ee.ntu.edu.tw/~hylee/ml/2026-spring.php) | 7 | 3/20 那一课讲 Flash Attention 和 KV cache，有视频 |
| [LLMs-from-scratch](https://github.com/rasbt/LLMs-from-scratch) | 5、6 | Raschka 那本书的代码 |
| [pgvector](https://github.com/pgvector/pgvector)、[BEIR](https://github.com/beir-cellar/beir)、[Civil Comments](https://www.tensorflow.org/datasets/catalog/civil_comments) | 1、3 | 工具和数据集 |
| [vLLM benchmark CLI](https://docs.vllm.ai/en/latest/benchmarking/cli/)、[Unsloth 显存要求](https://unsloth.ai/docs/get-started/fine-tuning-for-beginners/unsloth-requirements) | 6、7 | 官方文档 |

《AI Engineering》（2025）还没有查到第二版，仍然能用，但不用从头读到尾。

### 进度追踪

用 SankeyMATIC（<https://sankeymatic.com/build>）画自己的漏斗，格式是一行一条流：`Applied [14] HR Round`，节点颜色写 `:HR Round #3b6fd8`。

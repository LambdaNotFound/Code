# AI Engineer 面试准备计划

来源：1point3acres 帖子 <https://www.1point3acres.com/home/thread/1198103>（2026 年的求职复盘）。下面先总结原帖，再列出它的不足，最后是根据原帖改出的 10 周计划。

标签含义沿用 `.claude/CLAUDE.md`：`[KNOWN]` 已知事实，`[INFERRED]` 推断，`[COMPUTED]` 计算得出，`[COMMON]` 业内常识。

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

- **岗位不一定对口**：楼主走的是"backend 加 AI"路线，不是 ML 或 research 岗 [INFERRED]。目标如果是 applied ML 或 research engineer，这份准备明显不够：没有 fine-tuning 或 eval 的实操，也没有 ML coding（比如手写 attention、training loop）。
- **最大的缺口正是他挂的地方**：ML design 和 LLM system design 的准备几乎没写，偏偏 Databricks 和 Datadog 两家都是卡在这里 [INFERRED]。这块要单独花时间。
- **只是一个样本**：2/22 的结果加上幸存者偏差，说明不了哪种方法有效 [INFERRED]。他自己也承认 Perplexity 是因为没认真准备才挂的。
- **PagedAttention**：原帖写成 "page attention"，指的是 vLLM 用的 PagedAttention [KNOWN]。这类 inference 优化（KV cache、batching、quantization、speculative decoding）在 LLM SD 里是高频考点 [COMMON]。

## 10 周计划

| 周 | 内容 |
|---|---|
| 1–3 | 读《AI Engineering》，重点 RAG、eval、inference。跟着 Raschka 的书写一遍 attention 和 GPT。每天 1–2 题 LeetCode，用 `spaced_repetition/` 安排复习。 |
| 4–6 | HelloInterview 的经典 SD 练 20 题。额外加 LLM SD：RAG 系统、LLM gateway 和限流、inference serving、agent 平台、eval pipeline。 |
| 7 | 练 ML design：推荐、搜索排序、内容审核。再准备 project deep dive，讲法要简洁，别过度设计（吸取 Harvey 的教训）。 |
| 8–10 | 刷目标公司的地里面经和 Hack2Hire 多 part 题。BQ 准备 6–8 个 STAR 故事，HR screen 也要认真准备。 |

### 进度追踪

用 SankeyMATIC（<https://sankeymatic.com/build>）画自己的漏斗，格式是一行一条流：`Applied [14] HR Round`，节点颜色写 `:HR Round #3b6fd8`。

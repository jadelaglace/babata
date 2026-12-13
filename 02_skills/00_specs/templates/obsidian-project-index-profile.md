# obsidian-project-index/v2

MBA 的首页脑图规范适用于 Babata 新建与重建的 Obsidian 项目首页。课程发布继续按所声明的专用 profile 走完整的课程门禁。


## 内容编辑

脑图是项目内容的压缩表达，索引链接列表只承担导航。每个可见要点写成一个短的事实或判断句，并表达主体、动作和结果。不要把“时间线”“能力”“问题”“咨询材料”“优势”“支持”等分类或目录标签当成摘要。

先判断读者看完图应理解什么，再沿一条适合该内容的关系组织分支。人生回溯优先表现经历之间的时间、转折和选择变化；课程可按课程概念和决策关系展开。不同项目不要强制共用一套主题标签。保留能改变结论的事实、冲突、限制与未决项，删去可以直接从正文标题得知的装饰信息。要点应能独立传达意义、合起来能重构主线，也能在正文定位核对。

生成计划里每条图面摘要必须配一条 `evidence` 原文摘录，仅用于机器验证，不显示在脑图。摘要写成自己的短句，不把原文摘录当成可见节点。摘要与原文不一致时先修订计划，不能以链接存在或字面片段匹配替代内容审核。每个要点只表达一个事实判断，并明确行动者或对象、动作或变化、结果。内容丰富的大项目优先分成 4—6 个关系主题，挑出约 10—15 条摘要；较小项目按实际规模收缩。优先合并背景相近的节点，长正文只保留能改变主线理解的经历。

## 研究依据

这些规则参考了概念图研究关于层级和“节点之间关系”的做法，以及多媒体学习研究减少无关内容的建议。Babata 首页保留右向脑图的呈现方式，同时要求文字传达回溯要点。Mermaid 连线用于阅读方向和主题分组，不能代替摘要文本中的事实与关系。

- Novak & Cañas, *The Theory Underlying Concept Maps and How to Construct and Use Them* (2008), [IHMC CmapTools](https://cmap.ihmc.us/docs/theory-of-concept-maps).
- Nesbit & Adesope, “Learning With Concept and Knowledge Maps: A Meta-Analysis” (2006), [Review of Educational Research, DOI 10.3102/00346543076003413](https://doi.org/10.3102/00346543076003413).
- Mayer & Moreno, “Nine Ways to Reduce Cognitive Load in Multimedia Learning” (2003), [Educational Psychologist, DOI 10.1207/S15326985EP3801_6](https://doi.org/10.1207/S15326985EP3801_6).
- Mayer, *Multimedia Learning* (2009), Cambridge University Press, [DOI 10.1017/CBO9780511811678](https://doi.org/10.1017/CBO9780511811678).

## 输入

- 项目内已物化的 Markdown 正文，项目首页由本 profile 生成。
- UTF-8 JSON 计划。项目标题使用 `title`，`branches` 写真实的内容关系，`sources` 声明完整原文笔记清单。
- 每个 branch 包含一个能表达内容关系的 `title` 和若干 `points`。每个 point 含可见 `summary`、来源文件名 `source` 和隐藏校验用的一个或多个 `evidence` 原文摘录。
- 摘要不超过 56 字，证据至少 4 字并逐字来自对应正文。正文每篇只列一次，在图的独立“阅读原文”分支链接。工具校验完整范围、简洁度、唯一性和正文依据，Skill 负责摘要准确性与主线质量。
- 计划可用 `intro` 保留首页的简短导读。当前工具的输入范围是项目根目录的 Markdown 正文。项目已有目录结构时，在交给首页原子前由项目 materializer 准备对应的扁平笔记范围。

## 呈现与校验

单一左侧根向右生长，稳定主题色贯穿分支曲线。可见节点浓缩原文中关键的事件、因果、转折和结论；分类词、空泛主题和重复标题不作为节点。节点为透明文字，正文分叉使用圆点。首页内嵌原生 Mermaid 并保留文件形式的同一份 Mermaid，原生图是唯一默认展开的图。内容主题和原文入口分开呈现，摘要不按来源文件堆成一个长列表。PNG 从同一源渲染，白底，放到 `[!info]-` 折叠区，宽 760px。图的高宽比不超过 1.40，最小字号在该宽度至少 11px。SVG 校验要求响应式根和 Obsidian 实际处理的链接标签集合，含链接次序无关的一对一身份匹配。

Rust 以已验证的计划和逐笔记 SHA-256 计算构建标识，在 SQLite 事务内记录计划、输入清单和首页、Mermaid、PNG 的确切字节与哈希。重复构建先验证登记，再复用相同输入。恢复把已核实字节写入新的目录。项目发布前复核原地笔记哈希和渲染可读性，按所属项目的发布边界落盘。

Mermaid 渲染使用本地 Node 与 `@mermaid-js/mermaid-cli@11.12.0`，通过 `--mermaid-cli` 传入包内 `src/cli.js`。绘图进程收到生成的脑图文本。运行时生成物位于Git 外的 Babata 数据根 C2 区，与 Git 分离。

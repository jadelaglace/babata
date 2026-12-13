# obsidian-project-index/v3

MBA 的首页脑图规范适用于 Babata 新建与重建的 Obsidian 项目首页。课程发布继续按所声明的专用 profile 走完整的课程门禁。


## 内容编辑

脑图是项目内容的压缩表达，索引链接列表只承担导航。每个可见要点写成一个短的事实或判断句，并表达主体、动作和结果。不要把“时间线”“能力”“问题”“咨询材料”“优势”“支持”等分类或目录标签当成摘要。

先判断读者看完图应理解什么，再沿一条适合该内容的关系组织分支。人生回溯优先表现经历之间的时间、转折和选择变化；课程可按课程概念和决策关系展开。不同项目不要强制共用一套主题标签。保留能改变结论的事实、冲突、限制与未决项，删去可以直接从正文标题得知的装饰信息。要点应能独立传达意义、合起来能重构主线，也能在正文定位核对。先按委托建立内容覆盖表，再按问题的重要程度分配节点和版面。验收时只看图，应能复述正文的主要结论和行动。检查节点数量、文字量和视觉占位，压缩占位大而对结论贡献小的分支。资料篇幅长只说明可供取证的细节多。回溯类首页同时呈现必要转折、分析结论、近期做法和长期方向。咨询若是关键转折，提炼实际留下的做法，区分顾问意见、本人吸收的内容和仍待核实的判断。

生成计划里每条图面摘要必须配一条 `evidence` 原文摘录，仅用于机器验证，不显示在脑图。摘要写成自己的短句，不把原文摘录当成可见节点。摘要与原文不一致时先修订计划，不能以链接存在或字面片段匹配替代内容审核。主枝用来表达正文的主要结论，次枝只展开支撑这个结论的事实或做法。每个节点只讲一个意思，以客观、自然的短句写清必要的对象、变化和结果。回溯图使用客观叙述，避免把摘要写成第一人称代述。压缩导致句意跳跃时拆节点，保留读懂所需的时间、情境及关系。内容丰富的大项目优先分成 4—6 个关系主题，挑出约 10—18 条摘要；较小项目按实际规模收缩。优先合并背景相近的节点，长正文只保留能改变主线理解的经历。

## 研究依据

Novak 与 Cañas 在 IHMC 原文的 “Focus Question, Parking Lots and Expert Skeleton Maps” 一节说明，先确定具体要回答的问题，再挑有用的概念及关系。Babata 借用这条内容筛选原则。右向分组线表示阅读层级，事实、时间先后或因果关系由文字说明。下列多媒体学习资料用于延伸阅读，版面比例和字数上限由 Babata 实际渲染验收。

- MindMapping.com 的 “What is a Mind Map?” 说明中心议题、主分支和较次要的枝节如何形成层级。[Mind Mapping](https://www.mindmapping.com/mind-map)
- Novak & Cañas, *The Theory Underlying Concept Maps and How to Construct and Use Them* (2008), [IHMC CmapTools](https://cmap.ihmc.us/docs/theory-of-concept-maps).
- Nesbit & Adesope, “Learning With Concept and Knowledge Maps: A Meta-Analysis” (2006), [Review of Educational Research, DOI 10.3102/00346543076003413](https://doi.org/10.3102/00346543076003413).
- Mayer & Moreno, “Nine Ways to Reduce Cognitive Load in Multimedia Learning” (2003), [Educational Psychologist, DOI 10.1207/S15326985EP3801_6](https://doi.org/10.1207/S15326985EP3801_6).
- Mayer, *Multimedia Learning* (2009), Cambridge University Press, [DOI 10.1017/CBO9780511811678](https://doi.org/10.1017/CBO9780511811678).

## 输入

- 项目内已物化的 Markdown 正文，项目首页由本 profile 生成。
- UTF-8 JSON 计划。项目标题使用 `title`，`branches` 写真实的内容关系，`sources` 声明完整原文笔记清单。
- 每个 branch 包含一个能表达内容关系的 `title` 和若干 `points`。每个 point 含可见 `summary`、来源文件名 `source` 和隐藏校验用的一个或多个 `evidence` 原文摘录。
- 摘要不超过 56 字，证据至少 4 字并逐字来自对应正文。正文每篇在图下的“阅读原文”部分链接一次。工具校验完整范围、简洁度、唯一性和正文依据，Skill 负责摘要准确性与主线质量。
- 计划可用 `intro` 保留首页的简短导读。当前工具的输入范围是项目根目录的 Markdown 正文。项目已有目录结构时，在交给首页原子前由项目 materializer 准备对应的扁平笔记范围。

## 呈现与校验

单一左侧根向右生长，稳定主题色贯穿分支曲线。可见节点浓缩原文中关键的事件、因果、转折和结论；分类词、空泛主题和重复标题不作为节点。节点为透明文字。首页内嵌原生 Mermaid 并保留文件形式的同一份 Mermaid，原生图是唯一默认展开的图。文件名、目录与原文入口放在图外。PNG 从同一源渲染，白底，放到 `[!info]-` 折叠区，宽 760px。图的高宽比不超过 1.40，最小字号在该宽度至少 11px。SVG 校验响应式根并拒绝导航节点。既有 v2 登记仍可校验和恢复。

Rust 以已验证的计划和逐笔记 SHA-256 计算构建标识，在 SQLite 事务内记录计划、输入清单和首页、Mermaid、PNG 的确切字节与哈希。重复构建先验证登记，再复用相同输入。恢复把已核实字节写入新的目录。项目发布前复核原地笔记哈希和渲染可读性，按所属项目的发布边界落盘。

Mermaid 渲染使用本地 Node 与 `@mermaid-js/mermaid-cli@11.12.0`，通过 `--mermaid-cli` 传入包内 `src/cli.js`。绘图进程收到生成的脑图文本。运行时生成物位于Git 外的 Babata 数据根 C2 区，与 Git 分离。

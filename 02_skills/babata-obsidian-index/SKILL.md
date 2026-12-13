---
name: babata-obsidian-index
description: >-
  Build a readable, source-traceable Obsidian project index from materialized Markdown notes.
  Use for new or rebuilt Babata project homepages, including life reviews, collections and course vaults.
  Condense the material into factual or causal summaries, link to source notes, render the MBA-style
  right-growing Mermaid map, verify its PNG fallback, and restore or publish the verified output.
  Course-specific content, registration and publishing rules remain owned by each course profile.
---

# Babata Obsidian 项目首页

按仓库 `02_skills/00_specs/templates/obsidian-project-index-profile.md` 编制 Git 外计划。先确认项目现有 package、笔记范围和 live index。保留 Babata C2 的属性、导读、脑图、折叠 PNG 与分组导航；修订脑图时不另换首页结构。课程先按其专用 profile 判断内容、登记和发布条件。

1. 先保留首页属性、导读、内容脑图与分组阅读导航，导航按正文及配套材料分组；修改脑图不能删去首页框架。先列出用户要从图里读到的问题，再给每个问题分配篇幅。按内容关系组织分支，每个节点用客观自然的短句说清一件事，并附来源笔记与精确摘录。句意跳跃时拆节点，保留理解所需的情境。回溯历史只保留会改变解释或行动的转折。咨询写实际建议与用户吸收的做法，保留判断的不确定性。文件名和原文链接放在图下。
2. 用本地 Mermaid CLI 11.12.0 构建。可用 `npm install --prefix <工具目录> @mermaid-js/mermaid-cli@11.12.0`，将工具目录下包内的 `src/cli.js` 传给 Rust。示例命令使用 Babata 数据根配置。

    ```text
    babata --json outputs obsidian-index build --project <笔记目录> --plan <计划.json> --mermaid-cli <cli.js>
    babata --json outputs obsidian-index verify --id <构建标识> --project <笔记目录>
    babata --json outputs obsidian-index restore --id <构建标识> --destination <新的暂存目录>
    ```

    若本机尚未发布该能力，使用包含 `outputs.obsidian_index` 的已验证 Babata 构建。本地试用可在 `BABATA_DATA_HOME/04_runtime/tools/obsidian-index/` 找到 CLI 和 Mermaid 工具。用 `babata --json capabilities list` 核对实际构建。

3. 恢复到新暂存目录，对照登记哈希。把图缩到最终显示宽度，独立阅读，核对能否复述正文的主要结论和行动，以及各分支的节点数、文字量和视觉占位是否匹配重要性。复核来源、链接和可读性后一起发布首页、Mermaid 和 PNG，回读三件产物及输入哈希。记录实际构建、发布路径和验证结果。用户要求打开时使用登记的 live Obsidian URI。

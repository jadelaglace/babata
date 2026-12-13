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

按仓库 `02_skills/00_specs/templates/obsidian-project-index-profile.md` 编制 Git 外计划。先确认项目现有 package、笔记范围和 live index。课程先按其专用 profile 判断内容、登记和发布条件。

1. Read the project profile. Identify the story or decision a reader should understand. For a large project, build about 4–6 content branches around actual chronology, causes, choices or conclusions and choose about 10–15 factual short summaries with an actor, action and result. Use fewer when the project is smaller. Keep each point under 56 characters. Do not use labels such as “timeline”, “strengths” or “notes” in place of content. Merge background events when they lead to one outcome. Give every summary one or more exact body excerpts and its source note in the plan. Keep the source-note list separate from the content summaries.
2. 用本地 Mermaid CLI 11.12.0 构建。可用 `npm install --prefix <工具目录> @mermaid-js/mermaid-cli@11.12.0`，将工具目录下包内的 `src/cli.js` 传给 Rust。示例命令使用 Babata 数据根配置。

    ```text
    babata --json outputs obsidian-index build --project <笔记目录> --plan <计划.json> --mermaid-cli <cli.js>
    babata --json outputs obsidian-index verify --id <构建标识> --project <笔记目录>
    babata --json outputs obsidian-index restore --id <构建标识> --destination <新的暂存目录>
    ```

    若本机尚未发布该能力，使用包含 `outputs.obsidian_index` 的已验证 Babata 构建。本地试用可在 `BABATA_DATA_HOME/04_runtime/tools/obsidian-index/` 找到 CLI 和 Mermaid 工具。用 `babata --json capabilities list` 核对实际构建。

3. Rebuild to a new staging directory and compare every artifact hash. Review the PNG at its final 760px width. Confirm every visible map point carries a real event or conclusion, the branches express useful relationships, the source links resolve, and no claim is stronger than its source. Verify the input note hashes again. Publish the verified index and map assets under the project's existing rules. Record the build id, data root, live path, renderer version, source hashes and checks in a Git-external receipt. When the user asks to open Obsidian, use the registered live URI.

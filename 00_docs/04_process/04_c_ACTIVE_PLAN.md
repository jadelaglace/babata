# Babata 当前执行计划与进度控制

<!-- DOC-ID: DOC-ACTIVE-PLAN -->
<!-- DOC-AUTHORITY-BOUNDARY: active-plan-progress -->

本文只保存当前活动项、受限队列和恢复所需的临时结论。稳定生命周期由
[`DOC-PROCESS`](04_a_DEVELOPMENT_PROCESS.md) 定义；产品状态、完成证据和历史
分别由 `DOC-USAGE`、运行回执与 Git 历史拥有，不进入本恢复热路径。

## 1. 当前活动项（恢复时先读，最多一个）

<!-- CURRENT-ACTIVE: obsidian-index-253 -->

### obsidian-index-253

- 来源锚点：用户本轮指定 MBA 为 Babata Obsidian 默认要求。
- transition：new -> active
- transition evidence：https://github.com/jadelaglace/babata/issues/253
- 用户目标：把默认项目首页固化到 Docs、原子 Skill 和 Rust/SQLite。
- 当前状态：Docs、Rust/SQLite、输出原子 Skill、个人首页和本地全量工程检查均通过。
- 声明终端：工程检查、PR 和个人项目首页更新。
- 受保护边界：私有数据留在 Git 外，遵守原课程登记和发布条件。
- 下一步：复核回执与变更范围，提交并验证草稿 PR，回写终态。
- 恢复入口：本工作树的 #253 分支与 Git 外 run receipts。

## 2. 下次开工队列（禁止恢复时自动执行）

### #235 复杂发丝真正 alpha matting 后端：queued / requires-explicit-resume

- 用户原话（2026-11-15）：“先收尾，发丝的记一下，不急”。不由 Issue OPEN、空 Goal 或本条触发。
- 缺口：R04 冻结门槛为全图 MAE≤0.05 且发丝边缘带 MAE≤0.25；rembg 是分割模型，Round-1 带误差 0.436，
  加 `refine` 后新变体 0.343。需要可本地运行的 matting 模型（核许可、权重 hash、CPU 可行性），新 seed 复验。
- 证据：`D:/BabataEvidence/render-vision-235/REPORT.md` 第 3、5 节。

项目首页原子不启动外部来源或云端输出；通用记录到 Obsidian 的发布能力保持未启用。

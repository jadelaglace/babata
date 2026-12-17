# Skills

```text
02_skills/
├── 00_specs/                 # 可复用能力与输出合同；不声明 runtime 状态
├── babata-requirement/       # 用户意图、需求、验收、权威与交付证据
├── babata-architecture/      # 系统边界、数据权属、接口、质量与恢复合同
├── babata-collect/           # 唯一收集入口：显式范围 -> C0
├── babata-clean/             # 清洗入口：C0 -> 可追溯 C1/C1B
├── babata-research/          # 独立网络搜索与调研，不自动登记 C0
├── babata-render/            # 画面制作：PNG 输出与静态素材加工，不研究／不改写内容
├── babata-vision/            # 视觉：识别、比较、质量检查与诊断证据，不改素材
├── babata-wbs/               # 个人 WBS 规则与汇总模板；内部可替换任务源适配
├── babata-git/               # 仓库交付操作与只读预检，不拥有项目政策
└── babata-ops/               # 开发机／服务器运行维护与脱敏探针
```

## 规则

1. `00_specs` 定义可复用合同，不复制产品需求、当前 capability、批次或完成状态。
2. Skill / Agent / 浏览器 / 脚本不是数据权威；Babata 正式身份、版本和状态只由 core 写入。
   外部主权 WBS 任务由用户授权的任务源 native writer 写入，不复制本地任务主库。
3. `babata-collect` 是唯一用户可见收集 Skill；来源差异留在内部 recipe，不创建一来源一个 Skill。
4. `babata-collect` 在 C0 提交和回读后结束，不触发 C1；`babata-clean` 只从真实 C0 开始。
5. OCR、转写、摘要、标签和结构化结果都是可追溯派生物，不覆盖原件，也不进入 Git。
6. runtime capability 以 `babata --json capabilities list` 为准；当前使用结果只查 `DOC-USAGE`。
7. 搜索调研与 PNG 可各自使用；调研汇报只是两者的组合，非第三套知识／状态权威。
   `research.mjs` 只记录宿主实际观察；正式 PNG 通过原 outputs 服务接纳。依赖与调用见各自 reference。
8. 制作（render）与检查（vision）分开：修改透明内容归 render，测量／检查透明属性归 vision；
   两者共用 `image_ops.py`／`vision_backend.py`，结果写 Git 外 run 目录，不写正式库，不新增第三个视觉入口。
9. `babata-wbs` 是单一 WBS 入口，拥有平台无关规则／模板及内部可替换任务源适配；已有数据可离线
   汇总，实时操作才按本机私有配置加载当前飞书实现。选源、身份、完整性、最小写入和回读遵守内部
   窄契约，不再依赖独立 feishu-wbs；私有配置／快照不进仓库，不自动迁移、双写或回退旧源。
10. `babata-git`／`babata-ops` 分别拥有交付操作与运行维护，不吸收四件套或互相合并。新包
    `scripts/` 是规范源；目录单独拷出可用，不找 Babata 仓库或其他 Skill。依赖按 PATH／工具原生
    配置及标准默认目录发现，不新增私有环境变量；临时产物、秘密和运行证据不进 Git。
11. `babata-requirement` 是可复用的产品需求与验收入口；它不拥有架构、UI/UX、代码实现或
    runtime 状态。其六模块边界与按需专业路由是独立合同，不强制每个任务串行经过其他 Skill。

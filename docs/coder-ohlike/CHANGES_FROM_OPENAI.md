# Coder-OhLike — 与 `openai/codex` 的差异记录

> 目的：这份文档用于“回溯/移植”我们对上游 `openai/codex` 的魔改（Oh-My-OpenCode 风格多 Agent / 主从权限 / TUI 配置等）。  
> 重点不是逐行 diff，而是**按功能**记录“改了哪些文件/哪些关键逻辑/实现了什么”。

## 基线与对比方式

- 上游基线（本 repo 中的上游提交）：`8660ad6c64895fa0a0aea05c3935d9d3828763d7`
- 我们的主要改动起点提交：`158cebbb0b9ca4cd47548241da94415f07783b03`（以及其后的工作区改动）

### 复现“改动文件列表”

```bash
# 列出相对上游基线改了哪些文件（包含未提交改动）
git diff --name-status 8660ad6c

# 查看差异统计（文件+行数）
git diff --stat 8660ad6c
```

## 我们实现了什么（功能总览）

### 1) Oh-My 风格多 Agent（Prompt + 角色）

目标：让 `coder`（本 fork）拥有类似 Oh-My-OpenCode 的“主编排/子执行/只读专家”多角色体系，并用 Codex 自己的工具面（`spawn_agent`/`send_input`/`wait`/`update_plan` 等）替代 OpenCode 的 `delegate_task`。

- 新增/维护 Prompt 资产：
  - `codex-rs/core/templates/coder_agents/*.md`：Codex 适配后的角色 prompt（会被编译进二进制）
  - `codex-rs/core/templates/coder_agents_backup/*.md`：未改动的备份（便于 diff/回滚）
  - `codex-rs/core/templates/coder_categories/*.md` + `*_backup/`：分类 prompt（供 `spawn_agent(category=...)` 追加）
- 新增角色映射与默认行为：
  - `codex-rs/core/src/agent/role.rs`：把 `atlas/sisyphus/prometheus/...` 等 role 变成可配置 profile，并把 prompt 注入到 `developer_instructions`。

### 2) 主 Agent vs 子 Agent（默认权限模型）

目标：默认 **“主只能 spawn 子、不能 spawn 同级主；子不能 spawn 主；子不能 send_input 给主 thread”**，减少模型误用/越权。

- 主角色（由用户选择 persona / 作为主线程）：`atlas`, `sisyphus`, `prometheus`
- 子/工具型角色（允许 `spawn_agent` 的 target）：`sisyphus-junior`, `metis`, `momus`, `oracle`, `librarian`, `explore`, `multimodal-looker`
- 关键实现：
  - `codex-rs/core/src/agent/role.rs`
    - `SPAWNABLE_ROLES`：只允许这些 role 作为 `spawn_agent(agent_type=...)` 的枚举候选
    - `AgentRole::is_spawnable()`：运行时判断
  - `codex-rs/core/src/tools/spec.rs`
    - `spawn_agent` tool 的参数描述只列出 spawnable roles（模型在 schema 层就“看不到”主 role）
  - `codex-rs/core/src/tools/handlers/collab.rs`
    - `spawn_agent` handler 在运行时拒绝非 spawnable roles（即使模型硬传也无法 spawn）
    - 维持已有规则：子 agent 不能 `send_input` 给 parent thread（防止“子控主”）

### 3) spawn 权限配置（可持久化 + TUI 可交互编辑）

目标：允许用户配置“哪个 caller role 能 spawn 哪些子角色”，并提供 TUI 的 `/agent-config` 编辑器，写回 `config.toml`。

- 新增/扩展配置：
  - `codex-rs/core/src/config/mod.rs`
    - `[agent_spawn]`：`allow = { "<caller>" = ["<target>", ...] }`，支持 `["*"]`
  - `codex-rs/core/src/config/edit.rs`
    - `ConfigEditsBuilder::set_agent_spawn_allow(...)`：把 UI 修改写回 config
  - `codex-rs/core/config.schema.json`：同步 schema（便于 editor/校验）
- TUI `/agent-config`（弹窗双栏 caller/target 勾选）：
  - `codex-rs/tui/src/bottom_pane/agent_spawn_config_view.rs`
    - Callers：仅展示主/可发起 spawn 的角色（当前：`atlas/sisyphus/sisyphus-junior`）
    - Targets：仅展示子/可被 spawn 的角色（上面列的 7 个）
    - 快捷键：Tab/方向键切换，Space/Enter 勾选，`a` 允许全部目标，`d` 恢复默认，`s` 保存，Esc 取消
  - `codex-rs/tui/src/chatwidget.rs`：路由 `/agent-config` 打开弹窗
  - `codex-rs/tui/src/app.rs`：接收 `UpdateAgentSpawnAllow` 事件并持久化
  - `codex-rs/tui/src/chatwidget/tests.rs` + `codex-rs/tui/src/chatwidget/snapshots/*`：覆盖/快照

### 4) “atlas 缺少 spawn_agent 工具”的体验修复

目标：Atlas/Sisyphus 作为编排主角色，默认应该带有 collab 工具；避免出现“提示必须 spawn_agent 但工具不存在”的割裂体验。

- `codex-rs/core/src/codex.rs`：对编排类角色自动开启 `Feature::Collab`（并配套测试）

### 5) TUI/CLI 文案与行为适配（`coder` fork）

目标：避免和上游 `codex` 二进制混淆；在 UI/帮助文本里统一使用 `coder`（并兼容本地别名 `coder2`）。

- 主要涉及：
  - `README.md`
  - `codex-rs/cli/src/main.rs`、`codex-rs/cli/src/login.rs`、`codex-rs/cli/src/mcp_cmd.rs`、`codex-rs/cli/Cargo.toml`
  - `codex-rs/tui/src/history_cell.rs`、`codex-rs/tui/src/status/card.rs`、相关 snapshot

### 6) 测试/构建辅助

- `codex-rs/utils/cargo-bin/src/lib.rs`：测试里找不到 `coder` 二进制时增加 fallback（必要时推断路径/触发 build）
- `codex-rs/tui/src/update_action.rs`：更新提示中的 npm/bun 命令保持 `@latest`（与上游一致，避免 snapshot 漂移）
- 多处测试 fixture/snapshot 跟随新增字段（例如 session 配置里增加 `agent_role` 等）：
  - `codex-rs/protocol/src/protocol.rs`
  - `codex-rs/exec/src/lib.rs`、`codex-rs/exec/tests/*`
  - `codex-rs/mcp-server/src/outgoing_message.rs`
  - `codex-rs/core/tests/*`

## 变更文件索引（按模块）

> 说明：这里是“改动文件清单 + 一句话做了什么”，便于快速定位。更细的逐文件编辑过程见 `CODER_OHLIKE_PATCHLOG.md`。

### 仓库根目录

- `README.md`：说明这是 `openai/codex` 的个人 fork（`coder`），并补充 multi-agent / `/agent-config` 的用法。
- `CODER_OHLIKE_PATCHLOG.md`：用于 forward-port 的补丁日志（按文件记录“改了什么/为什么/预期行为”）。

### `codex-rs/core`（核心逻辑）

- `codex-rs/core/src/agent/role.rs`
  - 增加 Oh-My 风格 roles；把 prompts 注入配置；定义 spawnable roles（子角色）并限制 `spawn_agent` 可选项。
- `codex-rs/core/src/tools/handlers/collab.rs`
  - `spawn_agent`：支持 role/category；引入 `agent_spawn.allow` 权限；运行时拒绝 spawn 主/隐藏角色；保留“子不能 send_input 给主”的限制。
- `codex-rs/core/src/config/mod.rs`
  - 新增 `agent_role`（persona）与 `agent_spawn`（spawn 权限表）。
- `codex-rs/core/src/config/edit.rs`
  - 支持 TUI 写回 `[agent_spawn.allow]`。
- `codex-rs/core/src/codex.rs`
  - 编排主角色自动开启 collab 工具，避免“prompt 需要但工具缺失”。
- `codex-rs/core/src/agent/guards.rs` / `codex-rs/core/src/agent/control.rs`
  - 扩展多线程/子 agent 相关约束与状态追踪（深度、spawn 计数等）。
- `codex-rs/core/src/tools/spec.rs`
  - Tool schema/描述更新（包括 `spawn_agent` 的 role 枚举只暴露 spawnable roles）。
- `codex-rs/core/config.schema.json`
  - 同步 config schema（新增/更新 `agent_role`、`agent_spawn`）。
- `codex-rs/core/tests/*`
  - 更新 fixture/补充单测，覆盖 collab/role/spawn 权限与行为。

### `codex-rs/tui`（交互与可视化）

- `codex-rs/tui/src/app.rs`
  - `/agent` persona 切换；处理 `/agent-config` 写回 config 的事件。
- `codex-rs/tui/src/slash_command.rs`
  - 注册 `/agent-config`。
- `codex-rs/tui/src/chatwidget.rs`
  - 入口：打开 Agent spawn 权限配置弹窗；显示/传递当前 `agent_role`。
- `codex-rs/tui/src/bottom_pane/agent_spawn_config_view.rs`
  - `/agent-config` 的交互式 UI 实现（caller/target 双栏）。
- `codex-rs/tui/src/history_cell.rs` / `codex-rs/tui/src/status/card.rs`
  - 在 header/status 输出里展示 `agent:`，并把文案从 `codex` 改成 `coder`。
- `codex-rs/tui/src/update_action.rs`
  - 更新提示命令保持 `@latest`。
- `codex-rs/tui/src/chatwidget/tests.rs` + `codex-rs/tui/src/chatwidget/snapshots/*`
  - `/agent-config` 快照与行为测试。
- `codex-rs/tui/src/status/snapshots/*` / `codex-rs/tui/src/status/tests.rs`
  - status 输出快照随文案/字段更新。

### `codex-rs/cli`（命令行）

- `codex-rs/cli/Cargo.toml`、`codex-rs/cli/src/main.rs`、`codex-rs/cli/src/login.rs`、`codex-rs/cli/src/mcp_cmd.rs`
  - 二进制与文案适配为 `coder`，并同步相关测试。
- `codex-rs/cli/tests/*`
  - 兼容 rename/字段新增后的行为与输出。

### `codex-rs/utils`

- `codex-rs/utils/cargo-bin/src/lib.rs`：测试环境下定位/构建 `coder` 二进制的 fallback。

## 维护建议

- **新增/改动配置类型**后：运行 `cd codex-rs && just write-config-schema`（确保 `codex-rs/core/config.schema.json` 同步）。
- **变更多 Agent 相关 prompt**：建议同时改 `coder_agents_backup` 对照记录来源，便于后续升级上游时做 diff。
- **想最小化 forward-port 成本**：优先把“策略/规则”集中在 core（role/spawn 权限/工具 schema），UI 仅做展示和编辑。

## 附录：改动文件清单（相对上游基线）

> 生成方式：`git diff --name-status 8660ad6c`  
> 注意：此命令**不包含未 git add 的 untracked 文件**（例如新写的文档尚未纳入 git 时不会出现在这里）。

```text
A	CODER_OHLIKE_PATCHLOG.md
M	README.md
M	codex-rs/cli/Cargo.toml
M	codex-rs/cli/src/login.rs
M	codex-rs/cli/src/main.rs
M	codex-rs/cli/src/mcp_cmd.rs
M	codex-rs/cli/tests/execpolicy.rs
M	codex-rs/cli/tests/features.rs
M	codex-rs/cli/tests/mcp_add_remove.rs
M	codex-rs/cli/tests/mcp_list.rs
M	codex-rs/core/config.schema.json
M	codex-rs/core/src/agent/control.rs
M	codex-rs/core/src/agent/guards.rs
M	codex-rs/core/src/agent/role.rs
M	codex-rs/core/src/codex.rs
M	codex-rs/core/src/codex_thread.rs
M	codex-rs/core/src/config/edit.rs
M	codex-rs/core/src/config/mod.rs
M	codex-rs/core/src/config/profile.rs
M	codex-rs/core/src/tools/handlers/collab.rs
M	codex-rs/core/src/tools/spec.rs
M	codex-rs/core/src/util.rs
A	codex-rs/core/templates/coder_agents/PROMPTS_SOURCES.md
A	codex-rs/core/templates/coder_agents/atlas.md
A	codex-rs/core/templates/coder_agents/explore.md
A	codex-rs/core/templates/coder_agents/librarian.md
A	codex-rs/core/templates/coder_agents/metis.md
A	codex-rs/core/templates/coder_agents/momus.md
A	codex-rs/core/templates/coder_agents/multimodal-looker.md
A	codex-rs/core/templates/coder_agents/oracle.md
A	codex-rs/core/templates/coder_agents/prometheus.md
A	codex-rs/core/templates/coder_agents/sisyphus-junior.md
A	codex-rs/core/templates/coder_agents/sisyphus.md
A	codex-rs/core/templates/coder_agents_backup/PROMPTS_SOURCES.md
A	codex-rs/core/templates/coder_agents_backup/atlas.md
A	codex-rs/core/templates/coder_agents_backup/explore.md
A	codex-rs/core/templates/coder_agents_backup/librarian.md
A	codex-rs/core/templates/coder_agents_backup/metis.md
A	codex-rs/core/templates/coder_agents_backup/momus.md
A	codex-rs/core/templates/coder_agents_backup/multimodal-looker.md
A	codex-rs/core/templates/coder_agents_backup/oracle.md
A	codex-rs/core/templates/coder_agents_backup/prometheus.md
A	codex-rs/core/templates/coder_agents_backup/sisyphus-junior.md
A	codex-rs/core/templates/coder_agents_backup/sisyphus.md
A	codex-rs/core/templates/coder_categories/PROMPTS_SOURCES.md
A	codex-rs/core/templates/coder_categories/artistry.md
A	codex-rs/core/templates/coder_categories/deep.md
A	codex-rs/core/templates/coder_categories/quick.md
A	codex-rs/core/templates/coder_categories/ultrabrain.md
A	codex-rs/core/templates/coder_categories/unspecified-high.md
A	codex-rs/core/templates/coder_categories/unspecified-low.md
A	codex-rs/core/templates/coder_categories/visual-engineering.md
A	codex-rs/core/templates/coder_categories/writing.md
A	codex-rs/core/templates/coder_categories_backup/PROMPTS_SOURCES.md
A	codex-rs/core/templates/coder_categories_backup/artistry.md
A	codex-rs/core/templates/coder_categories_backup/deep.md
A	codex-rs/core/templates/coder_categories_backup/quick.md
A	codex-rs/core/templates/coder_categories_backup/ultrabrain.md
A	codex-rs/core/templates/coder_categories_backup/unspecified-high.md
A	codex-rs/core/templates/coder_categories_backup/unspecified-low.md
A	codex-rs/core/templates/coder_categories_backup/visual-engineering.md
A	codex-rs/core/templates/coder_categories_backup/writing.md
M	codex-rs/core/tests/common/test_codex.rs
M	codex-rs/core/tests/suite/cli_stream.rs
M	codex-rs/core/tests/suite/view_image.rs
M	codex-rs/exec-server/tests/suite/accept_elicitation.rs
M	codex-rs/exec/src/event_processor_with_human_output.rs
M	codex-rs/exec/src/lib.rs
M	codex-rs/exec/tests/event_processor_with_json_output.rs
M	codex-rs/mcp-server/src/outgoing_message.rs
M	codex-rs/protocol/src/protocol.rs
M	codex-rs/tui/src/app.rs
M	codex-rs/tui/src/app_event.rs
M	codex-rs/tui/src/bottom_pane/mod.rs
M	codex-rs/tui/src/chatwidget.rs
M	codex-rs/tui/src/chatwidget/tests.rs
M	codex-rs/tui/src/collab.rs
M	codex-rs/tui/src/history_cell.rs
M	codex-rs/tui/src/slash_command.rs
M	codex-rs/tui/src/status/card.rs
M	codex-rs/tui/src/status/snapshots/codex_tui__status__tests__status_snapshot_cached_limits_hide_credits_without_flag.snap
M	codex-rs/tui/src/status/snapshots/codex_tui__status__tests__status_snapshot_includes_credits_and_limits.snap
M	codex-rs/tui/src/status/snapshots/codex_tui__status__tests__status_snapshot_includes_forked_from.snap
M	codex-rs/tui/src/status/snapshots/codex_tui__status__tests__status_snapshot_includes_monthly_limit.snap
M	codex-rs/tui/src/status/snapshots/codex_tui__status__tests__status_snapshot_includes_reasoning_details.snap
M	codex-rs/tui/src/status/snapshots/codex_tui__status__tests__status_snapshot_shows_empty_limits_message.snap
M	codex-rs/tui/src/status/snapshots/codex_tui__status__tests__status_snapshot_shows_missing_limits_message.snap
M	codex-rs/tui/src/status/snapshots/codex_tui__status__tests__status_snapshot_shows_stale_limits_message.snap
M	codex-rs/tui/src/status/snapshots/codex_tui__status__tests__status_snapshot_truncates_in_narrow_terminal.snap
M	codex-rs/tui/src/status/tests.rs
M	codex-rs/tui/src/update_action.rs
M	codex-rs/tui/tests/all.rs
M	codex-rs/tui/tests/suite/no_panic_on_startup.rs
M	codex-rs/utils/cargo-bin/src/lib.rs
```

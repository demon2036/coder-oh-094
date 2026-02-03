# Coder (Codex fork) — Oh-My-Style Multi-Agent Patch Log

This file tracks every source change made to implement an Oh-My-OpenCode-like multi-agent system in this Codex fork (binary name: `coder`).

**How to use this log**
- Each entry is appended immediately after editing a file.
- For each file, record: **what changed**, **where**, and **expected behavior**.
- This is intended to make it easy to forward-port patches when upstream Codex updates.

---

## 2026-02-01

### `codex-cli/CODER_OHLIKE_PATCHLOG.md`
- Change: Added patch log template.
- Expected behavior: Provides a single place to audit/port all subsequent changes.

### `codex-cli/codex-rs/core/templates/coder_agents/`
- Change: Created prompt folder (directory).
- Expected behavior: Holds the active Codex-adapted agent prompts that `coder` loads/embeds.

### `codex-cli/codex-rs/core/templates/coder_agents_backup/`
- Change: Created prompt backup folder (directory).
- Expected behavior: Holds an unmodified copy of upstream/oh-my prompts for diffing and recovery.

### `codex-cli/codex-rs/core/templates/coder_agents_backup/*.md`
- Change: Added unmodified Oh-My-OpenCode prompt exports (`sisyphus`, `atlas`, `prometheus`, `metis`, `momus`, `oracle`, `librarian`, `explore`, `multimodal-looker`, `sisyphus-junior`) plus `PROMPTS_SOURCES.md`.
- Expected behavior: Provides a frozen “ground truth” snapshot to diff against the Codex-adapted prompts.

### `codex-cli/codex-rs/core/templates/coder_agents/*.md`
- Change: Seeded active prompt folder by copying from `coder_agents_backup` (will be edited for Codex tool names + swarm semantics).
- Expected behavior: Provides the working set of prompts that the `coder` multi-agent system uses at runtime.

### `codex-cli/codex-rs/core/templates/coder_agents/sisyphus.md`
- Change: Replaced remaining `delegate_task(...)` examples with Codex swarm/collab calls (`spawn_agent` + `send_input` + `wait` + `close_agent`); switched TODO tooling mention from `todowrite` → `update_plan`.
- Expected behavior: The Sisyphus prompt is Codex-compatible (no delegate_task references) and instructs the correct planning + delegation tools.

### `codex-cli/codex-rs/core/templates/coder_agents/sisyphus-junior.md`
- Change: Removed OpenCode-only tool references (`delegate_task`, `call_omo_agent`, `lsp_diagnostics`); replaced with Codex tool names and hard “no delegation” constraints (`spawn_agent`/`send_input`/`wait`/`close_agent` MUST NOT be used); switched `todowrite` → `update_plan`.
- Expected behavior: `sisyphus-junior` behaves as a focused executor prompt that writes code but cannot orchestrate or delegate.

### `codex-cli/codex-rs/core/templates/coder_agents/atlas.md`
- Change: Replaced the OpenCode `delegate_task`/categories/skills system with a Codex swarm/collab orchestration prompt using `spawn_agent`/`send_input`/`wait`/`close_agent` + `update_plan`.
- Expected behavior: Atlas can act as a pure orchestrator in `coder`, delegating work to `sisyphus-junior` and specialist read-only agents with a consistent 6-section spawn protocol.

### `codex-cli/codex-rs/core/templates/coder_agents/prometheus.md`
- Change: Replaced the original `delegate_task`-heavy prompt with a Codex-adapted plan-only prompt (no tool assumptions; produces an executable markdown plan + optional delegation suggestions).
- Expected behavior: Prometheus can be spawned as a planning subagent and returns a clean, immediately usable work plan (without relying on OpenCode-specific tools).

### `codex-cli/codex-rs/core/templates/coder_agents/metis.md`
- Change: Removed OpenCode-only tool references (`call_omo_agent`, `lsp_*`, `ast_grep`, `Task(...)`); rewrote delegation guidance to recommend Codex `spawn_agent` calls and updated tool reference table to Codex tools.
- Expected behavior: Metis functions as a read-only pre-plan gap finder that gives actionable planning directives compatible with Codex.

### `codex-cli/codex-rs/core/templates/coder_agents/explore.md`
- Change: Replaced OpenCode-specific tool strategy (LSP/ast_grep/grep/glob) with Codex tool names (`exec_command`/`grep_files`/`list_dir`/`read_file`).
- Expected behavior: The `explore` agent prompt matches Codex’s actual tool surface and produces actionable file-path-based answers without editing files.

### `codex-cli/codex-rs/core/templates/coder_agents/librarian.md`
- Change: Replaced OpenCode-specific web/context7/gh-tooling prompt with a Codex-adapted “external research” prompt that uses `web_search` (if enabled) and/or MCP resources, and otherwise falls back to local `exec_command` workflows.
- Expected behavior: `librarian` produces evidence-backed external research without assuming OpenCode-only tools exist.

### `codex-cli/codex-rs/core/templates/coder_agents/multimodal-looker.md`
- Change: Updated wording to reference Codex tool names (`read_file`) instead of generic “Read tool”.
- Expected behavior: `multimodal-looker` instructions match Codex terminology for interpreting PDFs/images without editing files.

### `codex-cli/codex-rs/core/src/agent/role.rs`
- Change: Added Oh-My-style agent roles (`sisyphus`, `atlas`, `prometheus`, `metis`, `momus`, `oracle`, `librarian`, `explore`, `multimodal-looker`, `sisyphus-junior`) and wired their `base_instructions` to `core/templates/coder_agents/*.md`; set read-only sandbox defaults for non-coding roles; added serde renames for hyphenated agent types; added `AgentRole::allows_collab_tools()` helper for subagent collab gating.
- Expected behavior: `spawn_agent(agent_type=...)` can select these new agent types and reliably inject the full nested prompt at launch time.

### `codex-cli/codex-rs/core/src/agent/guards.rs`
- Change: Increased `MAX_THREAD_SPAWN_DEPTH` from 1 → 2 (and updated unit test expectations).
- Expected behavior: Allows one additional orchestration layer (e.g., Sisyphus → Atlas → specialists) while still enforcing a hard recursion cap.

### `codex-cli/codex-rs/core/src/features.rs`
- Change: Enabled `Feature::Collab` by default.
- Expected behavior: The multi-agent tool surface (`spawn_agent`/`send_input`/`wait`/`close_agent`) is available out-of-the-box for orchestrator roles, matching Oh-My-OpenCode expectations without requiring `-c 'features.collab=true'`.

### `codex-cli/codex-rs/core/src/tools/handlers/collab.rs`
- Change: Enabled safe 2-level orchestration by (1) disabling `Feature::Collab` for spawned agents unless `AgentRole::allows_collab_tools()` is true, and (2) hard-blocking subagents from `send_input`/`wait`/`close_agent` calls targeting their parent thread; added unit tests covering the parent-thread restrictions.
- Expected behavior: Only orchestrator-style agents can orchestrate further, and no subagent can call back into (or close/wait on) its parent thread.

### `codex-cli/codex-rs/core/src/util.rs`
- Change: Renamed resume hint command generation from `codex resume ...` → `coder resume ...` (and updated unit tests).
- Expected behavior: Exit/resume hints shown by core/TUI/CLI instruct users to run `coder resume ...`.

### `codex-cli/codex-rs/tui/src/chatwidget.rs`
- Change: Bound `Tab` (when composer is empty, no modal/popup, and no task running) to `AppEvent::OpenAgentRolePicker`; updated `/agent` slash command to open the same picker.
- Expected behavior: Matches OpenCode-style UX: press Tab to pick/switch the active agent persona (Atlas, etc.).
- Change: Added `ChatWidget::agent_role()` getter for the active thread.
- Expected behavior: App-level role switching UI can query the current persona to highlight the selected role in the picker and to no-op if already on the chosen role.

### `codex-cli/codex-rs/tui/src/app_event.rs`
- Change: Added `OpenAgentRolePicker` + `SelectAgentRole(String)` app events.
- Expected behavior: The TUI can switch between named agent personas (Atlas, etc.) without exposing raw thread IDs in the UI contract.

### `codex-cli/codex-rs/cli/Cargo.toml`
- Change: Renamed the CLI binary target from `codex` → `coder`.
- Expected behavior: `cargo build -p codex-cli` produces the `coder` executable (distinct from upstream `codex`).

### `codex-cli/codex-rs/cli/src/main.rs`
- Change: Updated Clap metadata (`bin_name`, `override_usage`, comment examples) from `codex` → `coder`; updated user-facing command examples/completion generation and adjusted CLI unit tests/expected strings to reference `coder`.
- Expected behavior: CLI help/usage strings consistently reference the `coder` command name.

### `codex-cli/codex-rs/cli/src/mcp_cmd.rs`
- Change: Updated Clap `override_usage` from `codex mcp add ...` → `coder mcp add ...`; updated user-facing MCP command examples (`codex mcp ...` → `coder mcp ...`).
- Expected behavior: MCP subcommand help text matches the renamed `coder` binary.

### `codex-cli/codex-rs/cli/src/login.rs`
- Change: Updated user-facing CLI examples from `codex login ...` → `coder login ...`.
- Expected behavior: Login help/error output matches the renamed `coder` binary.

### `codex-cli/codex-rs/**/tests/**`
- Change: Updated test harness invocations from `cargo_bin("codex")` → `cargo_bin("coder")` (and any CLI-usage string assertions) in:
  - `codex-cli/codex-rs/exec-server/tests/suite/accept_elicitation.rs`
  - `codex-cli/codex-rs/core/tests/common/test_codex.rs`
  - `codex-cli/codex-rs/core/tests/suite/cli_stream.rs`
  - `codex-cli/codex-rs/cli/tests/mcp_list.rs`
  - `codex-cli/codex-rs/cli/tests/features.rs`
  - `codex-cli/codex-rs/cli/tests/execpolicy.rs`
  - `codex-cli/codex-rs/cli/tests/mcp_add_remove.rs`
  - `codex-cli/codex-rs/tui/tests/suite/no_panic_on_startup.rs`
  - `codex-cli/codex-rs/tui/tests/all.rs`
- Expected behavior: Cargo/Bazel tests that spawn the CLI binary resolve and run `coder` instead of `codex`.

### `codex-cli/codex-rs/protocol/src/protocol.rs`
- Change: Added optional `agent_role` field to `SessionConfiguredEvent`.
- Change: Updated `serialize_event` protocol test fixture to populate `agent_role`.
- Expected behavior: The TUI (and other clients) can label each thread with an agent role/persona (e.g. `atlas`) and implement role-based switching without relying on thread IDs or persisted thread names.

### `codex-cli/codex-rs/core/src/codex_thread.rs`
- Change: Extended `ThreadConfigSnapshot` with `agent_role: Option<String>`.
- Expected behavior: When the TUI attaches to threads created out-of-band (e.g. via collab tools), it can reconstruct a `SessionConfiguredEvent` that includes the agent role for display and switching.

### `codex-cli/codex-rs/core/src/codex.rs`
- Change: Plumbed `agent_role` through `SessionConfiguration`, `ThreadConfigSnapshot`, and the emitted `SessionConfiguredEvent`.
- Change: When `config.agent_role` is set, Codex now applies the corresponding `AgentRole` profile at thread spawn time and propagates the canonical role id into the session configuration.
- Expected behavior: Every thread can carry a stable “agent role/persona” label (separate from thread name), enabling UI display + role-based switching even when response storage/persistence is disabled.

### `codex-cli/codex-rs/core/src/agent/role.rs`
- Change: `AgentRole::apply_to_config` now injects role prompts into `config.developer_instructions` (instead of overriding `base_instructions`) and disables `Feature::Collab` for non-orchestrator roles.
- Change: Added `AgentRole::name()` + `AgentRole::from_name()` helpers to map stable role ids (`atlas`, `sisyphus-junior`, etc.) to the enum.
- Change: `AgentRole::apply_to_config` now sets `config.agent_role` (except for `Default`, which preserves the parent role).
- Expected behavior: Role prompts are “nested at launch” without discarding Codex model base instructions; non-orchestrator roles cannot see/use collab tools even if collab is enabled globally.

### `codex-cli/codex-rs/core/src/tools/handlers/collab.rs`
- Change: Removed redundant collab-disable logic in `spawn_agent` handler (now handled by `AgentRole::apply_to_config`).
- Expected behavior: Single source of truth for role-based collab gating; spawning subagents keeps the same restrictions.

### `codex-cli/codex-rs/core/src/config/profile.rs`
- Change: Added `agent_role` to `ConfigProfile` to allow per-profile default agent role selection.
- Expected behavior: Users (and the TUI) can select a default agent role via profiles, enabling quick switching between role/persona configurations.

### `codex-cli/codex-rs/core/src/config/mod.rs`
- Change: Added `agent_role` to `ConfigToml`/`ConfigProfile` resolution, `ConfigOverrides`, and the resolved `Config`.
- Expected behavior: The session config can carry a stable agent role/persona identifier (overridable via config/profile/CLI overrides), which core/TUI can use for prompt injection + UI display + switching.
 - Change: Defaulted `agent_role` to `"atlas"` when unspecified.
 - Expected behavior: `coder` starts in the Atlas persona by default (matching Oh-My-OpenCode), so the UI shows `agent: atlas` and multi-agent delegation prompts are active without extra config.

### `codex-cli/codex-rs/exec/tests/event_processor_with_json_output.rs`
- Change: Updated `SessionConfiguredEvent` fixture to include `agent_role`.
- Expected behavior: Exec JSON output tests remain compatible after extending `SessionConfiguredEvent` with the `agent_role` field.

### `codex-cli/codex-rs/exec/src/lib.rs`
- Change: Updated `ConfigOverrides` construction to populate the new `agent_role` field.
- Expected behavior: `codex-exec` continues to build after the shared config gained `agent_role` support.

### `codex-cli/codex-rs/mcp-server/src/outgoing_message.rs`
- Change: Updated `SessionConfiguredEvent` fixtures in MCP outgoing-message tests to include `agent_role`.
- Expected behavior: MCP server event serialization tests remain compatible after extending `SessionConfiguredEvent`.

### `codex-cli/codex-rs/tui/src/app.rs`
- Change: Updated synthesized/fixture `SessionConfiguredEvent` values to include `agent_role` (and propagate `agent_role` from `ThreadConfigSnapshot` when attaching to new threads).
- Expected behavior: TUI stays buildable after extending `SessionConfiguredEvent`, and can carry the agent role for threads created via collab tools.
- Change: Replaced the Tab picker to show *agent roles/personas* (Atlas, etc.) instead of raw thread IDs; selecting a role switches to the existing role thread or starts a new thread with `config.agent_role=<role>`.
- Expected behavior: Press `Tab` to switch between Atlas/Sisyphus/... like OpenCode; roles map 1:1 to threads and new roles auto-create a dedicated thread.
- Change: Updated `session_summary` resume-hint unit tests to expect `coder resume ...`.
- Expected behavior: TUI session summaries align with the renamed `coder` binary in user-facing hints.

### `codex-cli/codex-rs/tui/src/chatwidget/tests.rs`
- Change: Updated `SessionConfiguredEvent` fixtures to include `agent_role`.
- Expected behavior: TUI unit tests remain compatible after extending `SessionConfiguredEvent`.
- Change: Updated manual `ChatWidget { ... }` struct construction to include the new `agent_role` field.
- Expected behavior: `codex-tui` tests compile after `ChatWidget` gained `agent_role` state.

### `codex-cli/codex-rs/tui/src/history_cell.rs`
- Change: Session header now renders `agent:` (from `SessionConfiguredEvent.agent_role`) and renames the in-header title from “OpenAI Codex” to “Coder”.
- Expected behavior: The TUI visibly shows both the current model and the current agent role/persona in the session header box.

### `codex-cli/codex-rs/tui/src/chatwidget.rs`
- Change: Placeholder session header now passes `config.agent_role` into `SessionHeaderHistoryCell`.
- Expected behavior: The session header placeholder can show the intended default agent role before the first `SessionConfiguredEvent` arrives.

### `codex-cli/codex-rs/tui/src/status/card.rs`
- Change: Extended `/status` output to include an `Agent` field (from `agent_role`) and updated the header title from “OpenAI Codex” → “Coder”; updated ChatGPT login hint text to use `coder login`.
- Expected behavior: `/status` visibly shows the active persona (default `atlas`) and all user-facing strings match the renamed `coder` binary.

### `codex-cli/codex-rs/tui/src/status/tests.rs`
- Change: Updated `/status` snapshot tests to pass `agent_role` (`atlas`) into `new_status_output`.
- Expected behavior: `/status` tests compile after adding agent-role support (snapshots will need acceptance because the rendered output intentionally changed).

### `codex-cli/codex-rs/protocol/src/protocol.rs`
- Change: Added `agent_role: Option<String>` to `CollabAgentSpawnBeginEvent` and `CollabAgentSpawnEndEvent`.
- Expected behavior: Collab spawn events can carry the spawned agent’s role/persona so UIs can display role alongside the agent UUID.

### `codex-cli/codex-rs/core/src/tools/handlers/collab.rs`
- Change: `spawn_agent` now populates collab spawn events with `agent_role` (resolved from the child thread config after role application).
- Expected behavior: UIs can display the spawned agent’s role/persona at spawn time without guessing from the prompt.

### `codex-cli/codex-rs/tui/src/collab.rs`
- Change: `Agent spawned` collab UI now renders a `role:` line (from `CollabAgentSpawnEndEvent.agent_role`).
- Expected behavior: When an agent is spawned, the TUI shows both the role/persona and the agent UUID in the event details.

### `codex-cli/codex-rs/exec/src/event_processor_with_human_output.rs`
- Change: Human-readable collab output now prints `role:` for `spawn_agent` begin/end events when available.
- Expected behavior: Non-TUI output (e.g., `coder2 exec ...`) shows which role/persona was spawned alongside the agent UUID.

### `codex-cli/codex-rs/exec/tests/event_processor_with_json_output.rs`
- Change: Updated collab spawn event fixtures to include the new `agent_role` field.
- Expected behavior: Exec JSON output tests remain buildable after collab spawn events gained an `agent_role` field.

### `codex-cli/codex-rs/core/src/config/mod.rs`
- Change: Updated precedence/profile unit-test expected `Config { ... }` values to include `agent_role: Some(\"atlas\")`.
- Expected behavior: Config tests remain compatible after `agent_role` became a first-class resolved config field.

### `codex-cli/codex-rs/core/src/features.rs`
- Change: Set `Feature::Collab` default to disabled (`default_enabled: false`).
- Expected behavior: Default model tool specs do not include collab tools unless explicitly enabled, restoring upstream tool-set expectations while keeping collab available when turned on.

### `codex-cli/codex-rs/core/config.schema.json`
- Change: Regenerated config schema fixture after adding `agent_role` fields.
- Expected behavior: `config_schema_matches_fixture` test passes; editor schema matches the current `ConfigToml` structure.

### `codex-cli/codex-rs/core/templates/coder_categories_backup/*.md`
- Change: Added verbatim Oh-My category prompt appends (`visual-engineering`, `ultrabrain`, `deep`, `artistry`, `quick`, `unspecified-low`, `unspecified-high`, `writing`) plus `PROMPTS_SOURCES.md`.
- Expected behavior: Provides a frozen “ground truth” snapshot of category-specific prompt appends (used by Oh-My’s delegate_task) for diffing and recovery.

### `codex-cli/codex-rs/core/templates/coder_categories/*.md`
- Change: Seeded active category prompt folder by copying from `coder_categories_backup`.
- Expected behavior: Holds the working set of category prompt appends that `coder` can inject when spawning subagents by category.

### `codex-cli/codex-rs/core/src/tools/handlers/collab.rs`
- Change: `spawn_agent` now accepts `prompt` as an alias for `message` (serde alias) so Oh-My-style prompts don’t fail JSON parsing.
- Expected behavior: Existing prompts that call `spawn_agent(prompt="...")` work without being rewritten to `message=...`.
- Change: `spawn_agent` tool output now returns both `agent_id` and `task_id` (same value) for better alignment with Oh-My wording.
- Expected behavior: Orchestrator prompts that refer to “task_id” can keep working even though Codex internally uses thread/agent IDs.
- Change: Added two Oh-My-compatible background helpers:
  - `background_output(task_id=...)` → returns `{ agent_id, status, output? }` using the agent’s last known `AgentStatus`.
  - `background_cancel(all=true)` → closes all spawned agents tracked by `AgentControl` and returns a summary.
- Expected behavior: Atlas/Sisyphus prompts can safely “spawn in background” and later collect results or clean up without calling non-existent tools.

### `codex-cli/codex-rs/core/src/agent/guards.rs`
- Change: Exposed `Guards::spawned_threads()` to enumerate tracked spawned agents.
- Expected behavior: Higher-level tooling (e.g., `background_cancel`) can close all spawned agents deterministically.

### `codex-cli/codex-rs/core/src/agent/control.rs`
- Change: Added `AgentControl::spawned_threads()` wrapper around guard enumeration.
- Expected behavior: Tool handlers can close all spawned agents without reaching into private guard state.

### `codex-cli/codex-rs/core/src/tools/spec.rs`
- Change: `spawn_agent` schema now includes a `prompt` parameter as an alias for `message`.
- Expected behavior: Tool schema aligns with Oh-My prompt examples; models are less likely to emit invalid args.
- Change: Added `background_output` and `background_cancel` tool specs + registrations when `features.collab=true`.
- Expected behavior: These tools are available alongside `spawn_agent/send_input/wait/close_agent` under the collab feature gate.
- Change: Updated `spawn_agent.run_in_background` schema description to match new sync/async semantics.
- Expected behavior: Models using Oh-My prompt examples will get the intended behavior without being told the flag is ignored.

### `codex-cli/codex-rs/core/src/agent/role.rs`
- Change: Allowed `AgentRole::SisyphusJunior` (and `Default`/inherit) to retain collab tools when spawned.
- Expected behavior: `sisyphus-junior` can call `spawn_agent` for read-only research delegation (still constrained by spawn policy enforcement in the collab handler).

### `codex-cli/codex-rs/core/templates/coder_agents/sisyphus-junior.md`
- Change: Restored Oh-My intent: `sisyphus-junior` can spawn `explore`/`librarian` for research only (no implementation delegation / no categories).
- Expected behavior: Executor agents can do lightweight read-only research without becoming orchestrators, matching Oh-My’s “call_omo_agent for explore/librarian” rule.

### `codex-cli/codex-rs/tui/src/collab.rs`
- Change: `Agent spawned` event now renders `agent: <role> (<thread_id>)` instead of separate `role:` and `agent:` fields.
- Expected behavior: Collab output explicitly shows the spawned agent’s role/persona alongside its id, matching the OpenCode “agent role visible” expectation.
- Change: Removed prompt/agent-output truncation in collab events; prompts and `wait` results are now rendered as full multi-line blocks.
- Expected behavior: Collab event output shows complete prompt text and complete agent responses (no ellipsis), matching the “show everything for debugging” workflow.

### `codex-cli/codex-rs/tui/src/slash_command.rs`
- Change: Added `/agent-config` slash command.
- Expected behavior: Users can inspect agent spawn-policy configuration from within the TUI.

### `codex-cli/codex-rs/tui/src/chatwidget.rs`
- Change: Implemented `/agent-config` handler and added `add_agent_config_output()` UI output.
- Expected behavior: Displays defaults + `config.toml` overrides for `agent_spawn.allow`, with an example snippet to edit.

### `codex-cli/codex-rs/core/config.schema.json`
- Change: Regenerated the `config.toml` JSON schema fixture to include `agent_spawn`.
- Expected behavior: `codex-core` schema fixture tests pass after extending `ConfigToml`.

### `codex-cli/codex-rs/tui/src/app.rs`
- Change: Agent role switching is now **context-preserving**: selecting a role forks the current thread (keeps full rollout history), switches to the fork, and shuts down the previous role-thread.
- Expected behavior: `Tab` switching behaves like OpenCode persona switching (same chat history, only role/prompt changes), instead of starting a blank new thread.

### `codex-cli/codex-rs/core/templates/coder_agents/sisyphus.md`
- Change: Replaced `todowrite` mention with `update_plan` (Codex tool name).
- Expected behavior: Sisyphus can register/maintain plans using Codex’s real plan tool.

### `codex-cli/codex-rs/core/templates/coder_agents/atlas.md`
- Change: Replaced `TodoWrite` with `update_plan` (Codex tool name).
- Expected behavior: Atlas can register tracking items without referencing OpenCode-only TODO tooling.
- Change: Replaced `glob(...)`/`Read(...)` example calls with Codex equivalents (`list_dir` + `read_file` with absolute path guidance).
- Expected behavior: Atlas no longer instructs the model to call non-existent `Read/glob` tools during notepad reads.

### `codex-cli/codex-rs/core/templates/coder_agents/prometheus.md`
- Change: Replaced `TodoWrite/todoWrite` references with `update_plan` and converted the todo example to `update_plan({ plan: [...] })`.
- Expected behavior: Prometheus plan tracking works with Codex tools.
- Change: Removed remaining `load_skills=[...]` artifact from delegation wave table.
- Expected behavior: No skills system is assumed in the Codex fork prompts.
- Change: Replaced OpenCode-only `Write/Edit/Bash` examples with Codex-compatible `apply_patch` / `exec_command` examples.
- Expected behavior: Prometheus no longer asks for tools that do not exist in Codex.

### `codex-cli/codex-rs/core/src/config/mod.rs`
- Change: Added `AgentSpawnConfig` and new config fields: `ConfigToml.agent_spawn` and `Config.agent_spawn`.
- Expected behavior: The runtime config can carry an allowlist mapping for which agent roles may spawn which other roles (foundation for limiting `sisyphus-junior` to spawning only read-only research agents).
- Change: Updated config precedence unit tests to include the new `agent_spawn` field.
- Expected behavior: Core config tests remain valid after extending `Config`.

### `codex-cli/codex-rs/core/src/tools/handlers/collab.rs`
- Change: Enforced Oh-My invariants for `spawn_agent`: `category` is mutually exclusive with `agent_type/subagent_type`.
- Expected behavior: Prevents accidental “agent + category append” mixes; aligns with Oh-My delegation rules.
- Change: Added spawn-permission enforcement based on `Config.agent_spawn.allow` with safe defaults:
  - `atlas/sisyphus/orchestrator` → can spawn any role
  - `sisyphus-junior` → can spawn only `explore` and `librarian`
  - others → cannot spawn
- Expected behavior: `sisyphus-junior` can do read-only research delegation without becoming a full orchestrator; other agents are prevented from spawning outside policy.
- Change: Implemented Oh-My-compatible `run_in_background` semantics for `spawn_agent` (and `session_id` resumes):
  - `run_in_background=true` → returns immediately with `{agent_id, task_id, status}`.
  - `run_in_background=false` (default) → blocks until final status and returns `{agent_id, task_id, status, output?}`.
- Expected behavior: Atlas/Sisyphus/Sisyphus‑Junior can use a single `spawn_agent` call for synchronous delegation, or background it and later collect with `background_output`.
- Change: Fixed `spawn_agent` policy lookup to borrow the session config correctly.
- Expected behavior: Build succeeds; spawn permission enforcement reads the active `Config` without type mismatches.
- Change: Fixed `spawn_agent(session_id=...)` sync path to avoid moving `status` into UI events before returning it.
- Expected behavior: `run_in_background=false` resumes return `{status, output?}` reliably without borrow/move errors.

## 2026-02-03

### `codex-cli/codex-rs/core/src/config/mod.rs`
- Change: Forward-ported the Oh-like `agent_role` configuration onto `rust-v0.94.0` where `personality` is the stable config key; removed the fork’s legacy `model_personality` plumbing during conflict resolution.
- Expected behavior: `coder` keeps the Oh-like role system while using upstream `personality` config; configs that previously set `model_personality` should switch to `personality`.

### `codex-cli/codex-rs/exec/src/lib.rs`
- Change: Forward-ported `ConfigOverrides` mapping to use `personality` (0.94) instead of `model_personality` (0.93 fork) while preserving `agent_role`.
- Expected behavior: `coder exec` builds and respects `-c agent_role=...` and `-c personality=...` overrides.

### `codex-cli/codex-rs/tui/src/status/snapshots/*.snap`
- Change: Accepted updated status-line snapshots to reflect the `coder` version header (`Coder (v0.94.0)`).
- Expected behavior: `codex-tui` snapshot tests pass on 0.94.

### `codex-cli/codex-rs/mcp-server/tests/common/mcp_process.rs`
- Change: Updated the MCP test harness to expect the runtime `build_version` rather than the placeholder `"0.0.0"`.
- Expected behavior: MCP protocol JSON includes the correct `version` field on 0.94.

### `codex-cli/codex-rs/Cargo.lock`
- Change: Updated lockfile entries so workspace crates report version `0.94.0` (matching `[workspace.package]`), instead of `0.0.0`.
- Expected behavior: Local builds/tests no longer rewrite `Cargo.lock` just to reflect workspace crate versions.

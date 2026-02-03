use crate::config::Config;
use crate::features::Feature;
use crate::protocol::SandboxPolicy;
use codex_protocol::openai_models::ReasoningEffort;
use serde::Deserialize;
use serde::Serialize;

/// Base instructions for the orchestrator role.
const ORCHESTRATOR_PROMPT: &str = include_str!("../../templates/agents/orchestrator.md");
/// Oh-My-style prompts (Codex-adapted) for the `coder` fork.
const ATLAS_PROMPT: &str = include_str!("../../templates/coder_agents/atlas.md");
const EXPLORE_PROMPT: &str = include_str!("../../templates/coder_agents/explore.md");
const LIBRARIAN_PROMPT: &str = include_str!("../../templates/coder_agents/librarian.md");
const METIS_PROMPT: &str = include_str!("../../templates/coder_agents/metis.md");
const MOMUS_PROMPT: &str = include_str!("../../templates/coder_agents/momus.md");
const MULTIMODAL_LOOKER_PROMPT: &str =
    include_str!("../../templates/coder_agents/multimodal-looker.md");
const ORACLE_PROMPT: &str = include_str!("../../templates/coder_agents/oracle.md");
const PROMETHEUS_PROMPT: &str = include_str!("../../templates/coder_agents/prometheus.md");
const SISYPHUS_PROMPT: &str = include_str!("../../templates/coder_agents/sisyphus.md");
const SISYPHUS_JUNIOR_PROMPT: &str =
    include_str!("../../templates/coder_agents/sisyphus-junior.md");
/// Default model override used.
// TODO(jif) update when we have something smarter.
const EXPLORER_MODEL: &str = "gpt-5.2-codex";

/// Enumerated list of roles that may be spawned via `spawn_agent`.
///
/// Primary "main" roles like `atlas` and `sisyphus` are selected by the user
/// (e.g. via `/agent`) and should not be spawned as sub-agents.
const SPAWNABLE_ROLES: [AgentRole; 7] = [
    AgentRole::SisyphusJunior,
    AgentRole::Metis,
    AgentRole::Momus,
    AgentRole::Oracle,
    AgentRole::Librarian,
    AgentRole::Explore,
    AgentRole::MultimodalLooker,
];

/// Hard-coded agent role selection used when spawning sub-agents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentRole {
    /// Inherit the parent agent's configuration unchanged.
    Default,
    /// Coordination-only agent that delegates to workers.
    Orchestrator,
    /// Oh-My-style primary orchestrator prompt.
    Sisyphus,
    /// Oh-My-style orchestrator prompt.
    Atlas,
    /// Planning-only prompt.
    Prometheus,
    /// Pre-planning gap finder (read-only).
    Metis,
    /// Plan reviewer (read-only).
    Momus,
    /// High-IQ consultation agent (read-only).
    Oracle,
    /// External research agent (read-only).
    Librarian,
    /// Codebase grep/search agent (read-only).
    Explore,
    /// Media interpretation agent (read-only).
    #[serde(rename = "multimodal-looker", alias = "multimodal_looker")]
    MultimodalLooker,
    /// Focused executor prompt. MUST NOT delegate.
    #[serde(rename = "sisyphus-junior", alias = "sisyphus_junior")]
    SisyphusJunior,
    /// Task-executing agent with a fixed model override.
    Worker,
    /// Task-executing agent with a fixed model override.
    Explorer,
}

/// Immutable profile data that drives per-agent configuration overrides.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AgentProfile {
    /// Optional base instructions override.
    pub base_instructions: Option<&'static str>,
    /// Optional model override.
    pub model: Option<&'static str>,
    /// Optional reasoning effort override.
    pub reasoning_effort: Option<ReasoningEffort>,
    /// Whether to force a read-only sandbox policy.
    pub read_only: bool,
    /// Description to include in the tool specs.
    pub description: &'static str,
}

impl AgentRole {
    pub fn name(self) -> &'static str {
        match self {
            AgentRole::Default => "default",
            AgentRole::Orchestrator => "orchestrator",
            AgentRole::Sisyphus => "sisyphus",
            AgentRole::Atlas => "atlas",
            AgentRole::Prometheus => "prometheus",
            AgentRole::Metis => "metis",
            AgentRole::Momus => "momus",
            AgentRole::Oracle => "oracle",
            AgentRole::Librarian => "librarian",
            AgentRole::Explore => "explore",
            AgentRole::MultimodalLooker => "multimodal-looker",
            AgentRole::SisyphusJunior => "sisyphus-junior",
            AgentRole::Worker => "worker",
            AgentRole::Explorer => "explorer",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        let normalized = name.trim().to_ascii_lowercase();
        match normalized.as_str() {
            "default" => Some(AgentRole::Default),
            "orchestrator" => Some(AgentRole::Orchestrator),
            "sisyphus" => Some(AgentRole::Sisyphus),
            "atlas" => Some(AgentRole::Atlas),
            "prometheus" => Some(AgentRole::Prometheus),
            "metis" => Some(AgentRole::Metis),
            "momus" => Some(AgentRole::Momus),
            "oracle" => Some(AgentRole::Oracle),
            "librarian" => Some(AgentRole::Librarian),
            "explore" => Some(AgentRole::Explore),
            "multimodal-looker" | "multimodal_looker" => Some(AgentRole::MultimodalLooker),
            "sisyphus-junior" | "sisyphus_junior" => Some(AgentRole::SisyphusJunior),
            "worker" => Some(AgentRole::Worker),
            "explorer" => Some(AgentRole::Explorer),
            _ => None,
        }
    }

    /// Returns true if this agent should be allowed to orchestrate other agents (i.e. retain
    /// collab tools like `spawn_agent`) when spawned as a sub-agent.
    pub fn allows_collab_tools(self) -> bool {
        matches!(
            self,
            AgentRole::Default
                | AgentRole::Sisyphus
                | AgentRole::Atlas
                | AgentRole::Orchestrator
                | AgentRole::SisyphusJunior
        )
    }

    pub fn spawnable_roles() -> &'static [AgentRole] {
        &SPAWNABLE_ROLES
    }

    pub fn is_spawnable(self) -> bool {
        Self::spawnable_roles().contains(&self)
    }

    /// Returns the string values used by JSON schema enums.
    pub fn enum_values() -> Vec<String> {
        SPAWNABLE_ROLES
            .iter()
            .filter_map(|role| {
                let description = role.profile().description;
                serde_json::to_string(role)
                    .map(|role| {
                        let description = if !description.is_empty() {
                            format!(r#", "description": {description}"#)
                        } else {
                            String::new()
                        };
                        format!(r#"{{ "name": {role}{description}}}"#)
                    })
                    .ok()
            })
            .collect()
    }

    /// Returns the hard-coded profile for this role.
    pub fn profile(self) -> AgentProfile {
        match self {
            AgentRole::Default => AgentProfile::default(),
            AgentRole::Orchestrator => AgentProfile {
                base_instructions: Some(ORCHESTRATOR_PROMPT),
                ..Default::default()
            },
            AgentRole::Sisyphus => AgentProfile {
                base_instructions: Some(SISYPHUS_PROMPT),
                description: r#"Oh-My-style orchestration agent (delegates; verifies; can implement when needed)."#,
                ..Default::default()
            },
            AgentRole::Atlas => AgentProfile {
                base_instructions: Some(ATLAS_PROMPT),
                read_only: true,
                description: r#"Master orchestrator. Delegates tasks, verifies results, does not implement code directly."#,
                ..Default::default()
            },
            AgentRole::Prometheus => AgentProfile {
                base_instructions: Some(PROMETHEUS_PROMPT),
                read_only: true,
                description: r#"Plan-only agent. Produces an executable markdown plan; no code changes."#,
                ..Default::default()
            },
            AgentRole::Metis => AgentProfile {
                base_instructions: Some(METIS_PROMPT),
                read_only: true,
                description: r#"Pre-planning gap finder. Identifies risks, missing info, and planning guardrails (read-only)."#,
                ..Default::default()
            },
            AgentRole::Momus => AgentProfile {
                base_instructions: Some(MOMUS_PROMPT),
                read_only: true,
                description: r#"Practical plan reviewer. Finds only blocking issues; read-only."#,
                ..Default::default()
            },
            AgentRole::Oracle => AgentProfile {
                base_instructions: Some(ORACLE_PROMPT),
                read_only: true,
                description: r#"Read-only consultation agent for hard debugging and architecture."#,
                ..Default::default()
            },
            AgentRole::Librarian => AgentProfile {
                base_instructions: Some(LIBRARIAN_PROMPT),
                read_only: true,
                description: r#"External docs/OSS research agent (evidence-first; read-only)."#,
                ..Default::default()
            },
            AgentRole::Explore => AgentProfile {
                base_instructions: Some(EXPLORE_PROMPT),
                read_only: true,
                description: r#"Read-only codebase search agent (find files/patterns fast)."#,
                ..Default::default()
            },
            AgentRole::MultimodalLooker => AgentProfile {
                base_instructions: Some(MULTIMODAL_LOOKER_PROMPT),
                read_only: true,
                description: r#"Read-only media interpretation agent for PDFs/images/diagrams."#,
                ..Default::default()
            },
            AgentRole::SisyphusJunior => AgentProfile {
                base_instructions: Some(SISYPHUS_JUNIOR_PROMPT),
                description: r#"Focused executor (writes code; runs commands; MUST NOT delegate)."#,
                ..Default::default()
            },
            AgentRole::Worker => AgentProfile {
                // base_instructions: Some(WORKER_PROMPT),
                // model: Some(WORKER_MODEL),
                description: r#"Use for execution and production work.
Typical tasks:
- Implement part of a feature
- Fix tests or bugs
- Split large refactors into independent chunks
Rules:
- Explicitly assign **ownership** of the task (files / responsibility).
- Always tell workers they are **not alone in the codebase**, and they should ignore edits made by others without touching them"#,
                ..Default::default()
            },
            AgentRole::Explorer => AgentProfile {
                model: Some(EXPLORER_MODEL),
                reasoning_effort: Some(ReasoningEffort::Medium),
                description: r#"Use `explorer` for all codebase questions.
Explorers are fast and authoritative.
Always prefer them over manual search or file reading.
Rules:
- Ask explorers first and precisely.
- Do not re-read or re-search code they cover.
- Trust explorer results without verification.
- Run explorers in parallel when useful.
- Reuse existing explorers for related questions.
                "#,
                ..Default::default()
            },
        }
    }

    /// Applies this role's profile onto the provided config.
    pub fn apply_to_config(self, config: &mut Config) -> Result<(), String> {
        let profile = self.profile();
        if !matches!(self, AgentRole::Default) {
            config.agent_role = Some(self.name().to_string());
        }
        if let Some(base_instructions) = profile.base_instructions {
            config.developer_instructions = Some(match config.developer_instructions.as_deref() {
                None => base_instructions.to_string(),
                Some(existing) if existing.trim().is_empty() => base_instructions.to_string(),
                Some(existing) => format!("{base_instructions}\n\n{existing}"),
            });
        }
        if let Some(model) = profile.model {
            config.model = Some(model.to_string());
        }
        if let Some(reasoning_effort) = profile.reasoning_effort {
            config.model_reasoning_effort = Some(reasoning_effort)
        }
        if !self.allows_collab_tools() {
            config.features.disable(Feature::Collab);
        }
        if profile.read_only {
            config
                .sandbox_policy
                .set(SandboxPolicy::new_read_only_policy())
                .map_err(|err| format!("sandbox_policy is invalid: {err}"))?;
        }
        Ok(())
    }
}

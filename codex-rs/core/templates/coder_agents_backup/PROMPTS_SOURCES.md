# Oh My OpenCode agent prompt export

Generated: 2026-02-01T06:54:04.641Z

Source repo: /home/john/github/oh-my-opencode

Notes:
- This export is intended for review ("what does oh-my inject").
- Some prompts are dynamically generated; this script renders Atlas/Sisyphus with a representative set of tools/categories/skills.
- Prometheus is exported from src/agents/prometheus-prompt.ts constant.

## Files

- sisyphus.md (src/agents/sisyphus.ts:createSisyphusAgent)
- atlas.md (src/agents/atlas.ts:createAtlasAgent)
- sisyphus-junior.md (src/agents/sisyphus-junior.ts:createSisyphusJuniorAgentWithOverrides defaults)
- prometheus.md (src/agents/prometheus-prompt.ts:PROMETHEUS_SYSTEM_PROMPT)
- metis.md (src/agents/metis.ts:createMetisAgent)
- momus.md (src/agents/momus.ts:createMomusAgent)
- oracle.md (src/agents/oracle.ts:createOracleAgent)
- librarian.md (src/agents/librarian.ts:createLibrarianAgent)
- explore.md (src/agents/explore.ts:createExploreAgent)
- multimodal-looker.md (src/agents/multimodal-looker.ts:createMultimodalLookerAgent)

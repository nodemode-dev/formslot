# Agents and MCP

Agents reach FormSlot three ways: the MCP server (stdio from `formslot run mcp`, which `formslot mcp` also means, or HTTP at `/mcp` on the local service), Claude Code hooks, and the command line. All three answer from the same store. FormSlot has no terminal dock: it is a program agents call, not a window that hosts them.

## Layout

| Path | What lives there |
| --- | --- |
| `core/src/mcp/tools.rs`, `core/src/mcp/schema.rs` | The 13 tools and their schemas |
| `core/src/mcp/stdio.rs`, `core/src/mcp/http.rs` | The stdio transport and `POST /mcp` on the service |
| `core/src/mcp/resources.rs`, `core/src/mcp/prompts.rs`, `core/src/mcp/completion.rs`, `core/src/mcp/page.rs` | Resources, prompts, completions, paging |
| `core/src/mcp/lookup.rs`, `core/src/mcp/curate.rs` | The lookup and curation tool bodies |
| `core/src/hook.rs`, `core/src/check.rs` | `formslot hook <event>` and the PreToolUse `formslot check` |
| `core/src/install.rs`, `core/src/connect.rs`, `core/src/agentfiles.rs` | `formslot install` and `formslot connect` |
| `plugin/formslot/hooks/hooks.json` | The hooks Claude Code runs |
| `plugin/formslot/skills/formslot-lookup/SKILL.md`, `plugin/formslot/skills/formslot-curation/SKILL.md` | The two skills written into a project |
| `plugin/formslot/agents/formslot-scout.md` | The scout subagent |
| `.claude-plugin/marketplace.json`, `plugin/formslot/.claude-plugin/plugin.json` | The Claude Code plugin marketplace entry |
| `.claude/skills/formslot-dev/SKILL.md` | The skill for changing FormSlot's own code |
| `agents/manifest.json` | The tools with their classes and the skills, written by `formslot agents sync` |

## The tools

| Tool | Title | Class |
| --- | --- | --- |
| `slot_find` | Find reusable code | Read only |
| `slot_get` | Get one slot | Read only |
| `slot_source` | Read a slot's source | Read only |
| `slot_usages` | Find usages | Read only |
| `slot_similar` | Find similar code | Read only |
| `slot_context_pack` | Build a context pack | Read only |
| `slot_conventions` | Owner rules and declines | Read only |
| `slot_status` | formslot status | Read only |
| `slot_recall` | Recall records | Read only |
| `slot_suggest` | Suggest slot candidates | Read only |
| `slot_drift` | Check slot drift | Read only |
| `slot_reindex` | Reindex a corpus | Writes FormSlot's own store only |
| `slot_remember` | Propose a record | Writes FormSlot's own store only |

The server speaks MCP revision 2026-07-28 and the handshakes of 2025-11-25, 2025-06-18, 2025-03-26 and 2024-11-05. No tool waits for approval, because none writes outside FormSlot's store. `formslot run mcp --check` prints the version and the number of tools as one JSON line.

## The hooks (Claude Code only)

| Event | Command | What it does |
| --- | --- | --- |
| SessionStart | `formslot hook SessionStart` | A map digest of the project |
| UserPromptSubmit | `formslot hook UserPromptSubmit` | Matches for the prompt |
| PreToolUse on Write, Edit, NotebookEdit | `formslot check` | Reuse note, or a block for a declined feature (`--mode warn`, `deny` or `off`) |
| PostToolUse on Write, Edit, NotebookEdit | `formslot hook PostToolUse` | An async reindex |
| SubagentStart | `formslot hook SubagentStart` | Re-injects the rules for subagents |
| Stop | `formslot hook Stop` | A duplicate audit |

## Connecting each agent program

| Program | Command | What it gets |
| --- | --- | --- |
| Claude Code | `formslot install <repo> [--mode warn\|deny] [--enable]` | The hooks merged into `.claude/settings.json`, the MCP entry in `.mcp.json`, the two skills and the scout agent, and `slots.lock.json` when the repository has none |
| Codex | `formslot connect codex <repo>` | The MCP server in the project's config.toml in its .codex folder |
| Cursor | `formslot connect cursor <repo>` | The MCP server in the project's mcp.json in its .cursor folder |
| Antigravity | `formslot connect antigravity <repo>` | The MCP server in the project's `.agents` mcp_config.json |
| Grok Build | `formslot connect grok <repo>` | The MCP server in `.mcp.json`, the same file `install` writes, so a project connected for Claude Code works in Grok Build |
| OpenCode | Not a `connect` target | Add `formslot mcp` as a local MCP server by hand |

`connect --user` writes the program's user-wide configuration instead (for Grok Build, its config.toml in the `.grok` folder of your home), `--remove` undoes it, and `--dry-run` shows the change. The Form apps on Android start FormSlot as `libformslot.so mcp` themselves ([[Android]]).

## The contract

1. Every new tool declares its class; a tool that writes outside FormSlot's store does not belong here.
2. After changing tools or skills, run `formslot agents sync`; CI runs `./formslot agents sync --check`.
3. `install` and `connect` merge and keep every other key; `setup --remove` takes out only FormSlot's own entries and saves a `.formslot-backup` copy of each file it changes.

## Related

[[Service]] · [[Manual-Agents]] · `docs/CONTRACT.md`

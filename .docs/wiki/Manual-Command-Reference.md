# Manual: Command Reference

Every command, from `formslot help` (v0.22.0). FormSlot has no keyboard shortcuts or menus; these commands are its whole interface. Put `--data-dir <path>` before any command to use another data folder. Back to [[User-Manual]].

## Setup and the service

| Command | What it does |
| --- | --- |
| `setup [--yes] [--repo PATH]... [--no-path] [--dry-run]` | Guided first-time setup |
| `setup --status` | What setup put on this computer |
| `setup --remove [--yes] [--purge] [--dry-run]` | Guided undo |
| `serve [--detach]` | Run the service until stopped |
| `start`, `stop`, `status` | Start, stop or report on the service |
| `doctor [<repo>]` | Check everything; exits 1 on a real problem |
| `version`, `help` | The version; the full list |

## Projects and code

| Command | What it does |
| --- | --- |
| `add <path> [--name N] [--ref REV]` | Index a repository |
| `corpus list`, `corpus rename <old> <new>`, `corpus move <name> <new-path>` | Manage projects |
| `reindex <name> [--ref REV]` | Index again |
| `stats <name>`, `files <name>` | Size and files |
| `symbols <name>`, `show <name> <path>#<qualified>`, `refs <name> <symbol>` | Code units and their links |
| `dupes <name>`, `dupes --across <a> <b>`, `drift <a> <b>` | Copies and how they differ |
| `family --family-json <path> [--check]` | The Form family list from formMCP's file |

## Search and packs

| Command | What it does |
| --- | --- |
| `search <query>`, `search rebuild` | Ranked results; rebuild the indexes |
| `search <query> --dense`, `dense fetch`, `dense build`, `dense status` | The dense tier (dense builds only) |
| `map <corpus> [--tokens N] [--formmap]` | The repository map |
| `pack <task> [--corpus C] [--tokens N] [--tier T1\|T4\|T16]` | A context pack |
| `eval ...`, `eval --arm model ...` | Measure recall; the model arm calls Claude Code |

## Slots and memory

| Command | What it does |
| --- | --- |
| `slot list`, `get`, `source`, `suggest`, `seed`, `refresh`, `propose`, `confirm`, `decline`, `plan`, `apply`, `drift` | See [[Manual-Slots-and-Memory]] |
| `memory ingest`, `memory list`, `memory declines` | Owner memory |
| `recall <query>`, `remember --propose <text>` | Recall and propose records |

## Agents and keys

| Command | What it does |
| --- | --- |
| `install <repo> [--mode warn\|deny] [--enable] [--dry-run]` | Connect a project to Claude Code |
| `connect codex\|cursor\|antigravity\|grok [<repo>] [--user] [--remove] [--dry-run]` | Connect another agent program |
| `run mcp` (or `mcp`) | The MCP server on stdio, started by the agent program |
| `run mcp --check` | One line with the version and the number of tools |
| `check [--mode warn\|deny\|off]`, `hook <event>` | Claude Code's hooks (run by Claude Code, not by you) |
| `agents sync [--check]` | In a source checkout, write the agents manifest |
| `key set`, `key remove [anthropic]`, `key status` | The Anthropic key |

## Related

[[Manual-Setup]] · [[Manual-Projects-and-Search]]

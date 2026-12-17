# Manual: Slots and Memory

Slots are named pieces of reusable code; memory is the rules you set for your projects. Both are what FormSlot tells your agent. Back to [[User-Manual]].

## Slots

A slot names code worth reusing: its files, their hashes at a commit, and every copy FormSlot found in your projects. FormSlot ships 26 proposed slots for the Form family's shared parts (shell CSS, panels and dialogs, toast, the prefs store, the terminal dock, the MCP server, and more).

| Command | What it does |
| --- | --- |
| `formslot slot list [--status S]` | The slots (proposed, canonical or declined) |
| `formslot slot get <id>` | One slot: files, copies and events |
| `formslot slot source <id> [--file PATH]` | Its file text at the pinned commit |
| `formslot slot suggest <corpus> [--write DIR]` | Rank code that appears in several places and draft manifests for you to review; nothing is proposed by itself |
| `formslot slot propose <file.json>` | Store a proposal |
| `formslot slot confirm <id> --owner` | Make a slot canonical (the owner only) |
| `formslot slot decline <id> --owner --reason "<text>"` | Decline it, with the reason |
| `formslot slot refresh <id> --corpus <name>` (or `--all`) | Recompute hashes and copies from a project |
| `formslot slot plan --repo <path> <id>...` | Files, targets and order for using slots in a project |
| `formslot slot apply --repo <path> <id>... [--dry-run]` | Write only slots.lock.json in that project |
| `formslot slot drift --repo <path>` | Each copy: clean, local, behind, diverged or missing |

## Memory

| Command | What it does |
| --- | --- |
| `formslot memory ingest <corpus>` | Read the project's rules, declines, HASHOUT entries and decisions |
| `formslot memory list [--kind K] [--corpus C]` | The records |
| `formslot recall "<query>" [--anchor path#symbol]` | Ranked records with a token estimate |
| `formslot remember --propose "<text>" [--kind decision\|how-to]` | Propose a record; FormSlot answers NOOP, MERGE, SUPERSEDE or ADD |
| `formslot memory declines [--check <corpus>]` | The declined features; `--check` fails when one lost its owner line |

**Declines.** A decline is a rule that something should not be built. When Claude Code tries to write it, FormSlot blocks the write and quotes the rule and its line, for example "this project declines undo history for the canvas (owner rule, CLAUDE.md line 31)". Owner rules cannot be changed by an agent; agents can only propose.

## In Substrate

Substrate's right panel has a Slots tab. Opening a file shows which slots or code units cover it, with their status; a file nothing covers shows "No slot or unit covers this file".

## Related

[[Manual-Agents]] · [[Manual-Command-Reference]]

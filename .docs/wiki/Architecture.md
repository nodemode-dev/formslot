# Architecture

FormSlot is a Rust workspace of two crates. `formslot-core` (`core/`) owns all logic: reading git, extracting code units, the SQLite store, search, slots, memory, packs, the MCP server, the hooks and the HTTP service. `formslot-cli` (`cli/`) is the thin `formslot` command that parses arguments and calls the core. There is no window; Substrate (FormSubstrate) draws the Slots panel from the same data.

## The parts

| Part | Source | Responsibility |
| --- | --- | --- |
| Configuration and discovery | `core/src/config.rs`, `core/src/discovery.rs` | Port, data folder (`--data-dir`, `FORMSLOT_DATA_DIR`, `~/.formslot`), the service file, lock and token |
| Git and indexing | `core/src/git.rs`, `core/src/corpus.rs`, `core/src/select.rs`, `core/src/hygiene.rs`, `core/src/licence.rs` | Reading objects at a pinned commit with the system git, language and role rules, secret scan, licences ([[Index-and-Store]]) |
| Code units | `core/src/symbols/`, `core/src/facts.rs`, `core/src/dedup.rs`, `core/src/related.rs` | TypeScript, Python, Rust, CSS and HTML units, the call and use graph, clone groups and drift |
| Store | `core/src/store.rs`, `core/src/migrations/` | SQLite in WAL mode with forward-only migrations |
| Search and packs | `core/src/search/`, `core/src/count.rs`, `core/src/dense/` | Lexical and graph ranking, the repo map, context packs, token counts, the optional dense tier ([[Search-and-Packs]]) |
| Slots | `core/src/slots/` | Manifests, copies, refresh, suggest, consumer plans and the lock file ([[Slots]]) |
| Memory | `core/src/memory/` | Rules, declines, HASHOUT entries, decisions, recall and proposals ([[Memory]]) |
| MCP | `core/src/mcp/` | 13 tools over stdio and HTTP, resources and prompts ([[Agents-and-MCP]]) |
| Hooks and install | `core/src/hook.rs`, `core/src/check.rs`, `core/src/install.rs`, `core/src/connect.rs`, `core/src/agentfiles.rs` | Claude Code hooks, the pre-write check, connecting agent programs |
| Service | `core/src/http.rs`, `core/src/api.rs`, `core/src/lifecycle.rs` | The loopback HTTP service, leases and idle stop ([[Service]]) |
| Setup and keys | `core/src/setup.rs`, `core/src/keys.rs` | `formslot setup` and its undo; the Anthropic key in the system password store |
| Log | `core/src/log.rs`, `core/src/redact.rs` | A redacted JSON-lines log |
| CLI | `cli/src/main.rs` and the `*_cmd.rs` files | One file per command group |
| Claude Code plugin | `plugin/formslot/` | Hooks, the `formslot-lookup` and `formslot-curation` skills, the `formslot-scout` agent |
| Data | `data/slots/`, `data/declines.json` | The 26 first-load proposed slots and the declined approaches |

## Top-level folders

| Folder | What it holds |
| --- | --- |
| `agents/` | `manifest.json`, written by `formslot agents sync` |
| `assets/` | Icons |
| `cli/`, `core/` | The two crates, each with a `HASHOUT_LOG.md` |
| `data/` | Seed slots and declines |
| `docs/` | `docs/CONTRACT.md`, `docs/GUIDE.md`, `docs/slot.schema.json`, the eval gold sets and reports in `docs/eval/` |
| `plugin/` | The Claude Code plugin |
| `setup/` | `setup/build_release`, `setup/package_skill`, `setup/notices.py` and licence texts |

## How a lookup flows

1. Claude Code is about to write a file. Its PreToolUse hook runs `formslot check`, which reads the hook JSON on standard input.
2. The core opens the store in the data folder and looks for a decline whose rule matches the write (it blocks, quoting the owner line) and for existing units or slots that cover the new code (it adds a reuse note and lets the write go on).
3. When Claude calls an MCP tool such as `slot_find`, `formslot mcp` (started by Claude Code from `.mcp.json`) answers from the same store. Retrieved code reaches the agent inside an envelope (source, slot, licence, copy verdict) after a second secret scan.
4. Indexing (`formslot add`, `reindex`) runs in the core: git objects at the commit, only blobs not seen before, units, graph, clone prints, search lists, then memory ingest when asked.

## The contract

1. All logic belongs in `formslot-core`; the CLI and any shell stay thin.
2. HTTP listens on 127.0.0.1 only and checks the token, the Host and the Origin on every request.
3. FormSlot never edits a Form app's source; it writes only its own plugin files into a repository when asked, and merges `.claude/settings.json` keeping every other key.
4. A secret is never written to any file other than the key store, the log or an error message.

## Related

[[Index-and-Store]] · [[Search-and-Packs]] · [[Agents-and-MCP]] · `docs/CONTRACT.md`

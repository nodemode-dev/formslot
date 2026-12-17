# Memory

Memory holds owner rules, declined approaches, HASHOUT entries and decisions read from a repository, each with its source line. Recall returns them ranked with a token estimate. Owner rules are read-only to agents: agents propose, nothing is deleted, and superseded records keep their validity dates.

## Layout

| Path | What lives there |
| --- | --- |
| `core/src/memory/ingest.rs` | `memory ingest <corpus>`: rules, declines, HASHOUT entries and decisions into records |
| `core/src/memory/markdown.rs`, `core/src/memory/hashout.rs` | Reading CLAUDE.md-style rules and HASHOUT logs |
| `core/src/memory/declines.rs` | Decline specs; `memory declines --check` fails when one no longer finds its owner line |
| `core/src/memory/anchors.rs` | `path#symbol` anchors |
| `core/src/memory/recall.rs` | Ranked recall |
| `core/src/memory/propose.rs` | `remember --propose`: NOOP, MERGE, SUPERSEDE or ADD |
| `core/src/migrations/010_memory_owner_guard.sql` | The store-level guard on owner records |
| `data/declines.json` | The declined approaches shipped with FormSlot |
| `core/src/memory/HASHOUT_LOG.md` | Why memory works as it does |

## How it works

`memory ingest` reads the repository's rule files and logs at the indexed commit. `recall <query>` ranks records; `--anchor path#symbol` narrows to a place. A decline blocks a matching write through the PreToolUse hook (`formslot check`), quoting the owner line. `remember --propose <text>` compares the proposal with existing records and stores it as a proposal with one of four verdicts; the MCP tool `slot_remember` does the same.

## The contract

1. Owner records cannot be changed or deleted by an agent; the database guard enforces it.
2. Every record keeps its source line, so recall can quote where a rule came from.
3. A decline whose owner line is gone must fail `memory declines --check` rather than keep blocking silently.

## Related

[[Search-and-Packs]] · [[Agents-and-MCP]] · [[Manual-Slots-and-Memory]]

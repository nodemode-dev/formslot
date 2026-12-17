# Index and Store

A corpus is one git repository indexed at one commit. FormSlot reads the repository through the system git at that commit (never the working tree), decides each file's language and role, scans for secrets, extracts code units and their edges, and keeps everything in one SQLite database in the data folder.

## Layout

| Path | What lives there |
| --- | --- |
| `core/src/corpus.rs` | add, reindex, list, stats, files, rename and move: the service layer for corpora |
| `core/src/git.rs` | The system git: `ls-tree`, `cat-file --batch`, `diff-tree` |
| `core/src/select.rs` | Language and role rules as data |
| `core/src/hygiene.rs`, `core/src/redact.rs` | Built-in secret rules, optional gitleaks, redaction of known values and key shapes |
| `core/src/licence.rs` | SPDX headers, licence files and manifests |
| `core/src/symbols/` | Extractors for TypeScript, Python, Rust, CSS and HTML, the graph and persistence |
| `core/src/facts.rs` | Per-blob facts: units, then dedup prints; links after a run |
| `core/src/dedup.rs` | Lexer, T1 to T3 clone prints, clone links, drift between corpora |
| `core/src/family.rs` | The family list read from formMCP's family.json |
| `core/src/store.rs` | SQLite in WAL mode |
| `core/src/migrations/` | Forward-only SQL migrations, `001_corpus.sql` onward |
| `core/HASHOUT_LOG.md` | Why the core is built as it is |

## How it works

`formslot add <path> [--name N] [--ref REV]` names the corpus after the folder unless `--name` is given and indexes it at HEAD. `reindex` reads only blobs not seen before, so a re-index after a few commits is quick. A file the secret scan flags is not split into units or read into memory, and units already stored for such a file are dropped on the next index (v0.18.5). `corpus rename` keeps the index, units, memory and slot copies; `corpus move` points a corpus at a moved checkout of the same repository that still contains the last indexed commit.

## The contract

1. Read git objects at a pinned commit; never read the working tree for indexed content.
2. Schema changes are a new numbered migration; existing migrations are never edited.
3. New languages are a new extractor in `core/src/symbols/` plus their rules in `core/src/select.rs`.
4. Anything stored passes the secret scan first.

## Gotchas

- A corpus needs at least one commit.
- `family --check` fails while FormSlot's copy of the family list drifts from formMCP's family.json; FormSlot keeps no family list by hand.

## Related

[[Architecture]] · [[Search-and-Packs]] · [[Slots]]

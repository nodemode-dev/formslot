# Search and Packs

Search ranks code units, slots and memory records for a query. A pack joins what a task needs (slots, memory and code excerpts) under a token budget the caller chooses, with a byte-stable prefix so a model's prompt cache keeps working.

## Layout

| Path | What lives there |
| --- | --- |
| `core/src/search/lexical.rs`, `core/src/search/index.rs`, `core/src/search/text.rs` | bm25 and trigram lists |
| `core/src/search/rank.rs` | Fusion of the lexical lists with the graph, memory and slots |
| `core/src/search/map.rs` | The PageRank repo map and FORMMAP output |
| `core/src/search/pack.rs` | P0, P1 and P2 context packs, tiers T1, T4 and T16 |
| `core/src/search/tokens.rs`, `core/src/count.rs` | Local token estimates; `--count remote` asks Anthropic's counting endpoint |
| `core/src/search/slots.rs`, `core/src/search/docs.rs` | Slot and document entries in the index |
| `core/src/dense/` | The optional dense tier: model fetch, embedding, sqlite-vec vectors |
| `core/src/eval.rs`, `core/src/eval_model.rs`, `docs/eval/` | Recall, MRR and nDCG over a gold set; the model arm |
| `core/src/search/HASHOUT_LOG.md` | Why the ranking is built as it is |

## How it works

`formslot search <query>` fuses bm25 and trigram hits with graph neighbours, memory and slots. `formslot map <corpus> [--tokens N] [--formmap]` gives the ranked repository map. `formslot pack <task> --corpus C --tokens N` fills a budget in priority order. Counting is local unless `--count remote` is given, which sends the pack text and your Anthropic key to `api.anthropic.com` (since v0.20.0 checked against bundled Mozilla roots on Android). The dense tier exists only in a build made with `--features dense`; `dense fetch --yes` downloads gte-modernbert-base (about 154 MB) from huggingface.co. The released program is built without it.

## The contract

1. Nothing in search reaches the network except `--count remote` and `dense fetch --yes`, both run only by the person.
2. A pack stays under its budget and keeps a byte-stable prefix for the same inputs.
3. Ranking changes are measured with `formslot eval` against `docs/eval/gold.jsonl` and the held-out set, and the report is added to `docs/eval/`.

## Gotchas

- `formslot search rebuild` is needed after an upgrade that changes the index.
- `eval --arm model` runs `claude -p` on your Claude Code login, costs money, and runs on macOS and Linux only.

## Related

[[Index-and-Store]] · [[Memory]] · [[Slots]]

# Slots

A slot is a manifest for code worth reusing: its files with hashes at a pinned commit, its exports and conventions, its status (proposed, canonical or declined) and every copy found across corpora. Drift says which copies are clean, local, behind or diverged. The manifest schema is `docs/slot.schema.json`.

## Layout

| Path | What lives there |
| --- | --- |
| `core/src/slots/manifest.rs` | Parsing and validating manifests |
| `core/src/slots/storage.rs` | Slots and their events in the store |
| `core/src/slots/seed.rs` | `slot seed`: importing a folder of manifests as proposed |
| `core/src/slots/refresh.rs`, `core/src/slots/copies.rs` | Hashes, lines, content hash and copies from a corpus |
| `core/src/slots/source.rs` | `slot source`: file text at the pinned commit from git objects, in the excerpt envelope |
| `core/src/slots/suggest.rs` | Ranking candidates and drafting manifests |
| `core/src/slots/consumer.rs`, `core/src/slots/lock.rs` | `slot plan`, `slot apply` and slots.lock.json in a consumer repository |
| `core/src/slots/web.rs` | Slot data for Substrate's panel |
| `data/slots/` | The 26 first-load proposed slots |
| `core/src/slots/HASHOUT_LOG.md` | Why slots work as they do |

## How it works

Slots start as proposals (`slot propose`, `slot seed`, or drafts from `slot suggest --write DIR` for the owner to review). Only the owner makes one canonical (`slot confirm <id> --owner`) or declines it (`slot decline <id> --owner --reason`). `slot refresh` recomputes hashes and copies from a corpus. In a consumer repository, `slot plan` lists files, targets and order, `slot apply` writes only slots.lock.json, and `slot drift --repo` reports clean, local, behind, diverged or missing.

## The contract

1. Agents propose; only the owner confirms or declines.
2. `slot apply` never writes source files; it records the lock.
3. `slot source` serves at most 64 KiB per file and 256 KiB in all.

## Related

[[Index-and-Store]] · [[Memory]] · [[Manual-Slots-and-Memory]]

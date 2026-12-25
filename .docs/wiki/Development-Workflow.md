# Development Workflow

How changes to FormSlot are made, checked and merged. The branch model is in `.docs/BRANCHING.md`; releases are on [[Releasing]].

## Conventions

- **Read first.** `CLAUDE.md` and `AGENTS.md`, then the HASHOUT log of the area you touch: `core/HASHOUT_LOG.md`, `cli/HASHOUT_LOG.md`, `setup/HASHOUT_LOG.md`, and the logs in `core/src/search/`, `core/src/memory/`, `core/src/slots/` and `core/src/mcp/`.
- **No comments in code.** Source stays comment-free; the reasons live in the HASHOUT logs, dated in US Eastern time.
- **Surgical edits.** One region per change, by hand; no sed, scripts, patches or bundles.
- **The engine owns all logic.** The CLI stays thin.
- **Formatting.** `cargo fmt` with `rustfmt.toml` (140 columns, imports in written order) and `cargo clippy --all-targets -- -D warnings` must pass (v0.19.1).
- **No emoji anywhere, no em dash in markdown.** CI checks both.
- **Licences.** Every new dependency, binary, model or data file gets a row in `NOTICE.md` first; FormSlot is GPL-3.0-only.
- **Tests.** No new tests until the owner asks; `cargo test` runs the existing ones.
- **Versions with dots**, and commits with no trailers. nodemode-ai's own work is committed as `nodemode-ai <mackin@nodemode.ai>`; a contributor, and any chat or agent working for one, commits under the contributor's own name and GitHub email, and nobody else's commits are re-authored, re-signed, squashed or rebased.

## Pull requests

Branch from main (`feat/<topic>`, `fix/<topic>`, `docs/<topic>`, `chore/<topic>`), open a pull request into main, and merge with a merge commit through the owner's `fpush`, never squashed. Packaging and releases belong to formcompiler.

## What CI checks

| Workflow and job | What it runs |
| --- | --- |
| `.github/workflows/ci.yml` `test` | `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, the notices generator's unit tests, `python3 setup/notices.py --check` |
| `release-linux` | `setup/build_release`, the archive and its checksums, `./formslot version`, `./formslot agents sync --check`, the launcher with cargo off PATH |
| `android` | The NDK build of `formslot-cli` for `aarch64-linux-android`, and a check that it is an aarch64 Android executable |
| `release-windows` | `setup/build_release.bat` with and without `--no-sums`, `formslot.bat version`, the launcher with cargo off PATH |
| `scripts` | Shell syntax, no em dash in tracked markdown and no emoji in tracked text |
| `.github/workflows/validate.yml` | The reference skill validator on the skills, and the plugin |

`.github/workflows/wiki.yml` publishes `.docs/wiki` after a merge to main.

## Related

[[Releasing]] · [[Troubleshooting]]

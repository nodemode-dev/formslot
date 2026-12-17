# FormSlot

FormSlot is the Form family's codebase memory for coding agents. It indexes your git repositories at exact commits into a local SQLite store and answers what is already built, where it lives and the rules it follows: code units and their call graph, slots (manifests of reusable code with every copy found), and owner memory (rules, declined approaches, decisions read from the repository). It serves that through a command line, an MCP server on stdio and HTTP, Claude Code hooks and a small HTTP service on 127.0.0.1, in as few tokens as a task needs. It has no window: its panel lives in Substrate (FormSubstrate).

**Current version:** v0.20.0 · **Stack:** Rust 2024 (`formslot-core`, `formslot-cli`), SQLite through rusqlite, the system git · **Platforms:** macOS, Windows, Linux (command-line program); Android only as a program carried inside other Form apps and in Termux

## Status at a glance

| Area | State |
| --- | --- |
| Index, search, slots, memory, packs, the CLI | Stable, released |
| MCP server (13 tools, stdio and HTTP) and Claude Code hooks | Stable, released |
| `formslot setup` guided install and `setup --remove` | Stable |
| Dense search tier | **Opt-in, off by default**; the released program is built without it |
| `eval --arm model` | Runs on macOS and Linux only |
| Android (inside form.md, form.ext, formweb, formtxt, formskills, formMCP, and in Termux) | **In testing.** CI builds the `aarch64-linux-android` program on every commit; running it inside those apps depends on their own Android builds, none checked on a device by the maintainers ([[Android]]) |
| Desktop window | **Not built, by design.** The UI is Substrate's Slots panel |
| Tests | `cargo test` in CI, plus the notices generator's tests |

## Where to go

| Page | What it covers |
| --- | --- |
| [[User-Manual]] | The user manual: setup, projects, everyday commands, agents |
| [[Getting-Started]] | Install, build from source, the download, the first project |
| [[Architecture]] | The two crates, the store, the service, how a lookup flows |
| [[Index-and-Store]] | Corpora, git reading, symbol extraction, the SQLite store and migrations |
| [[Search-and-Packs]] | Lexical and graph search, the repo map, context packs, token counts, dense search |
| [[Slots]] | Slot manifests, copies, drift, consumers |
| [[Memory]] | Owner rules, declines, HASHOUT entries, recall and proposals |
| [[Agents-and-MCP]] | The MCP tools, hooks, the plugin, connecting each agent program |
| [[Service]] | The local HTTP service, leases and idle stop |
| [[Android]] | The Android build and Termux |
| [[Development-Workflow]] | Conventions, the CI checks, branches and pull requests |
| [[Releasing]] | formcompiler, the version sites, the CHANGELOG |
| [[Troubleshooting]] | Known failure modes and their fixes |

The plain-language guide is `docs/GUIDE.md`, the full contract `docs/CONTRACT.md`, and the branch model `.docs/BRANCHING.md`.

## Editing this wiki

The source of truth is `.docs/wiki/` in this repository. Edit pages there on a `docs/*` branch and merge them through a pull request like any other change. The `wiki` workflow (`.github/workflows/wiki.yml`) publishes the folder to the GitHub wiki on every push to main that touches `.docs/wiki/`, and can be run by hand. Direct edits in the GitHub wiki UI are overwritten at the next publish, so keep changes in the repository. The GitHub wiki must have one page created by hand once before the first publish; until then the workflow stops and says so.

Changing a subsystem's contract means updating its page in the same pull request.

Formatting rules for every page: no emoji anywhere, no em dash (use an interpunct `·`, a comma, a colon or parentheses), versions written `v1.2.3` with dots, times in US Eastern.

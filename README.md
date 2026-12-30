<p align="center">
  <img src="assets/app-icon/formslot-256.png" width="128" height="128" alt="FormSlot icon">
</p>

<h1 align="center">FormSlot</h1>

<p align="center">
  <b>Codebase memory; the Form family's memory for coding agents.</b><br>
  What is already built, where it lives and the rules it follows,<br>
  served in as few tokens as the task needs. Rust and SQLite, on your own machine.
</p>

<p align="center">
  <img alt="version 0.22.1" src="https://img.shields.io/badge/version-0.22.1-eef0f4?style=flat-square">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-1.90%2B-dea584?style=flat-square&logo=rust&logoColor=white">
  <img alt="SQLite" src="https://img.shields.io/badge/SQLite-bundled-0f80cc?style=flat-square">
  <img alt="macOS, Windows, Linux" src="https://img.shields.io/badge/macOS%20%C2%B7%20Windows%20%C2%B7%20Linux-native-2f7bf5?style=flat-square">
  <img alt="License: GPL-3.0" src="https://img.shields.io/badge/license-GPL--3.0-3a3a3a?style=flat-square">
  <img alt="Status: Live - v0.22.1" src="https://img.shields.io/badge/status-Live%20--%20v0.22.1-2ea043?style=flat-square">
</p>

<p align="center">
  <a href="https://formai.tools/"><b>Download FormSlot on formai.tools</b></a> ·
  <a href="#run-it-from-source">Run it from source</a>
</p>

<p align="center">
  <img src="docs/images/formslot-hero.png" alt="Dark terminal showing formslot stats for a repository and a ranked search for toast notification" width="100%">
  <br>
  <sub>Real output: language stats for a repository, then a ranked search over its code units and slots.</sub>
</p>

<p align="center">
  <a href="#features">Features</a> ·
  <a href="#everything-in-the-box">In the box</a> ·
  <a href="#built-for-agents">Agents</a> ·
  <a href="#under-the-hood">Under the hood</a> ·
  <a href="#download">Download</a> ·
  <a href="#run-it-from-source">Run from source</a> ·
  <a href="#android">Android</a>
</p>

<table>
  <tr>
    <td width="25%" valign="top">
      <h3>Reuse, not rewrite</h3>
      Slots name the code your repositories already have, so an agent finds it before it writes a second copy.
    </td>
    <td width="25%" valign="top">
      <h3>Rules it remembers</h3>
      Owner rules, declined approaches and decisions are read from your repository and recalled with a source line.
    </td>
    <td width="25%" valign="top">
      <h3>Small context</h3>
      A pack for a task fits a token budget you choose, with a byte-stable prefix that caches well.
    </td>
    <td width="25%" valign="top">
      <h3>Agent-ready</h3>
      The same index answers the CLI, an MCP server on stdio and Claude Code hooks.
    </td>
  </tr>
</table>

## Features

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/formslot-slots.png" alt="Terminal listing slots with their copy counts, then a drift report for a repository" width="100%">
      <br><sub>Slots with copy counts, then drift of a repository against them.</sub>
      <h3>Slots and drift</h3>
      A slot is a manifest for code worth reusing, with its files, hashes and every copy found. Drift says which copies are clean, local, behind or diverged.
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/formslot-recall.png" alt="Terminal showing a recalled owner rule and the start of a context pack for a task" width="100%">
      <br><sub>A recalled owner rule, then the head of a context pack for a task.</sub>
      <h3>Memory and packs</h3>
      Recall returns ranked records with a token estimate. A pack joins the slots, memory and code excerpts a task needs under your budget.
    </td>
  </tr>
</table>

## Everything in the box

<table>
  <tr>
    <td width="33%" valign="top">
      <h4>26 first-load slots</h4>
      Shell CSS · panels and dialogs · toast · prefs store · terminal dock · MCP server · agent bridge · model manager · family laws
    </td>
    <td width="33%" valign="top">
      <h4>5 languages parsed</h4>
      TypeScript · Python · Rust · CSS · HTML, with a per-repository call and use graph
    </td>
    <td width="33%" valign="top">
      <h4>Ways in</h4>
      CLI · MCP over stdio and HTTP · Claude Code plugin and hooks · lookup skill · HTTP service on <code>127.0.0.1</code>
    </td>
  </tr>
</table>

## Built for agents

FormSlot has 13 MCP tools (`slot_find`, `slot_get`, `slot_source`, `slot_context_pack` and nine more) over the same store as the CLI and the Claude Code hooks. Eleven only read; `slot_reindex` and `slot_remember` write formslot's own store and nothing else. The server speaks MCP revision 2026-07-28 and the earlier handshake revisions back to 2024-11-05. [`agents/manifest.json`](agents/manifest.json) lists every tool with its class.

```sh
formslot add ~/code/my-repo                       # index a repository at HEAD
formslot recall "seam carving"                    # ranked memory records with a token estimate
formslot pack "add a section to the Preferences dialog" --corpus my-repo --tokens 4000
formslot run mcp                                  # MCP server on stdio, started by the agent program (formslot mcp is the same)
formslot run mcp --check                          # one line: the version and the number of tools
```

Which agent program gets what:

| Program | Command | What it gets |
|---|---|---|
| Claude Code | `formslot install <repo>` | the MCP server, the hooks, the `formslot-lookup` and `formslot-curation` skills and the `formslot-scout` agent |
| Codex | `formslot connect codex <repo>` | the MCP server, in `.codex/config.toml` |
| Cursor | `formslot connect cursor <repo>` | the MCP server, in `.cursor/mcp.json` |
| Antigravity | `formslot connect antigravity <repo>` | the MCP server, in `.agents/mcp_config.json` |
| Grok Build | `formslot connect grok <repo>` | the MCP server, in `.mcp.json` (the file `formslot install` also writes, so a project connected for Claude Code is connected for Grok Build) |

Hooks, skills and the scout agent are Claude Code's only. The other four programs reach the same 13 tools through the MCP server.

`formslot install <repo>` connects a repository to Claude Code. It merges the hooks into `.claude/settings.json` (a map digest at session start, a reuse and declined-feature check before every write, and a duplicate audit at stop), adds the MCP server to `.mcp.json`, writes the two skills and the `formslot-scout` agent into `.claude/skills` and `.claude/agents`, where Claude Code loads them, and writes `slots.lock.json` when the repository has none. The same parts are also a Claude Code plugin: `claude plugin marketplace add nodemode-dev/formslot`, then `claude plugin install formslot@formslot`. Use one route per project, not both. For work on the plugin itself, `claude --plugin-dir plugin/formslot` loads it for one session. See [`AGENTS.md`](AGENTS.md) and [`docs/CONTRACT.md`](docs/CONTRACT.md).

Nothing leaves your computer unless you run one of three commands yourself: `pack --count remote` sends the pack text and your Anthropic key to `api.anthropic.com` for a token count, `dense fetch --yes` downloads a model from `huggingface.co`, and `eval --arm model` runs `claude` on your Claude Code login. [`docs/GUIDE.md`](docs/GUIDE.md) says what each one sends, and [`SECURITY.md`](SECURITY.md) how the local service is guarded.

## Under the hood

- **Workspace:** Rust 2024 with two crates, `formslot-core` and `formslot-cli`.
- **Store:** SQLite bundled through rusqlite, with the system git reading objects at a pinned commit.
- **Search:** bm25 and trigram lists fused with the graph, memory and slots, plus a PageRank repo map.
- **Evaluated:** `formslot eval` scores recall over a 147-task gold set in [`docs/eval`](docs/eval).

<!-- formbench:start -->
## FormBench

<p>
  <a href="https://formai.tools/benchmarks/formslot/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://formai.tools/benchmarks/formslot/score-dark.svg">
      <img src="https://formai.tools/benchmarks/formslot/score.svg" alt="FormSlot's current FormBench scores: Parity and Beyond" width="720">
    </picture>
  </a>
</p>

How FormSlot compares with what it replaces and with its open rivals, check by check: [formai.tools/benchmarks/formslot](https://formai.tools/benchmarks/formslot/). The picture always shows the newest scores.
<!-- formbench:end -->

## Download

| Platform | Download | Release |
|---|---|---|
| macOS | [Download FormSlot for macOS](https://formai.tools/get/formslot/macos) | [FormSlot releases](https://github.com/nodemode-dev/formslot/releases) |
| Windows | [Download FormSlot for Windows](https://formai.tools/get/formslot/windows) | [FormSlot releases](https://github.com/nodemode-dev/formslot/releases) |
| Linux | [Download FormSlot for Linux](https://formai.tools/get/formslot/linux) | [FormSlot releases](https://github.com/nodemode-dev/formslot/releases) |

[FormCompiler](https://github.com/nodemode-dev/formcompiler) builds and signs every FormSlot release and publishes it on this repository's releases page. [`CHANGELOG.md`](CHANGELOG.md) says what each version changed.

## Run it from source

FormSlot has no window of its own: you use it from a terminal, from Claude Code, or in [Substrate](https://github.com/nodemode-dev/formsubstrate) (FormSubstrate), where its panel lives.

**Requires:** git and Rust 1.90 or later.

```sh
git clone git@github.com:nodemode-dev/formslot.git
cd formslot
./formslot_oc_install     # checks git and cargo, builds the release binary
./formslot setup          # guided first-time setup in plain language
```

On Windows use `formslot_oc_install.bat` and `formslot.bat`. New users can double-click `Install formslot.command` (macOS) or `Install formslot.bat` (Windows). The plain-language guide is [`docs/GUIDE.md`](docs/GUIDE.md).

`FORMSLOT_DATA_DIR`, or `--data-dir <path>` before the command, moves the data folder from `~/.formslot`; `FORMSLOT_PORT` moves the service port from 5645 (`0` picks a free one).

> [!IMPORTANT]
> **Status:** release. The dense search tier is opt-in and off by default. See [`docs/eval`](docs/eval) for the reports.

**Contributing:** branch from `main`, keep changes to source here, and leave packaging and releases to formcompiler. See [`CONTRIBUTING.md`](CONTRIBUTING.md), the [code of conduct](CODE_OF_CONDUCT.md) and [`AGENTS.md`](AGENTS.md).

## Android

FormSlot has no window, so it has no Android app of its own. It runs on Android in two ways.

**Inside the Form apps.** form.md, form.ext, formweb, formtxt, formskills and formMCP build FormSlot from this repository for `aarch64-linux-android` and carry it in their APK as `lib/arm64-v8a/libformslot.so`, a program of its own. The app starts it as `libformslot.so mcp` and talks to it over MCP on stdio; FormSlot is never linked into the app. Each of those APKs says so in its notices:

> The FormSlot code in Android builds of this app is licensed under GPL-3.0. Source: https://github.com/nodemode-dev/formslot

The app's own licence is unchanged. The build they run, and that CI runs on every commit, is:

```sh
NDK=/path/to/ndk/28.2.13676358/toolchains/llvm/prebuilt/linux-x86_64/bin
CC_aarch64_linux_android=$NDK/aarch64-linux-android34-clang \
AR_aarch64_linux_android=$NDK/llvm-ar \
CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$NDK/aarch64-linux-android34-clang \
  cargo build --locked --release -p formslot-cli --target aarch64-linux-android
```

The result needs only Android's own `libc`, `libm` and `libdl`, and runs on Android 14 (API 34) and newer.

**Data location.** FormSlot keeps its store in the data folder, chosen in this order: `formslot --data-dir <path> <command>` (before the command), `FORMSLOT_DATA_DIR`, `$HOME/.formslot`, then `$XDG_DATA_HOME/formslot`. An Android app process has no home folder of its own, so the Form apps set `HOME` to their private files folder when they start FormSlot, and the store lands in `<app files>/.formslot` (formskills uses `<app files>/formslot/.formslot`). It goes when the app's data is cleared or the app is removed. A host that wants another place passes `--data-dir`. Android has no password store a program can reach, so `formslot key set` keeps the Anthropic key in an encrypted file in the data folder that only the app can read, and says so. `pack --count remote` checks `api.anthropic.com` against the Mozilla root list built into FormSlot, because Android's own certificate store needs the Java runtime the app has and FormSlot does not.

**In Termux.** Agents on an Android device (Claude Code, Codex, OpenCode, Grok Build) run in [Termux](https://termux.dev), and FormSlot runs there as on Linux. Each release from 0.21.0 has it built for 64-bit Arm, Android 14 or newer: download `formslot-v<version>-android-arm64.tar.gz` from the [releases page](https://github.com/nodemode-dev/formslot/releases/latest), then in the folder that holds it:

```sh
pkg install git ripgrep
tar xzf formslot-*-android-arm64.tar.gz
cd formslot-v*-android-arm64
./formslot setup          # places formslot in $PREFIX/bin, already on PATH
```

To build it on the device instead:

```sh
pkg install git rust clang
git clone https://github.com/nodemode-dev/formslot
cd formslot
./formslot_oc_install     # builds the release binary; several minutes on a phone
./formslot setup          # places formslot in $PREFIX/bin, already on PATH
```

In Termux the data folder is `~/.formslot` in Termux's home, `formslot doctor` gives `pkg install` lines for what is missing, and `formslot install <repo>` and `formslot connect` work as on Linux.

## Repository

| Path | What it is |
|---|---|
| `core/` | `formslot-core`: index, search, slots, memory, MCP and the service |
| `cli/` | `formslot-cli`: the `formslot` command |
| `plugin/formslot/` | Claude Code plugin, hooks and the lookup skill |
| `data/` | The 26 proposed slots and the declined approaches |
| `docs/` | Contract, guide, slot schema and eval reports |
| `setup/` | Release and skill packaging scripts |

## Maintainers

| Maintainer | Role |
|---|---|
| [@nodemode-ai](https://github.com/nodemode-ai) | Owner |
| [@gbarnai](https://github.com/gbarnai) | Co-owner |

Code owners are set in [`.github/CODEOWNERS`](.github/CODEOWNERS).

## License

FormSlot is licensed under the GNU General Public License v3.0 ([`LICENSE`](LICENSE), SPDX `GPL-3.0-only`). Copyright (C) 2026 NodeAgentc, Inc. Third-party notices: [`NOTICE.md`](NOTICE.md), with the full licence texts in [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt).

# Getting Started

How to get FormSlot: the released program, or a build from source on macOS, Linux or Windows.

## Download

Released builds come from formcompiler, which builds and signs them and opens a draft release `vX.Y.Z` on this repository (https://github.com/nodemode-dev/formslot/releases). The download links are on formai.tools:

| Platform | Where |
| --- | --- |
| macOS (Apple silicon and Intel) | https://formai.tools/get/formslot/macos (a signed disk image with `Install formslot.command`) |
| Windows x64 | https://formai.tools/get/formslot/windows |
| Linux x64 | https://formai.tools/get/formslot/linux |

There is no Android APK for FormSlot ([[Android]]).

## Build from source

**Requires:** git and Rust 1.90 or later. Claude Code to use the hooks.

### macOS and Linux

```sh
git clone git@github.com:nodemode-dev/formslot.git
cd formslot
./formslot_oc_install     # checks git and cargo, builds the release binary
./formslot setup          # guided first-time setup in plain language
```

### Windows

```bat
formslot_oc_install.bat
formslot.bat setup
```

New users can double-click `Install formslot.command` (macOS) or `Install formslot.bat` (Windows) instead.

The launcher `./formslot` (`formslot.bat` on Windows) rebuilds the release binary (formslot-cli under the cargo target folder) when a source file is newer than the binary and cargo is on PATH, then runs it; the first run takes a few minutes. Run heavy builds on a shared machine under a lock.

## The first project

1. `./formslot setup`, and when it asks for project folders, give a git repository with at least one commit.
2. Open a terminal in that project, run `claude`, and approve the formslot server when Claude Code asks.
3. Later projects: `formslot add <path>`, then `formslot install <path>`.

## Where things are kept

| Setting | Default | What |
| --- | --- | --- |
| `--data-dir <path>` (before the command) or `FORMSLOT_DATA_DIR` | `~/.formslot` (`$XDG_DATA_HOME/formslot` when `HOME` is unset) | The store, the service file, the log, hook state |
| `FORMSLOT_PORT` | 5645 | The service port on 127.0.0.1; 0 picks a free one |
| `FORMSLOT_IDLE_MINUTES` | 10 | The service stops after this many idle minutes; 0 turns it off |
| `FORMSLOT_LEASE_SECONDS` | 90 | How long a lease lasts without a heartbeat |
| `FORMSLOT_GITLEAKS_BIN`, `FORMSLOT_RG_BIN`, `FORMSLOT_CURL_BIN` | found on PATH | Optional programs |

## Build a release locally

`setup/build_release` (`setup/build_release.bat` on Windows) is the script formcompiler runs; `--dmg` on macOS also packs a disk image into the dist folder.

## Next

[[Architecture]] · [[User-Manual]] · [[Development-Workflow]]

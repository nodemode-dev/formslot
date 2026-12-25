# Changelog

Versions are written `vX.Y.Z` with dots. Dates are US Eastern. Each section is written from `git log`; the reasons behind a change are in the `HASHOUT_LOG.md` beside the code. This file starts at 0.16.0; earlier versions are in the git history.

## 0.22.1 · 2026-12-25

FormSlot commands wait for each other, and agents get code as it stands in the file more often.

### Changed
- Only one FormSlot process indexes at a time. `formslot add`, `reindex` and `setup` say that they wait for the other one, for 30 minutes at most, and then do their work. The service and the `slot_reindex` tool wait 30 seconds and then say that another FormSlot process is indexing.
- `formslot setup --remove` also removes the skills and the scout agent of an earlier FormSlot from a project that was moved. A file you changed stays, whatever you changed in it.

### Fixed
- A second FormSlot command no longer stops with "database is locked" while a large project is being indexed.
- The reindex that runs after Claude Code writes a file now waits for its turn, and a failure is written to `formslot.log`. Before, it could fail without a word and leave the index behind.
- Two FormSlot commands started at the same moment after an install or an upgrade both work. Before, one could stop with "table already exists".
- After you move a project or start with a new data folder, `formslot install` updates its own skills and scout agent again. Before, it said you had changed them by hand and never updated them.
- `formslot install` leaves a skill or agent file alone when it is saved in an encoding other than UTF-8. Before, it wrote its own text over it.
- A function call after a name such as `secret_key`, and a long CSS class that starts with `sk-`, reach your agent as written where the code shows what they are. Before, they were replaced by `[redacted by formslot]`.
- In a source checkout, a failed build no longer stops a FormSlot that was built before: the launcher says so and runs that one. On Windows, `formslot.bat` builds only when a source file is newer, not on every command.
- `formslot eval --arm model` no longer sends a stop signal to a process group that has already ended.
- The README, the guide and `formslot help` say that `formslot install` creates `slots.lock.json`, and the contributing guide names the sealed key file.

## 0.22.0 · 2026-12-22

One command for the MCP server in every Form app, and no key in plain text.

### New
- `formslot run mcp` starts the MCP server, the same words as in every other Form app. `formslot mcp` keeps working, so nothing you connected needs changing.
- `formslot run mcp --check` prints one line with the version and the number of tools, and stops.

### Changed
- On a computer with no system password store, and on Android, the Anthropic key is now kept in an encrypted file instead of a plain one. A key saved by an earlier version is encrypted and its plain copy deleted the next time you run `formslot key status` or use the key. If you go back to an earlier version, save the key again.

## 0.21.0 · 2026-12-21

FormSlot for Android is a download now, for the agents that run in Termux.

### New
- Each release has `formslot-v<version>-android-arm64.tar.gz`: the command line program for Termux on 64-bit Arm, Android 14 or newer, with its plugin, notices and checksums. Unpack it and run `./formslot setup`; there is nothing to compile on the device.
- `setup/build_release --android` makes that file, with the same NDK the Form apps use.

## 0.20.0 · 2026-12-15

FormSlot runs on Android, as its own small program inside the Form apps that offer coding agents there, and in Termux.

### New
- `--data-dir [folder]` before any command chooses the data folder for that run, the same as `FORMSLOT_DATA_DIR`. A Form app on Android passes its own private folder this way.
- When `HOME` is not set, as in an Android app's process, the data folder falls back to `XDG_DATA_HOME`.
- Termux: `formslot setup` puts `formslot` in `$PREFIX/bin` and shows the `pkg install` lines for `git` and `ripgrep` instead of the desktop install lines.
- A release build for Android on 64-bit Arm (Android 14 or newer), made by CI with the same NDK the Form apps use.

### Fixed
- Android: counting tokens with your Anthropic key works. It checks the server's certificate against the bundled Mozilla roots there, since the platform's own check needs a Java runtime that a program on Android does not have.
- `formslot mcp` now stops with one plain line naming `--data-dir` when its data folder cannot be made, instead of failing after the agent has connected.

### Changed
- The Form apps that carry FormSlot on Android say in their notices that the FormSlot code is GPL-3.0, with where its source is. FormSlot's own licence is unchanged.

## 0.19.1 · 2026-12-11

- For contributors: `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` both pass, and CI now runs them. A `rustfmt.toml` follows the code's own width (140 columns, imports in written order); `cargo fmt` wrote the remaining places in one commit of its own. The clippy errors on Rust 1.97 were fixed site by site with no change in behaviour; three functions with eight or nine arguments keep them under a function-level allow.
- Nothing changes in the program itself.

## 0.19.0 · 2026-12-11

- Grok Build is the fifth agent program. `formslot connect grok [<repo>]` adds the formslot MCP server to the project's `.mcp.json`, the file Grok Build reads in Claude Code's format; a project already connected with `formslot install` works in Grok Build as it is, and `connect grok --remove` disconnects it for both. `--user` writes `~/.grok/config.toml` instead, changing nothing else in it.
- `formslot doctor` and the first step of `formslot setup` look for `grok` too, also in its own install folder (`~/.grok/bin`; on Windows `%USERPROFILE%\.grok\bin` or `%LOCALAPPDATA%\Programs\grok`), and show Grok's official install line when it is missing. Setup still installs nothing.
- On Windows, the install line shown for Cursor is Cursor's Windows line, `irm 'https://cursor.com/install?win32=true' | iex`.
- On Windows, a program formslot finds and starts (`claude` in `eval --arm model`, `gitleaks`, `rg`, `curl`) is never handed to the command interpreter with words it would change: an npm shim such as `claude.cmd` starts as the script it names, a path with a space is given by its short name, and otherwise formslot says why and names the `FORMSLOT_<NAME>_BIN` setting that points at the program's `.exe`. The prompt of `eval --arm model` stays on standard input. The model arm itself still runs on macOS and Linux only.
- `formslot connect --user` finds your home folder the way setup does, so on Windows the entry lands in your user profile even when a shell has set `HOME` elsewhere.
- The README shows the family's Live status badge and names Grok Build in the agent table; the guide, the contract and the development skill name it too.

## 0.18.5 · 2026-11-29

- Files the secret scan flags are no longer split into search units or read into memory, and units already stored for such files are dropped on the next index.
- Redaction covers more key shapes: AWS keys starting `ASIA`, fal keys, and a value after a name such as `aws_secret_access_key`.
- Deleting the data folder in `formslot setup --remove` also deletes the files formslot writes there that it used to leave and call someone else's: `keys.json`, the key file `anthropic.key`, `agent_files.json`, the rotated log `formslot.1.log`, and the temporary files their writers leave if stopped part way.
- `formslot setup --remove` still keeps your Anthropic key in the system password store, since it is yours, and now says so at the start and under Kept in the summary, with the command that deletes it. `formslot key remove` also accepts the name, as `formslot key remove anthropic`. The guide says the same.
- `formslot key status`, and the key check in `setup --remove`, no longer create an empty data folder again after the removal deleted it.

## 0.18.4 · 2026-11-25

- FormSlot can be installed from FormPortal on Linux. The Linux release gains a `.zip` of the same folder the `.tar.gz` holds; FormPortal reads a Linux `.zip` and not a `.tar.gz`, so until now it said "Not built for this computer yet". The `.tar.gz` is still there for a download by hand.
- Nothing changes in the program itself, or on macOS and Windows.

## 0.18.3 · 2026-11-25

- With another program on port 5645, `formslot start` now says so and how to choose another port, where it only said the service exited. `formslot doctor` reports the same as a warning; before, it found nothing wrong.
- A contributing guide and a code of conduct. The README links both.
- Two notes in the engine log and the gold set no longer carry a path from the machine that wrote them.

## 0.18.2 · 2026-11-22

- This changelog. Every release commit from here on adds a section.
- The development skill and the README say that a release adds its changelog section.

## 0.18.1 · 2026-11-22

- `formslot eval --arm model` exits 1 on Windows before anything starts and says so. On Windows it could not stop a `claude` run that passed its time limit, or make its exported copy of the project read-only. The other arms run on Windows.
- `setup/build_release` stops on macOS when the program was built with the dense feature, which a signed macOS release cannot load.
- The guide's macOS line leads with opening the signed disk image. CLAUDE.md names the family list formslot reads, formMCP's `family.json`.

## 0.18.0 · 2026-11-22

- New `formslot connect codex|cursor|antigravity [<repo>] [--user] [--remove] [--dry-run]`: adds the formslot MCP server to that agent program's own configuration and changes nothing else in the file. The README has a table of which program gets what. Hooks, skills and the scout agent are Claude Code's only.
- `formslot doctor` and `formslot setup` look for all four agent programs: `claude`, `codex`, `cursor-agent` and `agy`.
- The hook matchers follow Claude Code's current events and tools: a forked session gets the digest, and a notebook write is checked. Run `formslot install <repo>` again to update a project connected earlier; a matcher you changed yourself is left alone.
- `formslot hook` no longer lists PreCompact, which did nothing.
- The lookup skill names `slot_status` first and the new tools. New `formslot-curation` skill for the owner: from `slot suggest --write DIR` to a confirmed slot. `formslot install` brings it.
- The scout agent also calls `slot_status` and `slot_recall`, and never a tool that writes.
- For people working on formslot: a development skill in `.claude/skills/formslot-dev`, `setup/package_skill` takes a skill folder, and a `validate` workflow runs the official skill and plugin validators.

## 0.17.0 · 2026-11-22

- The MCP server speaks revision 2026-07-28, which has no handshake, beside the handshake revisions back to 2024-11-05, on stdio and on `POST /mcp`. `server/discover` is answered.
- An `initialize` with a version the server does not know is answered with 2025-11-25, the newest handshake revision, where it was 2025-06-18.
- `POST /mcp` reads `MCP-Protocol-Version`: an unsupported value is 400.
- `slot_source` and `slot_context_pack` declare a result size of 200,000 characters, so Claude Code keeps their text in the conversation instead of writing it to a file.
- Four new tools, 13 in all: `slot_recall`, `slot_remember` (stores a proposal for the owner; cannot make a rule), `slot_suggest` and `slot_drift`. Each returns the same JSON as its command.
- New `formslot agents sync [--check]` writes `agents/manifest.json`, the list of tools with their classes and the skills. The check workflow fails while it differs.

## 0.16.6 · 2026-11-22

- `formslot install <repo>` also writes the `formslot-lookup` skill and the `formslot-scout` agent into the project, where Claude Code loads them. It updates its own earlier text and leaves a file you changed. `formslot doctor <repo>` reports both files, and the guided undo removes what install wrote.
- A marketplace file, so the plugin can also be installed with `claude plugin marketplace add nodemode-dev/formslot` and `claude plugin install formslot@formslot`. Use one route per project.
- The README's release links open this repository's releases.

## 0.16.5 · 2026-11-22

- The guide, the README and the contract name the three commands that send data and what each sends: `pack --count remote`, `dense fetch --yes` and `eval --arm model`. Nothing else leaves the computer.
- New `formslot key set`, `key remove` and `key status`: the Anthropic key is kept in the system password store, or in a file only you can read where the computer has none. Status never reads the password store.
- New `SECURITY.md`. NOTICE lists `claude` among the programs found on the system.

## 0.16.4 · 2026-11-22

- `formslot.bat` runs a built program when cargo is not on PATH, as `formslot` does.
- Both launchers build and run in `CARGO_TARGET_DIR` when it is set, where the installers already built.
- `.gitignore` lists only what this repository makes.

## 0.16.3 · 2026-11-22

- A check workflow, `ci.yml`, that formcompiler waits for before it builds a commit.
- `setup\build_release.bat --no-sums` writes no checksum file that signing would make wrong.
- `setup/build_release --dmg` signs the program when a signing identity is set and packs a disk image the notary takes.

## 0.16.2 · 2026-11-22

- The README follows the family template, with screenshots, icons and app names (5 November).
- The editor formslot works with is named FormSubstrate, and the application is Substrate. The evaluation corpus id keeps its earlier name.

No commit on `main` carries 0.16.1: the history goes from 0.16.0 to 0.16.2.

## 0.16.0 · 2026-11-01

- `formslot slot suggest` proposes new slots from duplicate clusters the store already found. It keeps drafts already in the folder and cannot clash on long ids.
- The dense list reorders code units only, so it no longer pushes owner rules and declines out of the results.
- `slot_context_pack` reaches the model as text, `slot_conventions` keeps owner rules, and structured results carry more.
- The slot term table is cached per process and rebuilt when a slot changes, also when a manifest is saved within the same second.
- The contract records the MCP result shapes that reach Claude Code.

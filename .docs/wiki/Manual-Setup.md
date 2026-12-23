# Manual: Setup, Settings and Undo

Installing FormSlot, the guided setup, its settings, updating it, and taking it all away again. Back to [[User-Manual]].

## Install

You need git and Claude Code (and Rust to build from source). FormSlot never installs other programs for you; it shows the exact command for anything missing.

- **macOS:** open the disk image and double-click `Install formslot.command`. If macOS refuses, right-click it, Open, then Open again (once).
- **Windows:** double-click `Install formslot.bat`. If SmartScreen shows "Windows protected your PC", choose More info, then Run anyway.
- **Any system, one command:** in the FormSlot folder run `./formslot_oc_install` (on Windows `formslot_oc_install.bat`). It offers the guided setup at the end.

## The guided setup

`formslot setup` (or `formslot` alone on a terminal) walks through six short steps: it checks this computer, puts `formslot` on your PATH, starts the service, indexes your projects and connects Claude Code. Press Enter to accept the answer in [brackets]; Ctrl+C leaves at any time with nothing half-done. It is safe to run again.

| Option | What it does |
| --- | --- |
| `--yes` | Accept every default |
| `--repo PATH` | A project to index and connect (repeatable) |
| `--no-path` | Do not add the PATH line |
| `--dry-run` | Show what would happen |
| `--status` | List what setup put on this computer, changing nothing |

## Settings

FormSlot has no preferences dialog; its settings are environment variables and one option:

| Setting | Default | What it does |
| --- | --- | --- |
| `--data-dir <folder>` (before the command) | | The data folder for this run; wins over the variable |
| `FORMSLOT_DATA_DIR` | `~/.formslot` | Where FormSlot keeps everything |
| `FORMSLOT_PORT` | 5645 | The service port; 0 lets the system pick |
| `FORMSLOT_IDLE_MINUTES` | 10 | Stop the service after this many idle minutes; 0 never |
| `FORMSLOT_LEASE_SECONDS` | 90 | How long a client's lease lasts without a heartbeat |
| `FORMSLOT_GITLEAKS_BIN`, `FORMSLOT_RG_BIN`, `FORMSLOT_CURL_BIN` | | Paths of optional programs |
| `formslot install <repo> --mode warn` or `deny` | warn | Whether a reuse finding only warns or blocks the write |

**The Anthropic key** for `pack --count remote`: `formslot key set` reads it from standard input and saves it in the system password store (in an encrypted file only you can read where there is none); `formslot key status` and `formslot key remove anthropic`.

## The service

The service starts when something needs it and stops after ten idle minutes. `formslot start`, `formslot stop` and `formslot status` do it by hand.

## Updating

After installing a new version (setup restarts a running service), read each project again: `formslot reindex <name>`, `formslot memory ingest <name>`, `formslot search rebuild`.

## Undoing everything

`formslot setup --remove` is a guided undo, each step asked and skippable: disconnect projects (only FormSlot's entries; backups saved as `.formslot-backup` files), stop the service, remove the PATH lines, remove the program, and last, defaulting to No, delete the data folder. `--yes` never deletes your data; `--yes --purge` does. Your Anthropic key is kept; remove it with `formslot key remove anthropic` first if you want it gone.

## Related

[[Manual-Projects-and-Search]] · [[Manual-Command-Reference]]

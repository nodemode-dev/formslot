# Manual: Projects and Search

Adding projects (FormSlot calls each one a corpus), finding code in them, and building short briefings for a task. Back to [[User-Manual]].

## Projects

| Command | What it does |
| --- | --- |
| `formslot add <path> [--name N] [--ref REV]` | Index a git repository at a commit (HEAD by default). The name is the folder's unless you give one |
| `formslot corpus list` | Your projects with their commit, folder and remote |
| `formslot reindex <name>` | Read it again after new commits; only new files are read |
| `formslot corpus rename <old> <new>` | A new name inside FormSlot; everything is kept. A name is 1 to 64 letters, digits, `.`, `_` or `-` |
| `formslot corpus move <name> <new-path>` | The folder moved on disk; then run `reindex`. The new folder must be a checkout of the same repository |
| `formslot stats <name>` | Files, lines and bytes by language, roles and licences |
| `formslot files <name> [--role R] [--language L]` | The indexed paths |

FormSlot reads the committed code, not your unsaved changes. It never changes your project's source.

## Finding code

| Command | What it does |
| --- | --- |
| `formslot search "<query>" [--corpus C] [--limit N]` | Ranked code units, slots and memory records |
| `formslot symbols <name> [--lang L] [--kind K] [--exported]` | The code units found (functions, classes, styles and so on) |
| `formslot show <name> <path>#<qualified>` | One unit, what it calls and who uses it |
| `formslot refs <name> <symbol>` | Everything that points at a name |
| `formslot dupes <name>` | Copied and near-copied code; `--across <a> <b>` between two projects |
| `formslot drift <a> <b>` | How shared code differs between two projects |
| `formslot map <corpus> [--tokens N]` | A ranked map of the repository; `--formmap` writes a FORMMAP.md under 150 lines |

Add `--json` to most commands for machine-readable output.

## Context packs

`formslot pack "<task>" --corpus <name> --tokens 4000` builds a short briefing for a task: the slots, rules and code excerpts it needs, under the token budget you give. `--tier T1`, `T4` or `T16` picks how much to include. The token count is worked out on your computer; `--count remote` asks Anthropic instead and sends the pack text and your key.

## Related

[[Manual-Slots-and-Memory]] · [[Manual-Command-Reference]]

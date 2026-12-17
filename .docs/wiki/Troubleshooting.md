# Troubleshooting

Known failure modes, from `docs/GUIDE.md`, the CHANGELOG and the HASHOUT logs, each with its fix. `formslot doctor` checks git, the data folder and its modes, the service, the store, optional tools and that the hooks find FormSlot, and exits 1 on a real problem.

| Symptom | Cause and fix |
| --- | --- |
| Claude Code does not use FormSlot ("MCP not approved") | Run `claude` in the project and approve the formslot server; `formslot install <path> --enable` connects it again and pre-approves it |
| "formslot: command not found" | Open a new terminal; the PATH line applies to new windows. `formslot setup --status` shows which shell file has it |
| Windows PATH | Setup adds the formslot folder under your local Programs folder to the user PATH; reopen the terminal or sign out and in |
| The service is not running | `formslot status`, then `formslot start` |
| Port 5645 in use | Start with another `FORMSLOT_PORT`, or 0 for a free one, and use the same value for later commands |
| `formslot mcp` fails as soon as the agent connects | Since v0.20.0 it stops at once with one line naming `--data-dir` when the data folder cannot be made; give a writable folder |
| A project folder was moved | `formslot corpus move <name> <new-path>`, then `formslot reindex <name>` |
| Results look stale after an upgrade | `formslot reindex <name>`, `formslot memory ingest <name>`, `formslot search rebuild` |
| A decline no longer blocks | `formslot memory declines --check <corpus>` fails when a decline lost its owner line |
| Windows: a program FormSlot starts is refused by the command interpreter | Since v0.19.0 FormSlot says why and names the `FORMSLOT_<NAME>_BIN` setting to point at the program's exe |
| `cargo fmt --check` or clippy fails in CI | Run `cargo fmt` and `cargo clippy --all-targets -- -D warnings` locally (v0.19.1) |
| `./formslot agents sync --check` fails in CI | Run `formslot agents sync` and commit `agents/manifest.json` |
| `setup --remove` left your Anthropic key | By design: it is yours. `formslot key remove anthropic` deletes it |

## Related

[[Getting-Started]] · [[Service]] · [[Manual-Setup]]

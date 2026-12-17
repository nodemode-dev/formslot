# Manual: Using FormSlot with Agents

What you see in Claude Code, and connecting the other agent programs. Back to [[User-Manual]].

## Claude Code

`formslot install <project>` (setup does it for the projects you give it) connects a project. Then run `claude` in the project once and approve the formslot server.

FormSlot speaks up only when it matters:

- **At the start of a session**, Claude gets a short map of the project.
- **The reuse note.** Before Claude writes code, FormSlot checks whether something like it exists and tells Claude, for example "ui.control-rows already covers a function named buildControlRows (src/ui/control-rows.ts, line 42). Consider reusing it." The write is not blocked (unless you installed with `--mode deny`). The same note is not repeated for an identical write.
- **A decline** blocks a write that would rebuild something you declined, quoting your rule.
- **After a write**, FormSlot reindexes in the background; **at the end**, it checks for new duplicates.

Claude can also ask FormSlot directly through its 13 tools: find reusable code, get a slot, read its source, find usages and similar code, build a context pack, read owner rules and declines, recall records, propose a record, suggest slots and check drift.

## Codex, Cursor, Antigravity and Grok Build

| Program | Command |
| --- | --- |
| Codex | `formslot connect codex /path/to/project` |
| Cursor | `formslot connect cursor /path/to/project` |
| Antigravity | `formslot connect antigravity /path/to/project` |
| Grok Build | `formslot connect grok /path/to/project` |

Each adds FormSlot to that program's own settings file in the project and changes nothing else. `--user` instead of a folder connects every project; `--remove` undoes it. Grok Build reads the same `.mcp.json` as Claude Code, so a project connected with `install` already works there. These programs get the tools but not the automatic notes, which come from Claude Code's hooks.

OpenCode has no `connect` command; add `formslot mcp` to its MCP servers by hand.

## Related

[[Manual-Slots-and-Memory]] · [[Agents-and-MCP]]

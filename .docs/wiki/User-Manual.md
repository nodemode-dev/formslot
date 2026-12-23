# User Manual

This is the FormSlot user manual: how to use it, written for the person running it rather than for a developer. FormSlot keeps a small, private memory of your projects on your own computer (the code that already exists, where it lives, and the rules you have set) and tells your coding agent about it, so the agent reuses code instead of writing it again and leaves alone what you have declined. It has no window: you use it from a terminal, through Claude Code and other agent programs, and in Substrate's Slots panel. The plain-language guide in the repository is `docs/GUIDE.md`; these pages follow it and the program's own `formslot help` (v0.22.0).

## What leaves your computer

Nothing, unless you run one of three commands yourself: `formslot pack "<task>" --count remote` (sends the pack text and your Anthropic key to api.anthropic.com for a token count), `formslot dense fetch --yes` (downloads a search model from huggingface.co; only in builds made with the dense feature, which the released program is not), and `formslot eval --arm model` (runs `claude` on your Claude Code login, which costs money). FormSlot has no account, no telemetry and no update check. What it tells Claude Code becomes part of your Claude Code conversation.

## Pages of this manual

- [[Manual-Setup]]: installing, the guided setup, settings, updating and undoing everything
- [[Manual-Projects-and-Search]]: adding projects, searching, maps and context packs
- [[Manual-Slots-and-Memory]]: reusable slots, owner rules, declines and recall
- [[Manual-Agents]]: what you see in Claude Code, and connecting Codex, Cursor, Antigravity and Grok Build
- [[Manual-Android-and-Termux]]: FormSlot on an Android device
- [[Manual-Command-Reference]]: every command

## Common tasks

**Set up for the first time**
1. Run the installer for your system, or `./formslot_oc_install` in the downloaded folder.
2. Answer the guided setup; give it your project folders.
3. In each project run `claude` once and approve the formslot server.

**Add another project**
1. `formslot add /path/to/project`
2. `formslot install /path/to/project`

**Find existing code before writing it**
`formslot search "colour row" --corpus <name>`

**Brief an agent on a task**
`formslot pack "add a section to the dialog" --corpus <name> --tokens 4000`

**See what setup did, or undo it**
`formslot setup --status`, then `formslot setup --remove`.

## When something goes wrong

Run `formslot doctor`: it checks git, the data folder, the service, the store and the hooks, and explains any problem. More on [[Troubleshooting]].

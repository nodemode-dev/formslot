# Manual: Android and Termux

FormSlot has no Android app to install. On an Android device it works in two ways, both **in testing**. Back to [[User-Manual]].

## Inside the Form apps

Some Form apps for Android (form.md, form.ext, formweb, formtxt, formskills and formMCP) carry FormSlot inside them and start it for their agents. You do nothing: it keeps its memory in that app's private storage. FormSlot itself saves no files for you on Android; when you save a file, the app you are in asks where through Android's save sheet (ACTION_CREATE_DOCUMENT).

## In Termux

If you run Claude Code, Codex, OpenCode or Grok Build in Termux, download `formslot-v<version>-android-arm64.tar.gz` from the [releases page](https://github.com/nodemode-dev/formslot/releases/latest) (v0.21.0 and later; 64-bit Arm, Android 14 or newer), then:

1. `pkg install git ripgrep`
2. `tar xzf formslot-*-android-arm64.tar.gz`, then `cd formslot-v*-android-arm64`
3. `./formslot setup`, which puts `formslot` on Termux's PATH

Or build it there:

1. `pkg install git rust clang`
2. `git clone https://github.com/nodemode-dev/formslot`, then `cd formslot`
3. `./formslot_oc_install` (several minutes on a phone)
4. `./formslot setup`, which puts `formslot` on Termux's PATH

Everything then works as on Linux: the data folder is `~/.formslot` in Termux's home, `formslot doctor` shows the `pkg install` lines for anything missing, and `formslot install` and `formslot connect` connect your projects.

## Related

[[Manual-Setup]] · [[Android]]

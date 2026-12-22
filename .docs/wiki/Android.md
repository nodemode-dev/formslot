# Android

FormSlot has no Android app and no android folder. Since v0.20.0 it runs on Android in two ways: as a program carried inside other Form apps, and in Termux. It is **in testing** there: CI builds and checks the Android program on every commit, but the apps that carry it have not been run on a physical device by the maintainers.

## Inside the Form apps

form.md, form.ext, formweb, formtxt, formskills and formMCP build FormSlot from this repository for `aarch64-linux-android` and carry it in their APK as `libformslot.so` in the arm64-v8a library folder, a program of its own. The app starts it as `libformslot.so mcp` and talks to it over MCP on stdio; FormSlot is never linked into the app. Those apps' notices say the FormSlot code is GPL-3.0 with a link to this repository. The build they run, and that CI's `android` job runs:

```sh
NDK=/path/to/ndk/28.2.13676358/toolchains/llvm/prebuilt/linux-x86_64/bin
CC_aarch64_linux_android=$NDK/aarch64-linux-android34-clang \
AR_aarch64_linux_android=$NDK/llvm-ar \
CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$NDK/aarch64-linux-android34-clang \
  cargo build --locked --release -p formslot-cli --target aarch64-linux-android
```

The result needs only Android's own libc, libm and libdl and runs on Android 14 (API 34) and newer. CI checks that it is an aarch64 Android executable, then packs it with `setup/build_release --android` and keeps the archive as the `formslot-android-arm64` artifact.

**Data folder.** An app process has no home folder, so the app passes `--data-dir` (or sets `HOME` to its private files folder) and the store lands in the app's private storage. When `HOME` is unset FormSlot falls back to `XDG_DATA_HOME`. `formslot mcp` stops with one plain line naming `--data-dir` when its folder cannot be made.

**Saving.** FormSlot writes no user files on Android; it keeps only its store in the folder the app gives it. Any file a person saves (ACTION_CREATE_DOCUMENT) is the carrying app's own save path, not FormSlot's.

**Token counts.** `pack --count remote` checks the server's certificate against bundled Mozilla roots on Android, because the platform's own check needs a Java runtime a plain program does not have (v0.20.0).

## In Termux

Claude Code, Codex, OpenCode and Grok Build on an Android device run in Termux, and FormSlot runs there as on Linux. From v0.21.0 each release has `formslot-v<version>-android-arm64.tar.gz` for 64-bit Arm and Android 14 or newer: unpack it and run `./formslot setup`. To build it on the device instead:

```sh
pkg install git rust clang
git clone https://github.com/nodemode-dev/formslot
cd formslot
./formslot_oc_install
./formslot setup          # places formslot in $PREFIX/bin
```

The data folder is `~/.formslot` in Termux's home; `formslot doctor` gives `pkg install` lines for what is missing, and `install` and `connect` work as on Linux.

## Related

[[Manual-Android-and-Termux]] · [[Agents-and-MCP]]

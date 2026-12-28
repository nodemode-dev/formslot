# Releasing

FormSlot builds nothing for release in its own repository. formcompiler (nodemode-dev/formcompiler) builds, signs and drafts every release from its entry for FormSlot. This repository's job is to land a version bump on main with CI green.

## The release flow

1. Work lands on main through pull requests merged with a merge commit.
2. The last commit of a series is `chore(release): vX.Y.Z`, changing every version site and adding the CHANGELOG section.
3. The owner's `fpush` signs the commits and merges the pull request when CI passes.
4. The owner runs `formai-build`, which creates or moves `compile_vX.Y.Z` to main's head; nobody pushes a `compile_v*` branch by hand.
5. formcompiler reads the version from `Cargo.toml`, waits for CI on that commit, and builds macOS (Apple silicon and Intel) with `setup/build_release --dmg`, Linux x64 with `setup/build_release`, and Windows x64 with `setup/build_release.bat --no-sums`. Its `android` extra runs `setup/build_release --android` and attaches the Termux program as `formslot-v<version>-android-arm64.tar.gz`; the apps that carry FormSlot still build their own copy.
6. formcompiler opens a draft release `vX.Y.Z` on this repository; the owner reviews and publishes it.

## Version sites

The v0.20.0 release commit (`git show --stat 33911e9`) changed:

| File | What changes |
| --- | --- |
| `Cargo.toml` | `[workspace.package]` version (formcompiler reads it here) |
| `Cargo.lock` | The `formslot-core` and `formslot-cli` packages |
| `plugin/formslot/.claude-plugin/plugin.json` | The plugin version |
| `README.md` | The version badge and the `Live - vX.Y.Z` status badge |
| `CHANGELOG.md` | The newest section |

A release that changes a skill or the scout agent under `plugin/formslot/` also adds the SHA-256 of the new text to that file's `released` list in `core/src/agentfiles.rs`. Without it, a later version calls that text one it does not know in every project that has moved.

## The CHANGELOG

Newest first, a `## X.Y.Z · YYYY-MM-DD` heading, then New, Fixed and Changed, written for the people who use FormSlot.

## Related

[[Development-Workflow]] · [[Getting-Started]]

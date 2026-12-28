# Branching Model

How work reaches FormSlot's main branch and becomes a release. One owner and a co-owner, with agents doing much of the work on branches: the process is light, and every change still lands through a pull request.

## The branches

```
main ────●──────────●──────────●────────── always releasable; releases are cut from here
          \        / \        /
           feat/... fix/... docs/...        work branches, short-lived, merged with a merge commit
```

| Branch | Role | Rules |
|---|---|---|
| `main` | The release branch | Always releasable. CI (`.github/workflows/ci.yml` and `.github/workflows/validate.yml`) must pass. No force-push |
| `feat/<topic>` | New capability | Branch from main, pull request back to main |
| `fix/<topic>` | Bug fix | Branch from main, pull request back to main |
| `docs/<topic>` | README, guide, contract, wiki, logs only | Branch from main, pull request back to main |
| `chore/<topic>` | Tooling, scripts, dependencies, CI | Branch from main, pull request back to main |
| `compile_vX.Y.Z` | Release trigger for formcompiler | Created or moved only by the owner's `formai-build`; never pushed by hand |

There is no `dev` branch.

## Workflow

1. `git switch main && git pull`, then `git switch -c fix/<topic>`.
2. Commit in small steps with Conventional Commits and the version in the summary, for example `fix: ... (v0.20.0)`. nodemode-ai's own work is committed as `nodemode-ai <mackin@nodemode.ai>`; a contributor, and any chat or agent working for one, commits under the contributor's own name and GitHub email, and nobody else's commits are re-authored, re-signed, squashed or rebased. No trailers. No emoji in commit messages.
3. Push and open a pull request into main. The owner's `fpush` signs the commits and opens and merges the pull request.
4. Merge with a merge commit. Never squash and never rebase-merge.
5. Releasing: the last commit of a series is `chore(release): vX.Y.Z`, raising every version site ([wiki: Releasing](wiki/Releasing.md)). After it lands on main, the owner runs `formai-build`, and formcompiler builds and drafts the release.

## Versioning

Semver. Versions and tags read `v` then three dot-separated integers (`v0.20.0`). Tags belong to main only; formcompiler sets them at the gated commit.

## GitHub protection settings

Set once under Settings, Branches for `main`: require a pull request before merging, require the CI checks to pass, allow merge commits, block force pushes and deletions.

## Keeping branches healthy

- Rebase or merge main into your branch when it drifts; resolve conflicts on the branch.
- Branches live days, not weeks.
- The wiki is edited in `.docs/wiki/` on a `docs/*` branch, never in the GitHub wiki UI.

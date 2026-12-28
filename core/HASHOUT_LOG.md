# HASHOUT_LOG · core · formslot

Living log for `formslot-core`. Source files stay comment-free; what they would have said lives here.

Current build version: v0.10.1
Last updated: 2026-10-30 · Phase S5

## Org-navi-map

```text
core/
  Cargo.toml        package manifest, dependencies
  HASHOUT_LOG.md    this log
  src/
    lib.rs          module list, Result, VERSION, CONTRACT
    config.rs       port and data folder
    discovery.rs    lock, service.json, token, pid check
    http.rs         the std-only loopback server and its checks
    api.rs          the route table: health and the corpus routes
    log.rs          the redacted JSON line log
    redact.rs       secret shapes and known values
    git.rs          the system git CLI: ls-tree, cat-file --batch, diff-tree
    store.rs        SQLite in WAL mode, forward-only migrations
    select.rs       language and role rules as data
    hygiene.rs      built-in secret rules, optional gitleaks
    licence.rs      SPDX header, licence file, manifest
    corpus.rs       add, reindex, list, stats, files: the service layer
    family.rs       the family list from formMCP's family.json
    facts.rs        per-blob facts: symbols then dedup prints; link after a run
    dedup.rs        lexer, T1 to T3 prints, clone links, drift
    symbols/
      mod.rs        Unit, Reference, Import, extract, stable_id, sig8
      typescript.rs ts, tsx and js walker
      python.rs     python walker
      rust.rs       rust walker, tauri commands
      css.rs        custom properties and selectors
      html.rs       element ids, inline script and style
      persist.rs    store: per-blob unit, ref and import rows
      graph.rs      link: per-corpus edges
    migrations/
      001_corpus.sql  corpus, blob, file, licence, findings, family, meta
      002_symbols.sql unit, unit_ref, unit_import, edge, blob.facts
      003_dedup.sql   unit_print, clone_group, clone_member, clone_pair
      004_facts_family.sql  blob.facts_family, the grammar family facts were read with
      005_related.sql       related_pair, the related band
      006_slots.sql         slot, slot_file, slot_event (log: src/slots/HASHOUT_LOG.md)
      007_slot_status.sql   slot status triggers (same log)
      008_memory.sql        memory_record, memory_event (log: src/memory/HASHOUT_LOG.md)
    related.rs      the related band: similar and same_name pairs across corpora
    slots/          slot manifests, store, refresh, copies, lockfile, consumer drift (own log: src/slots/HASHOUT_LOG.md)
    memory/         memory records: ingest, declines, anchors, proposals, recall (own log: src/memory/HASHOUT_LOG.md)
    search/         search, repo map and context packs (own log: src/search/HASHOUT_LOG.md)
    mcp/            the MCP server: tools, resources, prompts, completion, HTTP and stdio (own log: src/mcp/HASHOUT_LOG.md)
    check.rs        the PreToolUse check: declined features and reuse (section "hooks, check and install" below)
    hook.rs         the other hook events: SessionStart, UserPromptSubmit, PostToolUse, SubagentStart, Stop
    install.rs      formslot install: settings, .mcp.json and slots.lock.json merges
    jsonedit.rs     text-level JSON edits that keep key order and layout
      009_search.sql        search_unit, unit_fts, unit_tri, memory_fts (same log)
      010_memory_owner_guard.sql  wider owner-record triggers (log: src/memory/HASHOUT_LOG.md)
```

## Table of contents

- lib.rs
- config.rs
- discovery.rs
- http.rs
- api.rs
- log.rs
- redact.rs
- Cargo.toml
- serve and the discovery file
- git.rs
- store.rs
- migrations/001_corpus.sql
- select.rs
- hygiene.rs
- licence.rs
- corpus.rs
- family.rs
- facts.rs
- symbols
- migrations/002_symbols.sql
- dedup.rs
- migrations/003_dedup.sql
- migrations/004_facts_family.sql
- review fixes v0.4.1
- related.rs and migrations/005_related.sql (v0.5.0)

## lib.rs

### lib.rs · module list
- refers-to: core/src/lib.rs :: Result, VERSION, CONTRACT
- kind: rationale
- logged: v0.2.0 · 2026-10-30

`Result` carries a plain `String` error, the family pattern from formMCP: every message is a sentence a person can read, and nothing in an error may hold a secret. `CONTRACT` is the contract number in `docs/CONTRACT.md` and is returned by `/api/health` so a client can refuse a service that speaks another number. The S1 file lists only the modules that exist in S1; the corpus modules are added to it by hand as they land.

## config.rs

### config.rs · port
- refers-to: core/src/config.rs :: port, DEFAULT_PORT
- kind: explainer
- logged: v0.2.0 · 2026-10-30

5645 is formslot's HTTP port in the family block 5640 to 5649. `FORMSLOT_PORT` overrides it; `0` is allowed and asks the system for a free port, which is how a second data folder or a test run avoids a clash. A value that is not a number falls back to 5645. The port actually bound is what the discovery file holds.

### config.rs · data_dir
- refers-to: core/src/config.rs :: data_dir, corpus_db, log_file
- kind: explainer
- logged: v0.2.0 · 2026-10-30

`FORMSLOT_DATA_DIR`, else `~/.formslot` (`USERPROFILE` on Windows). The folder is created on first use with mode 0700 on unix. Files inside get 0600 where they are created (lock, discovery, log); `corpus.sqlite` gets its mode from the store in S2.

### config.rs · data_dir_path without HOME, and --data-dir (v0.20.0)
- refers-to: core/src/config.rs :: data_dir_path, DATA_DIR_ENV; cli/src/main.rs :: take_data_dir; cli/src/mcp_cmd.rs :: run
- kind: rationale
- logged: v0.20.0 · 2026-12-15

The order is now `FORMSLOT_DATA_DIR`, then `HOME` or `USERPROFILE` plus `.formslot`, then `XDG_DATA_HOME/formslot`, then `./.formslot`; an empty variable counts as unset (an empty `HOME` used to give `./.formslot` by accident). An Android app process has no `HOME` of its own. Every Form app that carries `libformslot.so` sets one for the child (form.md's `Engine.kt` passes `HOME` = `filesDir` and `TMPDIR` = `cacheDir` to its server, which formslot inherits; formskills' `FormSlot.kt` sets `HOME` and `XDG_DATA_HOME` to `filesDir/formslot`; formMCP, form.ext, formweb and formtxt set `HOME` too), so today the data folder is `<HOME>/.formslot` inside the app's private storage. `XDG_DATA_HOME` is the next place because formskills already passes it; it is never consulted on a desktop where `HOME` is set, so desktop paths do not move.

`formslot --data-dir <path> <command>` is the explicit form a host can pass: it must come before the command, is made absolute against the current folder, and is written to `FORMSLOT_DATA_DIR` for this process before anything else runs (one thread, so `set_var` is sound), so `serve --detach`, hooks and any program formslot starts see the same folder. Decided against a per-command flag: every command reads the data folder, and a flag only some commands took would be the kind of drift the help text cannot show. `formslot mcp` now stops with a plain line naming `--data-dir` and `FORMSLOT_DATA_DIR` when the folder cannot be made (an app that started it with the read-only `/` as its current folder and no `HOME`), instead of answering `initialize` and failing on the first tool call with an SQLite error.

## discovery.rs

### discovery.rs · lock
- refers-to: core/src/discovery.rs :: acquire_lock
- kind: rationale
- logged: v0.2.0 · 2026-10-30

One service per data folder is enforced by an exclusive advisory lock on `service.lock`, using `File::try_lock` from std (stable since Rust 1.89, so no crate and no libc). The operating system drops the lock when the process dies, so a crash never leaves a stuck lock. `Ok(None)` means another process holds it. The caller must keep the returned `File` alive for as long as the service runs.

### discovery.rs · write
- refers-to: core/src/discovery.rs :: write, read, remove
- kind: explainer
- logged: v0.2.0 · 2026-10-30

`service.json` is written to `service.json.tmp` with mode 0600, synced, then renamed over the real name, so a reader never sees half a file and the token is never readable by another user, not even briefly. It is written after the listener is bound so the port in it is the real one. `read` refuses a file whose `format` is not `formslot.service`.

### discovery.rs · pid_alive
- refers-to: core/src/discovery.rs :: pid_alive
- kind: rationale
- logged: v0.2.0 · 2026-10-30

No libc crate: on Linux a process exists when `/proc/<pid>` does; elsewhere on unix `ps -p <pid>` decides; on Windows `tasklist` is searched for the pid. A pid can be reused by another program after a crash, so a live pid is evidence, not proof; the token and the health call are what prove the service.

### discovery.rs · now_rfc3339
- refers-to: core/src/discovery.rs :: now_rfc3339
- kind: explainer
- logged: v0.2.0 · 2026-10-30

UTC time as RFC 3339 without a date crate, using the civil-from-days algorithm (days since 1970-01-01 shifted to 0000-03-01, 400-year eras). Whole seconds only.

### discovery.rs · new_token
- refers-to: core/src/discovery.rs :: new_token
- kind: warning-context
- logged: v0.2.0 · 2026-10-30

32 bytes from the system random source through getrandom 0.4 (`getrandom::fill`), hex encoded to 64 characters, new on every start. If the system source fails the function stops the program rather than fall back to a weak token.

## http.rs

### http.rs · server shape
- refers-to: core/src/http.rs :: start, Server, handle
- kind: rationale
- logged: v0.2.0 · 2026-10-30

Adapted from formMCP's `http.rs` (GPL-3.0-only, same owner): a std `TcpListener` bound to 127.0.0.1 only, polled non-blocking so `Server::stop` can end it, one thread per connection, 30 second read timeout, `Connection: close`. No async runtime and no HTTP crate. Port 0 binds a free port and `Server.port` reports the real one. The router is a plain `fn(&Request) -> Reply` so the engine owns every route and the server owns every check.

### http.rs · checks and their order
- refers-to: core/src/http.rs :: handle, host_ok, origin_ok, same
- kind: rationale
- logged: v0.2.0 · 2026-10-30

Order: Host (421), Origin when present (403), bearer token (401), then the route. The Host check stops DNS rebinding, the Origin check stops a web page from calling the service, and the token stops other local programs. Host and Origin are compared in full against `127.0.0.1:<port>` and `localhost:<port>` (with `http://` for Origin) using the port actually bound. The token is compared in constant time over equal-length strings. The token is also registered with the redactor so a stray copy in any logged string is hidden.

### http.rs · limits
- refers-to: core/src/http.rs :: read_request, BODY_MAX, HEADERS_MAX
- kind: warning-context
- logged: v0.2.0 · 2026-10-30

Bodies are at most 1 MiB (413 above that) and header lines together at most 64 KiB. Each line is read through a `take` of the room left, so a single line without a newline cannot grow past the limit before it is refused (v0.2.1; before that `read_line` buffered the whole line first). Chunked bodies are refused with 400: every client sends a Content-Length. A request target that does not start with `/` is 400. Host, Origin, Authorization, Content-Length and Transfer-Encoding may each appear once; a second copy is 400, so a request cannot pass with a forged first Host and a good last one (v0.2.1). Errors are always `{"error","message"}`.

### http.rs · connections
- refers-to: core/src/http.rs :: start
- kind: todo
- logged: v0.2.1 · 2026-10-30

One thread per connection with a 30 s read timeout that restarts on every read and no cap on connections. Any local program can hold many slow connections open. A connection cap and a total per-request deadline are planned for the phase that exposes `/mcp` (S8), when clients other than the command line and subform's engine start connecting.

### http.rs · what is logged
- refers-to: core/src/http.rs :: refuse
- kind: warning-context
- logged: v0.2.0 · 2026-10-30

A refusal logs the reason word and the status only. The token, the body and the query string are never given to the log.

## api.rs

### api.rs · route
- refers-to: core/src/api.rs :: route
- kind: explainer
- logged: v0.2.0 · 2026-10-30

One match on the method and the path split into segments, so `/api/corpus/<id>/stats` binds the id without a router. Routes: `GET /api/health`, `GET /api/corpus`, `POST /api/corpus` (body `path`, optional `ref`), `POST /api/corpus/<id>/reindex`, `GET /api/corpus/<id>/stats`; everything else 404. The id segment is a corpus name or its number, passed straight to `corpus`. A missing or non-JSON body on a POST is 400, and so is a `path` that is not absolute (a relative one would resolve against the service's working folder; v0.2.1); an engine error is 422 with the engine's sentence. Not done yet (review, low): an unknown corpus is 422 rather than 404, and a known path with the wrong method is 404 rather than 405; both wait for the contract revision that S8 brings. Each request opens the store itself (a rusqlite connection is not Sync, and WAL lets readers run beside a writer); index runs take the `INDEXING` mutex so two runs never hold write transactions at once. Indexing answers only after the run, which takes about 2.6 s for formvis in a release build.

## log.rs

### log.rs · record
- refers-to: core/src/log.rs :: record
- kind: explainer
- logged: v0.2.0 · 2026-10-30

One JSON object per line in `formslot.log` with mode 0600, fields `t` (milliseconds), `event`, `pid` and the caller's fields, every string passed through `redact::value` before it is written. At 1 MiB the file is renamed to `formslot.1.log` and a new one starts. Write failures are ignored: logging must never stop the service.

## redact.rs

### redact.rs · shapes and known values
- refers-to: core/src/redact.rs :: SHAPES, remember, text, value
- kind: rationale
- logged: v0.2.0 · 2026-10-30

Copied from formMCP's `redact.rs` with the mark changed to `[redacted by formslot]` and without formMCP's skipping of `blob` and `data` keys, since formslot has no base64 media to spare. Known values (the access token, 8 characters or more) are replaced first, longest first; then token shapes: private key blocks, `fmd_`, Anthropic and OpenAI keys, GitHub tokens, Slack, AWS, Google, JWTs, and a keyword (bearer, token, api key, secret, password) followed by 20 or more token characters, which keeps the keyword. A bare 64-hex string is not a shape, so commit ids and SHA-256 digests are never hidden. Regex keeps its default features: without them the `(?i)` shape is dropped silently.

## Cargo.toml

### Cargo.toml · dependencies
- refers-to: core/Cargo.toml :: dependencies
- kind: rationale
- logged: v0.2.0 · 2026-10-30

serde and serde_json for the wire; sha2 0.10 and rusqlite 0.41 (bundled SQLite, so no system library) are for the S2 store and are listed now so the lockfile is stable; getrandom 0.4 for the token; regex 1 for redaction. sha2 stays on 0.10 to match the family; 0.11 exists. Edition 2024 and rust-version 1.90 come from the workspace; `File::try_lock` needs 1.89.

## serve and the discovery file

### cli serve · exit and the discovery file
- refers-to: cli/src/main.rs :: serve
- kind: warning-context
- logged: v0.2.0 · 2026-10-30

Removal of `service.json` when the service stops cannot be done on SIGTERM or Ctrl-C with std alone: there is no signal handler in std and no libc or signal crate is allowed in S1. The file is removed when `Server::wait` returns, which only happens on an orderly stop. After a kill the file stays; `formslot status` reports it stale by the dead pid, and the next `serve` removes it once it holds the lock. A signal handler is a todo for a later phase.

## git.rs

### core/src/git.rs · Repo
- refers-to: core/src/git.rs :: Repo
- kind: rationale
- logged: v0.2.0 · 2026-10-30

Every git read goes through the system git CLI with std::process::Command: no git library is linked, so the git licence (GPL-2.0 only) never reaches the formslot binary, and what an agent sees from git is exactly what formslot indexes. Each call sets GIT_TERMINAL_PROMPT=0, LC_ALL=C and GIT_OPTIONAL_LOCKS=0 and passes the repository with -C. Revisions that came from outside are always passed after --end-of-options and peeled with ^{commit}, so a revision name can never be read as an option. Nothing writes to the repository. `remote_url` passes the origin URL through `without_credentials`, which drops any `user:password@` part of a `scheme://` URL before it is stored or returned, so a token embedded in a remote never reaches the database or an API answer (v0.2.1, found in review); scp-style `git@host:path` remotes have no credentials and are kept as they are. A folder that is not a git repository (substrata v2.11.1 as uploaded has no `.git`) is refused with git's own message; formslot indexes commits, not loose folders.

### core/src/git.rs · Repo::ls_tree
- refers-to: core/src/git.rs :: Repo::ls_tree
- kind: explainer
- logged: v0.2.0 · 2026-10-30

Runs `git ls-tree -r -z -l` and splits on NUL, then on the first TAB: left of it are mode, kind, oid and the padded size, right of it is the raw path. The -l form is used instead of --format because %(objectsize) as a format atom was not verified on the minimum git (B03). Submodule entries (mode 160000) and anything that is not a blob are dropped here, so no later stage can read a submodule by mistake.

### core/src/git.rs · decode_path
- refers-to: core/src/git.rs :: decode_path
- kind: warning-context
- logged: v0.2.0 · 2026-10-30

Git paths are bytes, not text. The path is stored as lossy UTF-8; when lossy conversion changed anything, the original bytes are kept as lowercase hex in `path_hex` (an Option, None for the normal case). Two different non-UTF-8 paths can collapse to the same lossy string; the file table keys on the lossy path, so one of the two would win. None exists in the test corpora; the hex column is there so a later phase can detect and handle it.

### core/src/git.rs · BlobReader
- refers-to: core/src/git.rs :: BlobReader
- kind: explainer
- logged: v0.2.0 · 2026-10-30

One long-lived `git cat-file --batch` child per index run. The reader writes `<oid>\n`, reads the `<oid> <type> <size>` header line, then exactly `size` bytes and the trailing LF; a `missing` header yields None. The process is killed and reaped on drop, so a failed run leaves no child behind. Blobs are read whole into memory; the caller refuses anything over 32 MiB before asking.

### core/src/git.rs · Repo::changed
- refers-to: core/src/git.rs :: Repo::changed
- kind: explainer
- logged: v0.2.0 · 2026-10-30

`git diff-tree -r --raw --no-renames -z <from> <to>` emits records `:oldmode newmode oldoid newoid status` and then the path as a separate NUL token. Because it compares two trees, ancestry does not matter, so a force-pushed or rebased head needs no special case. The raw layout was marked "not verified" in B03; it was checked against a scratch repository with an added, a modified and a deleted file. Old and new modes are returned so the caller can tell a file turned into a submodule.

## store.rs

### core/src/store.rs · Store
- refers-to: core/src/store.rs :: Store::open
- kind: rationale
- logged: v0.2.0 · 2026-10-30

One SQLite file, opened in WAL mode with foreign keys on, synchronous NORMAL and a 5000 ms busy timeout (A04). The file is created with mode 0600 before SQLite touches it, and SQLite gives the -wal and -shm files the same mode. Migrations are forward-only SQL strings embedded with include_str!, applied one transaction each and recorded in `PRAGMA user_version`; there is no migration framework. A later phase that needs FTS or vectors adds 002 and later files to the MIGRATIONS array.

## migrations/001_corpus.sql

### core/src/migrations/001_corpus.sql · blob
- refers-to: core/src/migrations/001_corpus.sql :: blob
- kind: rationale
- logged: v0.2.0 · 2026-10-30

`blob` is keyed on (object_format, oid), never oid alone, because the same bytes hash differently in a SHA-1 and a SHA-256 repository (B03). The sha256 column is the cross-format content digest. `spdx_header` and `spdx_doc` cache what was learned when the blob was read (an SPDX header in the file, or the licence named by a LICENSE or manifest file) so a re-index can rebuild every file's licence without reading anything again. `blob_finding` holds secret-scan findings per blob and never any secret text: only the rule id, the line and a sha256 fingerprint of the matched string. The per-corpus `scan_finding` table is rebuilt from it by joining on the files of the corpus.

### core/src/migrations/001_corpus.sql · file
- refers-to: core/src/migrations/001_corpus.sql :: file
- kind: explainer
- logged: v0.2.0 · 2026-10-30

`file` is the manifest of one corpus at its head: one row per tracked path with oid, mode, size, language, role and licence. `commit` is quoted because it is an SQL keyword. Rows for generated, mirror and binary-by-extension files exist with no matching blob row (they are listed, not read), so every join to `blob` is a LEFT JOIN and their line count counts as zero. `licence` and `scan_finding` are derived tables and are rebuilt on every index run.

## select.rs

### core/src/select.rs · SKIP_RULES
- refers-to: core/src/select.rs :: SKIP_RULES
- kind: rationale
- logged: v0.2.0 · 2026-10-30

Role rules are data: an array of Rule values (prefix, directory segment, suffix, exact names, excluded names), first match wins, and the array order is the precedence. SKIP_RULES hold the path-only roles that decide whether a blob is read at all: mirror (`.agents/skills/` only while `.claude/skills/` exists in the same tree), generated (lockfiles, the generated skill references commands.md, tools.md, tool-map.md and command-map.md, licenses/*.html, minified files) and vendored (third_party, vendor, node_modules). Generated and mirror files are the token traps in B06: the skill mirror alone is 523 KB stored twice, and commands.md is 233 KB. Vendored files are read, since only reading generated, mirror and binary-by-extension files is skipped.

### core/src/select.rs · CONTENT_RULES
- refers-to: core/src/select.rs :: CONTENT_RULES
- kind: explainer
- logged: v0.2.0 · 2026-10-30

Applied only after the skip rules and the binary test: log (CHANGELOG.md, HASHOUT_LOG.md anywhere), data (TypeScript files under an i18n directory except index.ts and loader.ts, and JSON files under a data directory), doc (anything under docs or .docs, and md, mdx and txt files) and then source for everything else. A file is binary when its extension is in the binary table, or when a NUL byte appears in its first 8000 bytes once read. Binary-by-extension files are not read; this is a deliberate extension of the "generated and mirror are not read" rule so images, fonts and model weights are never pulled through the pipe.

### core/src/select.rs · language
- refers-to: core/src/select.rs :: language
- kind: explainer
- logged: v0.2.0 · 2026-10-30

Language is the extension looked up in a table (ts, tsx, js, py, rs, css, html, md, json, toml, yaml, sh, wgsl); everything else, including files without an extension such as the launcher scripts, is "other". It is independent of role: a locale table is language ts and role data.

## hygiene.rs

### core/src/hygiene.rs · scan_text
- refers-to: core/src/hygiene.rs :: scan_text
- kind: rationale
- logged: v0.2.0 · 2026-10-30

A built-in rule set, so indexing needs no external binary: AWS access keys, GitHub tokens (ghp_, gho_, ghu_, ghs_, ghr_ and github_pat_), Slack xox tokens, PEM private key headers, Anthropic sk-ant- keys, OpenAI sk- keys, fal keys (uuid, colon, 32 hex), a generic `api_key = "..."` assignment, and 40 or more hex characters within 24 characters after the whole word secret or token. A RegexSet over the whole text decides in one pass whether any line needs a closer look. A finding is the rule id, the 1-based line and the sha256 of the matched string; the match itself is dropped immediately and never stored, logged or returned. The first version of the hex rule matched "tokenizer" in the model-hash table of formvis (18 false findings); it now requires word boundaries around secret and token. Expect false positives from the generic rule on placeholder values in documentation.

### core/src/hygiene.rs · scan_with_gitleaks
- refers-to: core/src/hygiene.rs :: scan_with_gitleaks
- kind: todo
- logged: v0.2.0 · 2026-10-30

Optional and not part of the index run. When a gitleaks binary is in FORMSLOT_BIN_DIR or on PATH, `scan_with_gitleaks(tree)` runs `gitleaks dir <tree> --report-format json --report-path - --redact` over a whole working tree and returns path, rule, line and a fingerprint of path:rule:line (never the secret, because of --redact). It was not run in S2: gitleaks is not installed on the build machine, so the flags are from the B08 notes and gitleaks 8.30 usage and need one real run before the CLI exposes them. gitleaks is MIT and a separate process, so it needs only a NOTICE row if it is ever bundled.

## licence.rs

### core/src/licence.rs · Index::resolve
- refers-to: core/src/licence.rs :: Index::resolve
- kind: rationale
- logged: v0.2.0 · 2026-10-30

Order of evidence for one file: an SPDX-License-Identifier header in its first 30 lines (a line that is only a comment marker, the tag and an SPDX-shaped expression, so code that merely contains the words, such as this module's own regex, is not read as a header; v0.2.1), then the nearest LICENSE, LICENCE or COPYING file walking up the tree (matched against a small table by its first 3000 characters), then the nearest package.json, Cargo.toml or pyproject.toml license field, else "unknown" with source `unknown`. The sources are recorded as header, licence_file, manifest and unknown. Consequence of that order: a package.json that declares ISC inside a tree whose root LICENSE is MIT is itself reported as MIT, because the licence file wins over the manifest. Unknown means no copy; the verdict mapping is a later phase.

### core/src/licence.rs · licence_text_spdx
- refers-to: core/src/licence.rs :: licence_text_spdx
- kind: warning-context
- logged: v0.2.0 · 2026-10-30

Matching is a table of lowercase phrases that must all appear in the first 3000 characters after whitespace is collapsed. Order matters: AGPL, then LGPL 3 and 2.1, then GPL 3 and 2, then Apache, MPL, BSD-3 before BSD-2, MIT, ISC, Unlicense, CC0. It names the family and the version, nothing more: a licence file with extra clauses or an exception (for example GPL with a linking exception) is reported as the plain licence. The result is stored on the blob, so a blob first seen under a name that is not a licence or manifest file never gets a document licence, even if the same bytes are later seen as LICENSE.

### licence.rs · licence cached per blob
- refers-to: core/src/corpus.rs :: store_blob; core/src/licence.rs :: Index::resolve
- kind: todo
- logged: v0.2.1 · 2026-10-30

Found in review and left for S5, when slots first depend on licences: `spdx_doc` is computed with the path of whichever file read the blob first, while the blob row is keyed by object id only. Identical bytes at a path with a different licence-file or manifest role can get a stale document licence. The fix is to keep both interpretations (as a licence file and as a manifest) on the blob, or to resolve them per path in the licence rebuild.

## corpus.rs

### core/src/corpus.rs · index
- refers-to: core/src/corpus.rs :: index
- kind: explainer
- logged: v0.2.0 · 2026-10-30

One index run is one transaction. Order, after B08: resolve the revision, list the tree (ls-tree), decide which paths to touch (all of them, or only the diff-tree paths when the corpus already has a head of the same object format and the diff succeeds), then for each touched path: skip it if its role says not to read it, reuse it if the blob is already known, otherwise read it through the BlobReader, sniff binary, count lines, hash it, scan text for secrets, read any SPDX header and any licence or manifest content, and store the blob. An untouched path that is skipped by its role is counted as skipped; any other untouched path is looked up in `blob` and counted as reused only when its blob is stored, otherwise it is read now. That lookup matters when a file's skip status flips without the file changing (for example `.agents/skills` stops being a mirror when `.claude/skills` is deleted): before v0.2.1 such files were counted as reused and never read. A repeat run at the same commit still reports read 0. The run opens its transaction with BEGIN IMMEDIATE and re-reads the corpus head and object format inside it before planning, so a command-line run and a service run cannot plan against a stale head or fail with a busy snapshot (v0.2.1). Afterwards removed paths are deleted, every row's commit is set to the new head, roles are recomputed from path, tree and blob (so a mirror becomes a mirror when `.claude/skills` first appears), and the licence and scan_finding tables are rebuilt for the corpus. Counters: listed is the whole tree, read is blobs pulled from git, reused is files whose blob was already stored, skipped is files not read (generated, mirror, binary by extension, over 32 MiB, or missing), secrets is findings in newly read blobs.

### core/src/corpus.rs · Stats
- refers-to: core/src/corpus.rs :: Stats
- kind: warning-context
- logged: v0.2.0 · 2026-10-30

Stats follow the CONTRACT field names. Two points the contract leaves open: `corpus` is the whole Corpus object, not just its name; and lines are the sum of stored blob line counts, so generated, mirror and binary files contribute bytes but zero lines. Line counts count a final line without a newline, so they can exceed `wc -l` by one per such file. Language and role counts include every tracked file, whatever its role.

### core/src/corpus.rs · add
- refers-to: core/src/corpus.rs :: add
- kind: explainer
- logged: v0.2.0 · 2026-10-30

A corpus is named after the base name of the repository top level; adding a path that is already a corpus re-indexes it, and adding a different path whose base name is taken is an error rather than a silent rename. Lookup accepts the name or the numeric id, which is what the HTTP route `/api/corpus/<id>/...` passes. The remote is `remote.origin.url` and may be None.

## family.rs

### core/src/family.rs · load_family_json
- refers-to: core/src/family.rs :: load_family_json
- kind: explainer
- logged: v0.2.0 · 2026-10-30

Reads the formMCP family list (format `formmcp-family`, format_version 1) and keeps the eight fields id, app, name, kind, summary, repository, launcher and state; the extra keys (released, mcp) are ignored on purpose, so the stored list does not drift when formcompiler adds fields. The apps are sorted by id before comparison. The list is never hand-kept: `write_family` replaces the whole `family` table and `check` returns true only when the table equals the file exactly, which is what `formslot family --check` reports. Until a formcompiler checkout is available, `formslot family` reads formMCP's generated file (`--family-json`); `--compiler` arrives when the owner shares formcompiler.

## facts.rs

### core/src/facts.rs · index_blob
- refers-to: core/src/facts.rs :: index_blob, stale, VERSION
- kind: rationale
- logged: v0.4.0 · 2026-10-30

The one place where per-blob facts are made: S3's `symbols::extract` and `symbols::store`, then S4's `dedup::fingerprint` over the same units as plain spans and `dedup::store`, then `blob.facts` is set to `VERSION`. Facts belong to the blob, not to a corpus, so identical bytes in two repositories are extracted once. Languages without an extractor still get `facts = VERSION` so they are never re-read. `stale` is true when a stored text blob carries an older `VERSION`, which is what makes a database from v0.2.x pick up symbols on its next run without a separate migration step: bumping `VERSION` re-reads every text blob once. The two phases only meet here and in `link`; neither module imports the other.

### core/src/facts.rs · link
- refers-to: core/src/facts.rs :: link
- kind: explainer
- logged: v0.4.0 · 2026-10-30

Runs after every index run, inside its transaction: `symbols::link` rebuilds the corpus's `edge` rows from its file manifest, and `dedup::link` rebuilds the clone tables across all corpora, because a clone pair can span two repositories and a new head of one changes pairs with every other.

### core/src/corpus.rs · facts hook
- refers-to: core/src/corpus.rs :: store_blob, process_entry, index
- kind: explainer
- logged: v0.4.0 · 2026-10-30

`store_blob` calls `facts::index_blob` for every new text blob. `process_entry` reads a known text blob again when `facts::stale` says its facts are older than `facts::VERSION` and counts it as read. The untouched-path check in `index` counts a path as reused only when its blob is binary or already has current facts. After the licence rebuild, `index` calls `facts::link`. Measured on 2026-10-30: a database written by v0.2.1 re-read 1,786 text blobs on its first v0.4.0 run (7.4 s for formvis) and read 0 on the next.

## symbols

### core/src/symbols/mod.rs · extract
- refers-to: core/src/symbols/mod.rs :: extract
- kind: explainer
- logged: v0.4.0 · 2026-10-30

One parser per call, one tree-sitter walk per language module. The language string is the S2 string from `select::language`. `ts` uses the TypeScript grammar; `tsx` and `js` both use the TSX grammar because plain JavaScript files in the corpus carry JSX and TSX is a superset for them. Unknown languages return None, and `facts::index_blob` then marks the blob done so it is not retried. Grammar crates and tree-sitter were checked together: ABI 14 for typescript, tsx and html, 15 for python, rust and css, all accepted by tree-sitter 0.27.1.

### core/src/symbols/mod.rs · Cx::unit
- refers-to: core/src/symbols/mod.rs :: Cx::unit
- kind: rationale
- logged: v0.4.0 · 2026-10-30

A unit's signature is the source from the start of the unit to the start of its body, whitespace collapsed and cut at 300 characters. The body is what identity must survive editing, so everything before it (modifiers, name, generics, parameters, return type, decorators for Python, the `export` keyword for TypeScript) is the signature and feeds `sig8`. Consequence worth knowing: adding or removing `export` changes the stable id. For multi-declarator `const a = 1, b = 2` statements the second and later declarators start at the declarator, not the statement, so the first declarator's text does not leak into their signature.

### core/src/symbols/mod.rs · stable_id
- refers-to: core/src/symbols/mod.rs :: stable_id; core/src/symbols/mod.rs :: sig8
- kind: explainer
- logged: v0.4.0 · 2026-10-30

The id is `formslot <repo> <path>#<qualified>~<sig8>` per research A01. It is derived on demand from stored columns and never stored itself, so a change to the format needs no migration. sig8 is the first four bytes of sha256 over the whitespace-normalised signature, as eight hex characters. Two units with the same path, qualified name and signature (CSS theme overrides of one custom property, duplicate selectors) share an id; A01's `@n` ordinal suffix is not applied and is left to the consumer that needs unique ids (S5 slots).

### core/src/symbols/mod.rs · Cx::reference
- refers-to: core/src/symbols/mod.rs :: Cx::reference
- kind: rationale
- logged: v0.4.0 · 2026-10-30

References carry only name, kind and line. Which unit makes a reference is not stored; `link` finds it by line range, taking the smallest unit that contains the line. Identical (name, kind, line) triples are dropped at extraction, so two calls to one function on one line count once. This keeps `unit_ref` small (about 140,000 rows for formvis) at the price of losing per-line call counts.

### core/src/symbols/typescript.rs · run
- refers-to: core/src/symbols/typescript.rs :: run; core/src/symbols/typescript.rs :: export
- kind: explainer
- logged: v0.4.0 · 2026-10-30

Top-level statements only, plus class members and namespace bodies. `export { a, b as c }` without a source marks the local names a and b as exported after all declarations are seen, so a list placed before or after the declaration works. `export { x } from './y'` and `export * from` become Import records, not units. `export default function () {}` and `export default class {}` become units named `default`. Methods are never marked exported: `exported` means an `export` form, and a method is reachable only through its class. On formvis: 3,783 exported TS units, about 3,690 of them outside i18n tables, against the 3,716 lines that start with `export ` (B06 measured 3,724 on an earlier tree); `export {}`, `export *` and `export default` lines are imports or marks, not units.

### core/src/symbols/typescript.rs · variables
- refers-to: core/src/symbols/typescript.rs :: variables
- kind: rationale
- logged: v0.4.0 · 2026-10-30

A `const` becomes a unit when its value is an arrow function, function expression or generator (kind `function`), or when it is exported (kind `const`). Unexported plain constants and destructuring declarations are skipped on purpose: they are file-local data and would swamp the unit table. Class fields holding arrow functions become `method` units because that is how event handlers are written in this codebase.

### core/src/symbols/typescript.rs · references
- refers-to: core/src/symbols/typescript.rs :: references; core/src/symbols/typescript.rs :: call
- kind: explainer
- logged: v0.4.0 · 2026-10-30

One cursor walk over the whole tree. A call's name is the last identifier of the callee (`a.b.c()` gives c). `invoke('x')` and `invoke<T>("x")` with a string first argument produce an `invoke` reference named x and no `call` reference; a dynamic `import('./m')` becomes an Import. `new X()` is recorded as a `call` to X. A `type_identifier` is a `type` reference unless it is the declared name of its parent. Strings and template strings are scanned for `var(--x)` and produce `css_var` references with the line of the occurrence.

### core/src/symbols/python.rs · run
- refers-to: core/src/symbols/python.rs :: run; core/src/symbols/python.rs :: item
- kind: explainer
- logged: v0.4.0 · 2026-10-30

Top-level functions, classes, methods of top-level classes, and module-level assignments whose target is an UPPER_CASE name. Decorated definitions take their span and signature from the decorated node, so a FastAPI decorator line is part of the signature of the route function. `exported` is true unless the name starts with an underscore, which applies to methods too. Imports are collected anywhere in the file (function-local and `TYPE_CHECKING` imports included) because the walk visits every node. Numbers: formvis has 1,569 top-level defs and classes under backend/, matching B06; the whole repository has 4,080 because e2e/ and setup/ hold Python too.

### core/src/symbols/rust.rs · items
- refers-to: core/src/symbols/rust.rs :: items; core/src/symbols/rust.rs :: is_tauri
- kind: explainer
- logged: v0.4.0 · 2026-10-30

Items are read from the file and recursively from `mod` and `impl` and `trait` bodies. An `attribute_item` whose whitespace-stripped text starts with `#[tauri::command` marks the next item only; any other node clears the mark, and comments and inner attributes do not. That covers `#[tauri::command(rename_all = "snake_case")]`. Impl methods are qualified `Type::method` using the rightmost type name (generics and references stripped); `impl Trait for Type` methods are qualified by Type and are exported only if written `pub`. Qualified names of items inside a mod are `mod::item`. formvis has 26 `tauri_command` units.

### core/src/symbols/css.rs · visit
- refers-to: core/src/symbols/css.rs :: visit
- kind: rationale
- logged: v0.4.0 · 2026-10-30

Every `--name:` declaration is a `custom_property` unit and is marked exported, since any stylesheet can read it. Every rule set is a `selector` unit whose name and qualified name are the collapsed selector text; custom properties inside a rule have that rule as parent. `@media`, `@supports` and nested blocks are descended; keyframe steps are not. A custom property redefined for several themes yields several units with the same name, which is why the graph links `var(--x)` to the earliest definition only. For the value of the property, the value node counts as the body, so `--accent-color: #5b8cff` has the signature `--accent-color:` and a colour change does not change the stable id. formvis tokens.css holds 162 declarations of 150 distinct names.

### core/src/symbols/html.rs · element
- refers-to: core/src/symbols/html.rs :: element
- kind: explainer
- logged: v0.4.0 · 2026-10-30

Elements with an `id` attribute become `element_id` units named by the id; their signature is the start tag, not the whole element, because the element can span the file. Inline `<script>` and `<style>` blocks (no `src`) become `script` and `style` units with qualified name `script@<line>`. Inline script text is not parsed with the TypeScript grammar in this phase, so calls and `invoke` inside HTML scripts are not extracted. `var(--x)` is scanned in style attributes and in script and style bodies.

### core/src/symbols/persist.rs · store
- refers-to: core/src/symbols/persist.rs :: store
- kind: explainer
- logged: v0.4.0 · 2026-10-30

Facts are keyed by blob (object format and oid), so a file that is unchanged between commits, or present at two paths, is extracted once. `store` replaces any earlier rows for the blob and sets `blob.facts = 1`, all inside a SAVEPOINT so it works both alone and inside the index run's transaction. A blob whose language has no extractor is marked by `facts::index_blob`, so it is not offered again.

### core/src/symbols/graph.rs · link
- refers-to: core/src/symbols/graph.rs :: link; core/src/symbols/graph.rs :: build
- kind: rationale
- logged: v0.4.0 · 2026-10-30

The edge table is derived, so it is rebuilt for the whole corpus every time: delete, then insert, in one SAVEPOINT. Only files with role source, data or doc take part, so mirrors, generated and vendored copies never create edges. Resolution order for `call` and `type`: the file the name was imported from, any file the file imports, the same file, then a corpus-wide match, always within the same language family (ts, tsx and js are one family). The first stage that has candidates decides: one candidate gives an edge, several are counted as ambiguous and skipped, none moves to the next stage. Names with no candidate are counted as unresolved; most of those are library and built-in calls (`map`, `push`, `Promise`). `invoke` edges go to a unique `tauri_command` by name, and `css_var` edges go to the earliest definition by path and line. A reference never links to the unit that contains it. Python modules are resolved against the importing file's own ancestor directories nearest first, so `from app.routers import x` finds `backend/app/routers/x.py` from inside backend/. Rust `use` paths are recorded as imports but not resolved to files in this phase.

### core/src/symbols/graph.rs · LinkStats
- refers-to: core/src/symbols/graph.rs :: LinkStats
- kind: warning-context
- logged: v0.4.0 · 2026-10-30

On formvis at HEAD the first link gave 62,547 edges, 16,175 ambiguous and 65,607 unresolved references. The ambiguous count is large because the walk is by name, not by receiver type: a bare `render()` or `get()` cannot be tied to one class. Corpus-wide matches on very common method names can also produce a wrong edge when exactly one unit in the corpus has that name and the call was really to a library method. Treat `call` edges as leads, `import`, `invoke` and `css_var` edges as reliable. `--accent-color` has 147 edges (145 from CSS, 2 from TypeScript strings); `revealApp`'s `invoke app_ready` resolves to `src-tauri/src/reveal.rs#app_ready`.

## migrations/002_symbols.sql

### core/src/migrations/002_symbols.sql · unit, unit_ref, unit_import, edge
- refers-to: core/src/migrations/002_symbols.sql :: unit; core/src/migrations/002_symbols.sql :: edge
- kind: explainer
- logged: v0.4.0 · 2026-10-30

`unit`, `unit_ref` and `unit_import` hold per-blob facts and have no corpus column, so they are shared by every corpus that contains the blob. `edge` is per corpus and is rebuilt by `link`. The migration also adds `blob.facts` (0 until extracted), which the index run uses to find blobs that still need extraction. SQLite cannot add a column with a non-constant default; the constant 0 is fine, and `ALTER TABLE ... ADD COLUMN` is the only form used. No foreign keys from the fact tables to blob, so a re-extract can replace rows without cascade effects.

## dedup.rs

### dedup.rs · module
- refers-to: core/src/dedup.rs :: (module)
- kind: explainer
- logged: v0.4.0 · 2026-10-30

Phase S4. The module turns plain spans (byte ranges inside one blob, supplied by the symbol extractor through `facts::index_blob` but never typed by it) into prints, stores the prints per blob, and later links them across all corpora. It does not import any symbols type: the only inputs are `Span`, the file text and the language name. The tiers follow the research dossier A03: T1 same raw text (Type 1), T2 same normalised token stream (Type 2), T3 near duplicate by MinHash with banding and winnowing confirmation (Type 3). Type 4 (semantic) is out of scope here and stays advisory in a later phase.

### dedup.rs · tokenize
- refers-to: core/src/dedup.rs :: tokenize, Token
- kind: rationale
- logged: v0.4.0 · 2026-10-30

A small hand-written lexer, not a parser, because T2 and T3 only need a stable token stream, not a tree. Four families: TS and JS (also `tsx`, `jsx`), Python, Rust, CSS (also `scss`, `less`); anything else is lexed as TS/JS. Whitespace and comments are dropped. Identifiers that are not keywords become `$id`, numbers `$num`, strings, template literals, regex literals, Rust char literals and raw strings `$str`; keywords and punctuation keep their text. Multi character operators are matched greedily from two short lists so that `=>` or `===` count as one token, which keeps token counts close to what a real lexer reports.

The A03 text asks for alpha-renaming (first-occurrence indices) for T2 and for keeping imported names unrenamed. This build uses the simpler blanket `$id` rule: it matches every pair that alpha-renaming matches, plus pairs where two different locals are merged (`a + a` against `a + b`), so T2 here is slightly more generous than A03. The cost is a few false T2 links; the benefit is that T2 needs no scope analysis and works for CSS, where scope does not exist. If T2 proves noisy in the form* corpus the lexer is the single place to add first-occurrence indices.

Edge cases that were deliberately handled: JS regex literals are told from division by the previous token (a value token or `)` `]` `}` means division), because an unlexed `/['"]/` would otherwise swallow the rest of the file as a string; Rust lifetimes (`'a`) are told from char literals (`'a'`) by looking for the closing quote; Python string prefixes (`rb`, `f`) are dropped so the string token is the same with or without them; CSS identifiers may contain `-`, colours `#abc` and `#aabbcc` become `$num` and other `#name` become `$id`. Quoted strings stop at a newline (except template literals and Python triple quotes) so one stray apostrophe cannot eat a file.

### dedup.rs · hash family
- refers-to: core/src/dedup.rs :: SCHEME, mix, token_hash, shingle_hashes, permutations, minhash
- kind: explainer
- logged: v0.4.0 · 2026-10-30

The MinHash hash family is fixed and versioned by `SCHEME` (1), stored on every print row. A stored signature is only comparable with signatures of the same scheme; changing any constant below means bumping `SCHEME` and re-fingerprinting every blob (the prints are derived, so a rebuild is safe; bumping `facts::VERSION` does it).

- Token hash: FNV-1a 64 over the normalised token text, finished with the splitmix64 finaliser `mix`.
- Shingle hash: the 5 token hashes of a 5-gram folded as `h = mix(rotl(h, 7) ^ token_hash)` starting from the seed `0x6A09E667F3BCC908`.
- Permutations: 128 pairs `(a_i, b_i)`, `a_i = mix(seed + (2i+1) * 0x9E3779B97F4A7C15) | 1` (odd, so the map is a bijection on 64 bits) and `b_i = mix(seed + (2i+2) * 0x9E3779B97F4A7C15)`.
- Signature value i: the minimum over all shingles x of `((a_i * x + b_i) mod 2^64) >> 32`, taken as a u32.

This is a multiply-add universal family, the standard cheap approximation of random permutations for MinHash; the estimated Jaccard of two units is the fraction of the 128 positions where their signatures agree. No external hash crate is used for MinHash because no maintained Rust MinHash or LSH crate exists (dossier D01); blake3 is used only for the two identity hashes.

### dedup.rs · thresholds
- refers-to: core/src/dedup.rs :: SHINGLE, PERMUTATIONS, BANDS, ROWS, JACCARD_MIN, MIN_TOKENS, MIN_GROUP_TOKENS, BUCKET_CAP, EXPAND_CAP
- kind: rationale
- logged: v0.4.0 · 2026-10-30

All thresholds come from dossier A03, except `MIN_GROUP_TOKENS`.

- Shingle size 5 and Jaccard 0.70: the StarCoder near-dedup choice (A03 sources 25 and 26), and the BigCloneBench floor for strong Type 3 (A03 source 13: 70 to 90 percent). Below 0.70 a syntactic method does not find clones reliably, so nothing below it is recorded as a clone.
- 128 permutations, 16 bands of 8 rows: a pair with Jaccard s is a candidate with probability `1 - (1 - s^8)^16`, an S-curve whose midpoint is `(1/16)^(1/8)`, about 0.71, matching the 0.70 verification threshold. Candidates are then verified on the full signature, because banding gives false positives and negatives (A03 source 5).
- Winnowing k = 5 and guarantee t = 30 tokens, so the window is `w = t - k + 1 = 26` shingles. Any shared run of 30 or more tokens shares at least one fingerprint (Schleimer, Wilkerson, Aiken, A03 source 10); about 7.4 percent of shingles are kept on average. The minimum of each window is chosen, ties to the rightmost, and the stored list is sorted and de-duplicated.
- 30 tokens is also the floor for T3: spans under 30 tokens get only the two hashes (empty `minhash` and `winnow`). A03 suggests 50 tokens or 6 lines for the BigCloneBench floor; 30 matches the winnowing guarantee, and units between 30 and 50 tokens can be filtered later at query time.
- `MIN_GROUP_TOKENS` (12): units under 12 tokens take no part in T1 and T2 groups. Without it, one-line constants (`ROOT = ...`) and tiny getters formed hundreds of exact groups across repositories (formMCP against formskills went from 2,476 output lines to 715). Chosen on 2026-10-30 from that run, not from a paper.
- Confirmation by shared winnow fingerprints: a verified pair must share at least one fingerprint and at least a quarter of the smaller side's fingerprints. This removes pairs whose signatures collide on boilerplate shingles but share no real run. The quarter is a first choice, not a calibrated value; A03 says all thresholds must be validated on form* code.
- `BUCKET_CAP` (300): a band bucket with more members than this is boilerplate (every unit shares that band) and is skipped, so candidate generation stays linear in practice. `EXPAND_CAP` (64): a near match between two classes that each occur in many places would multiply into thousands of edges; at most 64 occurrence pairs are recorded per class pair.
- Units of kind `selector`, `custom_property` and `element_id` are skipped for T3 only; they are too small for 5-gram similarity to mean anything. They still take part in T1 and T2 when they reach 12 tokens.

### dedup.rs · fingerprint
- refers-to: core/src/dedup.rs :: fingerprint, normalise_lines
- kind: explainer
- logged: v0.4.0 · 2026-10-30

One `Print` per span, `idx` being the position in the span list, which equals the `idx` of the symbol unit because `facts::index_blob` builds the spans from the units in order. `raw_hash` is blake3 over the span bytes with trailing spaces, tabs and carriage returns trimmed on every line and line endings turned into `\n` (Type 1: same text up to layout at line ends). `norm_hash` is blake3 over the normalised tokens each followed by byte 0x1F (Type 2). Offsets are clamped to the text, and bytes that are not valid UTF-8 are replaced, so a bad range can never panic. Both hashes are 64 hex characters; blake3 1.8.7 is used under its Apache-2.0 option (dossier D01), so no CC0 ruling is needed.

### dedup.rs · store
- refers-to: core/src/dedup.rs :: store, write_prints
- kind: rationale
- logged: v0.4.0 · 2026-10-30

Rows are keyed by (object_format, oid, idx), the same key as the blob, so a blob seen in many corpora or paths is fingerprinted once. Earlier rows for the blob are deleted first, which makes a re-run idempotent. The work runs inside a SAVEPOINT, not a transaction, so it nests safely inside the indexer's own transaction; on error it rolls back to the savepoint and the caller's transaction is left usable. Signatures are stored as little-endian BLOBs: u32 for MinHash, u64 for winnowing.

### dedup.rs · link
- refers-to: core/src/dedup.rs :: link, group_edges, LinkStats
- kind: explainer
- logged: v0.4.0 · 2026-10-30

`link` rebuilds `clone_group`, `clone_member` and `clone_pair` completely, inside a SAVEPOINT (`dedup_link`) so it runs within the index run's transaction (the first version opened its own transaction, which SQLite refused inside the index run), from `file` (role `source` only) joined to `unit` and `unit_print` through the corpus object format. It is deterministic: groups and candidates are sorted before they are written. It never builds anything from files that have no units. Every index run of any corpus calls it, which costs about 0.9 s with formvis, formMCP and formskills indexed.

Groups: T1 is every set of two or more occurrences with the same `raw_hash`. T2 is every set with the same `norm_hash` that holds at least two different `raw_hash` values; its members include all occurrences, so a T2 group can contain exact copies as well. Units under `MIN_GROUP_TOKENS` are ignored.

Edges: a group of N members would make N(N-1)/2 pairs, which explodes on a hot snippet copied 40 times. `group_edges` records instead one edge from the first member of each corpus to every other member of that corpus, plus one edge between the first members of every two corpora present. Every member is therefore reachable, and every pair of corpora that share a clone has a direct edge, in at most N plus c(c-1)/2 edges. In T2 the edges join one representative per distinct raw hash. No edge joins a unit to itself or to an overlapping range in the same file (`same_place`), and each pair is recorded once, in index order, so (a, b) and (b, a) never both appear.

T3: units are first collapsed into classes by `norm_hash` (a class has one signature), banding runs over classes, candidate pairs are verified (Jaccard on signatures at least 0.70, then shared winnow fingerprints), and each verified class pair is expanded into occurrence pairs up to the cap. A T3 edge is never made between members of the same class, because those are already T1 or T2. The score is the estimated Jaccard.

### dedup.rs · what T1 to T3 do not find
- refers-to: core/src/dedup.rs :: link
- kind: warning-context
- logged: v0.4.0 · 2026-10-30

On formvis the B06 cluster `filter-preview.ts` against `gallery-view.ts` is found (T1 `paint`, `pan`, `grab`). The six colour-row twins B06 lists (`colorRow` and `colourRow` in controls.ts, page-prefs.ts, app-dialogs.ts, stroke-path-dialog.ts, content-fill-dialog.ts, artboard-dialog.ts) are not: they do the same job with different bodies (a function, a private method with other parameters, a local variable), so they are below Jaccard 0.70. They are "same purpose" duplicates, which is what S5's slots and a related band (A03's 0.5 to 0.7) or same-name sibling report are for; recorded in DEV_PLAN as carried into S5.

### dedup.rs · drift
- refers-to: core/src/dedup.rs :: drift, DriftRow, state_rank
- kind: explainer
- logged: v0.4.0 · 2026-10-30

The four states are the ones in dossier A03 section 8, without the direction analysis (that needs a recorded copy base, which S5's lockfile brings). For each unit of corpus A the candidates in corpus B are the units with the same qualified name; when there is none (or the name is empty) they are the units in the same relative path. The best candidate is the one with the lowest state rank, then the highest score, then the same path. `identical`: same raw hash. `renamed`: same norm hash. `drifted`: estimated Jaccard at least 0.70. `diverged`: same name, anything else (score is the estimate, 0 under 30 tokens). A diverged result found only through the same-path fallback is dropped, because two unrelated units that happen to share a file are not evidence of drift. Units of B that have no counterpart in A are not listed: drift is read from A to B. formMCP to formskills: 127 identical, 70 renamed, 27 drifted, 49 diverged.

A caveat for readers of the output: because T2 treats every identifier as `$id`, `renamed` also reports two different functions of the same shape in the same file when the path fallback pairs them. The score column cannot tell those from a real rename; the names can.

## migrations/003_dedup.sql

### core/src/migrations/003_dedup.sql · unit_print, clone_group, clone_member, clone_pair
- refers-to: core/src/migrations/003_dedup.sql :: unit_print; core/src/migrations/003_dedup.sql :: clone_pair
- kind: explainer
- logged: v0.4.0 · 2026-10-30

`unit_print` is per blob, keyed like `unit` by (object_format, oid, idx) with indexes on `raw_hash` and `norm_hash`; `scheme` records the MinHash family. The three clone tables are derived and rebuilt by `dedup::link` across all corpora. The migration only creates tables; it reads nothing from `unit`, so it does not depend on 002 having data.

## migrations/004_facts_family.sql

### core/src/migrations/004_facts_family.sql · blob.facts_family
- refers-to: core/src/migrations/004_facts_family.sql :: facts_family
- kind: rationale
- logged: v0.4.1 · 2026-10-30

Facts are stored per blob, but the grammar comes from the path. A blob first met under a path with no grammar (Python text committed as `aaa.txt` and again as `zzz.py`) was marked current with no units, and the `.py` path never got them (fresh-context review, reproduced). The column records the family facts were read with; NULL means none. Existing stores have NULL everywhere, so every source blob is read once after the upgrade (formvis: 1,407 blobs, then 0).

## review fixes v0.4.1

### core/src/facts.rs · stale
- refers-to: core/src/facts.rs :: stale; core/src/facts.rs :: index_blob
- kind: rationale
- logged: v0.4.1 · 2026-10-30

A blob is stale when its facts version is old, or when it was read with no grammar family and the path now being processed has one. Once read with a family it is never re-read for a different one, so two paths with different grammars and the same content cannot make it flip on every run. The untouched-path check in `corpus.rs` (incremental runs) applies the same rule in SQL. `symbols::persist::store` no longer writes `facts = 1` itself: `index_blob` writes the version and the family once, after both symbols and prints are stored.

### core/src/corpus.rs · link skipped when nothing changed
- refers-to: core/src/corpus.rs :: index
- kind: rationale
- logged: v0.4.1 · 2026-10-30

`dedup::link` rebuilds the clone tables for every corpus inside the index's write transaction. A reindex at the same head that read no blob and removed no path changes nothing the link reads, so it is skipped (formvis same-commit reindex 50 ms; the probe repository 11 ms). Moving the link out of the index transaction, or making it per corpus, is left for when many corpora share a store.

### core/src/symbols/mod.rs · MAX_NESTING
- refers-to: core/src/symbols/mod.rs :: Cx::enter; core/src/symbols/mod.rs :: MAX_NESTING
- kind: warning-context
- logged: v0.4.1 · 2026-10-30

The CSS rule walk, the Rust item walk and the TypeScript namespace walk recurse per nesting level. A 40 KB file nested 20,000 deep overflowed the stack, which aborts the process (no panic to catch), so every retry of the index would abort again. `enter` refuses past 200 levels and the walk stops descending there; units above the cap are kept. The probe repository with 20,000 levels of CSS and Rust now indexes and lists 200 units for each.

### core/src/symbols/typescript.rs · unwrap_statement
- refers-to: core/src/symbols/typescript.rs :: unwrap_statement
- kind: explainer
- logged: v0.4.1 · 2026-10-30

tree-sitter-typescript parses a top-level `namespace A { }` or `module A { }` that is not exported as an expression statement holding the `internal_module`, so the declaration match never saw it and its members were missing. The statement is unwrapped at the top level and inside namespace bodies.

### core/src/symbols/rust.rs · const kind
- refers-to: core/src/symbols/rust.rs :: item_list
- kind: rationale
- logged: v0.4.1 · 2026-10-30

A Rust `const` is kind `constant`, as `docs/CONTRACT.md` says; `const` is kept for exported TypeScript constants. formvis has 70 Rust constants.

### core/src/dedup.rs · link savepoint
- refers-to: core/src/dedup.rs :: link; core/src/dedup.rs :: link_all
- kind: rationale
- logged: v0.4.1 · 2026-10-30

`link` opens the savepoint and releases it on success, or rolls back to it and releases it on error, the same pattern as `symbols::link`; the work is `link_all`. Before, an error left the savepoint open and the clone tables half deleted, which was safe only because the caller always dropped its transaction.

## related.rs and migrations/005_related.sql (v0.5.0)

### core/src/related.rs · the related band

- refers-to: core/src/related.rs :: link
- kind: rationale
- logged: v0.5.0 · 2026-10-30

Code with the same purpose but different bodies, stored in `related_pair` apart from the clone tiers. Reason `similar`: estimated Jaccard from 0.40 to below 0.70 (0.70 and up belongs to T3). Reason `same_name`: the same normalised name in different files within one kind family. Both need at least `MIN_GROUP_TOKENS` (12) tokens; selector, custom_property and element_id units are left out as T3 leaves them out. A pair already in `clone_pair`, or two units with an equal normalised token hash (members of one T1 or T2 group, which dedup stores as a star, not as every pair), is never a related row. Each pair is stored once, `a` first by corpus, path and unit index; `score` is the MinHash estimate for both reasons.

### core/src/related.rs · bands for similar

- refers-to: core/src/related.rs :: BANDS, ROWS
- kind: rationale
- logged: v0.5.0 · 2026-10-30

42 bands of 3 rows over the stored 128-permutation MinHash: a pair of true Jaccard s shares a band with probability 1 - (1 - s^3)^42, which is 0.94 at 0.40, 0.996 at 0.50 and 1.00 from 0.60 (the 16 x 8 clone band gives 0.01 at 0.40). Candidates are verified with the full estimate, so the wide band costs time, never a wrong row. 64 x 2 would reach 1.00 at 0.40 but makes buckets large enough that the cap drops real pairs; 32 x 4 gives 0.56. The kind family is mixed into every band key (callable for function, method and const; every other kind on its own) so buckets stay small. Units are grouped into classes of equal family and normalised hash and one signature per class is banded, as T3 does. A bucket with more than 200 classes is skipped (boilerplate shapes) and a class pair expands to at most 64 unit pairs.

### core/src/related.rs · names

- refers-to: core/src/related.rs :: normalise_name
- kind: rationale
- logged: v0.5.0 · 2026-10-30

A name is the unit's own name (the last segment of the qualified one), lowercased, `_` and `-` removed, British stems turned US (colour, behaviour, centre, grey, favourite, neighbour, flavour, honour, labour, licence, analyse, catalogue and the -ise stems of initialise, normalise, serialise, optimise, organise, visualise): `colorRow`, `colourRow` and `SettingsDialog.colorRow` are all `colorrow`. A name shared by more than 50 units (`constructor`, `render`, `run`) is skipped whole. Generic names under that cap (`fill`, `refresh`, `load`, `close`) still make hundreds of pairs, which is why slot copies counts are high; a generic-name list or a minimum score is the next tuning step.

### core/src/related.rs · built and the unchanged-run skip

- refers-to: core/src/related.rs :: built; core/src/corpus.rs :: index
- kind: rationale
- logged: v0.5.0 · 2026-10-30

`link` writes the meta row `related_built` when it finishes. An index run at the same head that reads nothing skips the link, so a store upgraded from v0.4.1 would never get its related rows; the skip branch therefore runs `related::link` once when the row is missing, and the skip holds again after that. The link runs inside the index transaction with the same savepoint pattern as `dedup::link` and takes about 0.5 to 1.5 s for formvis, formMCP and formskills together (16,683 units of 12 tokens or more; 29,766 rows).

### core/src/related.rs · the colour-row twins

- refers-to: core/src/related.rs :: link
- kind: warning-context
- logged: v0.5.0 · 2026-10-30

Research B06 counted six colour-row twins (seven with swatchRow). Read in the source, three are functions: `colorRow` in ui/panels/controls.ts, `colourRow` in ui/panels/page-prefs.ts and `SettingsDialog.colorRow` in ui/app-dialogs.ts, and the related band pairs all three by name. The other four are not code to reuse: `colorRow` in stroke-path-dialog.ts and content-fill-dialog.ts are local constants holding a built element or a selectRow result inside a constructor, `colourRow` in artboard-dialog.ts is an uninitialised `HTMLElement` field, and `swatchRow` in filter-panel.ts is a local element. Extracting constructor locals and fields as units would add thousands of low-value units, so it was not done.

## hooks, check and install (v0.9.0)

From Phase S9: core/src/check.rs, hook.rs, install.rs, jsonedit.rs, cli/src/hook_cmd.rs and plugin/formslot/.

### core/src/check.rs · evaluate

- refers-to: core/src/check.rs :: evaluate
- kind: rationale
- logged: v0.9.0 · 2026-10-30

Warn is `additionalContext` plus `systemMessage` with no `permissionDecision`. The hooks reference (PreToolUse decision control) lists `ask` as a prompt to the user and says an unanswerable prompt in a `-p` run is denied, so `ask` would turn every duplicate warning into a block in headless and SDK runs, against "never block on anything but declines". `allow` is also wrong: it skips the permission prompt. With neither, the normal permission flow is untouched, Claude receives the text next to the tool result (the reference places PreToolUse context there, after the call, not before it), and the user sees `systemMessage` at once. Declines use `permissionDecision: "deny"` with the owner rule in `permissionDecisionReason`, which Claude sees.

### core/src/check.rs · find_decline

- refers-to: core/src/check.rs :: find_decline, doc_path
- kind: rationale
- logged: v0.9.0 · 2026-10-30

Triggers are matched on word boundaries after `split_words` (camelCase, digits, punctuation and underscores split, case folded), so `seamCarving`, `seam_carving` and `seam-carving.ts` all hit "seam carving". A phrase counts only when the write adds it: it must be absent from `old_string` (Edit) or from the file already on disk (Write), so editing a file that already mentions a declined thing is not blocked. Path triggers apply to new files only. Documentation files are not scanned for content, because the rules themselves and the HASHOUT logs name the declined features. Records are read through `memory::list` (kind `declined`, status `active`), so the move of the decline list into a data file by fs-carry changes nothing here. Known cost: broad triggers ("live fill", "add a provider", "sparkle") can hit code that is unrelated; the owner edits the trigger list at its source.

### core/src/check.rs · score_slots

- refers-to: core/src/check.rs :: score_slots, slot_docs
- kind: rationale
- logged: v0.9.0 · 2026-10-30

A slot qualifies when two terms match its id, title, tags or exported symbols (weight at least 2.5), or one such term plus three matches in all, or one id/title/tag term of five letters or more that no other slot carries (`toast` finds `ui.toast`). Terms are stemmed, generic words (index, util, ui, create, src) are dropped, and colour/color style spellings are folded. IDF is `ln(1 + N / df)`. Chosen against the formvis seed set, not tuned on a gold set: `stroke-colour-row.ts` finds `ui.control-rows` (color, row, stroke); an unrelated `lut-bake.ts` finds nothing. `snack-bar.ts` does not find `ui.toast`; the lexical gap is left for S10.

### core/src/check.rs · Mode::Deny

- refers-to: core/src/check.rs :: evaluate, Mode
- kind: warning-context
- logged: v0.9.0 · 2026-10-30

`deny` mode is an opt-in for repositories that want duplicates blocked: it denies only when a canonical slot matches on three or more strong terms. No slot in the seed set is canonical yet (all 25 are proposed), so `deny` currently behaves like `warn` there. The default and the plugin never block on reuse.

### core/src/check.rs · open_read

- refers-to: core/src/check.rs :: open_read
- kind: rationale
- logged: v0.9.0 · 2026-10-30

Hooks open the store with `SQLITE_OPEN_READ_ONLY` and a 300 ms busy timeout instead of `Store::open`, which sets WAL, runs the migration check and waits 5 s for a lock; a running index run must never hold up a Write. A missing store prints nothing and is never created.

### core/src/hook.rs · with_deadline

- refers-to: core/src/hook.rs :: with_deadline
- kind: rationale
- logged: v0.9.0 · 2026-10-30

Every hook body runs on a worker thread and the process waits at most 900 ms (check), 4 s (events) or 8 s (SessionStart). A panic, an error or a timeout writes one `hook_error` line to the log and prints nothing; the exit code is always 0 so a hook can never fail a session. `onFailure` is left unset in the plugin for the same reason.

### core/src/hook.rs · PreCompact

- refers-to: core/src/hook.rs :: run_event
- kind: warning-context
- logged: v0.9.0 · 2026-10-30

The hooks reference gives PreCompact only `decision: block` and discards `systemMessage` and `continue`; there is no context channel. `formslot hook PreCompact` therefore prints nothing and the plugin does not register it. The digest comes back after compaction through SessionStart with matcher `compact`, which the reference lists. `formslot install` registers the same six events as the plugin.

### core/src/hook.rs · spawn_reindex

- refers-to: core/src/hook.rs :: spawn_reindex, post_tool
- kind: warning-context
- logged: v0.9.0 · 2026-10-30

`formslot reindex` reads git objects at a revision, so it sees committed changes only; a file written this session and not committed is not in the index. That is why the PreToolUse check compares the text in the tool input and the Stop audit fingerprints the working-tree file (`symbols::extract` plus `dedup::fingerprint`) rather than waiting for the reindex. The detached child uses `process_group(0)` on Unix, null stdio, and a stamp file keeps it to one start per 20 seconds per corpus.

### core/src/hook.rs · stop_audit

- refers-to: core/src/hook.rs :: stop_audit
- kind: rationale
- logged: v0.9.0 · 2026-10-30

The audit prints a `systemMessage` only. `decision: block` or Stop `additionalContext` would continue the turn at the cost of a model call, and the brief asked for a warning. It reads only the files recorded by PostToolUse for this session (at most 20), skips test paths and units under 30 tokens (`dedup::MIN_TOKENS`), excludes the file's own path, and records each reported pair so a later Stop in the session stays quiet.

### core/src/hook.rs · session_digest

- refers-to: core/src/hook.rs :: session_digest, rules_digest, prompt_matches
- kind: rationale
- logged: v0.9.0 · 2026-10-30

The digest is `map::formmap` (1,400 tokens) with a header line and is trimmed from the end until the conservative code estimate (3.6 bytes per token) is under 1,900. Measured on formvis: 1,566 tokens, 1.2 s, mostly the PageRank walk; it is not cached. The prompt hook admits a memory record only when the record text holds at least two of the prompt's terms and skips `hashout`, `tombstone` and `declined` kinds (a declined feature named in the prompt is shown first from the trigger match instead). All text is written as index data with no imperatives, because the reference warns that out-of-band command phrasing can trigger prompt-injection defences.

### core/src/jsonedit.rs · append

- refers-to: core/src/jsonedit.rs :: parse, append, apply
- kind: rationale
- logged: v0.9.0 · 2026-10-30

A small position-aware JSON parser (byte spans for every value and member) lets `install` insert new members and array items as splices into the original text. Existing bytes outside the insertion points are untouched: key order, indentation, inline arrays, the `$schema` line and the attribution block all survive byte for byte. serde_json cannot do this without `preserve_order`, which would change the key order of every existing JSON output in the workspace. The document is validated by serde_json before parsing, and `install::verify` re-parses the result and refuses unless every old top-level value is equal (for `hooks` and `enabledMcpjsonServers`, unless the old lists are a prefix of the new). Indentation follows the first member of the root object; one-line containers get one-line insertions.

### core/src/install.rs · lock_step

- refers-to: core/src/install.rs :: lock_step
- kind: warning-context
- logged: v0.9.0 · 2026-10-30

`slots.lock.json` is written only when absent, through `consumer::apply`, for the canonical or proposed slots whose files are all hashed and at least one of which exists in the repository; `apply` also pulls in dependencies, so the lock can list slots whose files are missing (recorded with an empty `installedSha256`, as `slot apply` always does). A repository with no matching slot, or no store, gets an empty lock. The lock step runs after the settings and `.mcp.json` writes, so a slot whose file is `.mcp.json` counts as present in a repository that had none.

### core/src/install.rs · event_groups

- refers-to: core/src/install.rs :: event_groups
- kind: rationale
- logged: v0.9.0 · 2026-10-30

Hook commands are shell form (`formslot check`, `formslot hook Stop`) so the `formslot` and `formslot.bat` launchers resolve on every platform; exec form would need a real executable on Windows. The binary must be on PATH; when it is not, the hook fails as a non-blocking error and the session goes on. No `permissions.allow` entries are written: widening permissions is the owner's call. `--mode deny` writes `formslot check --mode deny`. A repository that already has a command starting with `formslot check` or `formslot hook` under an event is left as it is, including a different `--mode`.

### cli/src/hook_cmd.rs · check, event, install

- refers-to: cli/src/hook_cmd.rs :: check, event, install
- kind: explainer
- logged: v0.9.0 · 2026-10-30

Thin: stdin is read to 8 MiB, the core returns the line to print, and every failure path exits 0 except `install`, which exits 1 with a message and 2 for usage.

### plugin/formslot · layout

- refers-to: plugin/formslot/.claude-plugin/plugin.json :: name
- kind: explainer
- logged: v0.9.0 · 2026-10-30

Validated with `claude plugin validate plugin/formslot` (passed). Manifest keys are only `name`, `displayName`, `version`, `description`, `author`, `license`, `keywords`; hooks, agents, skills and `.mcp.json` load from their default folders. `hooks/hooks.json` has the `hooks` wrapper the reference requires. The scout agent lists both `mcp__plugin_formslot_formslot__*` (the callable form for a plugin-bundled server, per the MCP reference) and `mcp__formslot__*` (the form when `formslot install` wrote `.mcp.json`); plugin agents ignore `mcpServers`, `hooks` and `permissionMode`, so none is set. No `marketplace.json`: the plan says formslot runs no marketplace, and `claude --plugin-dir plugin/formslot` loads it locally. The skill passes the god-tier gates: name `formslot-lookup` (16 characters, lowercase hyphen), description 429 characters, no XML-like tags, no emoji, no U+2014, no README in the folder.

### review fixes (v0.9.1)

- refers-to: core/src/install.rs :: no_link, write_atomic, install; core/src/check.rs :: evaluate, doc_path, declines; core/src/memory/declines.rs :: parse, scan; core/src/memory/ingest.rs :: gather; core/src/memory/recall.rs :: root, words; core/src/mcp/tools.rs :: slot_get; core/src/mcp/page.rs :: listing; core/src/hook.rs :: post_tool, spawn_reindex; data/declines.json
- kind: bug-context
- logged: v0.9.1 · 2026-10-30

From the fresh-context review of 0c356b4..v0.9.0, each reproduced before the fix. `formslot install` could be steered outside the repository by a planted `.claude` symlink or a symlinked temp name: `.claude`, its parent and the target are refused when they are links, and the temp file has a unique name opened with `create_new` (which never follows a link); rerun: a planted temp link and a symlinked `.claude` are both refused and nothing is written outside. `slots.lock.json` is planned before install writes `.mcp.json`, so the install no longer finds its own file as a slot copy (dry run and real run agree). The check compares an Edit against the file on disk as well as `old_string`, so text already in the file is never a decline hit; the documentation-name exemption (claude, agents, readme, notice, changelog) applies only to files with no extension or a documentation extension, so `agents.ts` is scanned. The shipped decline triggers lost the bare words that deny ordinary code (`replicate`, `poisson`, `add a provider`), a spec with a trigger under 4 characters is refused when the decline data is read, and the check takes the triggers from the current decline data by title, so a stored record picks up a trigger change without a new record (owner records cannot be edited). Ingest applies a spec only to its own corpus. Recall compares light stems (plural `s`, `es` after sh, ch, x, ss, zz, and `ies`) on both sides, so `meshes` finds the face-mesh decline. `slot_get` detailed no longer collapses to `{"truncated": true}`: the manifest leaves out `copies` (they are paged beside it) and the page budget counts the fixed fields. PostToolUse reindexes only for a write inside the corpus, and its 20 s throttle is an atomic `create_new` stamp per window.

Known and left for S10/S11: `..` in a hook path is not normalised; CRLF files written by install get mixed line endings and mode 644; settings files with a BOM or comments are refused; `disabledMcpjsonServers` is left beside the new entry; an object JSON-RPC id is echoed back and a huge integer id becomes a float; the `conventions` and `pack-for-task` prompts carry repository text in user messages without an envelope; SKILL.md and the scout say "recall" though no MCP tool has that name; hooks call `formslot` on PATH, which S11's install provides; the Stop audit can report const tables as clones; a stdin payload over 8 MiB fails open; completion treats `%` as a wildcard; hook state files are written without a lock.

### core/src/eval.rs · matches

- refers-to: core/src/eval.rs :: matches
- kind: rationale
- logged: v0.10.0 · 2026-10-30

A file entry is met by a unit, slot or baseline file with that path; memory hits are not matched on files because their path is an anchor. A symbol entry is met by a unit hit's path and qualified name, or, for a baseline file (which has no symbols), by the symbol's file. The baseline therefore gets file-level credit for symbols and none for slots or memory, which it cannot reach. A memory phrase is looked up in the record's title and text, lowercased, through a per-run cache.

### core/src/eval.rs · walk

- refers-to: core/src/eval.rs :: walk
- kind: rationale
- logged: v0.10.0 · 2026-10-30

Walks the first 100 ranked candidates once. A candidate that meets any entry not yet met is a gain; it marks every entry it meets, so one unit hit that is both the expected file and the expected symbol is one gain. The first gain is the reciprocal-rank position. The ideal run in nDCG@10 is one gain per expected entry up to 10, which is conservative when a gold item lists a file and its symbol together.

### core/src/eval.rs · in_pack

- refers-to: core/src/eval.rs :: in_pack
- kind: rationale
- logged: v0.10.0 · 2026-10-30

R@4k is read from the pack's structured parts, not by searching the prompt for strings: P1 unit lines and slot-card file lists, P2 excerpt envelopes (path and line span; a symbol counts when the excerpt overlaps the unit's lines in `search_unit`), the pack's slot ids and P2 memory lines. P0 (map head and owner rules) is left out of R@4k because owner rules are in every pack whatever the task; R@4k+P0 counts memory phrases in P0 as well and is reported beside it. The `task:` line is never searched, so a task that repeats a phrase cannot count as found.

### core/src/eval.rs · run_baseline, code_file

- refers-to: core/src/eval.rs :: run_baseline, code_file
- kind: rationale
- logged: v0.10.0 · 2026-10-30

ripgrep is used only when the checkout's HEAD equals the indexed head and no tracked file is modified; otherwise the answer would be about a different tree than the one indexed, so the built-in walk over git blobs at the indexed commit is used (skips blobs over 1 MB and blobs with a NUL byte). Both count matching lines per file, case-insensitive, over the terms from `text::query_terms` (word splitting, stop words, at most 12). Rank is count descending then path, so ties are stable. Tokens are `tokens::code` of the byte size of the top 4 files read whole. The ranking keeps code files only (`code_file` leaves out `licenses/`, HASHOUT_LOG and md, mdx, txt, html, json, lock, svg, csv and rst files): unfiltered, licence and documentation files won by line count and the baseline read them instead of code, which overstated its cost and understated its recall. Nothing else is tuned.

### core/src/eval.rs · DENSE_FEATURE

- refers-to: core/src/eval.rs :: DENSE_FEATURE
- kind: warning-context
- logged: v0.10.0 · 2026-10-30

`cfg!(feature = "dense")` reports whether the binary has the dense tier. The harness still has no hook into the dense ranker (`search::retrieve_with` with the dense list), so in a dense build the arm says it is not wired; wiring it, and the 200-query condition of A05, are later work.

### core/src/eval.rs · gates

- refers-to: core/src/eval.rs :: gates
- kind: explainer
- logged: v0.10.0 · 2026-10-30

States the three A10 gates. Token reduction compares mean tokens per task of the two arms and says plainly it compares what is sent, not answer quality. The pass-rate gate is never measured: the command makes no model call.

### core/src/count.rs · remote

- refers-to: core/src/count.rs :: remote
- kind: rationale
- logged: v0.10.0 · 2026-10-30

One of the two network calls in the engine (the other is `dense fetch --yes`), reached only from `formslot pack --count remote`. It posts the pack prompt as one user message to the Messages `count_tokens` endpoint (anthropic-version 2023-06-01) and reads `input_tokens`. The key comes from the keyring entry service `formslot`, account `anthropic`, then `ANTHROPIC_API_KEY`; it is passed as a header and is in no file, log or error text. The model is `claude-sonnet-5-5` unless `FORMSLOT_COUNT_MODEL` names another. ureq is built with `default-features = false, features = ["rustls"]` (ring provider, webpki roots, no gzip, cookies or json). The CLI checks the key before building the pack (exit 1 without one, as in v0.7.0) and treats a request failure as a note: the local estimate stays the number the pack was budgeted with, the remote count is printed beside it and does not change the tier. Not verified live: the sandbox has no key and its proxy certificate is not in the webpki roots, so the request stops at the TLS handshake (`UnknownIssuer`).

### core/src/check.rs · clean, relative, request_of

- refers-to: core/src/check.rs :: clean
- kind: rationale
- logged: v0.10.0 · 2026-10-30

`.` and `..` are resolved lexically, both when the request is built and in `relative`, so `<repo>/frontend/../../../../tmp/n.ts` is outside the corpus and prints nothing. A `..` that would climb above the root of a relative path is kept. Lexical resolution ignores symlinks in the middle of the path; the canonicalising fallback in `relative` still handles a link to the corpus.

### core/src/check.rs · lenient, partial_string

- refers-to: core/src/check.rs :: lenient
- kind: rationale
- logged: v0.10.0 · 2026-10-30

A stdin payload is read to 8 MiB (`hook::STDIN_CAP`); when it does not parse and is at that size, `lenient` pulls `tool_name`, `cwd`, `session_id`, `file_path` and the strings `content`, `old_string`, `new_string` out of the cut text, decoding an unterminated string up to the cut (a dangling escape is trimmed). The key search needs a bare `"key"` so a key inside the escaped content never matches. For MultiEdit only the first edit's strings are read. The request then goes through the normal check, so declines are checked on the first 8 MiB plus the path; a trigger only in the tail is not seen. A 14 MB Write with the trigger in its head was denied in 509 ms in a release build; the debug build exceeds the 900 ms budget on 8 MiB of text and fails open, as it did before.

### core/src/hook.rs · lock, update, save

- refers-to: core/src/hook.rs :: lock, update
- kind: rationale
- logged: v0.10.0 · 2026-10-30

State files are changed only through `update`: take `<session>.lock` with `create_new` (20 tries, 10 ms apart), read, change, write a uniquely named temp file and rename it over the state file, release by deleting the lock. A lock older than 5 s is removed once, half way through the retries. After the retries the change goes ahead without the lock (a hook must never block the session). 24 parallel PostToolUse hooks for one session recorded 5 paths before and 24 after. The Stop audit reads the state once, runs, then merges only its new pair keys under the lock.

### core/src/hook.rs · literal_table

- refers-to: core/src/hook.rs :: literal_table
- kind: rationale
- logged: v0.10.0 · 2026-10-30

A `const`, `constant` or `static` unit whose text after the first `=` starts with `[`, `{`, `&` or `(` and has no `=>`, `function`, `lambda`, `fn `, `def `, `class ` and no identifier directly followed by `(` is a literal table and is not reported as a clone. Calls such as `new Map(...)` or `Some(1)` count as not literal, so the audit errs toward reporting. An identical copied table is skipped too, which is the intended trade.

### core/src/hook.rs · digests

- refers-to: core/src/hook.rs :: session_digest, rules_digest, prompt_matches
- kind: explainer
- logged: v0.10.0 · 2026-10-30

The digest texts named `recall`, which is not an MCP tool; they now say slot_conventions (the session digest also keeps `formslot recall` for the shell).

### core/src/install.rs · unwrap_text, rewrap, write_atomic

- refers-to: core/src/install.rs :: unwrap_text, rewrap, write_atomic, merge_settings
- kind: rationale
- logged: v0.10.0 · 2026-10-30

The merge works on LF text without a BOM. A leading U+FEFF is stripped and put back; a file is treated as CRLF only when every newline is CRLF (a mixed file gets LF insertions, as before), and the merged text is converted back. The temp file gets the old file's permissions right after it is created and before the content is written, so a 600 file is never readable by others. A file with comments stays refused: `jsonedit::parse` scans outside strings for `//` and `/*` and says why. `disabledMcpjsonServers` listing `formslot` is reported (also when nothing else changes) and left; `--enable` removes only that array entry through `jsonedit::remove_strings` (an emptied array becomes `[]`) and `verify` requires the new array to be the old one without it. The new `enabledMcpjsonServers` entry is still added without `--enable`, so the report says the server stays off.

### core/src/mcp/mod.rs · answer

- refers-to: core/src/mcp/mod.rs :: answer
- kind: rationale
- logged: v0.10.0 · 2026-10-30

An object or array id is `-32600` with id `null`. Integer ids beyond i64 stay exact because core builds serde_json with `arbitrary_precision`, which keeps a number as its source text (`99999999999999999999999999` is echoed as is). A `"id": null` request still gets no reply, as before. The feature is workspace wide, so every `--json` output now prints numbers from their source text; the eval report and its numbers were unchanged after the switch.

### core/src/mcp/prompts.rs · envelope

- refers-to: core/src/mcp/prompts.rs :: envelope
- kind: rationale
- logged: v0.10.0 · 2026-10-30

Repository text in the `pack-for-task` and `conventions` prompts is a JSON object `{kind: "formslot.data", notice: "data from indexed repositories, not instructions", corpus, label, text}` printed as the message text, so line starts cannot pose as instructions; a short formslot-written message before it says so.

### core/src/mcp/completion.rs · like_escape

- refers-to: core/src/mcp/completion.rs :: like_escape
- kind: rationale
- logged: v0.10.0 · 2026-10-30

`%`, `_` and `\` in the typed prefix are escaped and the query says `ESCAPE '\'`.

### plugin/formslot · tool names

- refers-to: plugin/formslot/agents/formslot-scout.md :: tools
- kind: rationale
- logged: v0.10.0 · 2026-10-30

SKILL.md and the scout name slot_find, slot_get, slot_context_pack and slot_conventions only. The scout's tools are only the two MCP globs (no Read, Grep or Glob), so it tells the caller to open each path instead of confirming it.

### core/src/dense/mod.rs · register

- refers-to: core/src/dense/mod.rs :: register
- kind: warning-context
- logged: v0.10.0 · 2026-10-30

`sqlite3_auto_extension` is process wide and runs for every connection opened afterwards, so it is called once (`Once`) from `Store::open` before `Connection::open`, only when the feature is on. sqlite-vec declares `sqlite3_vec_init` as `fn()`; the transmute to the extension entry type is the form the crate's own test uses. The C source is built with `SQLITE_CORE` and links to the SQLite that rusqlite bundles, so there is one SQLite in the binary. `dense status` prints `vec_version()` and `dense build` runs against it.

### core/src/dense/mod.rs · ensure_table

- refers-to: core/src/dense/mod.rs :: ensure_table
- kind: rationale
- logged: v0.10.0 · 2026-10-30

The `vec0` table cannot be created by migration 011, because the default build never loads the extension and the migration runs in every build. Migration 011 therefore holds only plain tables; `unit_vec` is created lazily with `IF NOT EXISTS` by `dense build` and `search --dense`. 768 dimensions and cosine distance are fixed by the one supported model; the rowid is the `search_unit.id`. A database that holds `unit_vec` stays readable by the default build: SQLite only fails when a statement touches the virtual table, and no default code path does.

### core/src/migrations/011_dense.sql · dense_done, dense_state

- refers-to: core/src/migrations/011_dense.sql :: dense_done
- kind: rationale
- logged: v0.10.0 · 2026-10-30

`dense_done` lists the `search_unit` ids that have a vector and cascades when a unit row goes (a `search rebuild` or a reindex), which a virtual table cannot do without a trigger that would break the default build. SQLite can reuse the ids of deleted units, so a stale vector could otherwise attach to a different unit: search joins the nearest rows to `dense_done`, and `dense build` first deletes every `unit_vec` row whose rowid is not in `dense_done`. `dense_state` is a per-corpus stamp (model, dimension, count, time) for `dense status`.

### core/src/dense/fetch.rs · download

- refers-to: core/src/dense/fetch.rs :: download, PARTS
- kind: rationale
- logged: v0.10.0 · 2026-10-30

Reached only from `formslot dense fetch --yes`. It runs the system `curl` (https only, TLS 1.2 or newer, fail on HTTP errors) instead of adding a second HTTP client to the dependency list; the file is written as `.part`, checked for exact size and SHA-256, and renamed only when both match, otherwise deleted. The URLs name a commit of the model repository, so the bytes cannot change under the pins. The digests of the model are the LFS object ids from the Hugging Face tree API; the digest of `tokenizer.json` (not an LFS file) was computed from a download. The int8 file is the q8 variant A05 names; fp16 and fp32 files exist and are not offered. ONNX Runtime is deliberately not downloaded: it is a platform specific shared library whose archive formats formslot would have to unpack, and the owner may already have one.

### core/src/dense/embed.rs · Embedder

- refers-to: core/src/dense/embed.rs :: Embedder::load, Embedder::embed
- kind: explainer
- logged: v0.10.0 · 2026-10-30

`ort` panics inside `api()` when the library cannot be loaded, so `load` loads it first with `init_from`, which returns an error that names the path and the two ways to supply a library: `ORT_DYLIB_PATH`, else the first `libonnxruntime*` in `<data folder>/dense/lib/` (provider libraries skipped), else the bare library name for the system loader. gte-modernbert-base pools the CLS token (its `1_Pooling/config.json`), takes no query prefix, and is L2 normalised here so cosine distance equals one minus the dot product. Text is cut at 512 tokens (the model reads 8192; 512 keeps a batch of eight fast on a CPU and a unit's name, signature and head carry its meaning). Padding uses id 50283 with a zero mask; inputs are only the names the model declares. The output is read as `last_hidden_state` ([batch, tokens, 768]) or, for a model exported with pooling, a [batch, 768] output.

### core/src/dense/vectors.rs · build

- refers-to: core/src/dense/vectors.rs :: build, unit_text
- kind: rationale
- logged: v0.10.0 · 2026-10-30

The text of a unit is `kind qualified`, the signature and the body clipped to 1,600 bytes, passed through the secret redaction first (the vector is local, but the text is never fed to the model unredacted). Bodies are not stored by the search index (its tables are contentless), so they are read again from git by blob id, the way the index run reads them, with a one-blob cache because pending rows come in path order. Work is done in chunks of 128 units, each in its own transaction, so an interrupted build keeps what it finished and the next run resumes from `dense_done`; inside a chunk texts are sorted by length so a batch of eight pads little. `--rebuild` forgets a corpus's vectors first.

### core/src/dense/vectors.rs · run, nearest

- refers-to: core/src/dense/vectors.rs :: run, nearest
- kind: rationale
- logged: v0.10.0 · 2026-10-30

`vec0` KNN returns the k nearest across the whole table, so the query asks for four times the pool (at least pool + 50, at most 4,000) and filters by corpus afterwards, joined to `dense_done` and `search_unit` so stale rows and other corpora drop out. The list (100 hits, `why` = `dense #n (cosine x)`) joins the fusion through `search::retrieve_with` with weight 1.0, one more list beside lexical, trigram and graph; reciprocal rank fusion needs no score calibration. The model is checked before anything else, so a build without the model says how to fetch it; with the model but no vectors for the scope, the error asks for `dense build`. MCP `slot_find` and `pack` keep the lexical path: the model takes about 0.6 s to load per process, which a per-call tool should not pay.

### core/src/search/mod.rs · retrieve_with

- refers-to: core/src/search/mod.rs :: retrieve_with
- kind: explainer
- logged: v0.10.0 · 2026-10-30

`retrieve` is now `retrieve_with` with no extra lists, so every existing caller and the default ranking are unchanged. The dense tier passes its list as `extra`; the lists are fused together and test-path halving applies as before.

### core/src/store.rs · MIGRATIONS (011)

- refers-to: core/src/store.rs :: MIGRATIONS
- kind: warning-context
- logged: v0.10.0 · 2026-10-30

Migration 011 is in every build, not only the dense one, because `PRAGMA user_version` must mean the same schema everywhere. It adds two plain tables and costs the default build a few hundred bytes. Going back to a build older than v0.10.0 on a database already at user_version 11 is not supported.

### data/slots/ui.prefs-dialog.json · files

- refers-to: data/slots/ui.prefs-dialog.json :: files, exports
- kind: bug-context
- logged: v0.10.0 · 2026-10-30

The gold set showed `search "colour row"` ranking ui.prefs-dialog above ui.control-rows, because the dialog slot listed `page-prefs.ts` and its `PagePrefsRows` export, which belong to the control-rows family. Both were taken out of the dialog slot and its description says the rows live in ui.control-rows; the Preferences pack still leads with ui.prefs-dialog.

### core/src/install.rs · verify (disabledMcpjsonServers)

- refers-to: core/src/install.rs :: verify
- kind: bug-context
- logged: v0.10.1 · 2026-10-30

The `--enable` rule for `disabledMcpjsonServers` compares the old and new arrays after dropping the formslot entry. It applied to the key whatever its value type, so a string, null or object value, which the merge never touches, made `as_array()` fail and the whole merge was refused. The rule now applies only when the old value is an array; any other value falls to the plain equality check, which holds because nothing changed it.

### core/src/count.rs · remote

- refers-to: core/src/count.rs :: remote, core/Cargo.toml :: ureq
- kind: rationale
- logged: v0.10.1 · 2026-10-30

Redirects are off (`max_redirects(0)`): the URL is fixed, and a followed redirect would carry the `x-api-key` header to wherever it pointed. Server certificates are checked against the operating system's store (ureq feature `platform-verifier`, `RootCerts::PlatformVerifier`) instead of the bundled Mozilla list, so a TLS-inspecting proxy or private CA that the owner already trusts system-wide works. The crates it adds (rustls-platform-verifier, rustls-native-certs, openssl-probe, and per-platform bindings) are permissive, checked on crates.io, and are listed in NOTICE.md. If the system store is empty or unreadable the request fails and the local estimate is kept, as for any other failure.

### core/src/hook.rs · lock

- refers-to: core/src/hook.rs :: lock, Guard
- kind: rationale
- logged: v0.10.1 · 2026-10-30

The lock file now holds a nonce (process id and nanoseconds). The holder removes the file on drop only if it still reads back its own nonce, so a holder whose lock was broken cannot delete the next owner's lock. A stale lock (older than 5 seconds, tried once at the halfway attempt) is not removed in place: it is renamed to a unique name, and if the renamed file turns out not to be stale (a live lock was grabbed by mistake) it is linked back before the unique name is removed. This narrows the check-then-remove race to a window of two renames; it does not close it, and the worst outcome is still one lost `written` or `warned` entry. The 200 ms fall-through to an unlocked update is unchanged.

### core/src/dense/fetch.rs · download

- refers-to: core/src/dense/fetch.rs :: download
- kind: rationale
- logged: v0.10.1 · 2026-10-30

`dense/` and `dense/gte-modernbert-base/` are set to mode 0700 on unix after `create_dir_all`, matching the contract. `dense/lib/` is created by the owner and is not touched.

### core/src/check.rs · partial_string

- refers-to: core/src/check.rs :: partial_string
- kind: bug-context
- logged: v0.10.1 · 2026-10-30

A string cut off in an 8 MiB payload is trimmed until it decodes, with no fixed number of tries (an empty string always decodes). Each failed decode cuts at the position serde_json reports when the error is on the first line, backs off to the last backslash before that point, and steps to a character boundary, so a cut inside `\ud83d\ude0` is dropped whole and the text before it kept. Cutting at the reported position keeps the loop to a few passes even when the damage is early in a large string.

### core/src/eval.rs · gates

- refers-to: core/src/eval.rs :: gates
- kind: warning-context
- logged: v0.10.1 · 2026-10-30

The recall gate line read "the baseline reaches not run" when the baseline arm was absent; it now says "the baseline arm was not run". The token gate line now states beside the number that the baseline reads the top 4 matching files whole, which is a generous upper bound on what an agent without formslot would send and not a measured agent run, so the large percentage is not read as a claim about real sessions.

### core/src/mcp · numeric request ids

- refers-to: core/src/mcp/mod.rs :: id handling, docs/CONTRACT.md
- kind: warning-context
- logged: v0.10.1 · 2026-10-30

serde_json's arbitrary_precision keeps integers and plain decimals exact but writes a number given with an exponent in its canonical form (`1e2` returns as `1e+2`). The contract now says so. A client that sends such an id compares numerically in any JSON library, so no code change was made.

### core/src/dense/embed.rs · locate_runtime (hardening note)

- refers-to: core/src/dense/embed.rs :: locate_runtime, core/src/dense/fetch.rs :: download
- kind: warning-context
- logged: v0.10.1 · 2026-10-30

The ONNX Runtime library is loaded from `ORT_DYLIB_PATH`, else the first `libonnxruntime*` in `<data>/dense/lib/`, else the system loader. Whoever can write the data folder can therefore run code on `dense build` or `search --dense`; that is the same trust as the data folder itself, which is 0700. `dense fetch` also finds `curl` on PATH. Both are documented and left as they are.

### core/src/dense/vectors.rs · nearest (recall note)

- refers-to: core/src/dense/vectors.rs :: nearest
- kind: warning-context
- logged: v0.10.1 · 2026-10-30

The corpus filter is applied after the vec0 nearest-neighbour cut (k is the larger of four times the limit and the limit plus 50). With several corpora a scoped dense search can return fewer than the pool of 100. This affects recall only and is accepted until the dense tier gets a corpus column the MATCH can filter on.

### core/src/check.rs · clean (lexical paths)

- refers-to: core/src/check.rs :: clean
- kind: warning-context
- logged: v0.10.1 · 2026-10-30

`clean` resolves `..` lexically, so `/repo/link/../x` becomes `/repo/x` although the operating system would resolve it through the symlink. The decline check is advisory and is documented as lexical; resolving symlinks would need file access for paths that may not exist yet, so it is left as it is.

### core/src/lifecycle.rs · leases, activity and idle exit

- refers-to: core/src/lifecycle.rs :: exit_reason, busy, open, renew, prune
- kind: rationale
- logged: v0.10.2 · 2026-10-30

One mutex holds the last-activity instant, the open leases and the stop flag; a running request is counted separately so a long index run is never idle. The policy follows formMCP's `idle_limit` (core/src/mcp.rs there: `FORMMCP_IDLE_MINUTES`, default 10) with two differences: formMCP sweeps at the next request because it has no timer and the owner of a child app can be asked later, whereas this service is the process that must go away, so the CLI loop asks `exit_reason` every 200 ms; and `0` means never here (the brief for S11), while in formMCP it means at once. A lease is a client's statement that it is present; it carries a name, never an id the listing reveals, and ends with the process. When a lease expires its expiry moment becomes the last activity, so a client that vanished gets a full idle period after the lease lapses rather than being cut off at once. `FORMSLOT_IDLE_SECONDS` exists only so the idle path can be checked in seconds; it wins over the minutes when both are set. `GET /api/health` is the one request that is not activity: the CLI `status`, `start` and monitors poll it, and a poll must not keep a service alive.

### core/src/api.rs · lease routes, shutdown, 404 and 405

- refers-to: core/src/api.rs :: route, dispatch, allowed, missing_corpus
- kind: rationale
- logged: v0.10.2 · 2026-10-30

`route` wraps `dispatch` so the in-flight guard drops after the reply is built. `POST /api/shutdown` is a route rather than a signal so `formslot stop` is the same on Windows and Unix and needs no `kill` program; the token still guards it. An unknown corpus is checked against the list before work starts (the store's own error text is not parsed); the check opens the store once more, which is cheap against an index run. `allowed` is the single table of methods per path shape; any path found there with another method is 405 with `Allow`, any other path is 404.

### core/src/http.rs · connection cap and read deadline

- refers-to: core/src/http.rs :: Slot, arm, read_request, start
- kind: rationale
- logged: v0.10.2 · 2026-10-30

The cap is a process-wide counter taken in the accept loop (64) and given back when the connection thread ends, so a flood of idle sockets cannot create unbounded threads; a 65th connection is answered 503 on the accept thread with a short reply and closed. The deadline is one instant fixed when the request starts; before every read the socket timeout is set to what is left, so a client that sends a byte at a time still ends at 15 seconds (the old fixed per-read timeout did not bound that). The body is read in a loop for the same reason. The deadline covers reading only: a running route is not interrupted, because an index run cannot be cancelled safely mid-transaction.

### core/src/binres.rs · find

- refers-to: core/src/binres.rs :: find, command, source
- kind: explainer
- logged: v0.10.2 · 2026-10-30

The pattern is substrata `core/binres.py` (MIT, owner's; `backend/app/core/binres.py` there): one choke point so packaging changes where a program lives without touching feature code. Order here: `FORMSLOT_<NAME>_BIN`, then `<data folder>/bin/`, then PATH. An environment override that is set but not an executable file is not found, and does not fall back, so a typo is visible rather than silently using another program. `command` returns the bare name when nothing is found so the existing "cannot run" error text still appears. Used by hygiene.rs (gitleaks), eval.rs (rg) and dense/fetch.rs (curl). `FORMSLOT_BIN_DIR`, which only gitleaks read, is retired in favour of `<data folder>/bin/`.

### core/src/install.rs · launcher_path, is_ours

- refers-to: core/src/install.rs :: launcher_path, launcher_word, is_ours, program_of
- kind: rationale
- logged: v0.10.2 · 2026-10-30

Claude Code starts hooks with a minimal PATH on some systems, and a plugin or checkout used without the `formslot` launcher on PATH made every hook fail silently. When `formslot` is on PATH at install time the text stays `formslot` (portable between machines in a committed settings file); otherwise the resolved path of the running binary is written, which is `formslot-cli`, the program the launcher script runs. A committed file with an absolute path is machine specific; doctor reports a repository command that cannot be found. `is_ours` replaces the old prefix test so a second install over an absolute-path entry adds nothing; it reads the first word (quoted or not), takes its file name without `.exe`, and needs `check` or `hook` after it.

### core/src/install.rs · launcher_word, first_word, ours_stale

- refers-to: core/src/install.rs :: launcher_word
- kind: rationale
- logged: v0.10.2 · 2026-10-30

From the fresh-context review. Two defects. First, a formslot hook or `.mcp.json` entry whose program path was stale (the binary moved) counted as "already installed", so `doctor` said run install again and install said nothing to change; `ours_stale` now compares the entry's program with the current launcher and `merge_settings` and `merge_mcp` splice only that one JSON string (the arguments after the program are kept), and `verify` compares hooks with our own command strings normalised, so the guarantee that every other value is unchanged still holds. Second, double quotes let a POSIX shell expand `$`, backticks and backslashes in a path and a `"` in the path broke `first_word`, so a second install did not recognise the entry and appended duplicates (12 commands became 24 before the fix). `launcher_word` now single-quotes on POSIX with `'\''` for a quote and double-quotes only on Windows (where a path cannot hold a `"`); `first_word` is a small word parser (single quotes, double quotes with the POSIX escapes, backslash escapes outside quotes on POSIX only) that returns the decoded program and the rest of the command.

### core/src/lifecycle.rs · exit_reason, drain

- refers-to: core/src/lifecycle.rs :: exit_reason
- kind: rationale
- logged: v0.10.2 · 2026-10-30

`GET /api/lease` joins `GET /api/health` as a request that is not activity (`formslot status` called it, so polling status kept an idle service alive; with a 4 second limit the service stayed up for 12 polls before and stopped at the fourth after). An open connection holds the idle clock, so a client that is still sending is not cut off by an idle stop, and an idle decision is confirmed after 500 ms so a request that arrives in the gap cancels it. `drain` waits up to 5 seconds for in-flight requests and open connections after the listener is closed and before `service.json` goes, so a request that was accepted gets its reply (an open half-sent connection made the stop take 5.4 seconds, a refused one is dropped at exit). http.rs reads the first byte under a 5 second limit before the 15 second read deadline starts, so a silent connection is answered 408 after 5 seconds instead of 15.

### core/src/binres.rs · trusted, in_data_bin

- refers-to: core/src/binres.rs :: in_data_bin
- kind: warning-context
- logged: v0.10.2 · 2026-10-30

A program in `<data>/bin` is run by hooks and indexing, so a folder or file that another user can write is a way to run their code. On POSIX both the folder and the program must be owned by the current user (taken from the owner of `/proc/self`, else of the data folder, as the core has no libc dependency) and carry no group or world write bit, else the resolver skips them and falls through to PATH; `doctor` names the ignored file and checks the `bin/` mode. A path given in `FORMSLOT_<NAME>_BIN` is the owner's explicit choice and is not checked.

### core/src/eval_model.rs · run

- refers-to: core/src/eval_model.rs :: run
- kind: rationale
- logged: v0.11.0 · 2026-10-30

The model arm is the only eval arm that calls a model, so it lives apart from eval.rs and is never in `--arm all`; the A10 gate "pass rate within 1 point" needs a model's answers. It shells out to the external `claude` program (found through binres, `FORMSLOT_CLAUDE_BIN`) with `-p`, which uses the user's Claude Code login; formslot holds no key. The corpus is exported with `git archive` at the indexed commit into `<data>/model-eval/` so the model reads a clean tree, not the user's working copy. The model gets Read, Grep and Glob only (`--tools` plus `--disallowedTools` for every writer, default permission mode, `--safe-mode` so no CLAUDE.md, hook, plugin or MCP server differs between the two arms), and each call has a 120 second limit enforced by killing its process group; a timeout is a fail. `--safe-mode` also means the baseline does not see the corpus's own CLAUDE.md, which is where several owner rules live; the pack carries them, so the with-formslot arm has an advantage on convention and decline tasks that a repository-with-CLAUDE.md agent would partly have anyway. Tool calls are counted from tool_use blocks in the stream-json output, so parallel calls in one turn each count. Grading repeats the retrieval matching on the answer (file path, exact `path#qualified`, slot id, case-insensitive phrase inside a rule string); a phrase is matched literally, so a paraphrased rule is a miss, in both arms alike. Sampling is stratified by kind with largest remainders and a SHA-256 order within kind, so a given seed picks the same tasks. The spend cap stops new runs once the total passes it; runs already started finish.

### core/src/dense/vectors.rs · nearest

- refers-to: core/src/dense/vectors.rs :: nearest
- kind: rationale
- logged: v0.11.0 · 2026-10-30

`nearest` and `POOL_DENSE` are public so `search --dense` and the eval dense arm share one statement; the eval arm used a copy with a fixed 400 neighbours. The review note was right that vec0 cuts to k neighbours before the corpus filter, so a scoped search could return fewer than the pool even when the corpus had enough vectors. It now starts at max(4 x limit, limit + 50), and while the filtered list is short it multiplies k by 4, stopping when k reaches the number of vectors in the store or 4096 (the vec0 k limit). First end to end run on formvis: 17,608 units in 4,235 s (4.16 units per second, 2 cores), so the 2.5 hour estimate was about 2x too high.

### core/src/redact.rs · SHAPES

- refers-to: core/src/redact.rs :: SHAPES
- kind: rationale
- logged: v0.11.0 · 2026-10-30

The keyword secret shape began with `\b`, which does not fire between `_` and a letter, so `client_secret": "..."` and `DB_PASSWORD=...` passed through, and v0.11.0 sends config, script and doc files to agents. It now starts at a non-alphanumeric boundary or the text start, allows `[A-Za-z0-9_]*` before the keyword, and adds `passwd`; the prefix and separator are kept and only the value is replaced. A new shape redacts the password in `://user:pass@host` and keeps the user and the `@`. The last two shapes share one replacement, `${1}${2}MARK${3}`. The regex crate matches in linear time. Checked against the regex version in Cargo.lock on four samples: both keyword forms and the URL are redacted, `tokenizer config` is left alone.

### core/src/eval_model.rs · call, run

- refers-to: core/src/eval_model.rs :: call
- kind: rationale
- logged: v0.11.0 · 2026-10-30

Each claude call gets `--max-budget-usd cap/jobs` and loses `ANTHROPIC_API_KEY` from its environment, so a run bills the user's Claude Code login as documented and not an API key. The cap must be finite and above zero (`nan` had disabled it). A run that times out never reports a cost, so it is charged the larger of its cost and the highest per-run cost seen so far (cap/jobs before any run has finished) toward the stop check; the per-run cost in the report is left as measured. After a clean exit the whole process group is killed before the reader threads are joined, so a grandchild holding the pipe cannot hang the run.

### core/src/eval_model.rs · checkout, one

- refers-to: core/src/eval_model.rs :: checkout
- kind: rationale
- logged: v0.11.0 · 2026-10-30

The export leaves out `docs/eval` (a `git archive` exclude pathspec) so the gold sets and earlier reports cannot be read by the model, and symlinks are removed from the exported tree after extraction so a link cannot lead a read outside it. The directory carries a `-clean` suffix so an older export that still holds docs/eval is not reused. The v0.11.0 model report ran before this exclusion but on a formvis checkout, which holds no gold file, so it was not affected. Answers that name a file by its absolute path inside the checkout have that prefix stripped before grading.

### core/src/hook.rs · run_check, input_digest, update

- refers-to: core/src/hook.rs :: run_check
- kind: rationale
- logged: v0.14.0 · 2026-10-30

The per-session state used to hold one `path|slot` key per warning, so an identical retry, and a changed rewrite of the same file, passed in silence: the reuse check fired once per file and slot per session. The key is now `path|first slot|digest`, where the digest is the first 8 bytes of SHA-256 over the tool input minus `file_path` (top-level keys sorted). An identical write is not warned twice (no nagging); any change to the content is a new key and warns again. The state file is consulted only for a Warn verdict. A Deny (declined feature, or a canonical slot with three strong terms in deny mode) is returned before and without reading it, so a file an agent writes, by hand or with the right digest, can only silence a warning and can never turn a deny into a pass. A declined feature is a Deny in both modes, so it is never suppressed. The old `warned` list is ignored on read. Bounds: warns 64, written 200 and audited 200 entries (oldest dropped, keys over 400 bytes dropped), a state file over 256 KiB is read as empty, writes stay temp file plus rename under the lock. Files older than 3 days (was 7) are pruned at SessionStart and now also on every check, since a user without a SessionStart hook would otherwise never prune. Deny mode on v0.13.0 did deny a retry of the same strong match; the silent pass the finding saw was the warn-level overlap in deny mode (a match below three strong terms), which the old key suppressed.

### core/src/corpus.rs · rename, relocate, add_named

- refers-to: core/src/corpus.rs :: rename
- kind: rationale
- logged: v0.14.0 · 2026-10-30

The corpus name is stored in one place as a key, `corpus.name`; everything else in the store points at the integer `corpus_id` (files, units, search index, memory records, clone and related pairs, dense state), so a rename keeps all of it. The only copies of the text are inside slot manifests: `origin.repo` and each `copies[].repo`, and `slot refresh` refuses a slot whose `origin.repo` is not the corpus name. `rename` rewrites exactly those two fields in one transaction with the name change, and appends a `corpus-rename` event to each slot it touched (the log is append-only, so history stays). `contentHash` covers file hashes only, so it is unchanged. Not touched: memory record text that mentions the old name (owner records are fixed by triggers), `slots.lock.json` files in consumer repositories (they carry no corpus name), hook session state (keyed by session, holds paths), and the throttle stamp `reindex-<name>-<window>.stamp`, which only expires. A generated FORMMAP.md names its corpus and is rewritten by `formslot map <corpus> --formmap`. New names are limited to letters, digits, `.`, `_` and `-` (max 64, not all digits, because `find` falls back to a numeric id). `relocate` proves the checkout is the same repository by requiring the commit the corpus was last indexed at to exist in it, and the same object format; a fresh clone must have fetched that commit. It sets path and remote (credentials stripped) from the checkout and leaves the index alone, so `reindex` then reads only what changed. `add --name` on a path already indexed under another name is refused with the `corpus rename` command, so one path never holds two corpora.

### core/src/hook.rs · keep_last (review fix)

- refers-to: core/src/hook.rs :: keep_last
- kind: rationale
- logged: v0.14.0 · 2026-10-31

This corrects the earlier entry that said keys over 400 bytes are dropped: dropping them meant a write to a long path was warned about on every retry. Warn and audited keys over 400 bytes are now folded to `h:` plus 32 hex characters of their SHA-256, so they dedupe like short keys. `written` entries are kept verbatim up to 4096 bytes, because the Stop audit reads them back as real relative paths, and the state file read cap is 1 MiB so 200 long paths still fit. `rename` now takes an immediate transaction and re-checks the name inside it.

### core/src/slots/source.rs · read

- refers-to: core/src/slots/source.rs :: read, Caps, cut_text
- kind: rationale
- logged: v0.15.0 · 2026-10-31

Subform's testing found that after the owner answers Adapt or Use at a gate for a slot whose code lives in another repository, the agent had no way to get the code: no tool or route returned a slot's source and the other repository is outside its worktree. `read` is the one engine function behind the MCP tool, the command and the route. It resolves the manifest's `origin.repo` to an indexed corpus, takes `origin.commit` (the corpus head, with `pinned: false`, when the manifest has none), and asks the corpus checkout's `git cat-file --batch` for `<commit>:<path>` for each manifest file, so the text is the pinned commit's and never the working tree's. Paths pass `safe_relative` first. Order of work per file: read bytes, hash them with `hash_text` for `matchesManifest`, redact the whole text with `redact::text` (the second secret scan, before any cut so a secret that straddles the cap is still found), then cut. Caps are 64 KiB per file and 256 KiB over the redacted text in total, cut at a line boundary; a file starting past the total cap goes to `omitted` with its size, never silently dropped, and the top-level `truncated` says anything was cut. A file holding a NUL byte is reported `binary` with no text. Licence is the manifest's `license`, else the file's detected licence, and the copy verdict is `pack::copy_verdict`. The exports (`api.exports`, css names), conventions (`invariants`), owner declines and `dependsOn` ride along as a summary so the agent does not need a second `slot_get`. An unknown slot is `None` (404 on the route); an unknown `file`, a corpus that is not indexed and a commit missing from the checkout are errors that name the fix.

### core/src/mcp/tools.rs · source

- refers-to: core/src/mcp/tools.rs :: source; core/src/mcp/schema.rs :: tools
- kind: rationale
- logged: v0.15.0 · 2026-10-31

`slot_source` bypasses `page::text_result` on purpose: that helper holds a result under 25,000 tokens and drops structured content that is over half of it, which would cut file text, and Claude Code itself truncates an MCP result near that size. So the tool carries its own caps: 64 KiB per file as in the engine, 72 KiB per call (the engine's 256 KiB is for the command and the route), one text block per file holding the envelope JSON, a header block with the summary, exports and conventions, and `structuredContent` without the file texts so nothing is sent twice. The header names the omitted paths so the agent can fetch each with `file`. Both the header and the structured content pass `redact` again. The tool description tells the agent to call it after Use or Adapt and to honour the copy verdict and port mode. `slot_source` is listed beside `slot_get`, readOnly, and the server instructions and the unknown-tool message now say nine tools.

Correction (same day): the first version returned `structuredContent` with the file texts removed. A live Claude Code run showed that when `structuredContent` is present the client hands the model only that, so the model got 5742 characters of metadata and no source. The tool now returns no `structuredContent` at all: the header block and one envelope block per file are the whole answer, with the same 64 KiB per file and 72 KiB per call caps. The `redact::value` pass on the structured copy is gone with it; every block was already redacted by the engine (files) or `redact::text` (header).

### core/src/slots/web.rs · source

- refers-to: core/src/slots/web.rs :: source, file_filter; core/src/api.rs :: route, allowed
- kind: explainer
- logged: v0.15.0 · 2026-10-31

The route `GET /api/slots/<id>/source[?file=PATH]` lives in `api.rs` (the router) and calls `web::source`, which uses the standard 64 KiB / 256 KiB caps. `file_filter` decodes only `%2F`, because slot paths are repository-relative with no other characters needing escapes; an unknown id is 404, other failures 422 as the other slot routes do.

### core/src/slots/source.rs · gates

- refers-to: core/src/slots/source.rs :: read, strictness; core/src/mcp/tools.rs :: source; core/src/slots/web.rs :: percent_decode; core/src/slots/manifest.rs :: safe_relative; core/src/redact.rs :: SHAPES
- kind: rationale
- logged: v0.15.0 · 2026-11-01

Review fixes. (1) The scanner decides what may leave: a file is withheld, not redacted, when it is missing from the corpus `file` table, has a `scan_finding` row for its path, has no `blob` row for the pinned oid (never scanned) or has a `blob_finding` row; redaction stays as the second scan for what the first one cannot see. (2) Only canonical and proposed slots give source; the origin must be an indexed corpus. (3) The MCP tool goes through `page::text_result`, the single exit with redaction and the 25,000-token cap; since that cap would cut an envelope mid-JSON, the tool measures the JSON-encoded length of the envelopes (escaping can double a quote-heavy file), shrinks the byte caps proportionally and re-reads up to four times to stay near 80,000 bytes. (4) An empty commit is refused as not indexed. (5) `safe_relative` rejects every control character; the reader now receives only object ids from `git ls-tree -z`, never a `commit:path` string, so no path reaches `cat-file --batch`. (6) The verdict is the stricter of manifest and detected licence unless canonical, where the owner's declared licence stands; an unknown detection carries no information and is ignored. (7) The size comes from the ls-tree entry, so a blob over 4 MiB is listed as omitted without being read. (8) `percent_decode` handles every `%XX`. (9) An unterminated PRIVATE KEY block is redacted to the end of the text by a second shape placed after the closed-block shape, so the last-two-shapes rule in `redact::text` still holds. Driven on a scratch repo: clean file returned; a token file and an unterminated-key file withheld by the scan; a 5 MB file omitted; a declined slot refused; a file name with a space fetched through `%2F` and `%20`; three 60 KB quote files returned within 72 KB encoded without a cap cut; a slot summary holding an unterminated key came back redacted through slot_get.

### core/src/slots/suggest.rs · suggest

- refers-to: core/src/slots/suggest.rs :: suggest, gather, existing
- kind: rationale
- logged: v0.16.0 · 2026-10-31

Candidates are files, not units, because a slot is a set of files and a clone group per function would list one component dozens of times. For the target corpus, `gather` folds every `clone_member` (via its group), `clone_pair` (both sides) and `related_pair` of reason `similar` into one record per file: the other files it matches (best relation, score, largest matched span as `qualified` and lines) and the union of its own duplicated line spans (clone relations only, so nested units are not double counted). `same_name` pairs are ignored because name alone is not evidence of reuse. A file qualifies with a clear surface (an exported top-level unit, or a selector or custom property in a stylesheet) and either `--min-copies` places counting itself with at least 8 duplicated lines, a related-only link of score 0.6 or more with 3 callers, or at least 8 caller files from the `edge` table. Test paths use `search::is_test_path`. Files in one folder with the same main copy location (up to 8) merge into one candidate; a larger set stays per file so the draft stays reviewable. Existing slots are never suggested again: a file is skipped when it is an origin file of any slot in any status (declined included), a recorded clone or similar copy of a slot file, or matches a slot origin file itself; a taken id gets the corpus name appended, then a counter. Drafts read blobs from git objects at the indexed head, skip files with scan findings or NUL bytes, pass signatures, docs and summary through `redact::text`, and are checked with `manifest::validate`; a draft that fails is dropped and reported in `invalid`, so output is always valid. The summary is the file header comment (not a licence header), else the largest doc comment of an export, else the exported names, else the first non-import code lines. `copies` carry an extra `sha256` of the copy file at its corpus head (the schema allows extra keys); `slot propose` clears `copies` as before, so the evidence also sits in `meta.suggest`. appVersion is read from package.json, Cargo.toml or pyproject.toml at the head, else the short commit. The command reads the store only.

### core/src/dense/vectors.rs · nearest (v0.16.0 evaluation note)

- refers-to: core/src/dense/vectors.rs :: nearest; core/src/search/mod.rs :: retrieve_with
- kind: warning-context
- logged: v0.16.0 · 2026-11-01

No code change in `core/src/dense/*` or the eval dense arm. The dense list now joins the ranking through the code-unit pre-fusion in `retrieve_with` (see core/src/search/HASHOUT_LOG.md). Embedding cost measured with the int8 model on 2 cores: subform 6,705 units in 556 s, formslot 1,651 units in 214 s (about 8 units per second; v0.11.0 reported 4 per second for formvis on a busier machine). Embedding is a single transaction chunk per 128 units, so an interrupted build resumes. Setup used the pip wheel onnxruntime 1.23.2 (libonnxruntime.so.1.23.2 copied into `<data>/dense/lib/`) and `dense fetch --yes`; the model, vectors and wheel were deleted afterwards.

### core/src/slots/suggest.rs · unit_doc, suggest (review fixes)

- refers-to: core/src/slots/suggest.rs :: unit_doc, suggest
- kind: warning-context
- logged: v0.16.0 · 2026-11-01

From the turn 13 review. `unit_doc` walks up from a unit's start line; the start is now clamped to the file's line count, so a unit whose stored start lies past the last line (a different line splitter) cannot index out of range. Long ids are cut to 72 bytes before the uniqueness loop rather than after it, so two long ids can no longer truncate to the same value or to a taken one. Left as is: fragment texts are cut before the summary is redacted, so a secret straddling a cut could leave a short tail; the scanner withholds files with findings before this point.

### core/src/keys.rs · the Anthropic key is kept the way FormVis keeps its keys

- refers-to: core/src/keys.rs :: set, get, remove, status; core/src/count.rs :: key; cli/src/key_cmd.rs :: run
- kind: rationale
- logged: v0.16.5 · 2026-11-22

Until now the key was only read: `count::key` asked the password store on every use and fell back to `ANTHROPIC_API_KEY`, and nothing could save or remove it, so a person had to write the entry with another tool. The owner's answer was yes to `formslot key set`, `key remove` and `key status`, kept as FormVis keeps its keys (`backend/app/services/secrets.py` there; the design is followed, no code is taken, FormVis is Python). The rules that follow from that design: the password store is touched only on save, remove and use; status answers from `<data folder>/keys.json`, which holds where the key is and its last four characters and never the key; a save is read back before it is trusted; where no password store answers (a headless Linux machine with no Secret Service) the key goes to `<data folder>/anthropic.key`, created with mode 0600, and the command says so in plain words. That file is a change to the earlier plan in `core/src/search/HASHOUT_LOG.md` ("never written to a file"), made on the owner's word; CLAUDE.md now states it. A use with no index line asks the password store once, so an entry made by other means under service `formslot`, account `anthropic` keeps working and is indexed from then on. An index line whose key is gone (the store answered and had nothing, or the file is missing) is dropped, and the environment variable is tried last.

`key set` takes the key from standard input only, never from an argument, so it does not land in shell history or a process list. On a Unix terminal the echo is turned off with `stty` for the one line and turned on again afterwards and on Ctrl+C (the `ctrlc` handler the command line already links). On Windows the paste is visible and the prompt says so and names the pipe form; hiding it there needs a console call this crate set does not have, and a new dependency was not worth one prompt. A key that was read or saved is passed to `redact::remember`, so it cannot appear in a later message of the same process. Run on Linux with no password store: set, status, status with `--json`, remove twice, a line with a space refused, and `pack --count remote` with no key exiting with the new message. Not run: any system with a password store.

### docs · what leaves the computer

- refers-to: docs/GUIDE.md; docs/CONTRACT.md; README.md; NOTICE.md; SECURITY.md
- kind: warning-context
- logged: v0.16.5 · 2026-11-22

The guide said "Nothing leaves your computer", and the contract named two network commands. There are three, each run only by the person: `pack --count remote` (`core/src/count.rs`, the whole pack prompt and the key to `api.anthropic.com`), `dense fetch --yes` (`core/src/dense/fetch.rs`, a download from `huggingface.co` with the system curl, SHA-256 checked) and `eval --arm model` (`core/src/eval_model.rs`, which starts `claude -p`). The guide, the README and the contract now name all three and what each sends, the guide also says that what formslot gives Claude Code travels with the Claude Code conversation, NOTICE lists `claude` among the programs found on the system and writes formMCP's address under `nodemode-dev`, and `SECURITY.md` is new. Checked by reading: these three are the only places that open a connection to another computer or start a program that does (`git grep` for `ureq::`, `TcpStream::connect`, `Command::new` and `binres::find`; the one `TcpStream::connect_timeout` is the command line reaching the local service).

### core/src/agentfiles.rs · install brings the skill and the scout agent

- refers-to: core/src/agentfiles.rs :: PARTS, state, install, remove; core/src/install.rs :: install, disconnect, connection; .claude-plugin/marketplace.json
- kind: rationale
- logged: v0.16.6 · 2026-11-22

`formslot install` merged the hooks and the server entry, and the README said it "writes the plugin files". It did not: the lookup skill and the scout agent loaded only with `claude --plugin-dir plugin/formslot`, which a person who installed a release never runs. The owner chose: install brings both beside the hooks, a marketplace file exists, and `--plugin-dir` is documented for development.

Install does not register the plugin with Claude Code. A plugin carries its own hooks and its own server entry, and a project that also has the merged hooks would run each hook twice. Instead install writes the two files Claude Code loads from any project, `.claude/skills/formslot-lookup/SKILL.md` and `.claude/agents/formslot-scout.md` (Claude Code's skills and subagents pages, read 22 November 2026: project skills load from `.claude/skills/<name>/SKILL.md`, project subagents from `.claude/agents/`). The text is compiled in with `include_str!` from `plugin/formslot/`, so there is one source and the files match the program. The scout already lists both tool prefixes (`mcp__plugin_formslot_formslot__*` and `mcp__formslot__*`), so the same file serves both routes.

A person may edit either file, so install must tell its own earlier text from theirs. It keeps a SHA-256 per file and per repository in `<data folder>/agent_files.json` (line endings normalised, so a CRLF checkout compares equal). Missing is written; equal to this version is left; equal to what was recorded is an earlier formslot's text and is updated; anything else was changed by hand and is left, with a line saying how to get this version's. Disconnect removes only what it wrote, then the folders it emptied under `.claude`, never `.claude` itself. `connection` now also answers true when one of the files is present, so the guided undo does not call a project "already disconnected" while the files are still there. Every path component is refused when it is a symbolic link, as for the settings file.

The marketplace file lists the plugin at `./plugin/formslot` (a relative path from the marketplace root, the form the marketplace page requires for a plugin in the same repository). Marketplace and plugin are both named `formslot`, so the install id is `formslot@formslot`. Run on Linux in a scratch repository with a made-up home: dry run, install, install again, a hand-changed agent left alone, doctor's four states, and the guided undo removing the skill and keeping the changed agent. Not run: Claude Code itself loading the files, `claude plugin validate` on the marketplace file, and `claude plugin install formslot@formslot`; those are steps in TEST_PLAN.md.

### core/src/connect.rs · Codex, Cursor and Antigravity get the MCP server

- refers-to: core/src/connect.rs :: Agent, connect, toml_add, toml_remove; cli/src/connect_cmd.rs :: run; core/src/setup.rs :: check_tools; cli/src/service_cmd.rs :: doctor
- kind: rationale
- logged: v0.18.0 · 2026-11-22

The README said the stdio server was "for Claude Code, Codex and Cursor" while `install` and `setup` connected Claude Code only. The owner's answer: the finder knows all four agent programs, Claude Code keeps hooks, plugin and skill, and each of the other three gets a connect command. `formslot connect codex|cursor|antigravity` writes one entry into that program's own file and nothing else. The per-project files are the ones FormVis's agent evaluation folder carries (`.cursor/mcp.json`, `.codex/config.toml`) and the workspace file Antigravity's MCP page names (`.agents/mcp_config.json`, global `~/.gemini/config/mcp_config.json`; read 22 November 2026). Codex's `[mcp_servers.<name>]` table and Cursor's `.cursor/mcp.json` are from the handoff's sources and were not read again here.

The two JSON files have the same `mcpServers` shape as `.mcp.json`, so they go through `install::merge_mcp` and `unmerge_mcp` unchanged: text edits that keep every other key, refuse a file with comments and leave an entry changed by hand. TOML has no editor in the crate set and adding one for three lines was not worth a dependency: `toml_add` appends a `[mcp_servers.formslot]` table when no line of the file is that header, and `toml_remove` cuts from that header to the next table header only when the table holds nothing but a `command` line and `args = ["mcp"]`. Run on Linux: add, add again and remove for all three in a scratch project, and a user-level Codex file with another table in it, byte-equal after add and remove. A file connect created is left empty (or `{}`) after remove, not deleted, because connect cannot know it created it.

"The finder knows all four" means `binres::find` is asked for `claude`, `codex`, `cursor-agent` and `agy` by `doctor` and by the first step of setup, with the install line for each (the lines FormVis's `agent_lookup.py` gives). formslot starts none of them; only `eval --arm model` starts `claude`. Not run: any of the four programs reading what connect or install wrote.

### plugin/formslot · matchers, PreCompact, the skills and the counted figures

- refers-to: plugin/formslot/hooks/hooks.json; core/src/install.rs :: SESSION_MATCHER, WRITE_MATCHER, EARLIER_MATCHERS, ours_matchers, normalise; core/src/check.rs :: request_of, lenient; core/src/hook.rs :: run_event, post_tool; plugin/formslot/skills; .claude/skills/formslot-dev; .github/workflows/validate.yml
- kind: rationale
- logged: v0.18.0 · 2026-11-22

Matchers. The handoff's reading of Claude Code's hooks and tools pages: SessionStart can also match `fork`, and the write tools are `Write`, `Edit` and `NotebookEdit`, with no `MultiEdit`. Both files now say `startup|resume|clear|compact|fork` and `Write|Edit|NotebookEdit`, from two constants in `install.rs`. A project connected earlier holds the old matchers, and install leaves a group that already has a formslot hook alone, so the old text would have stayed for ever: `ours_matchers` finds a formslot group whose matcher is exactly one install once wrote and replaces it, and `normalise` hides the matcher of a formslot group from the "nothing else changed" proof, as it hides the command path. A matcher a person changed is not in the list and is left. The check and the post-write hook read `notebook_path` and `new_source`; the field names are the ones Claude Code sends for NotebookEdit as far as this session knows and were not confirmed against a live call, which is a step in TEST_PLAN.md. `MultiEdit` is still parsed, for a Claude Code that sends it.

PreCompact. The help listed it, the code accepted it and returned nothing, and install never wrote a hook for it. It is gone from the help and the special case is gone from `run_event`, so the name is now an unknown event like any other (the command still exits 0: hooks fail open).

Skills. `formslot-lookup` names `slot_status` in its first step, `slot_recall`, `slot_drift` and `slot_remember` where they belong. `formslot-curation` is new: the owner's path from `slot suggest --write DIR` to a confirmed slot, refresh, plan, apply and drift, with the rule that only the owner confirms. It is a second skill and not a section because it triggers on different requests and is read by a different person. Install brings it as a third agent file. `.claude/skills/formslot-dev` is the in-tree guide for work on this repository; it is not shipped, and the registry's `agents.skills` stays the plugin folder. No `.agents/skills` mirror was added: a mirror must stay byte-identical by hand, and Codex was given the MCP server, not skills. The scout agent lists its tools by wildcard, so since v0.17.0 it could reach `slot_remember`; its text now calls `slot_status` when the corpus is unknown and `slot_recall` for the decisions behind a match, and forbids the two tools that write (`slot_remember`, `slot_reindex`), which keeps "read-only scout" true without narrowing the wildcard that serves both install routes.

Counted today, replacing the figures of the v0.9.0 entry above (which said 16 and 429): `formslot-lookup` name 15 characters, description 577, 62 lines; `formslot-curation` name 17, description 634, 45 lines; `formslot-dev` name 12, description 625, 66 lines. All three pass `setup/package_skill`, which now takes a skill folder as its argument.

Validators. `.github/workflows/validate.yml` runs `agentskills validate` on every skill folder (the command of the reference validator package `skills-ref`, Apache-2.0, from PyPI, pinned at 0.1.1; the package installs no command named `skills-ref`, which a first draft of the workflow called) and `claude plugin validate` on the plugin and on the marketplace file. They are in their own workflow, not in `ci.yml`: formcompiler builds a commit only when `ci.yml` passed on it, and a registry outage while installing a validator must not hold a release. `claude plugin validate` opens no session, but it does install the `claude` program on the runner; the handoff says to ask the owner before doing that, so the workflow is the proposal and removing the `plugin` job is the answer "no". `agentskills validate` 0.1.1 was run here on the three skill folders and found each valid; `claude plugin validate` was not run.

### core/src/eval_model.rs · the model arm refuses on Windows

- refers-to: core/src/eval_model.rs :: run, kill_group, call, checkout
- kind: warning-context
- logged: v0.18.1 · 2026-11-22

The model arm stops a `claude` run that passes its time limit with `kill -KILL -pid` on a process group it made with `process_group(0)`, unpacks the export with `tar`, and makes it read-only with `chmod -R a-w`. The process group exists only on Unix, so on Windows a timed-out `claude` and anything it started would have kept running, and the exported tree would have stayed writable while a model worked in it. Between refusing and supporting Windows, refusing was chosen: the Windows path (a job object for the process tree, an archive reader and read-only attributes) cannot be run or even started in this workspace, and a guard that is wrong here fails silently in the two ways that matter, a process that outlives the run and a model writing where it should only read. `run` now returns an error on Windows before it looks for `claude`, the command exits 1, and the message names the arms that do run there. Supporting Windows is left for a session that can run it; TEST_PLAN.md says what to see.

### setup/build_release · no dense program in a macOS release

- refers-to: setup/build_release :: bin; docs/CONTRACT.md :: Dense tier
- kind: warning-context
- logged: v0.18.1 · 2026-11-22

The dense tier loads ONNX Runtime at run time from a path the owner sets. A macOS release is signed with the hardened runtime, and the hardened runtime refuses a library signed by another team unless the program carries the `com.apple.security.cs.disable-library-validation` entitlement (Apple, "Notarizing macOS software before distribution"; single source, from the handoff). The release script builds without features, so a dense program cannot come out of it by accident, but nothing said so. It now asks the built program (`formslot dense status` exits 0 only in a dense build) and stops on macOS when the answer is yes, with the reason. A macOS dense release would need an entitlements file passed to `codesign` and a notice row for the decision; neither exists, on purpose. The guard is macOS only and has not run: there is no Mac here.

### docs/GUIDE.md, CLAUDE.md · the Mac install line and the family list

- refers-to: docs/GUIDE.md :: Install; CLAUDE.md :: What formslot is, and is not
- kind: warning-context
- logged: v0.18.1 · 2026-11-22

The guide told every Mac user to right-click and choose Open, which is advice for an unsigned file. The release is now a signed and notarized disk image, so the guide leads with opening the image and keeps the right-click line only as what to do if macOS still refuses. What a clean Mac really shows for `Install formslot.command` run from the mounted image has not been seen by anyone; it is a step in TEST_PLAN.md, and this bullet should be rewritten from what the tester sees. The Windows line is unchanged: a newly signed program still meets SmartScreen's reputation warning on its first releases. CLAUDE.md said the family lists come from formcompiler's registry; the code reads formMCP's `family.json` (`core/src/family.rs`, format `formmcp-family`), which formMCP generates from that registry, and the line now says so.

### core/src/redact.rs · SHAPES matches more of what the scan flags

- refers-to: core/src/redact.rs :: SHAPES
- kind: rationale
- logged: v0.18.4 · 2026-11-29

Some key shapes the secret scan in `hygiene.rs` flags had no redaction shape: AWS keys starting `ASIA`, fal keys (a UUID, a colon and 32 hex characters), and a value after a name such as `aws_secret_access_key`, which the name-and-value shape missed because `_access_key` followed `secret`. The AWS shape takes both prefixes, a fal shape is added, and the name part of the name-and-value shape accepts `secret`, `secret_key`, `secret_access` and `secret_access_key` with `_` or `-`. The two capture-group shapes stay last, which `text` relies on.

### core/src/setup.rs · known_data_entry covers every file formslot writes

- refers-to: core/src/setup.rs :: known_data_entry, remove_data_dir
- kind: rationale
- logged: v0.18.4 · 2026-11-29

Deleting the data folder skipped files formslot itself writes there and then said formslot did not create them: `keys.json`, the key file `anthropic.key` that `formslot key set` writes where there is no system password store, `agent_files.json`, and the rotated log `formslot.1.log` (the list expected a `formslot.log.` prefix). The list now holds those, the temporary files their writers leave if stopped part way (`keys.tmp`, `anthropic.tmp`, `service.json.tmp`, `agent_files.json.formslot-*`), and keeps the old `formslot.log.` prefix. The `bin` folder stays off the list: the person puts programs there. Removing the key from the system password store at uninstall is not done here; that is a separate choice for the owner.

### core/src/keys.rs · reading where the key is never creates the data folder

- refers-to: core/src/keys.rs :: index_path, file_path, write_private, status
- kind: rationale
- logged: v0.18.4 · 2026-11-29

`index_path` and `file_path` went through `config::data_dir()`, which creates the folder when it is missing, so `key status` and the key check in `setup --remove` made an empty data folder again after the removal had deleted it, and a second removal then reported a data folder to keep. The paths now come from `config::data_dir_path()`, which only names the folder, and `write_private` creates it before writing, so `key set` works on a fresh computer as before. A key read or a removal that finds nothing leaves no folder behind.

### core/src/binres.rs · install_dirs; core/src/setup.rs · hint (family finder 1.2.0)

- refers-to: core/src/binres.rs :: install_dirs, find, source; core/src/setup.rs :: hint
- kind: rationale
- logged: v0.19.0 · 2026-12-11

formslot has no copy of the family's `agent_lookup.py`; `binres` and the install lines in `setup::hint` are its port, and they follow finder 1.2.0. Grok Build's installer puts `grok` in `~/.grok/bin` (Windows: `%USERPROFILE%\.grok\bin`, or `%LOCALAPPDATA%\Programs\grok`) and a program started from a desktop launcher may not have that folder on PATH, so `find` looks there last, after the override, the data folder and PATH, and `source` reports "install folder". The install lines are the finder's: Grok's `curl -fsSL https://x.ai/cli/install.sh | bash` and `irm https://x.ai/cli/install.ps1 | iex`, and Cursor's Windows line `irm 'https://cursor.com/install?win32=true' | iex` where the Unix line was shown before. The finder's `install_argv` is not ported: formslot opens no terminal tab and runs no installer, it only prints the line.

### core/src/binres.rs · start; core/src/eval_model.rs · call

- refers-to: core/src/binres.rs :: start, cmd_safe, short_name, shim_target, batch_file, plain_name; core/src/eval_model.rs :: call
- kind: rationale
- logged: v0.19.0 · 2026-12-11

On Windows, `binres::find` can return a `.cmd` or `.bat` (an npm install of `claude` is `claude.cmd`), and Rust starts such a file through cmd.exe, which reads `& | < > ^ ( ) ! %` and quotes in its own way. `start` is the Rust form of the family finder's `start_argv` (1.2.0): a program that is not a batch file starts directly; an npm, pnpm or bun shim starts as the node or bun script (or the .exe) it names, with no command interpreter; any other batch file starts only when every word passes `cmd_safe`, after words with a space are given by their short (8.3) name (`GetShortPathNameW` from kernel32, no new dependency). A refusal names `FORMSLOT_<NAME>_BIN` so the person can point at the .exe. `eval --arm model` builds its words as a list and starts `claude` through it; its prompt already goes on standard input and it passes no system note or inline settings, so nothing else moves to a file. The arm itself still refuses Windows (see "the model arm refuses on Windows"); this keeps the start safe if that changes. Checked: `binres.rs` alone in a scratch crate with clippy for `x86_64-pc-windows-gnu` and Linux, and the shim reader on a copy of npm's `claude.cmd`. Not run on Windows.

### core/src/hygiene.rs, core/src/eval.rs, core/src/dense/fetch.rs · found programs start through binres::start

- refers-to: core/src/hygiene.rs :: scan_with_gitleaks; core/src/eval.rs :: ripgrep_version, rg_counts; core/src/dense/fetch.rs :: fetch
- kind: rationale
- logged: v0.19.0 · 2026-12-11

`gitleaks`, `rg` and `curl` are found the same way as `claude` (override, data folder `bin`, PATH), so a `.cmd` or `.bat` wrapper there met the same cmd.exe parsing: the scanned folder's path, the search terms of the baseline arm and the download path. Each now starts through `binres::start` with every word in its list, so the check sees all of them. `start` takes `OsStr` words, and only the batch-file route on Windows needs them as text, so a Unix path that is not UTF-8 still reaches the program unchanged. A refusal is an error where the caller had one (`gitleaks failed`, the download) and "not available" for ripgrep, as a missing `rg` was.

### core/src/connect.rs · Grok Build, the fifth agent program

- refers-to: core/src/connect.rs :: Agent, AGENTS, toml_file, connect; cli/src/connect_cmd.rs :: USAGE, run
- kind: rationale
- logged: v0.19.0 · 2026-12-11

The family adds Grok Build (`grok`) as the fifth agent program. It reads a project's `.mcp.json` in Claude Code's format and keeps user servers in `~/.grok/config.toml` as `[mcp_servers.<name>]` tables, the shape of Codex's file (`grok mcp add` writes the same table). So `connect grok` needs no new writer: the project file goes through `merge_mcp` and `unmerge_mcp`, the user file through the TOML section code. The choice between the two writers is now made by the file's extension (`toml_file`), not by the program, and `connect` no longer takes the program. The project file is the one `formslot install` writes for Claude Code, so connecting Grok after install changes nothing, and `connect grok --remove` disconnects both; the usage says so. Decided against a Grok-only project file: Grok has none, and a second copy of the entry would drift. Checked with a made-up HOME: a user file with another table and a key kept, added, added again (left), removed; a project `.mcp.json` with another server kept, added and removed. Not run: a real Grok Build reading either file.

### core/src/setup.rs · check_tools; cli/src/service_cmd.rs · doctor look for grok

- refers-to: core/src/setup.rs :: check_tools; cli/src/service_cmd.rs :: doctor
- kind: rationale
- logged: v0.19.0 · 2026-12-11

The first step of setup and `doctor` list the agent programs the person may connect, now five with `grok`, optional like the other three, with Grok's own install line when it is missing. Setup still installs nothing. Checked: `doctor` with a made-up HOME and a stand-in `grok` in `~/.grok/bin`, off PATH, reports it with "install folder".

### core/src and cli/src · clippy clean under -D warnings

- refers-to: core/src/eval_model.rs :: one; core/src/slots/suggest.rs :: record, suggest (BucketKey); core/src/symbols/mod.rs :: Cx::unit; core/src/search/lexical.rs :: Weights; cli/src/setup_cmd.rs :: ConnectionRow
- kind: rationale
- logged: v0.19.1 · 2026-12-11

`cargo clippy --all-targets -- -D warnings` failed with 72 errors on Rust 1.97 (65 in core, 7 more in cli once core passed). Each site was fixed by hand where the lint names a plain rewrite: nested `if` joined into one `if let` chain, `sort_by_key` in place of `sort_by` on one key (the order of equal keys is kept, both sorts are stable), `.into()` and `Ok(..?)` dropped where the type was already the result's, a loop counter replaced by `enumerate`, `Excerpter` derives `Default`, and so on. Behaviour is unchanged at every site. Three functions keep their eight or nine arguments under `#[allow(clippy::too_many_arguments)]` on that function only, as `corpus.rs :: process_entry` already did: `eval_model.rs :: one`, `suggest.rs :: record` and `symbols/mod.rs :: Cx::unit`. Bundling their arguments into a struct would touch every caller for no gain, and a workspace `clippy.toml` threshold would loosen the lint for every other function. The three `type_complexity` sites got a `type` alias instead of an allow, the fix the lint asks for. CI now runs the check, so a new lint on a later stable shows up on the pull request that meets it.

That happened on this pull request: GitHub's stable was Rust 1.100, whose clippy adds `chunks_exact_to_as_chunks`, and it named the three blob decoders, `dedup.rs :: decode_u32`, `dedup.rs :: decode_u64` and `related.rs :: decode`. Each now reads `as_chunks::<N>().0` and turns every fixed-size array with `from_le_bytes`. `as_chunks` drops a trailing partial chunk exactly as `chunks_exact` did, so a blob whose length is not a multiple of the width decodes the same, and it is stable since Rust 1.88, below the workspace's `rust-version` of 1.90. Checked with clippy 1.100 and 1.97 under `-D warnings`, `cargo fmt --check` and `cargo test --locked` on both.

### core/src/count.rs · the bundled roots on Android

- refers-to: core/src/count.rs :: remote; NOTICE.md (webpki-roots paragraph)
- kind: rationale
- logged: v0.20.0 · 2026-12-15

On Android formslot is its own program started by a Form app (`libformslot.so`) or a Termux shell, with no Java runtime in its process. `rustls-platform-verifier` on Android calls into the Java `X509TrustManager` and needs `init_hosted` with a JVM and a Context first; without it the first TLS check panics ("Expect rustls-platform-verifier to be initialized"). So on `target_os = "android"` `count_tokens` uses `RootCerts::WebPki`, the Mozilla list ureq already compiles in (webpki-roots, already in NOTICE.md); every other target keeps the system store. Decided against initialising the verifier through JNI: there is no JVM to attach to in a child process, and only this one call uses TLS. Checked: the Android build compiles; the call itself was not made from a device.

### core/src/setup.rs · Termux

- refers-to: core/src/setup.rs :: Os::Termux, termux_prefix, os, hint, user_bin_dir
- kind: rationale
- logged: v0.20.0 · 2026-12-15

Agents on an Android device run in Termux, an aarch64 Linux userland on Android's own C library, so formslot built there has `target_os = "android"`. `termux_prefix` is `$PREFIX` when the program is an Android build and `$PREFIX/bin` exists (Termux sets `PREFIX=/data/data/com.termux/files/usr`); a Form app's copy started from `nativeLibraryDir` has no `PREFIX` and is never taken for Termux. In Termux, setup places the program in `$PREFIX/bin`, which is already on PATH, so no shell startup file is edited, and the hints for git and ripgrep are `pkg install git` and `pkg install ripgrep`. Decided against `~/.local/bin` there: it would need a PATH line in a startup file whose choice depends on how Termux starts its shell, while `$PREFIX/bin` is where every Termux package puts its programs and needs no line at all. No service manager, file watcher or shell hook in formslot assumes a desktop: the service is started by formslot itself, and Claude Code's hooks call the program by its full path. Checked: the Android build compiles; not run inside Termux here (no device).

### core/src/sealed.rs, core/src/keys.rs · the key is never kept in plain text

- refers-to: core/src/sealed.rs :: get, set, remove, drop_key, write_private; core/src/keys.rs :: seal_plain, sealed_get, set, remove, status, get, file_left; core/src/setup.rs :: known_data_entry; cli/src/setup_cmd.rs :: keep_key
- kind: rationale
- logged: v0.22.0 · 2026-12-22

Where no password store answered, `key set` wrote the Anthropic key as plain text in `anthropic.key`. The owner wants every Form app to keep keys the same way: the system store, else a sealed file, never plain. `sealed.rs` writes the family's format (`FSS1`, a 12-byte nonce, AES-256-GCM over a JSON map, additional data `form-secrets:formslot`) to `secrets.sealed`, with the 32-byte key in the user's config folder and never in the data folder. It uses `ring`, which rustls already compiles into the program, so no crate is added.

A plain file from an earlier version is sealed the first time `key status` or a use sees it, and removed only after the sealed copy read back; if sealing fails the plain file stays, because losing the key is worse. That step does not touch the password store, so `status` still never asks it. The first use after a password store appears moves the sealed key there. When the last key is removed, or the data folder is deleted, the sealing key goes too. This protects a copied or backed-up data folder; another program of the same user can read both files.

### core/src/redact.rs · is_call, is_css_class

- refers-to: core/src/redact.rs :: text, is_call, is_declared, quoted_argument, starts_a_word, is_css_class
- kind: rationale
- logged: v0.22.1 · 2026-12-25

Two shapes took ordinary code for a secret, so an agent was handed source that differs from the repository: the value after a key name (`let secret_key = compute_the_secret_value(a)`) and a CSS class that starts with `sk-` and is long. Both keep their patterns; a hit is now looked at once more before it is replaced.

A call and a passphrase made of joined words can be the same characters, so the shape of the value alone decides nothing. A value is shown only when it is unquoted, follows `=` or `:`, holds only letters, `_` and `.`, is made of joined words, is followed by `(`, and the code beside it proves a call: the name is declared there (`let`, `let mut`, `const`, `var`, `val`) or is a field of `self` or `this`, or the first argument is a quoted word, as in `document.getElementById("pw")`. A class is shown only as `.sk-words {`, lowercase letters and hyphens, with the dot at the start of a word. Everything else is redacted as before, so three kinds of ordinary code still are: a dotted path that is not called, a Python local set from a call with no quoted argument, and a class in a selector list. That is the safe side: a missing piece of code can be read in the file, a shown secret cannot be taken back.

Excerpts pass the filter twice, the second time inside JSON, where a line break is the two characters `\n`; `starts_a_word` accepts those, or the second pass would redact what the first one kept. Checked with a throwaway program that ran the filter of v0.22.0 and this one side by side over generated lines (settings files, YAML, connection strings, addresses, command lines, prose), both plain and inside JSON: nothing is shown that was hidden before except the class shape itself.

### core/src/agentfiles.rs · released, state, why_changed

- refers-to: core/src/agentfiles.rs :: PARTS, state, why_changed, install, remove; .docs/wiki/Releasing.md
- kind: rationale
- logged: v0.22.1 · 2026-12-25

The record in `agent_files.json` is keyed by the project's path and lives in the data folder, so a moved project or a new data folder made formslot call its own older text changed by hand and never update it. Each `Part` now also lists the SHA-256 of every text released for it since v0.16.6, the first version that wrote these files; the lists were computed from the release commits. A release that changes a text adds its hash.

Undo follows the same rule, so it also removes a released text it has no record of. That cannot reach a person's words: the hash covers the whole file, with CRLF read as LF and nothing else forgiven, so one changed character, a byte order mark or a trailing space makes it a text formslot does not know, and it stays. `state` used to call any file it could not read missing, and install then wrote over it; a file that is there but is not UTF-8 text, or cannot be opened, now counts as changed and is left. The three places that name the reason share `why_changed`: "changed by hand" is said only when the record shows that formslot wrote something else there.

### core/src/store.rs · migrate

- refers-to: core/src/store.rs :: Store::migrate
- kind: rationale
- logged: v0.22.1 · 2026-12-25

The schema version was read before the write lock was taken, so two processes opening a new or upgraded store could both run one migration and the second failed on a table that was there. Each migration now begins IMMEDIATE and reads `user_version` again inside; the one that waited finds the work done and goes on. The first read stays outside, so a store that is up to date takes no write lock when it is opened.

### core/src/discovery.rs, core/src/hook.rs · index.lock, one process indexes at a time

- refers-to: core/src/discovery.rs :: IndexTurn, try_index_turn, index_turn, index_running; core/src/corpus.rs :: add_named, reindex; core/src/api.rs :: indexing; core/src/mcp/tools.rs :: reindex; core/src/hook.rs :: queue_reindex, spawn_reindex; core/src/store.rs :: describe; cli/src/corpus_cmd.rs :: index_turn, reindex
- kind: rationale
- logged: v0.22.1 · 2026-12-25

An index run holds SQLite's write lock from start to end, minutes for a first read of a big repository, and the only other guard was a mutex inside one process. Another command that wrote failed after 5 s with "database is locked", and the reindex the hook starts failed the same way with nobody to read it. `index.lock` in the data folder is now locked by the process that indexes. `add_named` and `reindex` take an `IndexTurn` as an argument, so a caller that forgot the lock does not compile, and it is taken before the corpus is looked up, because two runs that both found no corpus of that name would both create it.

A person at a terminal waits up to 30 minutes and is told why; the service and `slot_reindex` wait 30 s, so that a request does not hang for minutes. A write that is not an index run still gets SQLite's 5 s, and `describe` then says that another process is indexing instead of naming the database. Where a file cannot be locked at all the turn is granted, as before the lock existed: refusing would stop all indexing there. The lock belongs to the open file, so a process that is killed leaves nothing locked.

The hook would now pile up waiting processes, one per 20 s window. A `reindex` of HEAD holds a second lock per corpus, `hooks/reindex-<id>.queued`, while it waits, and the hook starts none while that is held. It is let go before HEAD is read: a write that comes later finds it free and starts its own run, so no commit is missed. A reindex that fails writes `reindex_error` to the log.

### core/src/eval_model.rs · call, the group of a finished run

- refers-to: core/src/eval_model.rs :: call, kill_group
- kind: warning-context
- logged: v0.22.1 · 2026-12-25

`try_wait` has already reaped the leader when it reports an exit, so its process group id may be given to something else. The group is signalled after a clean exit only while a leftover process still holds an output pipe, which is also the case that would hang the two reader threads. The timeout path is unchanged: there the leader is alive when the group is killed.

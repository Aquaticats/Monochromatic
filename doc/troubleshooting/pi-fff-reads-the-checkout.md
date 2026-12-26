# `@ff-labs/pi-fff` reads the whole checkout on start and on ignore-file changes

## Symptom

A Pi run in a large worktree makes several GB of disk reads in bursts.
Measured 2026-12-26 05:51 to 05:56 `-05:00`:
each running `pi` process had read 3.4 to 7.5 GB
with 0.6 to 1.3 million read calls in 28 to 43 minutes,
including bursts of 56,583 and 58,555 read calls and 358 and 252 MB within 3 s in two runs.
The worktree has 57,832 tracked files.

## Root cause

`@ff-labs/pi-fff` 0.9.6 is a Pi package in
`~/.pi/agent/npm/node_modules/@ff-labs/pi-fff`.
Its `session_start` handler awaits `ensureFinder` unconditionally:

- `src/index.ts:467-495`:
  `pi.on("session_start", ... await ensureFinder(activeCwd))`.
- `src/index.ts:334-357`:
  `ensureFinder` calls `FileFinder.create` with
  `basePath`,
  `aiMode: true`,
  `enableHomeDirScanning: true` and no
  `disableWatch`,
  `disableContentIndexing` or `disableMmapCache`.

Its library `@ff-labs/fff-node` 0.11.0 defaults all three to enabled:

- `dist/fff-api.d.ts:45-62`:
  `disableMmapCache`,
  `disableContentIndexing` and `disableWatch` exist as options.
- `dist/index.js:1454-1478`:
  `FileFinder.create` turns each absent disable flag into an enabled native feature
  (`!(options.disableContentIndexing ?? options.disableMmapCache ?? false)` at `:1461`,
  `!(options.disableWatch ?? false)` at `:1462`).
- `dist/index.js:370-395`:
  the native create call receives `enable_mmap_cache`,
  `enable_content_indexing` and `watch`.

So opening the finder scans paths,
watches the tree,
builds a content index that reads file contents in the background
and warms an mmap cache.
A changed ignore file or a rescan event makes the watcher scan the tree again.

The extension exposes no environment variable or flag to skip `ensureFinder`.
`PI_FFF_MODE` and `--fff-mode` change only tool names and mentions;
`FFF_FRECENCY_DB`,
`FFF_HISTORY_DB` and `FFF_ENABLE_ROOT_SCAN` do not disable scanning.
The library options that would (`disableWatch`,
`disableContentIndexing`,
`disableMmapCache`)
are not passed by the extension and no environment variable overrides them.

## Verification

Versions and files observed:

- `@ff-labs/pi-fff` `0.9.6`,
  `~/.pi/agent/npm/node_modules/@ff-labs/pi-fff/src/index.ts`
- `@ff-labs/fff-node` `0.11.0`,
  `~/.pi/agent/npm/node_modules/@ff-labs/fff-node/dist/index.js` and `dist/fff-api.d.ts`
- Pi `1.12.0`,
  `/home/user/Monochromatic/package/advisor/core/node_modules/@earendil-works/pi-coding-agent`

A throwaway 300-file repository in `${HOME}/temp/agent/pi-reads-look-scratch` was started with bare Pi in RPC mode
(`--mode rpc --no-session --agent-dir <empty settings>`),
and `syscr` and `read_bytes` were read from `/proc/<pid>/io` every 0.5 s:

- Without the extension:
  219 read calls and about 4.5 MB in 6 s.
- With `-e ~/.pi/agent/npm/node_modules/@ff-labs/pi-fff/src/index.ts`:
  733 read calls and about 16 MB in 3 s at session start.
- Writing `.gitignore` at 4 s:
  a further 326 read calls and about 3 MB,
  a full rescan.
- Writing 100 new files at 4 s:
  a further 620 read calls,
  path updates only.
- A commit at 4 s:
  a further 149 read calls,
  no full rescan.
- A merge at 4 s:
  a further 324 read calls and about 1 MB,
  a rescan of the changed paths.

The earlier 40 s measurement on one worktree in
`resume-codex-session-01a295da-2026-12-22/what-the-file-finder-reads.ts`
read 34,662 calls and 596 MB with the content index
and 10,585 calls and 234 MB with `disableContentIndexing` and `disableMmapCache`,
still unfinished at 40 s.

The Pi settings file read by Pi 1.12.0 on this account on 2026-12-26
(`~/.pi/agent/settings.json`) did not list `npm:@ff-labs/pi-fff` in `packages`;
a fresh `pi --offline --mode rpc --no-session` under `strace -f -e trace=openat,execve`
opened no file under `@ff-labs`,
so Pi does not load the extension from the current settings.
The package is present as a dependency in `~/.pi/agent/npm/package.json`.
A run or session that does load it gets the reads above.

## Verified workarounds

- Remove `npm:@ff-labs/pi-fff` from Pi's `packages` in `~/.pi/agent/settings.json`
  (or replace its plain string entry with the object form
  `{"source": "npm:@ff-labs/pi-fff", "extensions": [], "skills": [], "prompts": [], "themes": []}`).
  Restart Pi afterwards.
  Cost:
  `ffgrep`,
  `fffind`,
  `fff-multi-grep` and FFF-backed `@` completion are gone.
- Every driven run is handed `--tools +grep,+find` by
  `package/pi-shared/subagent-driver/src/pi-command-line-of-a-run.ts`,
  so Pi's built-in `grep` and `find` tools are present in the run.
  A headless session created through Pi's SDK with `tools: ["+grep","+find"]`
  had active tools `read`,
  `bash`,
  `edit`,
  `write`,
  `grep`,
  `find`;
  without the modifier only `read`,
  `bash`,
  `edit`,
  `write`.
  The driver's README and `drive-pi-subagent.unit.test.ts` hold the control.
- Do not pass `--no-extensions` to Pi to remove this extension:
  it also removes the owner's other extensions (including the `process` tool the driver reads)
  and Pi's built-in extensions.

## What we learned today

- Pi only discovers packages listed in `packages` in `settings.json`,
  explicit `--extension` entries and `~/.pi/agent/extensions`.
  `~/.pi/agent/npm/package.json` is not auto-loaded by Pi 1.12.0.
- The extension's own flags cannot turn off the index,
  watcher or mmap cache.
- The watcher treats an ignore-file change as a rescan,
  so one tool call that edits or creates an ignored pattern
  can trigger another whole-tree read.

## What does not work

- Setting `PI_FFF_MODE=tools-only` (or `override`):
  `session_start` still awaits `ensureFinder`.
- Setting `FFF_FRECENCY_DB` or `FFF_HISTORY_DB`:
  the finder is still created on `basePath`.
- Adding `--exclude-tools ffgrep,fffind`:
  the extension's `session_start` still creates the finder.

## Upstream filing decision

No upstream issue is drafted and nothing is filed.
The extension has no option to disable the scan,
and the library already offers the disable flags;
an upstream change would be to expose them through extension flags or environment.

## Status

Unapproved and non-final.
Written by the pi-reads-look run on 2026-12-26.
Done:
source trace at the versions above,
throwaway-repo process counters,
SDK check that `--tools +grep,+find` activates the built-in tools.
Open:
the library's default full content index was not rebuilt on this worktree after the owner change,
and no counter was taken on this worktree for the no-extension arm;
only the throwaway repository and the earlier record quoted above were measured.
A long tool call that changes no file was not measured on this checkout;
only the gitignore-change,
new-files,
commit and merge events were.

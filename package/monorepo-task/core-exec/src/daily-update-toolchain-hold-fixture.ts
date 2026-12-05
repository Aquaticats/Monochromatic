/**
 What `mpm-shadow update` and `mpm-shadow install` printed on the nights the daily update has to read, and the lines
 `mise` printed around them, kept apart from the tests that use them so the tests stay inside the file's line budget.

 Every text here was taken from a real run of the `mpm-shadow` binary built from `main` in this worktree
 (`cargo build --release`), against a disposable folder holding a copy of this repository's `toolchain.plan.jsonc` and
 `toolchain.lock.json` (or a two-entry copy of them), with `HOME` and every `XDG` folder pointing inside that folder. The
 line beside each text says which run it was. Where a capture holds the plan's other lines, the text below keeps the ones
 that carry what a test needs and says so. The two `MISE_` texts are the exception to the `mpm-shadow` rule: they are the
 lines `mise` itself printed around a task, and the doc of each names the `mise run` it was copied from.

 @module
 */

/**
 One held tool and the tools around it moving, as the plain `update` of 2026-12-04 printed them: the first nine lines and
 the last line of that report, verbatim, with the sixty lines between them left out.

 That run held `node`, because `SHASUMS256.txt` of Node.js 26.14.0 has no row for one archive, and moved twelve tools;
 it ended `3`. This is the shape issue 6917 was filed on.
 */
export const REPORT_ONE_HELD_REST_MOVED: string = [
  'unchanged bin',
  'unchanged mpm',
  'unchanged bun',
  'updated   pnpm  12.23.0 -> 12.26.0',
  'unchanged cargo:fd-find',
  'unchanged ripgrep',
  'unchanged cargo:fastmod',
  'unchanged cargo:cargo-fuzz',
  'held      node  SHASUMS256.txt of Node.js 26.14.0 has no row for node-v26.14.0-linux-arm64-musl.tar.gz',
  'toolchain update: wrote toolchain.lock.json (12 tools moved, 1 tools held)',
].join('\n',);

/**
 A night whose only news is the held tool, from the third `update` of the same folder: nothing moved, one tool was held,
 and the last line says the lock is already current. The lines are the first four of that report and its held line and last
 line, verbatim, with the sixty-three lines between them left out; every one of those is `unchanged`.
 */
export const REPORT_NOTHING_MOVED_ONE_HELD: string = [
  'unchanged bin',
  'unchanged mpm',
  'unchanged bun',
  'unchanged pnpm',
  'held      node  SHASUMS256.txt of Node.js 26.14.0 has no row for node-v26.14.0-linux-arm64-musl.tar.gz',
  'toolchain update: toolchain.lock.json is already current (0 tools moved, 1 tools held)',
].join('\n',);

/**
 A plan whose one tool that needs a lookup was held, verbatim from an `update` over a two-entry copy of the plan
 (`llama.cpp`, whose request names an exact version, and `node`).

 Its tool lines say only `pinned` and `held`, so the daily update reads it as the night whose lookups all failed: in a plan
 with one tool that needs a lookup, holding that tool *is* every lookup failing. It is here to hold that boundary, not as
 an example of a night with one held tool.
 */
export const REPORT_ONLY_LOOKUP_TOOL_HELD: string = [
  'pinned    llama.cpp',
  'held      node  SHASUMS256.txt of Node.js 26.14.0 has no row for node-v26.14.0-linux-arm64-musl.tar.gz',
  'toolchain update: toolchain.lock.json is already current (0 tools moved, 1 tools held)',
].join('\n',);

/**
 The whole plan held and nothing moved, from the `update` of 2026-12-04 run inside a network namespace of its own
 (`unshare --user --map-root-user --net`), which is a night with no network: the first two lines and the last line,
 verbatim, with the sixty-six lines between them left out.

 Every tool line of that report says `held`, but the one entry whose request names an exact version
 (`pinned    llama.cpp`), which the command keeps without asking anything. Its last line, with 0 tools moved, still says
 the lock was written.
 */
export const REPORT_NOTHING_LOOKED_UP: string = [
  'held      bin  https://api.github.com/repos/marcosnils/bin/releases?per_page=1: the request failed: client error (Connect)',
  'held      mpm  https://pypi.org/pypi/meta-package-manager/json: the request failed: client error (Connect)',
  'pinned    llama.cpp',
  'toolchain update: wrote toolchain.lock.json (0 tools moved, 68 tools held)',
].join('\n',);

/**
 A failed lookup that wrote nothing, as `format_update_report` builds it for a status `1`: a `failed` line and the
 summary sentence (`package/mpm-shadow/cli/src/toolchain/update/the_update_report.rs`).

 Built here rather than captured: no run of the built command was made for it, because a plain `update` holds instead of
 failing when any tool answers.
 */
export const REPORT_LOOKUPS_FAILED: string = [
  'failed    node  SHASUMS256.txt of Node.js 26.14.0 has no row for node-v26.14.0-linux-arm64-musl.tar.gz',
  'toolchain update: 1 lookups failed; toolchain.lock.json was not written',
].join('\n',);

/**
 The refusal `mpm-shadow install` printed, verbatim, when the plan was ahead of the lock for a held tool: a copy of this
 repository's plan with `node` edited to an exact version after the lock was written, after the `update` that held it.

 The message is one line of the program's standard error, with the line ends it builds inside it escaped as `\n`; the
 sentence is `preparing_the_lock.rs`'s, and it names the entry as `  <tool id>: <why the lookup failed>`.
 */
export const INSTALL_REFUSED_PLAN_AHEAD: string = `mpm-shadow: mpm-shadow install could not resolve the plan entries ${
   String.raw`the lock lacks, so it wrote nothing and installed nothing:\n  node: SHASUMS256.txt of Node.js 26.14.0 has no row `
   }for node-v26.14.0-linux-arm64-musl.tar.gz\\nfix the lookup and run \`mpm-shadow install\` again, or run `
  + `\`mpm-shadow update <id>\` to see it on its own`;

/**
 The line `mise` prints before a task's own output: the prefix it gives a task of the repository's root config, `//`, the
 task's name, and the command it runs, cut where the terminal it measured ran out of room.

 Copied from a real `mise run toolchain:update` under mise 2026.11.14, the version installed on the machine the daily
 update runs on: a stand-in task of the same name, in a config holding `monorepo_root = true` as this repository's root
 config does, printed it uncut as `[//:toolchain:update] $ const { existsSync, readdirSync, statSync } = await
 import('node:fs');` on standard error, and the journal of the 2026-12-04 run holds the cut form below. The cut is mise's
 own: it shortens the echoed command to the width it measures, so both a cut line and an uncut one carry this prefix.
 */
export const MISE_ECHO_OF_THE_UPDATE_COMMAND: string
  = '[//:toolchain:update] $ const { existsSync, readdirSync, statSync } = await imp…';

/**
 The sentence `mise` prints after that task, on standard error, when the task ended with a status other than 0: the
 update's own status `3` for a held tool reaches the step as this line and nothing else.

 Copied from the same two captures as `MISE_ECHO_OF_THE_UPDATE_COMMAND`; both hold it word for word.
 */
export const MISE_SAYS_THE_UPDATE_TASK_FAILED: string = '[//:toolchain:update] ERROR task failed';

/**
 A refusal of the install step that is not the hold's echo: rows that could not be installed, verbatim from the same
 folder's first `install`, with its first line left out because it names the folder's own paths.
 */
export const INSTALL_ROW_FAILED: string = [
  'toolchain install: 53 installed, 0 unchanged, 16 failed',
  'toolchain install: pnpm failed: bin install (pnpm) failed for pnpm: • Getting v12.26.0 release for pnpm/pnpm',
].join('\n',);

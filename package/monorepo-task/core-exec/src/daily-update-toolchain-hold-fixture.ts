/**
 What `chromapm update` and `chromapm install` printed on the nights the daily update has to read, and the lines Pants
 logged around them, kept apart from the tests that use them so the tests stay inside the file's line budget.

 These fixtures adapt reports captured in this worktree to the current program, task and lock names
 (`cargo build --release`), against a disposable folder holding a copy of this repository's `chromapm.plan.jsonc` and
 `chromapm.lock.json` (or a two-entry copy of them), with `HOME` and every `XDG` folder pointing inside that folder. The
 line beside each text says which run it was. Where a capture holds the plan's other lines, the text below keeps the ones
 that carry what a test needs and says so. The three Pants texts are the exception to the `chromapm` rule: they are the
 lines Pants logged around a target, captured from a real run of `pants --no-pantsd export-codegen
 //package/monorepo-task/core-exec:lint.types` on 2026-12-19, with its machine path replaced by the relative package path.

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
  'unchanged chromapm',
  'unchanged bun',
  'updated   pnpm  12.23.0 -> 12.26.0',
  'unchanged cargo:fd-find',
  'unchanged ripgrep',
  'unchanged cargo:fastmod',
  'unchanged cargo:cargo-fuzz',
  'held      node  SHASUMS256.txt of Node.js 26.14.0 has no row for node-v26.14.0-linux-arm64-musl.tar.gz',
  'chromapm update: wrote chromapm.lock.json (12 tools moved, 1 tools held)',
].join('\n',);

/**
 A night whose only news is the held tool, from the third `update` of the same folder: nothing moved, one tool was held,
 and the last line says the lock is already current. The lines are the first four of that report and its held line and last
 line, verbatim, with the sixty-three lines between them left out; every one of those is `unchanged`.
 */
export const REPORT_NOTHING_MOVED_ONE_HELD: string = [
  'unchanged bin',
  'unchanged chromapm',
  'unchanged bun',
  'unchanged pnpm',
  'held      node  SHASUMS256.txt of Node.js 26.14.0 has no row for node-v26.14.0-linux-arm64-musl.tar.gz',
  'chromapm update: chromapm.lock.json is already current (0 tools moved, 1 tools held)',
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
  'chromapm update: chromapm.lock.json is already current (0 tools moved, 1 tools held)',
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
  'held      uv  https://pypi.org/pypi/uv/json: the request failed: client error (Connect)',
  'pinned    llama.cpp',
  'chromapm update: wrote chromapm.lock.json (0 tools moved, 68 tools held)',
].join('\n',);

/**
 A failed lookup that wrote nothing, as `format_update_report` builds it for a status `1`: a `failed` line and the
 summary sentence (`package/chromapm/cli/src/toolchain/update/the_update_report.rs`).

 Built here rather than captured: no run of the built command was made for it, because a plain `update` holds instead of
 failing when any tool answers.
 */
export const REPORT_LOOKUPS_FAILED: string = [
  'failed    node  SHASUMS256.txt of Node.js 26.14.0 has no row for node-v26.14.0-linux-arm64-musl.tar.gz',
  'chromapm update: 1 lookups failed; chromapm.lock.json was not written',
].join('\n',);

/**
 The refusal `chromapm install` printed when the plan was ahead of the lock for a held tool: a copy of this
 repository's plan with `node` edited to an exact version after the lock was written, after the `update` that held it.

 The message is one line of the program's standard error, with the line ends it builds inside it escaped as `\n`; the
 sentence is `preparing_the_lock.rs`'s, and it names the entry as `  <tool id>: <why the lookup failed>`.
 */
export const INSTALL_REFUSED_PLAN_AHEAD: string = `chromapm: chromapm install could not resolve the plan entries ${
   String.raw`the lock lacks, so it wrote nothing and installed nothing:\n  node: SHASUMS256.txt of Node.js 26.14.0 has no row `
   }for node-v26.14.0-linux-arm64-musl.tar.gz\\nfix the lookup and run \`chromapm install\` again, or run `
  + `\`chromapm update <id>\` to see it on its own`;

/**
 The line Pants logs when it starts a target, from the 2026-12-19 capture.
 */
export const PANTS_LOG_START_OF_THE_UPDATE: string
  = '11:02:54.41 [INFO] Starting: Running the `adhoc_tool` at package/monorepo-task/core-exec:lint.types';

/**
 The line Pants logs when it completes a target, from the 2026-12-19 capture.
 */
export const PANTS_LOG_COMPLETED_UPDATE: string
  = '11:02:55.41 [INFO] Completed: Running the `adhoc_tool` at package/monorepo-task/core-exec:lint.types (1.0s)';

/**
 The line Pants logs when it writes generated files, from the 2026-12-19 capture.
 */
export const PANTS_LOG_WRITING_GENERATED_FILES: string
  = '11:02:55.41 [INFO] Writing generated files to dist/codegen';

/**
 A refusal of the install step that is not the hold's echo: rows that could not be installed, verbatim from the same
 folder's first `install`, with its first line left out because it names the folder's own paths.
 */
export const INSTALL_ROW_FAILED: string = [
  'chromapm install: 53 installed, 0 unchanged, 16 failed',
  'chromapm install: pnpm failed: bin install (pnpm) failed for pnpm: • Getting v12.26.0 release for pnpm/pnpm',
].join('\n',);

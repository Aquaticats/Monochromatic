/**
 The package tests check's tasks that run alone rather than in the one Pants call of a package, each with why.

 A task that writes a file another task reads, or a target Pants runs through `run` instead of `export-codegen`, cannot
 share one call without racing or hiding a task that ran nothing. The list comes from reading every package's `BUILD`
 file that declares more than one task this check runs (`package-test-kinds.ts` and its modules read each one) and the
 task each body starts.

 Imports nothing, so the check reads it before any dependency is installed.

 @module
 */

//region Constants

/**
 Why a `run_shell_command` target runs alone: Pants runs it with `run`, which takes one target, and `export-codegen`
 runs nothing for it.
 */
export const RUN_SHELL_COMMAND_SERIAL_REASON = 'Pants runs a run_shell_command target through `run`, one target a call, because export-codegen leaves it out';

/**
 The tasks that run alone, by task reference, with why.
 */
export const SERIAL_TASK_REASONS: ReadonlyMap<string, string> = new Map([
  [
    '//package/music-player/design:verify:cover-picker:revisit',
    'it writes questions/cover-picker-revisit.html, which //package/music-player/design:lint:cover-picker:revisit reads, so the writer and reader cannot run side by side',
  ],
  [
    '//package/music-player/design:verify:first-run:access',
    'it writes questions/first-run-access.html, which //package/music-player/design:lint:first-run:access reads, so the writer and reader cannot run side by side',
  ],
  [
    '//package/music-player/design:verify:search:filename-comparison',
    'it writes questions/search-filename-comparison.html, which //package/music-player/design:lint:search:filename-comparison reads, so the writer and reader cannot run side by side',
  ],
  [
    '//package/music-player/design:verify:template-editor',
    'it writes questions/template-editor.html, which //package/music-player/design:lint:template-editor reads, so the writer and reader cannot run side by side',
  ],
  [
    '//package/monorepo-task/core-exec:lint:parse',
    RUN_SHELL_COMMAND_SERIAL_REASON,
  ],
]);

//endregion Constants

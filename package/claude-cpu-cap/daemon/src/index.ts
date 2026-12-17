/**
 The package's one entry for a reader: every exported answer and the watcher's own entry.

 The tests import this built file from `dist/final/node/index.mjs`; `cpu-watch.ts` exports its start functions and runs
 only when it is the main module, so importing this entry runs no pass and touches no cgroup.

 @module
 */

export * from './cap.ts';
export * from './constants.ts';
export * from './days-back-argument.ts';
export * from './desktop-notification.ts';
export * from './files.ts';
export * from './hook-run-claim.ts';
export * from './hook-run-counters.ts';
export * from './hook-run-ending.ts';
export * from './hook-run-watch-decisions.ts';
export * from './hook-run-watch-line.ts';
export * from './hook-run-watch.ts';
export * from './hwmon.ts';
export * from './installed-daemon-copy.ts';
export * from './installed-daemon-paths.ts';
export * from './installed-daemon-releases.ts';
export * from './install-command.ts';
export * from './installed-daemon-start-check.ts';
export * from './io-weight-error.ts';
export * from './io-weight.ts';
export * from './memory-taken.ts';
export * from './pantsd-idle-stop.ts';
export * from './pass-metrics.ts';
export * from './paths.ts';
export * from './power.ts';
export * from './pressure.ts';
export * from './process-table.ts';
export * from './run-pass.ts';
export * from './sample-stats.ts';
export * from './samples.ts';
export * from './session-alert-text.ts';
export * from './session-kinds.ts';
export * from './session-reading.ts';
export * from './session-watch.ts';
export * from './streak.ts';
export type * from './types.ts';
export * from './cpu-watch.ts';

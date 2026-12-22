/**
 Built testing seam for the build that runs before a package's check.

 This sub-entry exists so the control test drives the decision and the runner the daily update uses, and every
 re-exported declaration is internal and carries no compatibility promise. It is a second seam because the first one is
 already at the file's line limit.

 @module
 */

export {
  BUILD_TASK,
  buildTaskOf,
  checksFromTasks,
  NO_BUILD_TASK,
  reproduceBuildCommand,
  reproduceCommand,
} from './daily-update-package-check-discovery.ts';
export {
  builtFileReadBy,
  checksWithBuilds,
  NO_BUILT_FILE,
} from './daily-update-package-built-file.ts';
export {
  type CommandRunner,
  runCheckBounded,
  runOneCommandBounded,
} from './daily-update-check-command.ts';
export { reproduceCombinedCommand, } from './daily-update-package-check-discovery.ts';
export { runOneCheck, } from './daily-update-check-run.ts';
export { compareChecks, } from './daily-update-check-comparison.ts';
export { errorOf, } from './daily-update-error-for-issue.ts';
export { LISTED_ISSUE_LINES, } from './daily-update-check-after-update.ts';
export { renderIssue, } from './daily-update-issue-text.ts';
export { TYPESCRIPT_CHECK_TIMEOUT_MS, } from './daily-update-check-bounds.ts';
export {
  firstErrorOf,
  NO_ERROR_IN_OUTPUT,
} from './daily-update-first-error.ts';
export { dailyUpdateGroups, } from './daily-update-plan.ts';
export {
  componentThePlanDoesNotInstall,
  RUST_TOOLCHAIN_FILE_PATH,
  rustComponentsFromLock,
  rustToolchainChannelFromLock,
  rustToolchainFileDrift,
  rustToolchainFileText,
} from './rust-toolchain-file.ts';
export { runUpdateWithChecks, } from './daily-update-check-phase.ts';
export type {
  CheckBuild,
  CheckBuildOutcome,
  CheckOutcome,
  CheckResult,
  FirstError,
  ListedTask,
  PackageCheck,
  PackageSources,
} from './daily-update-package-check-types.ts';

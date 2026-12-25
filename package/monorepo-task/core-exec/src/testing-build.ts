/**
 Built testing seam for the daily update's issue text, groups and run with its report, and for the Rust toolchain file.

 This sub-entry exists so tests drive bundled code, and every re-exported declaration is internal and carries no
 compatibility promise. It is a second seam because the first one is already at the file's line limit.

 @module
 */

export { LISTED_ISSUE_LINES, } from './daily-update-check-after-update.ts';
export { renderIssue, } from './daily-update-issue-text.ts';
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

/**
 Built testing seam for the landing command.

 This sub-entry exists only so package tests exercise bundled code. Every re-exported declaration is internal and carries
 no compatibility promise: the command runs from source, and nothing imports this seam but the tests beside it.

 @module
 */

export { takeLandingLock, } from './land-a-branch-landing-lock.ts';
export { runLandingCommand, } from './land-a-branch-on-main.ts';
export { runReadingLines, } from './land-a-branch-running-a-program.ts';
export { runQuickChecksBeforeMain, } from './land-a-branch-running-the-checks.ts';
export type {
  QuickChecksOutcome,
  QuickChecksRunner,
} from './land-a-branch-red-findings-on-main.ts';

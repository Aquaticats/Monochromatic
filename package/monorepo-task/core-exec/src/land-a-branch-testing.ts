/**
 Built testing seam for the landing command.

 This sub-entry exists only so package tests exercise bundled code. Every re-exported declaration is internal and carries
 no compatibility promise: the command runs from source, and nothing imports this seam but the tests beside it.

 @module
 */

export { runLandingCommand, } from './land-a-branch-on-main.ts';
export {
  otherPackagesReachedOf,
} from './ci-push-checks-other-packages-reached.ts';
export {
  lineOfOtherPackages,
  otherPackagesReachedLineOf,
} from './packages-beyond-a-branch-change.ts';
export type {
  QuickChecksOutcome,
  QuickChecksRunner,
} from './land-a-branch-red-findings-on-main.ts';

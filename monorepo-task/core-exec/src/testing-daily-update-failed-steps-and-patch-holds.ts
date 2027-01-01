/**
 Built testing seam for the daily update's failed-step issues and exact-version patch holds.

 This sub-entry exists only so this package's tests exercise bundled code. Every re-exported declaration is internal and
 carries no compatibility promise.

 @module
 */

export {
  type PatchedPackage,
  patchEntriesOf,
} from './daily-update-patch-entries.ts';
export {
  type PatchHoldPlan,
  type PatchOverridePin,
  pinPatchOverrides,
  unpinPatchOverrides,
} from './daily-update-patch-overrides.ts';
export { patchHoldSentence, } from './daily-update-patch-hold-words.ts';
export {
  failedStepEnding,
  failedStepMarker,
  renderFailedStepIssue,
  reportFailedSteps,
} from './daily-update-failed-step-issue.ts';

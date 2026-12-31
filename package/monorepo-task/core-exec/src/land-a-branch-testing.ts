/**
 Built testing seam for the landing command.

 This sub-entry exists only so package tests exercise bundled code. Every re-exported declaration is internal and carries
 no compatibility promise: the command runs from source, and nothing imports this seam but the tests beside it.

 @module
 */

/* oxlint-disable stylistic/export-per-line -- testing seam keeps its two short re-exports compact beside their modules. */

export { runLandingCommand, } from './land-a-branch-on-main.ts';
export type { QuickChecksOutcome, QuickChecksRunner, } from './land-a-branch-landing.ts';

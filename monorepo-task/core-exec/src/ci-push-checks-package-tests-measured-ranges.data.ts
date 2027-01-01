/**
 The changed paths of the three measured push runs of 2026-12-25, and the texts of the content-read inputs they changed
 at each end, as fixtures for the package tests check's selection.

 Measured on 2026-12-25 in runs 51843381525, 51848198654 and 51858781061 of `push-checks.yml`, each of which chose every
 package for the package tests check before the check's own input list was narrowed. `paths` holds every path each range
 changed, as `git diff --name-only` printed it from the run's start commit to its head commit; `texts` holds, for each
 content-read input the range changed, its text at those two commits, with only the entries that changed and the
 neighbouring structure each reader needs.

 @module
 */

import measured from './ci-push-checks-package-tests-measured-ranges.data.json' with { type: 'json', };

/**
 One measured range of the package tests check.
 */
export type MeasuredRange = {
  /**
   The run that measured the range.
   */
  readonly run: string;
  /**
   The commit the range starts at.
   */
  readonly start: string;
  /**
   The commit the run validated.
   */
  readonly head: string;
  /**
   Every path the range changed.
   */
  readonly paths: readonly string[];
  /**
   The text of each content-read input the range changed, at the range's two commits.
   */
  readonly texts: Readonly<Record<string, {
    readonly before: string;
    readonly after: string;
  }>>;
};

/**
 The three measured ranges, in the order of their run numbers.
 */
export const MEASURED_RANGES: readonly MeasuredRange[] = measured as readonly MeasuredRange[];

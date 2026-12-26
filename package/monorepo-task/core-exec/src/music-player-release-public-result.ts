/**
 What the published-release check of `.github/workflows/music-player-release.yml` collected and how it tells the reader,
 in words, what is wrong and what to do. The release is already public, so the report never says it will fix or retract
 anything: it points at the runbook's rule for a published entry whose files are missing or wrong.

 @module
 */

import {
  sayOnStandardError,
} from './github-actions-step-support.ts';

/**
 One thing the published release failed.

 @example
 ```ts
 const failure: ReleaseCheckFailure = { message: 'The file x does not match SHA256SUMS.' };
 ```
 */
export type ReleaseCheckFailure = {
  /**
   What is wrong, in plain words, naming the affected input.
   */
  readonly message: string;
};

/**
 Makes the recorder that adds failures to one check's list.

 @param failures - List the check collects failures in

 @returns A function that records one failure message

 @example
 ```ts
 const recordFailure = failureRecorder(failures);
 recordFailure('The file x is missing.');
 ```
 */
export function failureRecorder(failures: ReleaseCheckFailure[],): (message: string) => void {
  return function recordFailure(message: string,): void {
    failures.push({ message, },);
  };
}

/**
 Longest piece of a tool's error output kept in one failure message.
 */
export const MAXIMUM_ERROR_TEXT_LENGTH = 400;

/**
 Turns a tool's multi-line output into one bounded line for a failure message.

 @param text - Captured output

 @returns One line of at most {@link MAXIMUM_ERROR_TEXT_LENGTH} characters

 @example
 ```ts
 const detail = shortErrorText(stderr);
 ```
 */
export function shortErrorText(text: string,): string {
  /**
   The output without surrounding spaces.
   */
  const trimmed = text.trim();
  /**
   The output with its line breaks turned into spaces.
   */
  const oneLine = trimmed.replaceAll(
    '\n',
    ' ',
  );
  return oneLine.length <= MAXIMUM_ERROR_TEXT_LENGTH
    ? oneLine
    : `${oneLine.slice(
      0,
      MAXIMUM_ERROR_TEXT_LENGTH,
    )}...`;
}

/**
 Whether any failure is about the Flatpak repository, whose entry can be republished by rerunning the publish job.

 @param failures - Failures collected so far

 @returns true when a failure names the Flatpak repository or the installed Flatpak

 @example
 ```ts
 const onlyFlatpak = includesFlatpakFailure(failures);
 ```
 */
function includesFlatpakFailure(failures: readonly ReleaseCheckFailure[],): boolean {
  return failures.some(function mentionsFlatpak(failure: ReleaseCheckFailure,): boolean {
    /**
     The failure message under test.
     */
    const { message } = failure;
    return message.includes('Flatpak',);
  },);
}

/**
 Prints the final report: every thing that is wrong, then the plain instruction for what to do, naming the runbook
 section that owns it.

 @param tag - Public tag the check tried

 @param failures - Every failure the check collected

 @example
 ```ts
 reportReleaseCheckFailures({ tag: 'music-player-v0.2.0', failures, },);
 ```
 */
export function reportReleaseCheckFailures(
  {
    tag,
    failures,
  }: {
    readonly tag: string;
    readonly failures: readonly ReleaseCheckFailure[];
  },
): void {
  sayOnStandardError(`The public release ${tag} did not pass its own checks. What is wrong:`,);
  for (const failure of failures)
    sayOnStandardError(`- ${failure.message}`,);
  sayOnStandardError(`The release ${tag} is public and cannot be changed or taken back: releases and tags are immutable.`,);
  sayOnStandardError('What to do: release the next patch version with the correction, and say in that release\'s notes that this version is broken (doc/runbook/release-the-music-player.md, "A published entry with missing or wrong files").',);
  if (includesFlatpakFailure(failures,)) {
    sayOnStandardError('If only the player\'s Flatpak repository is wrong, doc/runbook/music-player-flatpak-repository.md says how to rerun the job that publishes it.',);
  }
}

/**
 Reading the update's hidden report marker from an issue body: the package folder and the check it names.

 Only the update's own marker with the red-on-github cause and a check the update reads is accepted, so other update
 issues and foreign issues are left alone.

 @module
 */

import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';
import { GITHUB_CHECK_IDS, } from './daily-update-github-checks.ts';
import type { GithubCheckId, } from './daily-update-package-check-types.ts';

/**
 What the hidden marker of a report issue names.
 */
export type ReportMarker = {
  /**
   Repository-relative package folder.
   */
  readonly package: string;
  /**
   The check the report is for.
   */
  readonly check: GithubCheckId;
};

/**
 The start of the marker of a report issue the update opened for a red package.
 */
const REPORT_MARKER_START = '<!-- toolchain-daily-update package=';

/**
 The separator between the package and the check in a report marker.
 */
const MARKER_TASK_SEPARATOR = ' task=';

/**
 The separator before the cause in a report marker.
 */
const MARKER_CAUSE_SEPARATOR = ' cause=';

/**
 The only cause a report marker of a red package carries.
 */
const REPORT_MARKER_CAUSE = 'red-on-github';

/**
 The code point of a space, the highest character a marker field may not hold, control characters lying below it.
 */
const SPACE_CODE_POINT = 32;

/**
 Whether text holds a space or control character, which a marker field cannot.

 @param text - the field text

 @returns whether it has one

 @example
 ```ts
 hasWhitespace('package/a/b'); // false
 hasWhitespace('a b'); // true
 ```
 */
function hasWhitespace(text: string,): boolean {
  for (const character of text) {
    /**
     The code point of this character.
     */
    const codePoint = character.codePointAt(0,);
    if ((codePoint !== undefined) && (codePoint <= SPACE_CODE_POINT))
      return true;
  }
  return false;
}

/**
 Whether text is one of the check ids the update reads.

 @param text - the text to check

 @returns whether it is a check id

 @example
 ```ts
 isGithubCheckId('rust-lint'); // true
 ```
 */
function isGithubCheckId(text: string,): text is GithubCheckId {
  /**
   The same list, typed so that any text can be looked up in it.
   */
  const known: readonly string[] = GITHUB_CHECK_IDS;
  return known.includes(text,);
}

/**
 Reads the update's report marker out of an issue body.

 @param body - the issue body

 @returns the package and check the marker names, absent when no report marker is there or its check is not one
 the update reads

 @example
 ```ts
 reportMarkerOf('body\n<!-- toolchain-daily-update package=package/a/b task=rust-lint cause=red-on-github -->');
 ```
 */
export function reportMarkerOf(body: string,): Absence<ReportMarker> {
  /**
   Where the report marker begins.
   */
  const start = body.indexOf(REPORT_MARKER_START,);
  if (start === (-1))
    return NOTHING_FOUND;
  /**
   Where that marker ends, when it does.
   */
  const end = body.indexOf(
    ' -->',
    start + REPORT_MARKER_START.length,
  );
  if (end === (-1))
    return NOTHING_FOUND;
  /**
   The marker's fields after its fixed start.
   */
  const fields = body.slice(
    start + REPORT_MARKER_START.length,
    end,
  );
  /**
   Where the package ends and the check begins.
   */
  const taskAt = fields.indexOf(MARKER_TASK_SEPARATOR,);
  if (taskAt <= 0)
    return NOTHING_FOUND;
  /**
   The package folder the marker names.
   */
  const packageDirectory = fields.slice(
    0,
    taskAt,
  );
  /**
   The rest after the task separator.
   */
  const afterTask = fields.slice(taskAt + MARKER_TASK_SEPARATOR.length,);
  /**
   Where the check ends and the cause begins.
   */
  const causeAt = afterTask.indexOf(MARKER_CAUSE_SEPARATOR,);
  if (causeAt <= 0)
    return NOTHING_FOUND;
  /**
   The check and the cause the marker names.
   */
  const check = afterTask.slice(
    0,
    causeAt,
  );
  /**
   The cause after its separator.
   */
  const cause = afterTask.slice(causeAt + MARKER_CAUSE_SEPARATOR.length,);
  if ((cause !== REPORT_MARKER_CAUSE)
    || hasWhitespace(packageDirectory,)
    || hasWhitespace(check,)
    || (!isGithubCheckId(check,)))
    return NOTHING_FOUND;
  return present({
    package: packageDirectory,
    check,
  },);
}

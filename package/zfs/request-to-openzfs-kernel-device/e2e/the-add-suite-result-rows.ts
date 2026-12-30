// Reading result and START rows from one guest log and judging a test row.

import { isSummaryLine, } from './the-add-suite-summary-lines.ts';

//region Reading result rows

/**
 The marker after which a nextest result row of the native_binary test program names its test.
 */
const NATIVE_BINARY_MARKER = '::native_binary ';

/**
 The marker after which a nextest result row of the package's library test program names its test.
 */
const LIBRARY_SUITE_MARKER = ' monochromatic-git-policy-cli ';

/**
 The index `indexOf` answers when it finds nothing.
 */
const NOT_FOUND_INDEX = -1;

/**
 Read the test name out of one nextest PASS or FAIL row.

 @param line - one line of a nextest log

 @returns the full test name, or empty text when the line is not a result row

 @example
 ```ts
 resultNameOf('        PASS [   1.000s] (  1/1) monochromatic-git-policy-cli::native_binary zfs_add_guest::a_test');
 ```
 */
export function resultNameOf(line: string,): string {
  /**
   The line without its leading spaces.
   */
  const trimmed = line.trimStart();
  if ((!trimmed.startsWith('PASS [',)) && (!trimmed.startsWith('FAIL [',)))
    return '';
  return nameAfterMarker(line,);
}

/**
 Read the test name out of one nextest START row.

 @param line - one line of a nextest log

 @returns the full test name, or empty text when the line is not a START row

 @example
 ```ts
 startNameOf('       START [         ] monochromatic-git-policy-cli::native_binary zfs_add_guest::a_test');
 ```
 */
export function startNameOf(line: string,): string {
  /**
   The line without its leading spaces.
   */
  const trimmed = line.trimStart();
  if (!trimmed.startsWith('START [',))
    return '';
  return nameAfterMarker(line,);
}

/**
 Read the test name after the native-binary marker of one row.

 @param line - one nextest row holding the marker

 @returns the full test name, or empty text when the marker is absent
 */
function nameAfterMarker(line: string,): string {
  /**
   Every suite marker a result row may hold.
   */
  const markers: readonly string[] = [
    NATIVE_BINARY_MARKER,
    LIBRARY_SUITE_MARKER,
  ];
  for (const marker of markers) {
    /**
     Where the suite marker starts in the line.
     */
    const markerAt = line.indexOf(marker,);
    if (markerAt === NOT_FOUND_INDEX)
      continue;
    /**
     The text after the suite marker.
     */
    const after = line.slice(markerAt + marker.length,)
      .trim();
    /**
     Where the test name ends.
     */
    const nameEnd = after.indexOf(' ',);
    if (nameEnd === NOT_FOUND_INDEX)
      return after;
    return after.slice(
      0,
      nameEnd,
    );
  }
  return '';
}

/**
 Read the duration in seconds out of one nextest PASS row.

 @param line - one line of a nextest log

 @returns the duration, or a negative number when the line holds none

 @example
 ```ts
 resultSecondsOf('        PASS [   1.234s] (  1/1) monochromatic-git-policy-cli::native_binary zfs_add_guest::a_test');
 ```
 */
export function resultSecondsOf(line: string,): number {
  /**
   Where the result line's bracket opens.
   */
  const openAt = line.indexOf('[',);
  if (openAt === NOT_FOUND_INDEX)
    return NOT_FOUND_INDEX;
  /**
   Where the duration bracket closes.
   */
  const closeAt = line.indexOf(
    ']',
    openAt,
  );
  if (closeAt === NOT_FOUND_INDEX)
    return NOT_FOUND_INDEX;
  /**
   The text inside the bracket, trimmed.
   */
  const inside = line.slice(
    openAt + 1,
    closeAt,
  )
    .trim();
  if (!inside.endsWith('s',))
    return NOT_FOUND_INDEX;
  /**
   The seconds text without its `s` suffix.
   */
  const secondsText = inside.slice(
    0,
    -1,
  );
  /**
   The seconds value as a number.
   */
  const seconds = Number(secondsText,);
  return Number.isFinite(seconds,) ? seconds : NOT_FOUND_INDEX;
}

/**
 Whether one log line starts with a word a test prints when it returned without running.

 @param line - one line of a guest nextest log

 @returns whether the line starts with SKIP or SKIPPED

 @example
 ```ts
 isSkippedLine('SKIPPED the_removal_lineage_guest_arms: CLI_GIT_ZFS_REMOVAL_LINEAGE_GUEST is not set');
 ```
 */
export function isSkippedLine(line: string,): boolean {
  return line.startsWith('SKIP ',) || line.startsWith('SKIPPED ',);
}

/**
 Whether a log text prints SKIP, SKIPPED or UNRUN at the start of a line.

 @param text - a guest nextest log

 @returns whether any line starts with those words

 @example
 ```ts
 logHasSkipOrUnrun('SKIP zfs_add_guest::a_test');
 ```
 */
export function logHasSkipOrUnrun(text: string,): boolean {
  for (const line of text.split('\n',)) {
    if (isSkippedLine(line,) || line.startsWith('UNRUN ',))
      return true;
  }
  return false;
}

/**
 Whether a log text has a PASS row for exactly one test name.

 @param text - a guest nextest log

 @param name - the exact full nextest test name

 @returns whether the log has that PASS row

 @example
 ```ts
 logHasPass({ text: log, name: 'zfs_add_guest::a_test' });
 ```
 */
export function logHasPass({
  text,
  name,
}: {
  readonly text: string;
  readonly name: string;
}): boolean {
  for (const line of text.split('\n',)) {
    /**
     The test name this result row names.
     */
    const rowName = resultNameOf(line,);
    /**
     Whether this result row starts with PASS.
     */
    const trimmed = line.trimStart();
    if ((rowName === name) && trimmed.startsWith('PASS [',))
      return true;
  }
  return false;
}

//endregion Reading result rows

//region Reading every result row of a log

/**
 Extract every test name that produced a result row in one nextest log.

 @param text - one nextest log

 @returns each test name a result row named, in log order

 @example
 ```ts
 resultNamesOfLog('        PASS [   1.000s] (  1/1) pkg::native_binary zfs_add_guest::a');
 ```
 */
export function resultNamesOfLog(text: string,): readonly string[] {
  /**
   Every test name a result row named, in log order.
   */
  const names: string[] = [];
  /**
   Whether the reader is between a summary line and the next run's start, where nextest repeats its failure rows.
   */
  let repeatingSummaryRows = false;
  for (const line of text.split('\n',)) {
    if (repeatingSummaryRows) {
      if (!line.trimStart()
        .startsWith('Starting ',))
        continue;
      repeatingSummaryRows = false;
    }
    if (isSummaryLine(line,)) {
      repeatingSummaryRows = true;
      continue;
    }
    /**
     The test this result row names, empty for any other line.
     */
    const name = resultNameOf(line,);
    if (name !== '')
      names.push(name,);
  }
  return names;
}

//endregion Reading every result row of a log

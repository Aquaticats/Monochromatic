// The two log records the language-reap-rate measurement reads from cargo and from a failed test run.
// What: the test executable path cargo names in its build standard error, and the leftover child list a failed run
// prints under either of its two wordings.
// Why: the measurement runs the executable cargo names and classifies each failed run by the children it reports, so
// one owner reads both records in one pass without a pattern at the call site.
// Tested in language-reap-records.test.ts.
import {
  isLineTerminator,
  isLowercaseHexadecimalDigit
} from './scan-characters.ts';

/**
 The words cargo prints before the test executable's path.
 */
const executablePrefix = 'Executable tests/language.rs (';

/**
 The folder and file-name prefix inside the executable's path.
 */
const executableTargetPrefix = 'target/debug/deps/language-';

/**
 The words a failed run uses when the worker was dropped with children left.
 */
const droppedWithChildren = 'child process';

/**
 The two wordings that follow the subject and lead into the bracket list.
 */
const listOpeners = [
  'es remain after the worker was dropped: [',
  ' was left when the drop returned: [',
] as const;

/**
 The test executable path cargo names in its build standard error.
 
 What: the first `Executable tests/language.rs (` record whose path is `target/debug/deps/language-` followed by one or
 more lowercase hexadecimal digits and a closing parenthesis, returned as the pattern's first capture gave it; the
 answer an unanchored `Executable tests/language\.rs \((target/debug/deps/language-[0-9a-f]+)\)` match gave.
 
 Why: the measurement runs the binary cargo just built, and a record of another target or a path of another shape
 names no binary to run.
 
 
 @returns The executable path, or absence when cargo named none.
 
 @param stderr - cargo's build standard error
 
 @internal
 */
/**
 Sentinel returned when cargo names no language test executable.
 A unique symbol; callers narrow with `=== NO_EXECUTABLE`.
 */
export const NO_EXECUTABLE: unique symbol = Symbol('cargo names no language test executable');
/**
 The cargoLanguageTestExecutable function.
 
 @param stderr - The stderr argument.
 
 @returns The cargoLanguageTestExecutable result.
 
 @internal
 */
export function cargoLanguageTestExecutable(stderr: string): string | typeof NO_EXECUTABLE {
  for (let at = stderr.indexOf(executablePrefix); at >= 0; at = stderr.indexOf(
    executablePrefix,
    at + 1
  )) {
    /**
     The path start value.
     */
    const pathStart = at + executablePrefix.length;
    if (!stderr.startsWith(
      executableTargetPrefix,
      pathStart
    )) continue;
    /**
     The digits start value.
     */
    const digitsStart = pathStart + executableTargetPrefix.length;
    /**
     The digits end value.
     */
    let digitsEnd = digitsStart;
    while ((digitsEnd < stderr.length) && isLowercaseHexadecimalDigit(stderr[digitsEnd] ?? '')) digitsEnd++;
    if ((digitsEnd === digitsStart) || (stderr[digitsEnd] !== ')')) continue;
    return stderr.slice(
      pathStart,
      digitsEnd
    );
  }
  return NO_EXECUTABLE;
}

/**
 The leftover child list one failed run prints.
 
 What: the first `child process` record that says either `es remain after the worker was dropped: [` or
 ` was left when the drop returned: [`, with the text from after the bracket up to the last closing bracket on that
 line; the answer an unanchored
 `child process(?:es remain after the worker was dropped| was left when the drop returned): \[(.*)\]` match gave.
 
 Why: the measurement counts a leftover child as a zombie when the list names one, so a missed list counts the run as
 another failure kind.
 
 
 @returns The text of the list, or absence when the log reports no such list.
 
 @param log - one failed run's log text
 
 @internal
 */
/**
 Sentinel returned when a log reports no leftover child list.
 A unique symbol; callers narrow with `=== NO_LEFTOVER_CHILDREN`.
 */
export const NO_LEFTOVER_CHILDREN: unique symbol = Symbol('log reports no leftover child list');
/**
 The reportedLeftoverChildren function.
 
 @param log - The log argument.
 
 @returns The reportedLeftoverChildren result.
 
 @internal
 */
export function reportedLeftoverChildren(log: string): string | typeof NO_LEFTOVER_CHILDREN {
  for (let at = log.indexOf(droppedWithChildren); at >= 0; at = log.indexOf(
    droppedWithChildren,
    at + 1
  )) {
    /**
     The rest value.
     */
    const rest = at + droppedWithChildren.length;
    /**
     The opener value.
     */
    const opener = listOpeners.find(function findCandidate(candidate) {
      return log.startsWith(
        candidate,
        rest
      );
    });
    if (opener === undefined) continue;
    /**
     The capture start value.
     */
    const captureStart = rest + opener.length;
    /**
     The line end value.
     */
    let lineEnd = captureStart;
    while ((lineEnd < log.length) && (!isLineTerminator(log[lineEnd] ?? ''))) lineEnd++;
    for (let close = lineEnd - 1; close >= captureStart; close--) {
      if (log[close] === ']') return log.slice(
        captureStart,
        close
      );
    }
  }
  return NO_LEFTOVER_CHILDREN;
}

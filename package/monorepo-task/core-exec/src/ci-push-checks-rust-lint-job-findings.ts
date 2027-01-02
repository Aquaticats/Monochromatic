/**
 What one task of the Rust lint job printed and how it ended: the findings of rustfmt, rustc and Clippy, and why a run is
 red.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { PANTS_RAN_NOTHING, } from './ci-push-checks-package-tests-judge.ts';
import type { PackageTestRun, } from './ci-push-checks-package-tests-task.ts';

//region Constants

/**
 How many characters of one finding's line the run's last lines repeat.
 */
const FINDING_LINE_LENGTH = 300;

/**
 How many lines after a diagnostic's own line may hold its location.
 */
const LOCATION_DISTANCE = 3;

/**
 The starts of the lines that only sum up the diagnostics before them.
 */
const SUMMARY_LINE_STARTS: readonly string[] = [
  'error: could not compile',
  'error: aborting',
  'warning: build failed',
];

/**
 The starts of the lines that open a diagnostic.
 */
const DIAGNOSTIC_LINE_STARTS: readonly string[] = [
  'error: ',
  'error[',
  'warning: ',
  'warning[',
];

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

//endregion Constants

//region Reading what a task printed

/**
 Whether one line opens a diagnostic of rustc or Clippy.

 @param line - one line

 @returns whether it is a diagnostic's first line and not a summary of others

 @example
 ```ts
 isDiagnosticLine('error: unused variable: `x`'); // true
 ```
 */
function isDiagnosticLine(line: string,): boolean {
  /**
   Whether the line starts with one text.

   @param start - the text

   @returns whether the line starts so

   @example
   ```ts
   isStartOfLine('error: ');
   ```
   */
  function isStartOfLine(start: string,): boolean {
    return line.startsWith(start,);
  }
  if (SUMMARY_LINE_STARTS.some(isStartOfLine,)) return false;
  return DIAGNOSTIC_LINE_STARTS.some(isStartOfLine,);
}

/**
 Whether one line names where a diagnostic is.

 @param line - one line

 @returns whether it is a location line

 @example
 ```ts
 namesLocation('  --> src/lib.rs:3:5'); // true
 ```
 */
function namesLocation(line: string,): boolean {
  /**
   The line without its indent.
   */
  const text = line.trimStart();
  return text.startsWith('--> ',);
}

/**
 The findings one task printed: each rustfmt difference, and each rustc or Clippy diagnostic that names its place, each
 once. A failing Pants task prints its program's output twice, and Clippy repeats a finding for a test build.

 @param output - everything the task printed

 @returns each finding as its message and where it is

 @example
 ```ts
 findingsOfOutput({ output: 'Diff in /a/src/lib.rs:3:\n' }); // ['Diff in /a/src/lib.rs:3:']
 ```
 */
export function findingsOfOutput({ output, }: { readonly output: string; },): readonly string[] {
  /**
   The output's lines.
   */
  const lines = output.split('\n',);
  /**
   The findings found so far, each once, in the order they first appear.
   */
  const findings = new Set<string>();
  for (const [at, line,] of lines.entries()) {
    if (line.startsWith('Diff in ',)) {
      findings.add(line.slice(
        0,
        FINDING_LINE_LENGTH,
      ),);
      continue;
    }
    if (!isDiagnosticLine(line,)) continue;
    /**
     The lines right after the diagnostic's own.
     */
    const following = lines.slice(
      at + 1,
      at + 1
        + LOCATION_DISTANCE,
    );
    /**
     The one naming the place.
     */
    const location = following.find(namesLocation,);
    if (location === undefined) continue;
    findings.add(`${line.slice(
      0,
      FINDING_LINE_LENGTH,
    )} ${location.trim()}`,);
  }
  return [...findings,];
}

/**
 Why one task run is red, or an empty string when it passed: it ended with a status of its own, or Pants ran no target.

 @param run - the task's status and output

 @returns the reason, or an empty string

 @example
 ```ts
 problemOfRun({ run: { status: 1, output: '' } }); // 'ended with exit status 1'
 ```
 */
export function problemOfRun({ run, }: { readonly run: PackageTestRun; },): string {
  if (run.stoppedAfterMilliseconds !== undefined) {
    return `was stopped after ${String(run.stoppedAfterMilliseconds / MILLISECONDS_PER_SECOND,)} seconds`;
  }
  if (run.status !== 0) return `ended with exit status ${String(run.status,)}`;
  if (run.output
    .includes(PANTS_RAN_NOTHING,)) return 'ran no target';
  return '';
}

//endregion Reading what a task printed

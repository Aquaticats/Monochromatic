/**
 Guards for what the removal-lineage driver reads: which arm prints which line, the command line that runs one binary's
 arms, and the refusal a pulled log earns when an arm's lines are missing, told apart by what nextest reported.

 The nextest lines the logs below hold are copied from a real run of
 `cargo nextest run --no-capture --status-level all`, and of the same run without `--no-fail-fast`, taken on 2026-11-29 with
 cargo-nextest 0.9.152 on a three-test crate: two passing tests that print a line each and one that fails. The first run
 printed one `PASS [...]` line per test and the summary `3 tests run: 2 passed, 1 failed, 0 skipped`; the second printed
 `Cancelling due to test failure` and
 `warning: 2/3 tests were not run due to test failure (run with --no-fail-fast to run all tests, or run with --max-fail)`.
 The capture itself is in the logs below rather than at a path, because it was taken in a scratch folder that expires.
 */
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { GuestDriverError, } from '../bin/mvm-guest-error.ts';
import {
  REMOVAL_LINEAGE_ARMS,
  type RemovalLineageArm,
  armCommandLine,
  expectedMarkers,
  filtersetOf,
  requireTheArmsLines,
} from './removal-lineage-proof-guest-arms-fixture.ts';

//region The captured nextest output

/**
 The binary ID nextest prints the library's own tests under, as the capture and this package's gate logs print it.
 */
const LIBRARY_SUITE = 'monochromatic-git-policy-cli';

/**
 The binary ID nextest prints the `native_binary` target's tests under.
 */
const NATIVE_BINARY_SUITE = `${ LIBRARY_SUITE }::native_binary`;

/**
 A nextest status line for one test, as the reporter prints it: an indent, the tag, the duration, the run's counter, the
 binary and then the test's name within that binary.

 Captured shape: `        PASS [   0.003s] (2/3) capture a_marker_arm`.

 @param tag - the status tag the line carries

 @param arm - the arm whose status line this is

 @returns the line as nextest printed it

 @example
 ```ts
 statusLine({ tag: 'PASS', arm: THE_LINEAGE_ARM });
 ```
 */
function statusLine({
  tag,
  arm,
}: {
  readonly tag: string;
  readonly arm: RemovalLineageArm;
},): string {
  /**
   The suite nextest names the arm's binary by.
   */
  const suite: string = arm.binary === 'lib' ? LIBRARY_SUITE : NATIVE_BINARY_SUITE;
  return `        ${ tag } [   0.003s] (2/3) ${ suite } ${ arm.test }`;
}

/**
 The last lines of a run that cancelled the tests it had not started, which is what a run without `--no-fail-fast` printed.
 */
const CANCELLED_LINES: readonly string[] = [
  '  Cancelling due to test failure',
  '────────────',
  '     Summary [   0.004s] 1/3 tests run: 0 passed, 1 failed, 0 skipped',
  '        FAIL [   0.003s] (1/3) capture a_failing_arm',
  'warning: 2/3 tests were not run due to test failure (run with --no-fail-fast to run all tests, or run with --max-fail)',
  'error: test run failed',
];

//endregion The captured nextest output

//region The arms of the real driver

/**
 One arm of the table, found by a word of its own name so no control reads an index.

 @param word - a word the arm's printed name must hold

 @returns the arm

 @throws Error when the table holds no such arm, which keeps every control below off an index

 @example
 ```ts
 armNamed({ word: 'the_removal_lineage_guest_arms' });
 ```
 */
function armNamed({ word, }: { readonly word: string; },): RemovalLineageArm {
  /**
   The arm whose printed name holds the word.
   */
  const found = REMOVAL_LINEAGE_ARMS.find(function holds({ test, }: { readonly test: string; },) {
    return test.includes(word,);
  },);
  if (found === undefined)
    throw new Error(`the table holds no arm whose name holds '${ word }'`,);
  return found;
}

/**
 The lineage arm, whose own two bookmark-count lines are the ones issue 6710 was opened for.
 */
const THE_LINEAGE_ARM: RemovalLineageArm = armNamed({ word: 'the_removal_lineage_guest_arms', },);

/**
 The resume arm, whose three force counts at a plan that stands beside a bookmark nothing explains are what issue 6722's
 own scenes left out.
 */
const THE_RESUME_ARM: RemovalLineageArm = armNamed({ word: 'the_removal_resume_guest_arms', },);

/**
 The destruction arm, which is the one that fails on `main` for the cause issue 6679 owns.
 */
const THE_DESTRUCTION_ARM: RemovalLineageArm = armNamed({ word: 'the_removal_destruction_guest_arms', },);

/**
 The completion arm, which a log of a run that reported only some arms lacks.
 */
const THE_COMPLETION_ARM: RemovalLineageArm = armNamed({ word: 'the_removal_completion_guest_arms', },);

/**
 The refusal arm, which runs in the `native_binary` target and is the last the table names.
 */
const THE_REFUSAL_ARM: RemovalLineageArm = armNamed({ word: 'zfs_removal_refusal_guest', },);

/**
 The lines of every arm but the ones a control leaves out, which is the output a log holds when those arms printed
 nothing.

 @param leftOut - the arms whose lines the log does not hold

 @returns the remaining arms' lines, in the table's order
 */
function linesOfEveryOtherArm({ leftOut, }: { readonly leftOut: readonly RemovalLineageArm[]; },): readonly string[] {
  /**
   One line per claim of every arm the control keeps.
   */
  const lines: string[] = [];
  for (const arm of REMOVAL_LINEAGE_ARMS) {
    if (leftOut.includes(arm,))
      continue;
    for (const line of arm.lines)
      lines.push(line,);
  }
  return lines;
}

/**
 A log of a run that performed every arm: each line on a line of its own.

 @returns the log's text
 */
function logOfEveryArm(): string {
  return `${ expectedMarkers().join('\n',) }\n`;
}

/**
 A log that performed every arm but the lineage arm, whose own status line nextest printed.

 @param tag - the status tag the missing arm's own line carries

 @returns the log's text
 */
function logWithoutLineageArm({ tag, }: { readonly tag: string; },): string {
  return [
    `${ linesOfEveryOtherArm({ leftOut: [THE_LINEAGE_ARM,], },).join('\n',) }\n`,
    statusLine({
      tag,
      arm: THE_LINEAGE_ARM,
    },),
    '',
  ].join('',);
}

//endregion The arms of the real driver

//region The script beside this file

/**
 The lines of the arm script this driver runs in the guest, read from its own file.

 A control that reads a sibling's text is the only way to prove the script builds its command lines through the tested
 reading rather than carrying a copy of the words, because a guest script may not be imported: it is a file the guest runs.

 @returns the script's lines, in the order the guest runs them
 */
async function scriptLines(): Promise<readonly string[]> {
  /**
   The script's own text, read from the file beside this one.
   */
  const text: string = await readFile(
    join(
      import.meta.dirname,
      'removal-lineage-proof-guest-arm-scripts.ts',
    ),
    'utf8',
  );
  return text.split('\n',);
}

//endregion The script beside this file

await describe({
  name: '',
  children: [
    //region The table
    describe({
      name: 'REMOVAL_LINEAGE_ARMS',
      children: [
        it({
          name: 'names seven arms, each by the module path and function nextest prints',
          fn: async () => {
            expect(REMOVAL_LINEAGE_ARMS,).toHaveLength(7,);
            for (const arm of REMOVAL_LINEAGE_ARMS) {
              expect(arm.test,).toContain('::',);
              // The filterset matches the function alone, so an arm's word is its printed name's last segment.
              expect(arm.test.includes(':: '),).toBe(false,);
            }
          },
        },),
        it({
          name: 'gives every arm at least one line, and no line to two arms',
          fn: async () => {
            /**
             Every line of every arm, which a log must be able to tell apart.
             */
            const lines: readonly string[] = expectedMarkers();
            expect(new Set(lines,).size,).toBe(lines.length,);
            for (const arm of REMOVAL_LINEAGE_ARMS)
              expect(arm.lines.length,).toBeGreaterThan(0,);
          },
        },),
        it({
          name: 'ties the two bookmark-count lines the bookmark merge added to the lineage arm',
          fn: async () => {
            expect(THE_LINEAGE_ARM.lines,).toContain('REMOVAL bookmark-count=one-refused',);
            expect(THE_LINEAGE_ARM.lines,).toContain('REMOVAL bookmark-count=two-passed',);
          },
        },),
        it({
          name: 'ties one line to each force count the resume arm reads at a plan that stands',
          fn: async () => {
            expect(THE_RESUME_ARM.lines,).toContain('RESUME no-force=refused',);
            expect(THE_RESUME_ARM.lines,).toContain('RESUME one-force=refused',);
            expect(THE_RESUME_ARM.lines,).toContain('RESUME two-forces=adopted',);
          },
        },),
        it({
          name: 'answers the driver own list as every arm line, in table order',
          fn: async () => {
            /**
             The table's lines, gathered arm by arm.
             */
            const lines: readonly string[] = linesOfEveryOtherArm({ leftOut: [], },);
            expect(expectedMarkers(),).toEqual(lines,);
          },
        },),
      ],
    },),
    //endregion The table

    //region The command lines
    describe({
      name: armCommandLine.name,
      children: [
        it({
          name: 'carries --no-fail-fast on both binaries, so one failing arm leaves the rest to report',
          fn: async () => {
            expect(armCommandLine({ binary: 'lib', },),).toContain('--no-fail-fast',);
            expect(armCommandLine({ binary: 'native_binary', },),).toContain('--no-fail-fast',);
          },
        },),
        it({
          name: 'asks nextest for a status line per arm, which is what the refusal reads each arm against',
          fn: async () => {
            expect(armCommandLine({ binary: 'lib', },),).toContain('--status-level pass',);
            expect(armCommandLine({ binary: 'native_binary', },),).toContain('--status-level pass',);
          },
        },),
        it({
          name: 'keeps each arm output, without which a passing arm prints no line to find',
          fn: async () => {
            expect(armCommandLine({ binary: 'lib', },),).toContain('--no-capture',);
          },
        },),
        it({
          name: 'runs the library by --lib and the refusal arm by the native_binary target',
          fn: async () => {
            expect(armCommandLine({ binary: 'lib', },),).toContain('--lib --run-ignored all',);
            expect(armCommandLine({ binary: 'native_binary', },),).toContain('--test native_binary',);
          },
        },),
        it({
          name: 'selects every arm of the binary it runs, and no arm of the other',
          fn: async () => {
            /**
             The library's command line.
             */
            const library: string = armCommandLine({ binary: 'lib', },);
            /**
             The test target's command line.
             */
            const target: string = armCommandLine({ binary: 'native_binary', },);
            expect(library,).toContain(filtersetOf({ binary: 'lib', },),);
            expect(library,).not.toContain(THE_REFUSAL_ARM.test,);
            expect(target,).toContain(filtersetOf({ binary: 'native_binary', },),);
            expect(target,).not.toContain(THE_LINEAGE_ARM.test,);
          },
        },),
        it({
          name: 'takes its whole command line from the fixture, so no script carries the words a second time',
          fn: async () => {
            /**
             The script's lines.
             */
            const lines: readonly string[] = await scriptLines();
            /**
             The script's lines that run nextest.
             */
            const nextest: readonly string[] = lines.filter(function runsNextest(line,) {
              return line.includes('cargo nextest run',);
            },);
            expect(nextest,).toHaveLength(0,);
            expect(lines.filter(function buildsThroughTheFixture(line,) {
              return line.includes('armCommandLine(',);
            },),).toHaveLength(2,);
          },
        },),
      ],
    },),
    //endregion The command lines

    //region The guest own checks
    describe({
      name: 'the arm script',
      children: [
        it({
          name: 'takes the lines it greps from the table, so an arm that printed nothing fails the run',
          fn: async () => {
            /**
             The script's lines.
             */
            const lines: readonly string[] = await scriptLines();
            expect(lines,).toContain('const EXPECTED_MARKERS: readonly string[] = expectedMarkers();',);
          },
        },),
        it({
          name: 'greps once per line of the table, inside the one map over it',
          fn: async () => {
            /**
             The script's lines.
             */
            const lines: readonly string[] = await scriptLines();
            /**
             The lines that build one grep per marker of the table.
             */
            const greps: readonly string[] = lines.filter(function greps(line,) {
              return line.includes('--fixed-strings',);
            },);
            expect(greps,).toHaveLength(1,);
            expect(lines.indexOf(greps[0] ?? '',),).toBeGreaterThan(lines.indexOf(
              lines.find(function mapsTheTable(line,) {
                return line.includes('EXPECTED_MARKERS.map(',);
              },) ?? '',
            ),);
          },
        },),
        it({
          name: 'refuses a log holding the skip word before it reads any arm',
          fn: async () => {
            /**
             The script's lines, in the order the guest runs them.
             */
            const lines: readonly string[] = await scriptLines();
            /**
             Where the script greps for the skip word.
             */
            const skipLine: number = lines.findIndex(function isSkipCheck(line,) {
              return line.includes('SKIP_WORD',);
            },);
            /**
             Where the script turns the table into one grep per arm line.
             */
            const firstMarker: number = lines.findIndex(function isMarkerGrep(line,) {
              return line.includes('EXPECTED_MARKERS.map(',);
            },);
            expect(skipLine,).toBeGreaterThan(0,);
            expect(firstMarker,).toBeGreaterThan(0,);
            expect(skipLine,).toBeLessThan(firstMarker,);
          },
        },),
      ],
    },),
    //endregion The guest own checks

    //region The refusal
    describe({
      name: requireTheArmsLines.name,
      children: [
        it({
          name: 'passes a log that holds every line of every arm',
          fn: async () => {
            expect(function checks(): void {
              requireTheArmsLines({ log: logOfEveryArm(), },);
            },).not.toThrow();
          },
        },),
        it({
          name: 'names the arm nextest reported as failed and the lines it did not see',
          fn: async () => {
            /**
             The log of a run whose lineage arm failed without printing anything.
             */
            const log: string = [
              linesOfEveryOtherArm({ leftOut: [THE_LINEAGE_ARM,], },).join('\n',),
              statusLine({ tag: 'FAIL', arm: THE_LINEAGE_ARM, },),
              'error: test run failed',
            ].join('\n',);
            expect(function checks(): void {
              requireTheArmsLines({ log, },);
            },).toThrow(GuestDriverError,);
            let refusal: unknown;
            try {
              requireTheArmsLines({ log, },);
            }
            catch (error) {
              refusal = error;
            }
            expect((refusal as Error).message,).toContain(`the arm ${ THE_LINEAGE_ARM.test } failed in nextest`,);
            for (const line of THE_LINEAGE_ARM.lines)
              expect((refusal as Error).message,).toContain(line,);
          },
        },),
        it({
          name: 'names the arm of a run that cancelled the tests it had not started as never reported',
          fn: async () => {
            /**
             The log of a run that stopped at the destruction arm, which is what the guest of 2026-11-28 wrote.
             */
            const log: string = [
              linesOfEveryOtherArm({ leftOut: [THE_LINEAGE_ARM, THE_DESTRUCTION_ARM,], },).join('\n',),
              statusLine({ tag: 'FAIL', arm: THE_DESTRUCTION_ARM, },),
              ...CANCELLED_LINES,
            ].join('\n',);
            let refusal: unknown;
            try {
              requireTheArmsLines({ log, },);
            }
            catch (error) {
              refusal = error;
            }
            expect((refusal as Error).message,).toContain(`the arm ${ THE_DESTRUCTION_ARM.test } failed in nextest`,);
            expect((refusal as Error).message,).toContain(`nextest never reported the arm ${ THE_LINEAGE_ARM.test }`,);
            expect((refusal as Error).message,).toContain('--no-fail-fast',);
          },
        },),
        it({
          name: 'names an arm nextest reported as passed without its lines',
          fn: async () => {
            let refusal: unknown;
            try {
              requireTheArmsLines({ log: logWithoutLineageArm({ tag: 'PASS', },), },);
            }
            catch (error) {
              refusal = error;
            }
            expect((refusal as Error).message,).toContain(`the arm ${ THE_LINEAGE_ARM.test } passed in nextest`,);
            for (const line of THE_LINEAGE_ARM.lines)
              expect((refusal as Error).message,).toContain(line,);
          },
        },),
        it({
          name: 'names an arm nextest reported as skipped without its lines',
          fn: async () => {
            let refusal: unknown;
            try {
              requireTheArmsLines({ log: logWithoutLineageArm({ tag: 'SKIP', },), },);
            }
            catch (error) {
              refusal = error;
            }
            expect((refusal as Error).message,).toContain(`the arm ${ THE_LINEAGE_ARM.test } was skipped in nextest`,);
          },
        },),
        it({
          name: 'names every arm a log lacks, in the table order, so two red arms are one refusal',
          fn: async () => {
            /**
             A log that lost the lineage arm's lines and whose refusal arm failed with every line it prints present.
             */
            const log: string = [
              ...linesOfEveryOtherArm({ leftOut: [THE_LINEAGE_ARM, THE_REFUSAL_ARM,], },),
              statusLine({ tag: 'PASS', arm: THE_LINEAGE_ARM, },),
              statusLine({ tag: 'FAIL', arm: THE_REFUSAL_ARM, },),
            ].join('\n',);
            let refusal: unknown;
            try {
              requireTheArmsLines({ log, },);
            }
            catch (error) {
              refusal = error;
            }
            expect((refusal as Error).message,).toContain(`the arm ${ THE_LINEAGE_ARM.test }`,);
            expect((refusal as Error).message,).toContain(`the arm ${ THE_REFUSAL_ARM.test } failed in nextest`,);
            expect((refusal as Error).message,).not.toContain(THE_COMPLETION_ARM.test,);
          },
        },),
        it({
          name: 'names the one line an arm printed of the several it owes',
          fn: async () => {
            /**
             The one line of the arm the log holds, which is the first it prints.
             */
            const printed = THE_LINEAGE_ARM.lines.at(0,);
            if (printed === undefined)
              throw new Error('the lineage arm prints no line at all',);
            /**
             A log of a run whose lineage arm printed one line and then failed.
             */
            const log: string = [
              ...linesOfEveryOtherArm({ leftOut: [THE_LINEAGE_ARM,], },),
              printed,
              statusLine({ tag: 'FAIL', arm: THE_LINEAGE_ARM, },),
            ].join('\n',);
            let refusal: unknown;
            try {
              requireTheArmsLines({ log, },);
            }
            catch (error) {
              refusal = error;
            }
            expect((refusal as Error).message,).toContain('1 of its',);
          },
        },),
      ],
    },),
    //endregion The refusal
  ],
},);

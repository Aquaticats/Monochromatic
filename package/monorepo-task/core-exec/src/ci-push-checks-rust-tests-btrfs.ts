/**
 The tests the Rust tests check ran green only because their fixture root is no Btrfs, run again on a Btrfs image the
 step mounts, as the rented try's guest script runs the controls that asked for Btrfs again on a Btrfs folder of its
 machine (`package/git-policy/cli.container-tests/src/remote_try_guest_script_btrfs.rs`).

 A test that a run acknowledged the absence of Btrfs for prints its skip line, and `--success-output=final` puts that
 line under the passing test's own name. The step picks those names out of the log, mounts the image, and runs just
 them again with the crate's own `test` target's build and target folders, so Cargo compiles nothing again. A red one,
 or an image that cannot be made, leaves the crate red.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import type { PackageTestRun, } from './ci-push-checks-package-tests-task.ts';
import {
  mountBtrfsFixtureOf,
  runBtrfsControlsOf,
  type BtrfsFixtureRoot,
} from './ci-push-checks-rust-tests-btrfs-image.ts';
import {
  crateRedReasonOf,
  runCrateTest,
  testsRunOf,
  withoutColorCodes,
} from './ci-push-checks-rust-tests-task.ts';

//region Constants

/**
 The words a control prints where its fixture root is no Btrfs and the run acknowledged that: its skip sites are
 `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support_btrfs_controls.rs:61`,
 `package/git-policy/cli/src/linux_file_and_disk_calls/file_operations_that_never_follow_a_link/fs_btrfs_test_support.rs:87`
 and
 `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_landed_removal_tests.rs:3744`.
 */
const BTRFS_CONTROL_NOT_RUN = 'BTRFS CONTROL NOT RUN';

/**
 The words the copy-flow fault control prints where its fixture root shares no data blocks between files, as
 `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_fault_trace_tests.rs:2349`
 prints it.
 */
const NO_SHARED_DATA_BLOCKS = 'shares no data blocks between files';

/**
 The start of a nextest status line of a passing test under `--success-output=final`, which prints the test's own
 output under its name.
 */
const PASSING_LINE_START = '        PASS [';

/**
 The start of a nextest summary line, which ends the test whose output is being read.
 */
const SUMMARY_START = '     Summary [';

//endregion Constants

//region Picking the tests and the filter

/**
 The names of the passing tests whose own output says their fixture root is no Btrfs.

 @param output - everything the first run printed

 @returns each name once, in the order its output appeared

 @example
 ```ts
 btrfsSkippedTestsOf({ output: capturedNextestLog });
 ```
 */
export function btrfsSkippedTestsOf({ output, }: { readonly output: string; },): readonly string[] {
  /**
   The test whose output is being read, empty between tests, and the names found so far.
   */
  const found = {
    current: '',
    names: new Set<string>(),
  };
  for (const line of output.split('\n',)) {
    /**
     The line without its terminal colors and trailing spaces.
     */
    const text = withoutColorCodes(line,)
      .trimEnd();
    /**
     The passing test the line names, empty when the line is no passing status line.
     */
    const passing = passingTestNameOf(text,);
    if (passing !== '') {
      found.current = passing;
      continue;
    }
    if (text.startsWith(SUMMARY_START,)) {
      found.current = '';
      continue;
    }
    if ((found.current !== '')
      && (text.includes(BTRFS_CONTROL_NOT_RUN,) || text.includes(NO_SHARED_DATA_BLOCKS,))) {
      found.names
        .add(found.current,);
    }
  }
  return [...found.names,];
}

/**
 The test a nextest status line names, or an empty string for any other line.

 @param line - one line without its terminal colors

 @returns the test's name, or an empty string

 @example
 ```ts
 passingTestNameOf('        PASS [   0.006s] (1/2) probe prints_and_passes'); // 'prints_and_passes'
 ```
 */
function passingTestNameOf(line: string,): string {
  if (!line.startsWith(PASSING_LINE_START,)) return '';
  /**
   Where the line's elapsed time closes.
   */
  const timeCloses = line.indexOf(
    '] (',
    PASSING_LINE_START.length,
  );
  if (timeCloses === (-1)) return '';
  /**
   Where the passed-over count closes, before the binary's own name.
   */
  const countCloses = line.indexOf(
    ') ',
    timeCloses,
  );
  if (countCloses === (-1)) return '';
  /**
   The binary's name and the test's name.
   */
  const words = line.slice(countCloses + 2,)
    .split(' ',);
  return words.length === 2 ? words[1] ?? '' : '';
}

/**
 The nextest filter that selects exactly the named tests, as the rented try's guest script builds it.

 @param names - the test names to select

 @returns the filterset expression

 @example
 ```ts
 btrfsControlFilterOf({ names: ['a::b'] }); // 'test(/^(a::b)$/)'
 ```
 */
export function btrfsControlFilterOf({ names, }: { readonly names: readonly string[]; },): string {
  return `test(/^(${names.join('|',)})$/)`;
}

//endregion Picking the tests and the filter

//region Running them again on an image

/**
 Runs the tests a green first run skipped for want of Btrfs again on a mounted Btrfs image, answering red when one of
 them fails or the image cannot be made.

 @param folder - the crate folder

 @param cwd - the checkout root

 @param firstRun - what the crate's test task left

 @param write - where the lines go, or the step's streams when left out

 @param prepare - makes the Btrfs folder, or the mounted one the tests run on

 @param run - runs the named tests on the mounted folder

 @returns the run that judges the crate, the first one when nothing skipped or it was red already

 @example
 ```ts
 await withBtrfsControlsOf({ folder: 'package/a/core-rust', cwd: process.cwd(), firstRun });
 ```
 */
export async function withBtrfsControlsOf({
  folder,
  cwd,
  firstRun,
  write,
  prepare = mountBtrfsFixtureOf,
  run = runBtrfsControlsOf,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly firstRun: PackageTestRun;
  readonly write?: (text: string,) => void;
  readonly prepare?: (request: { readonly cwd: string; },) => Promise<BtrfsFixtureRoot>;
  readonly run?: (request: {
    readonly folder: string;
    readonly cwd: string;
    readonly root: string;
    readonly filter: string;
    readonly write?: (text: string,) => void;
  },) => Promise<PackageTestRun>;
},): Promise<PackageTestRun> {
  if (crateRedReasonOf({ run: firstRun, },) !== '') return firstRun;
  /**
   The tests whose output said they skipped for want of Btrfs.
   */
  const names = btrfsSkippedTestsOf({ output: firstRun.output, },);
  if (names.length === 0) return firstRun;
  /**
   The first run's output, ending in a line break so lines that follow stand on their own.
   */
  const earlier = firstRun.output
    .endsWith('\n',) ? firstRun.output : `${firstRun.output}\n`;
  /**
   Where the mounted folder is, or why there is none.
   */
  const mounted = await prepare({ cwd, },);
  if ('reason' in mounted) {
    return {
      status: 1,
      output: `${earlier}Error: ${String(names.length,)} tests skipped for want of Btrfs were left out: ${mounted.reason}\n`,
    };
  }
  /**
   The line that says which tests run again and where.
   */
  const notice = `Running ${String(names.length,)} tests that skipped for want of Btrfs again on ${mounted.root}\n`;
  if (write === undefined) process.stdout
    .write(notice,);
  else write(notice,);
  /**
   What the second run left.
   */
  const second = await run({
    folder,
    cwd,
    root: mounted.root,
    filter: btrfsControlFilterOf({ names, },),
    ...(write === undefined ? {} : { write, }),
  },);
  /**
   Both runs' output, which the crate's red lines are read from.
   */
  const combined = `${earlier}${second.output}`;
  if (second.status !== 0) return {
    status: second.status,
    output: combined,
  };
  /**
   Why a second run that ended zero is red anyway, such as one that ran no test.
   */
  const redReason = crateRedReasonOf({ run: second, },);
  if (redReason !== '') return {
    status: 1,
    output: `${combined}Error: ${redReason}\n`,
  };
  /**
   How many tests the filtered run ran.
   */
  const counts = testsRunOf({ output: second.output, },);
  /**
   That count when one summary named it.
   */
  const ranAgain = counts.length === 1 ? counts[0] : undefined;
  if (ranAgain === names.length) return {
    status: 0,
    output: combined,
  };
  return {
    status: 1,
    output: `${combined}Error: ${String(names.length,)} tests skipped for want of Btrfs and ${String(ranAgain ?? 0,)} ran on it\n`,
  };
}

/**
 Runs one crate's test task and then, on a Btrfs image, the tests that skipped for want of Btrfs.

 @param folder - the crate folder

 @param cwd - the checkout root

 @param limitMilliseconds - how long the crate's test task may run, where the usual limit of a task is too short

 @param write - where the task's output goes, or the step's streams when left out

 @returns the run that judges the crate

 @example
 ```ts
 await runCrateTestWithBtrfsControls({ folder: 'package/a/core-rust', cwd: process.cwd() });
 ```
 */
export async function runCrateTestWithBtrfsControls({
  folder,
  cwd,
  limitMilliseconds,
  write,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly limitMilliseconds?: number;
  readonly write?: (text: string,) => void;
},): Promise<PackageTestRun> {
  /**
   What the crate's own test task left.
   */
  const firstRun = await runCrateTest({
    folder,
    cwd,
    ...(limitMilliseconds === undefined ? {} : { limitMilliseconds, }),
    ...(write === undefined ? {} : { write, }),
  },);
  return await withBtrfsControlsOf({
    folder,
    cwd,
    firstRun,
    ...(write === undefined ? {} : { write, }),
  },);
}

//endregion Running them again on an image

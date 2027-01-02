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

import {
  mkdir,
  readFile,
  truncate,
  writeFile,
} from 'node:fs/promises';
import {
  userInfo,
} from 'node:os';
import {
  join,
} from 'node:path';

import {
  type PackageTestRun,
  runStreamed,
} from './ci-push-checks-package-tests-task.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';
import {
  crateRedReasonOf,
  crateTestEnvironmentOf,
  runCrateTest,
  testsRunOf,
  withoutColorCodes,
} from './ci-push-checks-rust-tests-task.ts';
import {
  requiredEnvironment,
  runProgram,
} from './github-actions-step-support.ts';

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
 The nextest status line of a passing test under `--success-output=final`, whose last word is the test's name.
 */
const PASSING_LINE = /^ {8}PASS \[\s*[0-9.]+s\] \([0-9]+\/[0-9]+\) \S+ (?<name>\S+)$/u;

/**
 The start of a nextest summary line, which ends the test whose output is being read.
 */
const SUMMARY_START = '     Summary [';

/**
 The image size the rented machine's preparation gives its Btrfs image
 (`package/git-policy/cli.container-tests/src/remote_prepare_machine_constants.rs:47`).
 */
const BTRFS_IMAGE_SIZE_BYTES = 16 * 1024 * 1024 * 1024;

/**
 The mount options the rented machine's preparation uses
 (`package/git-policy/cli.container-tests/src/remote_prepare_prepare_script.rs:285`).
 */
const BTRFS_MOUNT_OPTIONS = 'loop,user_subvol_rm_allowed';

/**
 The name of the image file and its mount folder under the runner's temporary folder.
 */
const BTRFS_FIXTURE_NAME = 'git-policy-btrfs-fixture';

/**
 The words of `//package/git-policy/cli:test` (`package/git-policy/cli/BUILD`) that select its build and target folders
 and its targets, so the second run reuses what the first run compiled.
 */
const LIBRARY_TESTS_CONFIGURATION = 'build.build-dir="{cargo-cache-home}/build/{workspace-path-hash}/library-tests"';
const LIBRARY_TESTS_TARGET_FOLDER = 'target/library-tests';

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
   The names found so far.
   */
  const names = new Set<string>();
  /**
   The test whose output is being read, empty between tests.
   */
  let current = '';
  for (const line of output.split('\n',)) {
    /**
     The line without its terminal colors and trailing spaces.
     */
    const text = withoutColorCodes(line,).trimEnd();
    /**
     The passing test the line names, when it is a nextest status line.
     */
    const passing = PASSING_LINE.exec(text,);
    if (passing !== null) {
      current = passing.groups?.name ?? '';
      continue;
    }
    if (text.startsWith(SUMMARY_START,)) {
      current = '';
      continue;
    }
    if ((current !== '')
      && (text.includes(BTRFS_CONTROL_NOT_RUN,) || text.includes(NO_SHARED_DATA_BLOCKS,))) {
      names.add(current,);
    }
  }
  return [...names,];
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
 A mounted Btrfs folder to run the skipped tests again on, or the reason one could not be made.
 */
export type BtrfsFixtureRoot =
  | {
    readonly root: string;
  }
  | {
    readonly reason: string;
  };

/**
 Runs one program under sudo, answering why it failed.

 @param program - the program to run

 @param args - its arguments

 @param cwd - the folder to run it in

 @returns nothing when it ended with status 0, or the failure
 */
async function runUnderSudo({
  program,
  args,
  cwd,
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly cwd: string;
},): Promise<Absence<string>> {
  /**
   What the program left.
   */
  const run = await runProgram({
    file: 'sudo',
    args: [program, ...args,],
    cwd,
    captureStderr: true,
  },);
  if (run.status === 0) return NOTHING_FOUND;
  /**
   What it printed on standard error, trimmed.
   */
  const said = run.stderr.trim();
  return present(
    `${program} ended with exit status ${String(run.status,)}${said === '' ? '' : `: ${said}`}`,
  );
}

/**
 Whether this kernel lists Btrfs in `/proc/filesystems`.

 @returns whether Btrfs is listed
 */
async function btrfsIsListed(): Promise<boolean> {
  /**
   What `/proc/filesystems` holds.
   */
  const filesystems = await readFile('/proc/filesystems', 'utf8',);
  return filesystems.split(/\s+/u,).includes('btrfs',);
}

/**
 Makes and mounts the Btrfs image under the runner's temporary folder, as the rented machine's preparation does
 (`package/git-policy/cli.container-tests/src/remote_prepare_prepare_script.rs:279`), and hands the folder to this
 account.

 @param cwd - the folder the sudo commands run in

 @returns the mounted folder, or why none could be made
 */
async function mountBtrfsFixtureOf({ cwd, }: { readonly cwd: string; },): Promise<BtrfsFixtureRoot> {
  if (!(await btrfsIsListed())) {
    /**
     What loading the kernel's Btrfs module left.
     */
    const loaded = await runProgram({
      file: 'sudo',
      args: ['modprobe', 'btrfs',],
      cwd,
      captureStderr: true,
    },);
    if ((loaded.status !== 0) || !(await btrfsIsListed())) {
      return { reason: `modprobe btrfs ended with exit status ${String(loaded.status,)}: ${loaded.stderr.trim()}`, };
    }
  }
  /**
   The folder the fixtures live on and the image file mounted there.
   */
  const root = join(
    requiredEnvironment('RUNNER_TEMP',),
    BTRFS_FIXTURE_NAME,
  );
  const image = `${root}.image`;
  await mkdir(root, { recursive: true, },);
  /**
   Whether this folder is already a mountpoint of an earlier run.
   */
  const mounted = await runProgram({
    file: 'mountpoint',
    args: ['--quiet', root,],
    cwd,
    reportStartFailure: false,
    discardStderr: true,
  },);
  if (mounted.status !== 0) {
    await writeFile(image, '',);
    await truncate(image, BTRFS_IMAGE_SIZE_BYTES,);
    /**
     What gave the image its Btrfs filesystem.
     */
    const formatted = await runUnderSudo({
      program: 'mkfs.btrfs',
      args: ['--quiet', image,],
      cwd,
    },);
    if (formatted.present) return { reason: formatted.value, };
    /**
     What mounted the image.
     */
    const attached = await runUnderSudo({
      program: 'mount',
      args: [`--options=${BTRFS_MOUNT_OPTIONS}`, image, root,],
      cwd,
    },);
    if (attached.present) return { reason: attached.value, };
  }
  /**
   This account, which owns the fixture folders the controls make there.
   */
  const owner = `${String(userInfo().uid,)}:${String(userInfo().gid,)}`;
  /**
   What gave this account the folder.
   */
  const chowned = await runUnderSudo({
    program: 'chown',
    args: [owner, root,],
    cwd,
  },);
  if (chowned.present) return { reason: chowned.value, };
  /**
   What gave the folder the rented runner's preparation gives it
   (`package/git-policy/cli.container-tests/src/remote_prepare_runner_prepare_script.rs:160`).
   */
  const permissioned = await runUnderSudo({
    program: 'chmod',
    args: ['1777', root,],
    cwd,
  },);
  if (permissioned.present) return { reason: permissioned.value, };
  return { root, };
}

/**
 Runs the named tests again on the mounted Btrfs folder, with the crate's own build and target folders.

 @param folder - the crate folder

 @param cwd - the checkout root

 @param root - the mounted Btrfs folder

 @param names - the tests to run

 @param write - where the run's output goes, or the step's streams when left out

 @returns the run's status and output
 */
async function runBtrfsControlsOf({
  folder,
  cwd,
  root,
  names,
  write,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly root: string;
  readonly names: readonly string[];
  readonly write?: (text: string,) => void;
},): Promise<PackageTestRun> {
  return await runStreamed({
    file: 'cargo',
    args: [
      'nextest',
      'run',
      '--config',
      LIBRARY_TESTS_CONFIGURATION,
      '--target-dir',
      LIBRARY_TESTS_TARGET_FOLDER,
      '--locked',
      '--offline',
      '--lib',
      '--test',
      'native_binary',
      '--features',
      'test-only-switches',
      '--no-fail-fast',
      '--success-output=final',
      '-E',
      btrfsControlFilterOf({ names, },),
    ],
    cwd: join(cwd, folder,),
    environment: {
      ...crateTestEnvironmentOf({ cwd, },),
      // A control whose fixture root answers no Btrfs fails asking for one instead of skipping silently: the wrapper
      // reads an empty acknowledgement as none, which the rented try's `as_a_person` gives by leaving it unset.
      CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED: '',
      CLI_GIT_TEST_ROOT: root,
      CLI_GIT_ZFS_ABSENT_ACKNOWLEDGED: '1',
    },
    ...(write === undefined ? {} : { write, }),
  },);
}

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
    readonly names: readonly string[];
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
  const earlier = firstRun.output.endsWith('\n',) ? firstRun.output : `${firstRun.output}\n`;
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
   Where this pass's lines go: the crate group's writer, or the step's standard output.
   */
  const print = write ?? function toOutput(text: string,): void {
    process.stdout.write(text,);
  };
  print(`Running ${String(names.length,)} tests that skipped for want of Btrfs again on ${mounted.root}\n`,);
  /**
   What the second run left.
   */
  const second = await run({
    folder,
    cwd,
    root: mounted.root,
    names,
    ...(write === undefined ? {} : { write, }),
  },);
  /**
   Both runs' output, which the crate's red lines are read from.
   */
  const combined = `${earlier}${second.output}`;
  if (second.status !== 0) return { status: second.status, output: combined, };
  /**
   Why a second run that ended zero is red anyway, such as one that ran no test.
   */
  const redReason = crateRedReasonOf({ run: second, },);
  if (redReason !== '') return { status: 1, output: `${combined}Error: ${redReason}\n`, };
  /**
   How many tests the filtered run ran.
   */
  const counts = testsRunOf({ output: second.output, },);
  /**
   That count when one summary named it.
   */
  const ranAgain = counts.length === 1 ? counts[0] : undefined;
  if (ranAgain === names.length) return { status: 0, output: combined, };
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

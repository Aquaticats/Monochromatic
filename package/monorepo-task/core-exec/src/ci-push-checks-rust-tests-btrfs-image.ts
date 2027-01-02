/**
 Makes and mounts the Btrfs image the Rust tests check runs a crate's skipped tests again on, and runs just those tests
 there with the crate's own build and target folders.

 The image, its mount options and its ownership follow the rented machine's preparation
 (`package/git-policy/cli.container-tests/src/remote_prepare_prepare_script.rs` and the runner script beside it), and
 the filtered run follows the rented try's guest script
 (`package/git-policy/cli.container-tests/src/remote_try_guest_script_btrfs.rs`).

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
import { crateTestEnvironmentOf, } from './ci-push-checks-rust-tests-task.ts';
import {
  requiredEnvironment,
  runProgram,
} from './github-actions-step-support.ts';

//region Constants

/**
 Bytes in one gibibyte, as the image size is counted in.
 */
const BYTES_PER_GIBIBYTE = 1_073_741_824;

/**
 The image size the rented machine's preparation gives its Btrfs image
 (`package/git-policy/cli.container-tests/src/remote_prepare_machine_constants.rs:47`).
 */
const BTRFS_IMAGE_SIZE_BYTES = 16 * BYTES_PER_GIBIBYTE;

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
 The Cargo build-folder setting of `//package/git-policy/cli:test` (`package/git-policy/cli/BUILD`), so the second run
 reuses what the first run compiled.
 */
const LIBRARY_TESTS_CONFIGURATION = 'build.build-dir="{cargo-cache-home}/build/{workspace-path-hash}/library-tests"';

/**
 The target folder of `//package/git-policy/cli:test` (`package/git-policy/cli/BUILD`), for the same reason.
 */
const LIBRARY_TESTS_TARGET_FOLDER = 'target/library-tests';

//endregion Constants

//region The image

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

 @example
 ```ts
 await runUnderSudo({ program: 'mkfs.btrfs', args: ['--quiet', '/x'], cwd: process.cwd() });
 ```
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
    args: [
      program,
      ...args,
    ],
    cwd,
    captureStderr: true,
  },);
  if (run.status === 0) return NOTHING_FOUND;
  /**
   What it printed on standard error, trimmed.
   */
  const said = run.stderr
    .trim();
  return present(
    `${program} ended with exit status ${String(run.status,)}${said === '' ? '' : `: ${said}`}`,
  );
}

/**
 Whether this kernel lists Btrfs in `/proc/filesystems`.

 @returns whether Btrfs is listed

 @example
 ```ts
 await btrfsIsListed(); // true on a kernel with Btrfs
 ```
 */
async function btrfsIsListed(): Promise<boolean> {
  /**
   What `/proc/filesystems` holds, one file system per line after a tab and an optional `nodev`.
   */
  const filesystems = await readFile(
    '/proc/filesystems',
    'utf8',
  );
  return filesystems.split('\n',)
    .some(function lastWordIsBtrfs(line: string,): boolean {
      return line.trim()
        .split('\t',)
        .at(-1,)
        === 'btrfs';
    },);
}

/**
 Makes and mounts the Btrfs image under the runner's temporary folder, as the rented machine's preparation does
 (`package/git-policy/cli.container-tests/src/remote_prepare_prepare_script.rs:279`), and hands the folder to this
 account.

 @param cwd - the folder the sudo commands run in

 @returns the mounted folder, or why none could be made

 @example
 ```ts
 await mountBtrfsFixtureOf({ cwd: process.cwd() });
 ```
 */
export async function mountBtrfsFixtureOf({ cwd, }: { readonly cwd: string; },): Promise<BtrfsFixtureRoot> {
  if (!(await btrfsIsListed())) {
    /**
     What loading the kernel's Btrfs module left.
     */
    const loaded = await runProgram({
      file: 'sudo',
      args: [
        'modprobe',
        'btrfs',
      ],
      cwd,
      captureStderr: true,
    },);
    if ((loaded.status !== 0) || (!(await btrfsIsListed()))) {
      return { reason: `modprobe btrfs ended with exit status ${String(loaded.status,)}: ${loaded.stderr
        .trim()}`, };
    }
  }
  /**
   The folder the fixtures live on and the image file mounted there.
   */
  const root = join(
    requiredEnvironment('RUNNER_TEMP',),
    BTRFS_FIXTURE_NAME,
  );
  /**
   The image file mounted at that folder.
   */
  const image = `${root}.image`;
  await mkdir(
    root,
    { recursive: true, },
  );
  /**
   Whether this folder is already a mountpoint of an earlier run.
   */
  const mounted = await runProgram({
    file: 'mountpoint',
    args: [
      '--quiet',
      root,
    ],
    cwd,
    reportStartFailure: false,
    discardStderr: true,
  },);
  if (mounted.status !== 0) {
    await writeFile(
      image,
      '',
    );
    await truncate(
      image,
      BTRFS_IMAGE_SIZE_BYTES,
    );
    /**
     What gave the image its Btrfs filesystem.
     */
    const formatted = await runUnderSudo({
      program: 'mkfs.btrfs',
      args: [
        '--quiet',
        image,
      ],
      cwd,
    },);
    if (formatted.present) return { reason: formatted.value, };
    /**
     What mounted the image.
     */
    const attached = await runUnderSudo({
      program: 'mount',
      args: [
        `--options=${BTRFS_MOUNT_OPTIONS}`,
        image,
        root,
      ],
      cwd,
    },);
    if (attached.present) return { reason: attached.value, };
  }
  /**
   This account, which owns the fixture folders the controls make there.
   */
  const owner = `${String(userInfo()
    .uid,)}:${String(userInfo()
      .gid,)}`;
  /**
   What gave this account the folder.
   */
  const chowned = await runUnderSudo({
    program: 'chown',
    args: [
      owner,
      root,
    ],
    cwd,
  },);
  if (chowned.present) return { reason: chowned.value, };
  /**
   What gave the folder the permissions the rented runner's preparation gives it
   (`package/git-policy/cli.container-tests/src/remote_prepare_runner_prepare_script.rs:160`).
   */
  const permissioned = await runUnderSudo({
    program: 'chmod',
    args: [
      '1777',
      root,
    ],
    cwd,
  },);
  if (permissioned.present) return { reason: permissioned.value, };
  return { root, };
}

//endregion The image

//region The filtered run

/**
 Runs the tests the filter selects on the mounted Btrfs folder, with the crate's own build and target folders.

 @param folder - the crate folder

 @param cwd - the checkout root

 @param root - the mounted Btrfs folder

 @param filter - the nextest filterset expression selecting the tests to run

 @param write - where the run's output goes, or the step's streams when left out

 @returns the run's status and output

 @example
 ```ts
 await runBtrfsControlsOf({ folder: 'package/a/core-rust', cwd: process.cwd(), root: '/btrfs', filter: 'test(/^(a::b)$/)' });
 ```
 */
export async function runBtrfsControlsOf({
  folder,
  cwd,
  root,
  filter,
  write,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly root: string;
  readonly filter: string;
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
      filter,
    ],
    cwd: join(
      cwd,
      folder,
    ),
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

//endregion The filtered run

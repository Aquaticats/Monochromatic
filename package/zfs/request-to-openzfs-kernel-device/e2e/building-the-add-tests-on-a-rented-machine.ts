// Building the wrapper and its add tests on a rented machine from the pushed commit.
//
// What:  runs `mvm run-commit` on a machine the run rents, builds the nextest archive in that Ubuntu 24.04 guest
//        (its own glibc matches the test guests), lists the add tests, and pulls the archive, runner, workspace files
//        and test list back into the build folder on this computer.
// Why not here: this computer's CachyOS glibc is 2.44 while the guests carry Ubuntu 24.04's 2.39, and the owner asked
//        that nothing be compiled or packed on this computer; the pushed commit is what the rented machine checks out.

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  chmod,
  copyFile,
  mkdir,
  open,
  readFile,
  rename,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  requireCompleteZfsAddTestsBuild,
  ZFS_ADD_TESTS_ARCHIVE_NAME,
  ZFS_ADD_TESTS_NEXTEST_NAME,
  ZFS_ADD_TESTS_WORKSPACE_NAME,
} from './fixture.build-the-zfs-add-tests-outside-the-guest.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';

//region Constants

/**
 Milliseconds the rented machine may spend building and listing the archive.
 Sized from the measured 2026-12-26 guest run: 7.3 minutes for the wrapper release build and about 3 minutes for the
 test build, with room for a cold rented machine and the list step; a build that outlives it stops rather than holding
 a run forever.
 */
export const ZFS_ADD_TESTS_RUN_COMMIT_TIMEOUT_MS = 1_800_000;

/**
 The mode the nextest runner pulled back is made executable with.
 */
const NEXTEST_RUNNER_FILE_MODE = 0o755;

/**
 The mode every log this module writes is given.
 */
const LOG_FILE_MODE = 0o600;

/**
 The pulled list JSON name in the guest and in the build folder.
 */
const PULLED_LIST_JSON = 'add-tests-list.json';

/**
 The name the pulled nextest runner has in the checkout before it is moved into the build folder.
 */
const PULLED_NEXTEST_NAME = 'add-tests-cargo-nextest';

/**
 The name the pulled workspace manifest has in the checkout before it is moved into the build folder.
 */
const PULLED_MANIFEST_NAME = 'add-tests-Cargo.toml';

/**
 The name the pulled nextest config has in the checkout before it is moved into the build folder.
 */
const PULLED_CONFIG_NAME = 'add-tests-nextest.toml';

//endregion Constants

//region Building on the rented machine

/**
 Run the archive `mvm run-commit` command asynchronously so the test guests' create and prepare start beside it.

 @param options - the run's options, whose log directory receives the command output

 @param args - the words after `mvm`

 @param log - the log name under the run's log directory

 @param timeoutMs - the bound in milliseconds the command is given

 @param workingFolder - the checkout the command runs in

 @throws Error naming the log when the command exits nonzero or ends past its bound

 @example
 ```ts
 await runArchiveCommand({ options, args: ['run-commit'], log: 'archive.log', timeoutMs: 1_800_000, workingFolder: '/repo' });
 ```
 */
async function runArchiveCommand({
  options,
  args,
  log,
  timeoutMs,
  workingFolder,
}: {
  readonly options: Options;
  readonly args: readonly string[];
  readonly log: string;
  readonly timeoutMs: number;
  readonly workingFolder: string;
},): Promise<void> {
  /**
   The log file the command's whole output goes into.
   */
  await using output = await open(
    join(
      options.logDir,
      log,
    ),
    'w',
    LOG_FILE_MODE,
  );
  /**
   The command process.
   */
  const child = spawn(
    'mvm',
    args,
    {
      stdio: [
        'ignore',
        output.fd,
        output.fd,
      ],
      timeout: timeoutMs,
      cwd: workingFolder,
    },
  );
  /**
   What the close event carried: the status first.
   */
  const closed: readonly unknown[] = await once(
    child,
    'close',
  );
  if (closed[0] !== 0)
    throw new Error(`mvm run-commit exited ${String(closed[0],)}; see ${log}`,);
}

/**
 The shell script the rented machine runs inside its checkout of the pushed commit.
 It builds the same archive selection the host container route builds, then lists the `zfs_add_guest` tests so the
 suite step can share every listed test between guests.

 @returns the shell script text

 @example
 ```ts
 rentedAddTestsBuildScript();
 ```
 */
export function rentedAddTestsBuildScript(): string {
  return [
    'set -eu',
    'cd package/git-policy/cli',
    'export CARGO_TARGET_DIR=/root/add-tests-target',
    'cargo nextest archive --release --locked --features test-only-switches --test native_binary --archive-file /root/add-tests.tar.zst',
    'cargo nextest list --release --locked --features test-only-switches --test native_binary --run-ignored all --filterset \'test(zfs_add_guest::)\' --message-format json > /root/add-tests-list.json',
    'cp "$(command -v cargo-nextest)" /root/add-tests-cargo-nextest',
    'cp Cargo.toml /root/add-tests-Cargo.toml',
    'cp .config/nextest.toml /root/add-tests-nextest.toml',
  ].join('\n',);
}

/**
 Build the add tests archive on a rented machine from the pushed commit and put its files into the build folder.

 The machine is named after `options.name` with `-archive` so it is easy to see what rents it, and it is destroyed by
 `mvm run-commit` after the pull.

 @param options - run options, whose backend, name and size the rented machine uses

 @param buildDirectory - folder the pulled files are written into and the guest steps later read

 @throws Error when the machine fails, a pulled file is absent, or the archive is incomplete

 @example
 ```ts
 await buildAddTestsOnRentedMachine({ options, buildDirectory: '/work/add-tests-build' });
 ```
 */
export async function buildAddTestsOnRentedMachine({
  options,
  buildDirectory,
}: {
  readonly options: Options;
  readonly buildDirectory: string;
},): Promise<void> {
  await mkdir(
    buildDirectory,
    { recursive: true, },
  );
  /**
   The machine name for this archive build, following the owner's descriptive machine naming.
   */
  const machineName = `${options.name}-archive`;
  /**
   Every guest file the command leaves and --pull copies into the checkout root by basename.
   */
  const pulled = [
    `/root/${ZFS_ADD_TESTS_ARCHIVE_NAME}`,
    `/root/${PULLED_NEXTEST_NAME}`,
    `/root/${PULLED_MANIFEST_NAME}`,
    `/root/${PULLED_CONFIG_NAME}`,
    `/root/${PULLED_LIST_JSON}`,
  ];
  await runArchiveCommand({
    options,
    args: [
      ...options.backend
        .mvmArgumentWords,
      'run-commit',
      '--name',
      machineName,
      '--prefix',
      machineName,
      ...options.backend
        .createMachineKindWords,
      '--vcpus',
      options.vcpus ?? '8',
      '--memory',
      options.memoryGiB ?? '16',
      ...pulled.flatMap(function pullOne(path: string,): readonly string[] {
        return [
          '--pull',
          path,
        ];
      },),
      '--',
      'sh',
      '-ec',
      rentedAddTestsBuildScript(),
    ],
    log: 'zfs-suite-archive.log',
    timeoutMs: ZFS_ADD_TESTS_RUN_COMMIT_TIMEOUT_MS,
    workingFolder: options.wrapperCrate,
  },);
  await Promise.all(pulled.map(async function moveOne(guestPath: string,): Promise<void> {
    /**
     The file's basename in the checkout and in the build folder.
     */
    const name = guestPath.slice(guestPath.lastIndexOf('/') + 1,);
    await copyFile(
      join(
        options.wrapperCrate,
        name,
      ),
      join(
        buildDirectory,
        name,
      ),
    );
    await rm(
      join(
        options.wrapperCrate,
        name,
      ),
      { force: true, },
    );
  },));
  await chmod(
    join(
      buildDirectory,
      PULLED_NEXTEST_NAME,
    ),
    NEXTEST_RUNNER_FILE_MODE,
  );
  await rename(
    join(
      buildDirectory,
      PULLED_NEXTEST_NAME,
    ),
    join(
      buildDirectory,
      ZFS_ADD_TESTS_NEXTEST_NAME,
    ),
  );
  /**
   The remapped workspace folder nextest reads its manifest and config from on the guest.
   */
  const workspaceDirectory = join(
    buildDirectory,
    ZFS_ADD_TESTS_WORKSPACE_NAME,
  );
  await mkdir(
    join(
      workspaceDirectory,
      '.config',
    ),
    { recursive: true, },
  );
  await rename(
    join(
      buildDirectory,
      PULLED_MANIFEST_NAME,
    ),
    join(
      workspaceDirectory,
      'Cargo.toml',
    ),
  );
  await rename(
    join(
      buildDirectory,
      PULLED_CONFIG_NAME,
    ),
    join(
      workspaceDirectory,
      '.config',
      'nextest.toml',
    ),
  );
  requireCompleteZfsAddTestsBuild(buildDirectory,);
  /**
   The test list the rented machine wrote, read after all required build files exist.
   */
  const listJson = await readFile(
    join(
      buildDirectory,
      PULLED_LIST_JSON,
    ),
    'utf8',
  );
  /**
   The list text without surrounding whitespace.
   */
  const trimmedListJson = listJson.trim();
  if (trimmedListJson.length === 0)
    throw new Error(`the add tests build in '${buildDirectory}' pulled an empty ${PULLED_LIST_JSON}`,);
  console.log(`zfs add suite: built and listed the add tests archive on rented machine ${machineName} into ${buildDirectory}`,);
}

/**
 Read the test list JSON the rented machine pulled back.

 @param buildDirectory - folder the rented machine wrote its pulled files into

 @returns the JSON text of the `cargo nextest list` answer

 @example
 ```ts
 await readRentedAddTestsListJson('/work/add-tests-build');
 ```
 */
export async function readRentedAddTestsListJson(buildDirectory: string,): Promise<string> {
  return await readFile(
    join(
      buildDirectory,
      PULLED_LIST_JSON,
    ),
    'utf8',
  );
}

//endregion Building on the rented machine

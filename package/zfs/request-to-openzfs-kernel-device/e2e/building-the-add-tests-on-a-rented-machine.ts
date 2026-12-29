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
  mkdir,
  open,
  readFile,
  rename,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  addSuiteListFilterset,
} from './the-add-suite-selected-modules.ts';
import {
  shellQuote,
} from './the-command-a-guest-is-sent.ts';
import {
  requireCompleteZfsAddTestsBuild,
  ZFS_ADD_TESTS_ARCHIVE_NAME,
  ZFS_ADD_TESTS_NEXTEST_NAME,
  ZFS_ADD_TESTS_WORKSPACE_NAME,
} from './fixture.build-the-zfs-add-tests-outside-the-guest.ts';
import {
  PULLED_ADD_TESTS_FILE_NAMES,
  PULLED_CONFIG_NAME,
  PULLED_LIST_JSON,
  PULLED_MANIFEST_NAME,
  PULLED_NEXTEST_NAME,
  moveFetchedAddTestsFiles,
} from './moving-the-fetched-add-tests-files.ts';
import {
  AddTestsBuildError,
  type AddTestsBuildAnswer,
  RUN_COMMIT_MACHINE_MAY_STILL_STAND_EXIT_STATUS,
  archiveRunCommitReason,
  runCommitLogSaysMachineMayStillStand,
} from './reading-the-add-tests-archive-command-result.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';
import {
  registerSuiteExitAction,
  trackChildProgram,
} from './the-suite-ends-its-machines-when-stopped.ts';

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
 How the archive command ended: with an exit status, or by a signal.
 */
type ArchiveCommandEnd = {
  readonly kind: 'exited';
  readonly status: number;
} | {
  readonly kind: 'signal';
};

/**
 Run the archive `mvm run-commit` command asynchronously so the test guests' create and prepare start beside it.

 @param options - the run's options, whose log directory receives the command output

 @param args - the words after `mvm`

 @param log - the log name under the run's log directory

 @param timeoutMs - the bound in milliseconds the command is given

 @param workingFolder - the checkout the command runs in

 @returns whether the command exited with a status or a signal ended it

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
},): Promise<ArchiveCommandEnd> {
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
  trackChildProgram(child,);
  /**
   What the close event carried: the status first.
   */
  const closed: readonly unknown[] = await once(
    child,
    'close',
  );
  return (typeof closed[0]) === 'number'
    ? {
      kind: 'exited',
      status: closed[0],
    }
    : { kind: 'signal', };
}

/**
 The shell script the rented machine runs inside its checkout of the pushed commit.
 It builds the same archive selection the host container route builds, then lists the add-suite modules' tests so the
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
    `cargo nextest list --release --locked --features test-only-switches --test native_binary --run-ignored all --filterset ${shellQuote(addSuiteListFilterset(),)} --message-format json > /root/add-tests-list.json`,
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

 @returns what a successful build says about the machine whose cleanup did not confirm gone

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
},): Promise<AddTestsBuildAnswer> {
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
  /**
   Moves every fetched file out of the checkout root, called on the normal way out and on a signal.
   */
  async function moveFetched(): Promise<void> {
    await moveFetchedAddTestsFiles({
      logDirectory: options.logDir,
      wrapperCrate: options.wrapperCrate,
      buildDirectory,
    },);
  }
  /**
   The registration that moves fetched files when a signal stops the suite.
   */
  using moveFetchedOnExit = registerSuiteExitAction(moveFetched,);
  /**
   The command's end, with fetched files moved as the command block ends or throws.
   */
  const end = await (async function runArchiveAndMoveFetched(): Promise<ArchiveCommandEnd> {
    /**
     Moves fetched files when this command block ends or throws.
     */
    await using localMove = {
      async [Symbol.asyncDispose](): Promise<void> {
        await moveFetched();
      },
    };
    return await runArchiveCommand({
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
  })();
  /**
   The archive command's own log text.
   */
  const logText = await readFile(
    join(
      options.logDir,
      'zfs-suite-archive.log',
    ),
    'utf8',
  );
  /**
   The cleanup sentence's presence, which tells a succeeded command with an unconfirmed destroy from a command that
   itself exited 3 with its machine confirmed gone.
   */
  const cleanupUnconfirmed = runCommitLogSaysMachineMayStillStand(logText,);
  /**
   The backend kind the archive machine was asked on.
   */
  const { kind: archiveBackendKind, } = options.backend;
  /**
   The machine that may still stand, when the cleanup of its destroy did not confirm it gone.
   */
  const mayStillStandMachine = cleanupUnconfirmed
    ? {
      name: machineName,
      backendKind: archiveBackendKind,
    }
    : undefined;
  /**
   What the exit status says a person reads: the exit code, or that a signal ended it.
   */
  const statusWords = (end.kind === 'exited') ? String(end.status,) : 'a signal';
  /**
   Whether the command itself worked: status 0, or status 3 with the cleanup sentence, which promises the command
   succeeded (`package/mvm/cli/src/run-commit-command.ts:69-72`).
   */
  const commandWorked = (end.kind === 'exited')
    && ((end.status === 0)
      || ((end.status === RUN_COMMIT_MACHINE_MAY_STILL_STAND_EXIT_STATUS) && cleanupUnconfirmed));
  if (!commandWorked) {
    /**
     The reason line the log gives for the command's failure.
     */
    const reason = archiveRunCommitReason(logText,);
    throw new AddTestsBuildError({
      message: `mvm run-commit exited ${statusWords}${(reason === '') ? '' : `: ${reason}`}; see zfs-suite-archive.log`,
      ...((mayStillStandMachine === undefined) ? {} : { mayStillStandMachine, }),
    },);
  }
  try {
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
    await requireCompleteZfsAddTestsBuild(buildDirectory,);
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
    return (mayStillStandMachine === undefined) ? {} : { mayStillStandMachine, };
  }
  catch (error: unknown) {
    if (mayStillStandMachine === undefined)
      throw error;
    throw new AddTestsBuildError({
      message: String(error,),
      mayStillStandMachine,
    },);
  }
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

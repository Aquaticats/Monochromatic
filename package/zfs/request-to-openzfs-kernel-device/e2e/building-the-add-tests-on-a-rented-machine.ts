// Building the wrapper and its add tests on a rented machine from the pushed commit.
//
// What:  runs `mvm run-commit` on a machine the run rents, builds the nextest archive in that Ubuntu 24.04 guest
//        (its own glibc matches the test guests), lists the add tests, and pulls the archive, runner, workspace files
//        and test list back into the build folder on this computer.
// Why not here: this computer's CachyOS glibc is 2.44 while the guests carry Ubuntu 24.04's 2.39, and the owner asked
//        that nothing be compiled or packed on this computer; the pushed commit is what the rented machine checks out.

import {
  chmod,
  mkdir,
  readFile,
  rename,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  ARCHIVE_MODULE_INFO_PATH,
  ARCHIVE_MODULE_TAR_PATH,
  archiveMachineModuleFinishLines,
  archiveMachineModuleStartLines,
} from './building-the-openzfs-module-on-the-archive-machine.ts';
import {
  addSuiteAllListFilterset,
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
  runCommitLogSaysNoMachine,
} from './reading-the-add-tests-archive-command-result.ts';
import {
  NO_MACHINE_TO_RENT_EXIT_STATUS,
} from './the-suite-could-not-rent-a-machine.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';
import {
  runArchiveCommand,
  type ArchiveCommandEnd,
} from './running-the-add-tests-archive-command.ts';
import {
  registerSuiteExitAction,
} from './the-suite-ends-its-machines-when-stopped.ts';

//region Constants

/**
 Virtual CPUs the rented archive machine is asked for, a size of its own instead of the guests' `--vcpus`.

 Measured on Google Cloud spot machines on 2027-01-01, each running only the archive part (the same
 `mvm run-commit` script, including the OpenZFS module built beside it), with one waiting agent at
 {@link WAITING_AGENT_USD_PER_HOUR}:

 - 16 processors, 32 GiB asked: ran on n2-standard-16 (16 vCPUs, 64 GiB) at 0.07696 USD an hour; setup 93.19 s,
   command 221.96 s, wall 335 s; machine cost 0.006771 USD and waiting agent 0.4653 USD (0.4721 USD together).
 - 32 processors, 64 GiB asked: ran on n2-standard-32 (32 vCPUs, 128 GiB) at 0.15392 USD an hour; setup 94.94 s,
   command 263.95 s, wall 381 s; machine cost 0.0154 USD and waiting agent 0.5292 USD (0.5446 USD together).

 The 32-processor machine was not faster (its command took 42 s longer), and cost more; the smaller size is taken.
 */
export const ARCHIVE_MACHINE_VCPUS = '16';

/**
 GiB of memory the rented archive machine is asked for, paired with {@link ARCHIVE_MACHINE_VCPUS}.
 */
export const ARCHIVE_MACHINE_MEMORY_GIB = '32';

/**
 What one waiting agent costs an hour, from the owner's count in `doc/decision/ci-provider.md` (2026-12-31): an agent
 that waits for a run counts at 5 USD an hour, so a machine whose build saves an agent's minute must be priced with it.
 */
export const WAITING_AGENT_USD_PER_HOUR = 5;

/**
 Milliseconds the rented machine may spend building and listing the archive, over every start `mvm` makes inside
 this one command when a provider takes a machine away and `--again-when-taken-away` starts the command again: at
 most three starts (after two losses the next start is forced on-demand,
 `package/mvm/cli/src/backend/run-commit/starting-again-after-a-machine-was-lost.ts:39,91`). One measured start
 took 335 s wall (16 vCPUs, on Google Cloud spot machines on 2027-01-01, in {@link ARCHIVE_MACHINE_VCPUS}), so
 three starts of that length need 1,005 s; this bound keeps the room it already had for a cold rented machine on
 top of that. Sized also from the measured 2026-12-26 guest run: 7.3 minutes for the wrapper release build and
 about 3 minutes for the test build. The unoptimized archive built in 99.883 s wall (user 310.361 s, sys 19.682 s)
 from a clean target folder on a rented 8-vCPU machine on 2026-12-31; a build that outlives this bound stops rather
 than holding a run forever. Every user reads this constant: the spawn bound here, the wait for the archive machine
 (`running-the-add-suite-across-guests.ts`, `buildBoundMs`) and the longest work of a suite guest written as the
 gcloud machines' `--delete-after` (`the-add-suite-guest-share-helpers.ts`).
 */
export const ZFS_ADD_TESTS_RUN_COMMIT_TIMEOUT_MS = 1_800_000;

/**
 The mode the nextest runner pulled back is made executable with.
 */
const NEXTEST_RUNNER_FILE_MODE = 0o755;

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
    ...archiveMachineModuleStartLines(),
    'cd package/git-policy/cli',
    'export CARGO_TARGET_DIR=/root/add-tests-target',
    'cargo nextest archive --locked --features test-only-switches --lib --test native_binary --archive-file /root/add-tests.tar.zst',
    `cargo nextest list --locked --features test-only-switches --lib --test native_binary --run-ignored all --filterset ${shellQuote(addSuiteAllListFilterset(),)} --message-format json > /root/add-tests-list.json`,
    'cp "$(command -v cargo-nextest)" /root/add-tests-cargo-nextest',
    'cp Cargo.toml /root/add-tests-Cargo.toml',
    'cp .config/nextest.toml /root/add-tests-nextest.toml',
    ...archiveMachineModuleFinishLines(),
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
    ARCHIVE_MODULE_TAR_PATH,
    ARCHIVE_MODULE_INFO_PATH,
  ];
  /**
   The one move every fetched file out of the checkout root, which the normal way out and a signal both wait for.
   */
  const moveFetched = (function onceMove(): () => Promise<void> {
    /**
     The move state: whether it began, and the one task both callers wait for.
     */
    const state = {
      started: false,
      task: Promise.resolve(),
    };
    return function moveFetchedFiles(): Promise<void> {
      if (!state.started) {
        state.started = true;
        state.task = moveFetchedAddTestsFiles({
          logDirectory: options.logDir,
          wrapperCrate: options.wrapperCrate,
          buildDirectory,
        },);
      }
      return state.task;
    };
  })();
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
        // The machine's name holds this run's own id, so no later run could start from a disk kept under it.
        '--keep-no-disk',
        ...options.backend
          .againWhenTakenAwayWords,
        '--name',
        machineName,
        '--prefix',
        machineName,
        ...options.backend
          .createMachineKindWords,
        '--vcpus',
        ARCHIVE_MACHINE_VCPUS,
        '--memory',
        ARCHIVE_MACHINE_MEMORY_GIB,
        ...((options.rental === undefined) ? [] : [
          '--rental',
          options.rental,
        ]),
        ...((options.quotaWaitSeconds === undefined) ? [] : [
          '--quota-wait-seconds',
          options.quotaWaitSeconds,
        ]),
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
    /**
     Whether mvm refused for lack of any machine, which another machine can run instead.
     */
    const noMachine = (end.kind === 'exited')
      && (end.status === NO_MACHINE_TO_RENT_EXIT_STATUS)
      && runCommitLogSaysNoMachine(logText,);
    throw new AddTestsBuildError({
      message: `mvm run-commit exited ${statusWords}${(reason === '') ? '' : `: ${reason}`}; see zfs-suite-archive.log`,
      ...((mayStillStandMachine === undefined) ? {} : { mayStillStandMachine, }),
      ...(noMachine ? { noMachine: true, } : {}),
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

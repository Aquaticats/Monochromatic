/**
 Controls for the sweep that ends Google Cloud machines killed `run-commit`
 runs left on any worktree of this data folder: a dead run's machine goes, a
 living run's machine, another host's machine and a machine from `mvm create`
 stay, and a listing failure changes nothing and says so in one line.

 Every case runs the built `mvm` against the `gcloud` stand-in in a disposable
 home. No provider is reached and no machine exists anywhere.

 @module
 */

import {
  access,
  lstat,
  lutimes,
  mkdir,
  readFile,
  readdir,
  symlink,
  utimes,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  MS_PER_DAY,
  MS_PER_MINUTE,
} from '@monochromatic-dev/const-core/ts';

import {
  acquireRunCommitLock,
  GCLOUD_GONE_RUN_SWEEP_INTERVAL_MS,
  GCLOUD_GONE_RUN_SWEEP_STAMP_FILE,
  isRunCommitLockHeld,
  RunCommitMachineBusyError,
} from '../../../dist/final/node/index.mjs';

import {
  createSandbox,
  runCli,
  STARTED_PROCESS_FILE_ENV,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import {
  ENDED_RUN_ZONE,
  endedRunOffers,
  prepareEndedRun,
  until,
  type EndedRunCase,
} from './fixture.gcloud-ended-run.ts';
import {
  gcloudCalls,
  readGcloudWorld,
  type GcloudWorld,
  type WorldInstance,
} from './fixture.gcloud-world.ts';
import { it, } from '../../fixture.test-limits.ts';

//region Constants

/**
 Mark this case's data folder carries, planted before every run.
 */
const HOST_MARK = '0123456789abcdef';

/**
 Mark of another computer or data folder.
 */
const OTHER_HOST_MARK = 'fedcba9876543210';

/**
 Run name of a run whose machine must be removed.
 */
const DEAD_RUN = 'memory-rented-dead-run';

/**
 Run name of a run whose lock a live process holds.
 */
const LIVE_RUN = 'memory-rented-live-run';

/**
 Run name of a machine labelled for another host.
 */
const OTHER_HOST_RUN = 'memory-rented-other-host';

/**
 Machine a dead run of another worktree left.
 */
const DEAD_MACHINE = 'memory-rented-e0dead';

/**
 Machine a living run holds.
 */
const LIVE_MACHINE = 'memory-rented-e01a2b';

/**
 Machine labelled for another host.
 */
const OTHER_HOST_MACHINE = 'memory-rented-e0cafe';

/**
 Machine a person made with `mvm create`.
 */
const CREATED_MACHINE = 'memory-rented-e0123';

/**
 Run name of a lock whose owner stands in another process namespace.
 */
const FOREIGN_NAMESPACE_RUN = 'memory-rented-foreign-namespace';

/**
 Machine whose lock owner stands in another process namespace.
 */
const FOREIGN_NAMESPACE_MACHINE = 'memory-rented-e0f0e0';

/**
 Process id no live process holds.
 */
const DEAD_PID = 2_147_483_647;

/**
 A namespace identity that differs from this test process's own.
 */
const FOREIGN_NAMESPACE = 'pid:[another-namespace]';

/**
 Preload that records each child process the command starts in a file.
 */
const PROCESS_RECORDER = new URL('fixture.record-a-process-start.ts', import.meta.url,).href;

/**
 Name of the pending lines folder under the provider records folder.
 */
const MESSAGE_FOLDER = 'run-sweep-messages';

/**
 Prefix of a pending line written for the gcloud backend.
 */
const GCLOUD_MESSAGE_PREFIX = 'gcloud.';

/**
 Lock folder name under the provider records folder.
 */
const SWEEP_LOCK_FOLDER = 'run-sweep-locks';

/**
 Lock name the gone-run sweep worker holds while it runs.
 */
const SWEEP_LOCK_NAME = 'sweep-gcloud-gone-run';

/**
 Command words that name an instances listing.
 */
const INSTANCES_LIST = [
  'compute',
  'instances',
  'list',
] as const;

//endregion Constants

//region Helpers

/**
 One machine carrying a run's labels.

 @param input - machine name, run name and host mark

 @returns the world instance

 @example
 ```ts
 runMachine({ name: 'mvm-memory-rented-e0dead', runName: 'memory-rented-dead-run', hostMark: HOST_MARK });
 ```
 */
function runMachine({
  hostMark = HOST_MARK,
  name,
  runName,
}: {
  readonly hostMark?: string;
  readonly name: string;
  readonly runName: string;
},): WorldInstance {
  return {
    labels: {
      mvm: 'true',
      'mvm-run-commit': runName,
      'mvm-run-host': hostMark,
    },
    machineType: 'n4-highcpu-4',
    name,
    zone: ENDED_RUN_ZONE,
  };
}

/**
 One machine a person made with `mvm create`, carrying only mvm's mark.

 @param name - machine name

 @returns the world instance

 @example
 ```ts
 createdMachine('mvm-person');
 ```
 */
function createdMachine(name: string,): WorldInstance {
  return {
    labels: { mvm: 'true', },
    machineType: 'n4-highcpu-4',
    name,
    zone: ENDED_RUN_ZONE,
  };
}

/**
 Writes the mark of this case's data folder where `runCommitHostMark` reads it.

 @param sandbox - sandbox whose home holds the data folder

 @example
 ```ts
 await plantHostMark(sandbox);
 ```
 */
async function plantHostMark(sandbox: Sandbox,): Promise<void> {
  /**
   Folder holding the mark and the run locks.
   */
  const directory = join(
    sandbox.home,
    '.local',
    'share',
    'mvm',
    'run-commit-locks',
  );
  await mkdir(
    directory,
    { recursive: true, },
  );
  await symlink(
    HOST_MARK,
    join(
      directory,
      'disk-host-mark',
    ),
  );
}

/**
 Writes a run lock whose owner is this live test process.

 @param input - sandbox and run name

 @example
 ```ts
 await plantLiveLock({ runName: LIVE_RUN, sandbox });
 ```
 */
async function plantLiveLock({
  runName,
  sandbox,
}: {
  readonly runName: string;
  readonly sandbox: Sandbox;
},): Promise<void> {
  /**
   Folder holding the run locks.
   */
  const directory = join(
    sandbox.home,
    '.local',
    'share',
    'mvm',
    'run-commit-locks',
  );
  await mkdir(
    directory,
    { recursive: true, },
  );
  await symlink(
    `mvm-run-commit-lock pid=${String(process.pid,)} start= token=test`,
    join(
      directory,
      `${runName}.lock`,
    ),
  );
}

/**
 Writes a run lock whose owner stands in another process namespace and whose
 process id names no live process here.

 @param input - sandbox and run name

 @example
 ```ts
 await plantForeignNamespaceLock({ runName: FOREIGN_NAMESPACE_RUN, sandbox });
 ```
 */
async function plantForeignNamespaceLock({
  runName,
  sandbox,
}: {
  readonly runName: string;
  readonly sandbox: Sandbox;
},): Promise<void> {
  await mkdir(
    join(
      sandbox.home,
      '.local',
      'share',
      'mvm',
      'run-commit-locks',
    ),
    { recursive: true, },
  );
  await symlink(
    `mvm-run-commit-lock pid=${String(DEAD_PID)} start= token=test@ns=${FOREIGN_NAMESPACE}`,
    join(
      sandbox.home,
      '.local',
      'share',
      'mvm',
      'run-commit-locks',
      `${runName}.lock`,
    ),
  );
}

/**
 Path of the sweep stamp file in one sandbox.

 @param sandbox - sandbox whose provider records folder holds it

 @returns path of the stamp file
 */
function sweepStampPath(sandbox: Sandbox,): string {
  return join(
    sandbox.home,
    'provider-records',
    GCLOUD_GONE_RUN_SWEEP_STAMP_FILE,
  );
}

/**
 Rewrites the stand-in world in place.

 @param input - prepared case and function returning the new world
 */
async function rewriteWorld({
  change,
  prepared,
}: {
  readonly change: (world: GcloudWorld,) => GcloudWorld;
  readonly prepared: EndedRunCase;
},): Promise<void> {
  /**
   World as it stands now.
   */
  const standing = await readGcloudWorld({ state: prepared.state, },);
  await writeFile(
    join(
      prepared.state,
      'world.json',
    ),
    JSON.stringify(change(standing,),),
  );
}

/**
 Whether one path exists.

 @param path - path to look for

 @returns whether it exists
 */
async function exists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

/**
 Whether one call is an instances listing.

 @param call - one recorded command line

 @returns whether it asks for the instances list
 */
function isInstancesList(call: readonly string[],): boolean {
  return INSTANCES_LIST.every(function atWord(word, index,) {
    return call[index] === word;
  },);
}

/**
 Pending lines the sweep left for the next gcloud command.

 @param sandbox - sandbox whose provider records folder holds them

 @returns their file names
 */
async function sweepMessages(sandbox: Sandbox,): Promise<readonly string[]> {
  try {
    return (await readdir(join(
      sandbox.home,
      'provider-records',
      MESSAGE_FOLDER,
    ),)).filter(function isGcloudLine(entry,) {
      return entry.startsWith(GCLOUD_MESSAGE_PREFIX,)
        && entry.endsWith('.txt',);
    },);
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return [];
    throw error;
  }
}

/**
 Whether the sweep worker lock stands. The lock is a symbolic link whose target
 is the owner's words and no path, so the link itself is asked for.

 @param sandbox - sandbox whose provider records folder holds the lock

 @returns whether the worker lock link exists
 */
async function sweepLockStands(sandbox: Sandbox,): Promise<boolean> {
  try {
    await lstat(join(
      sandbox.home,
      'provider-records',
      SWEEP_LOCK_FOLDER,
      `${SWEEP_LOCK_NAME}.lock`,
    ),);
    return true;
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

/**
 Waits until the sweep's second instances listing finished and its worker lock
 was let go.

 @param input - prepared case, sandbox and listing count before the command

 @example
 ```ts
 await waitSweepDone({ before: 0, prepared, sandbox });
 ```
 */
async function waitSweepDone({
  before,
  prepared,
  sandbox,
}: {
  readonly before: number;
  readonly prepared: EndedRunCase;
  readonly sandbox: Sandbox;
},): Promise<void> {
  await until({
    holds: async function sweepFinished(): Promise<boolean> {
      /**
       Every recorded call.
       */
      const calls = await gcloudCalls({ state: prepared.state, },);
      /**
       How many instances listings ran.
       */
      const listings = calls.filter(isInstancesList,)
        .length;
      return (listings >= (before + 2))
        && (!(await sweepLockStands(sandbox,)));
    },
    what: 'the gone-run sweep to finish',
  },);
}

/**
 Names of the machines the stand-in holds.

 @param prepared - prepared case

 @returns their full names
 */
async function machineNames(prepared: EndedRunCase,): Promise<readonly string[]> {
  return ((await readGcloudWorld({ state: prepared.state, },)).instances ?? []).map(function nameOf(instance,) {
    return instance.name;
  },);
}

/**
 Runs one gcloud `list` command in the case.

 @param input - prepared case and sandbox

 @returns the command's result
 */
async function runList({
  env = {},
  prepared,
  sandbox,
}: {
  readonly env?: Readonly<Record<string, string>>;
  readonly prepared: EndedRunCase;
  readonly sandbox: Sandbox;
}) {
  return await runCli({
    args: ['list',],
    backendWords: ['--backend', 'gcloud',],
    cwd: prepared.work,
    env: {
      ...prepared.env,
      ...env,
    },
    sandbox,
  },);
}

//endregion Helpers

await describe({
  name: 'a killed run-commit leaves no distant machine standing',
  children: [
    it({
      name: 'ends the machine of a dead run of another worktree, says so in one line, and leaves it out of the listing',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await plantHostMark(sandbox,);
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers(),
            instances: [runMachine({
              name: `mvm-${DEAD_MACHINE}`,
              runName: DEAD_RUN,
            },),],
          },
        },);
        const before = (await gcloudCalls({ state: prepared.state, },))
          .filter(isInstancesList,)
          .length;
        const first = await runList({
          prepared,
          sandbox,
        },);
        expect(first.exitCode,).toBe(0,);
        await until({
          holds: async function machineGone(): Promise<boolean> {
            return !(await machineNames(prepared,)).includes(`mvm-${DEAD_MACHINE}`,);
          },
          what: 'the dead run machine to go',
        },);
        await waitSweepDone({
          before,
          prepared,
          sandbox,
        },);
        await until({
          holds: async function lineLeft(): Promise<boolean> {
            return (await sweepMessages(sandbox,)).length > 0;
          },
          what: 'the sweep line for the next command',
        },);
        const printed = await runList({
          prepared,
          sandbox,
        },);
        expect(printed.exitCode,).toBe(0,);
        const lines = printed.stderr.split('\n',)
          .filter(function namesMachine(line,) {
            return line.includes(`ended the machine mvm-${DEAD_MACHINE}`,);
          },);
        expect(lines,).toHaveLength(1,);
        expect(lines[0],).toContain(`which a run-commit ${DEAD_RUN} of this computer left`,);
        expect(lines[0],).toContain(`no living process on this computer holds the name ${DEAD_RUN}`,);
        expect(printed.stdout,).not.toContain(`mvm-${DEAD_MACHINE}`,);
      },
    },),
    it({
      name: 'leaves the machine of a run whose lock a live process holds',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await plantHostMark(sandbox,);
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers(),
            instances: [runMachine({
              name: `mvm-${LIVE_MACHINE}`,
              runName: LIVE_RUN,
            },),],
          },
        },);
        await plantLiveLock({
          runName: LIVE_RUN,
          sandbox,
        },);
        const before = (await gcloudCalls({ state: prepared.state, },))
          .filter(isInstancesList,)
          .length;
        const result = await runList({
          prepared,
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        await waitSweepDone({
          before,
          prepared,
          sandbox,
        },);
        expect(await machineNames(prepared,),).toContain(`mvm-${LIVE_MACHINE}`,);
        expect(await sweepMessages(sandbox,),).toEqual([],);
      },
    },),
    it({
      name: 'leaves a machine whose long descriptive run label is locked, and ends it once the lock is free',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await plantHostMark(sandbox,);
        /** Long descriptive run name of a worktree with many words. */
        const longRun = 'memory-rented-machine-follows-processors-01234567';
        /** Machine carrying that long run label. */
        const longMachine = 'mvm-memory-rented-e0123';
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers(),
            instances: [runMachine({
              name: longMachine,
              runName: longRun,
            },),],
          },
        },);
        /** Folder holding the sandbox's run locks. */
        const lockDirectory = join(
          sandbox.home,
          '.local',
          'share',
          'mvm',
          'run-commit-locks',
        );
        const lock = await acquireRunCommitLock({
          lockDirectory,
          name: longRun,
        },);
        const before = (await gcloudCalls({ state: prepared.state, },))
          .filter(isInstancesList,)
          .length;
        const first = await runList({
          prepared,
          sandbox,
        },);
        expect(first.exitCode,).toBe(0,);
        await waitSweepDone({
          before,
          prepared,
          sandbox,
        },);
        expect(await machineNames(prepared,),).toContain(longMachine,);
        expect(await sweepMessages(sandbox,),).toEqual([],);
        await lock[Symbol.asyncDispose]();
        /**
         Time older than the sweep interval, so the next list starts a sweep.
         */
        const past = new Date(Date.now() - (2 * GCLOUD_GONE_RUN_SWEEP_INTERVAL_MS),);
        await utimes(
          sweepStampPath(sandbox,),
          past,
          past,
        );
        const secondBefore = (await gcloudCalls({ state: prepared.state, },))
          .filter(isInstancesList,)
          .length;
        const second = await runList({
          prepared,
          sandbox,
        },);
        expect(second.exitCode,).toBe(0,);
        await until({
          holds: async function longMachineGone(): Promise<boolean> {
            return !(await machineNames(prepared,)).includes(longMachine,);
          },
          what: 'the unlocked long-labeled machine to go',
        },);
        await waitSweepDone({
          before: secondBefore,
          prepared,
          sandbox,
        },);
      },
    },),
    it({
      name: 'leaves a machine that carries another host mark',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await plantHostMark(sandbox,);
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers(),
            instances: [runMachine({
              hostMark: OTHER_HOST_MARK,
              name: `mvm-${OTHER_HOST_MACHINE}`,
              runName: OTHER_HOST_RUN,
            },),],
          },
        },);
        const before = (await gcloudCalls({ state: prepared.state, },))
          .filter(isInstancesList,)
          .length;
        const result = await runList({
          prepared,
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        await waitSweepDone({
          before,
          prepared,
          sandbox,
        },);
        expect(await machineNames(prepared,),).toContain(`mvm-${OTHER_HOST_MACHINE}`,);
        expect(await sweepMessages(sandbox,),).toEqual([],);
      },
    },),
    it({
      name: 'leaves a machine a person made with mvm create',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await plantHostMark(sandbox,);
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers(),
            instances: [createdMachine(`mvm-${CREATED_MACHINE}`,),],
          },
        },);
        const before = (await gcloudCalls({ state: prepared.state, },))
          .filter(isInstancesList,)
          .length;
        const result = await runList({
          prepared,
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        await waitSweepDone({
          before,
          prepared,
          sandbox,
        },);
        expect(await machineNames(prepared,),).toContain(`mvm-${CREATED_MACHINE}`,);
        expect(await sweepMessages(sandbox,),).toEqual([],);
      },
    },),
    it({
      name: 'changes nothing and leaves one line when the sweep listing fails',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await plantHostMark(sandbox,);
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers(),
            instances: [runMachine({
              name: `mvm-${DEAD_MACHINE}`,
              runName: DEAD_RUN,
            },),],
            listFails: 'the instances list refused',
          },
        },);
        const first = await runCli({
          args: ['list',],
          backendWords: ['--backend', 'gcloud',],
          cwd: prepared.work,
          env: prepared.env,
          sandbox,
        },);
        expect(first.exitCode,).not.toBe(0,);
        await until({
          holds: async function lineLeft(): Promise<boolean> {
            return (await sweepMessages(sandbox,)).length > 0;
          },
          what: 'the failed sweep line for the next command',
        },);
        expect(await machineNames(prepared,),).toContain(`mvm-${DEAD_MACHINE}`,);
        const second = await runCli({
          args: ['sizes',],
          backendWords: ['--backend', 'gcloud',],
          cwd: prepared.work,
          env: prepared.env,
          sandbox,
        },);
        expect(second.exitCode,).toBe(0,);
        const lines = second.stderr.split('\n',)
          .filter(function namesFailure(line,) {
            return line.includes('could not read the Google Cloud machine listing to end machines gone run-commits left',);
          },);
        expect(lines,).toHaveLength(1,);
        expect(await machineNames(prepared,),).toContain(`mvm-${DEAD_MACHINE}`,);
      },
    },),
    it({
      name: 'ends no machine whose lock owner stands in another process namespace',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await plantHostMark(sandbox,);
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers(),
            instances: [runMachine({
              name: `mvm-${FOREIGN_NAMESPACE_MACHINE}`,
              runName: FOREIGN_NAMESPACE_RUN,
            },),],
          },
        },);
        await plantForeignNamespaceLock({
          runName: FOREIGN_NAMESPACE_RUN,
          sandbox,
        },);
        const before = (await gcloudCalls({ state: prepared.state, },))
          .filter(isInstancesList,)
          .length;
        const result = await runList({
          prepared,
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        await waitSweepDone({
          before,
          prepared,
          sandbox,
        },);
        expect(await machineNames(prepared,),).toContain(`mvm-${FOREIGN_NAMESPACE_MACHINE}`,);
        expect(await sweepMessages(sandbox,),).toEqual([],);
      },
    },),
    it({
      name: 'counts a lock whose owner stands in another process namespace as alive',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Folder holding the two lock links.
         */
        const lockDirectory = join(
          sandbox.home,
          'locks',
        );
        await mkdir(
          lockDirectory,
          { recursive: true, },
        );
        await symlink(
          `mvm-run-commit-lock pid=${String(DEAD_PID)} start= token=test@ns=${FOREIGN_NAMESPACE}`,
          join(
            lockDirectory,
            'other-namespace.lock',
          ),
        );
        await symlink(
          `mvm-run-commit-lock pid=${String(DEAD_PID)} start= token=test`,
          join(
            lockDirectory,
            'dead-same-namespace.lock',
          ),
        );
        await symlink(
          `mvm-run-commit-lock pid=${String(DEAD_PID)} start= token=test@ns=${FOREIGN_NAMESPACE}`,
          join(
            lockDirectory,
            'foreign-busy.lock',
          ),
        );
        expect(await isRunCommitLockHeld({
          lockDirectory,
          name: 'other-namespace',
        },),).toBe(true,);
        expect(await isRunCommitLockHeld({
          lockDirectory,
          name: 'dead-same-namespace',
        },),).toBe(false,);
        /**
         Refusal the lock raises for an owner in another namespace.
         */
        let busy: unknown;
        try {
          await acquireRunCommitLock({
            lockDirectory,
            name: 'foreign-busy',
          },);
        }
        catch (error: unknown) {
          busy = error;
        }
        expect(busy,).toBeInstanceOf(RunCommitMachineBusyError,);
      },
    },),
    it({
      name: 'lets the next run take over a lock from another process namespace after one day, and no sweep before or after',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Folder holding the lock link.
         */
        const lockDirectory = join(
          sandbox.home,
          'locks',
        );
        await mkdir(
          lockDirectory,
          { recursive: true, },
        );
        /**
         Link a killed sandbox left behind.
         */
        const path = join(
          lockDirectory,
          'foreign-left.lock',
        );
        await symlink(
          `mvm-run-commit-lock pid=${String(DEAD_PID)} start= token=test@ns=${FOREIGN_NAMESPACE}`,
          path,
        );
        /**
         A time one minute past the day the lock lasts.
         */
        const overADayAgo = new Date(Date.now() - MS_PER_DAY - MS_PER_MINUTE,);
        await lutimes(
          path,
          overADayAgo,
          overADayAgo,
        );
        expect(await isRunCommitLockHeld({
          lockDirectory,
          name: 'foreign-left',
        },),).toBe(true,);
        await using lock = await acquireRunCommitLock({
          lockDirectory,
          name: 'foreign-left',
        },);
        expect(lock.path,).toBe(path,);
      },
    },),
    it({
      name: 'starts no sweep worker within ten minutes and starts one after them',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await plantHostMark(sandbox,);
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers(),
            instances: [runMachine({
              name: `mvm-${DEAD_MACHINE}`,
              runName: DEAD_RUN,
            },),],
          },
        },);
        const firstBefore = (await gcloudCalls({ state: prepared.state, },))
          .filter(isInstancesList,)
          .length;
        const first = await runList({
          prepared,
          sandbox,
        },);
        expect(first.exitCode,).toBe(0,);
        await until({
          holds: async function machineGone(): Promise<boolean> {
            return !(await machineNames(prepared,)).includes(`mvm-${DEAD_MACHINE}`,);
          },
          what: 'the first sweep to end the first machine',
        },);
        await waitSweepDone({
          before: firstBefore,
          prepared,
          sandbox,
        },);
        await rewriteWorld({
          change: function putAnotherDeadMachine(world,) {
            return {
              ...world,
              instances: [runMachine({
                name: `mvm-${DEAD_MACHINE}`,
                runName: DEAD_RUN,
              },),],
            };
          },
          prepared,
        },);
        /**
         Whether the stamp stands after the first command.
         */
        const stampStands = await exists(sweepStampPath(sandbox,),);
        expect(stampStands,).toBe(true,);
        // The first command leaves the stamp fresh for the whole interval.
        /**
         File the second command records every process start in.
         */
        const startedFile = join(sandbox.home, 'started-processes.txt',);
        const second = await runList({
          env: {
            [STARTED_PROCESS_FILE_ENV]: startedFile,
            NODE_OPTIONS: `--import=${PROCESS_RECORDER}`,
          },
          prepared,
          sandbox,
        },);
        expect(second.exitCode,).toBe(0,);
        expect(
          (await readFile(startedFile, 'utf8',)).split('\n',).filter(function isSweepStart(line,) {
            // The hidden word `startGcloudGoneRunMachineSweep` starts a worker with.
            // Producer: src/background-sweeps-for-a-command.ts.
            return line.includes('--internal-gcloud-gone-run-sweep',);
          },),
        ).toEqual([],);
        expect(await machineNames(prepared,),).toContain(`mvm-${DEAD_MACHINE}`,);
        /**
         Time older than the ten-minute interval.
         */
        const past = new Date(Date.now() - (2 * GCLOUD_GONE_RUN_SWEEP_INTERVAL_MS),);
        await utimes(
          sweepStampPath(sandbox,),
          past,
          past,
        );
        const thirdBefore = (await gcloudCalls({ state: prepared.state, },))
          .filter(isInstancesList,)
          .length;
        const third = await runList({
          prepared,
          sandbox,
        },);
        expect(third.exitCode,).toBe(0,);
        await until({
          holds: async function secondMachineGone(): Promise<boolean> {
            return !(await machineNames(prepared,)).includes(`mvm-${DEAD_MACHINE}`,);
          },
          what: 'the sweep after ten minutes to end the machine',
        },);
        await waitSweepDone({
          before: thirdBefore,
          prepared,
          sandbox,
        },);
      },
    },),
    it({
      name: 'starts no sweep worker for exec',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await plantHostMark(sandbox,);
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers(),
            instances: [runMachine({
              name: `mvm-${DEAD_MACHINE}`,
              runName: DEAD_RUN,
            },),],
          },
        },);
        const result = await runCli({
          args: [
            'exec',
            'dev',
            '--',
            'true',
          ],
          backendWords: ['--backend', 'gcloud',],
          cwd: prepared.work,
          env: prepared.env,
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        /**
         Whether the sweep stamp stands after exec.
         */
        const stampStands = await exists(sweepStampPath(sandbox,),);
        expect(stampStands,).toBe(false,);
        expect(await machineNames(prepared,),).toContain(`mvm-${DEAD_MACHINE}`,);
      },
    },),
  ],
},);

/**
 Controls for a machine a finished `run-commit` asked Google Cloud to delete:
 while Google still lists it as stopping, the next run of the worktree waits
 for it to go instead of removing the kept template disk it boots from, and the
 gone-run sweep leaves it alone.

 Every case runs the built `mvm` against the `gcloud` stand-in, in a disposable
 home. No machine or disk is made at any provider, and no claim about what
 Google Cloud does rests on the stand-in.

 @module
 */

import {
  lstat,
  mkdir,
  readdir,
  symlink,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createSandbox,
  runCli,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import { it, } from '../../fixture.test-limits.ts';
import {
  ENDED_RUN_NAME,
  ENDED_RUN_ZONE,
  disksOf,
  endedRunOffers,
  type EndedRunCase,
  prepareEndedRun,
  startEndedRun,
  until,
} from './fixture.gcloud-ended-run.ts';
import {
  gcloudCalls,
  readGcloudWorld,
  writeGcloudWorld,
} from './fixture.gcloud-world.ts';

//region Constants

/**
 Mark of this case's data folder, which the machines of its runs carry.
 */
const HOST_MARK = '0123456789abcdef';

/**
 Name of the worktree's kept template disk.
 */
const KEPT_DISK = `mvm-${ENDED_RUN_NAME}`;

/**
 Machine of an earlier run this case leaves in the status Google reports while
 it deletes the machine.
 */
const STOPPING_MACHINE = `mvm-${ENDED_RUN_NAME}-e01d`;

/**
 Run name of a machine a finished run left for Google to delete in the sweep
 case.
 */
const SWEEP_RUN = 'wt-finished';

/**
 Machine the sweep case holds in the stopping status.
 */
const SWEEP_MACHINE = `mvm-${SWEEP_RUN}-e01d`;

/**
 Poll interval of the wait for a run's output or the sweep's end, in
 milliseconds.
 */
const POLL_MS = 20;

/**
 Longest the next-run case waits for the run to say it waits for the stopping
 machine or to end, in milliseconds: far longer than listing the machines
 takes, and short enough to fail a run that neither says nor ends.
 */
const WAITING_LINE_WAIT_MS = 30_000;

/**
 Command words that name an instances listing.
 */
const INSTANCES_LIST = [
  'compute',
  'instances',
  'list',
] as const;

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

//endregion Constants

//region Helpers

/**
 Writes the mark of this case's data folder where the run reads it.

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
 Names of the machines the stand-in holds.

 @param prepared - prepared case

 @returns their full names
 */
async function machineNames(prepared: EndedRunCase,): Promise<readonly string[]> {
  return ((await readGcloudWorld({ state: prepared.state, },)).instances ?? [])
    .map(function nameOf(instance,) {
      return instance.name;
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
 Whether the sweep worker lock stands.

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
       How many instances listings ran.
       */
      const listings = (await gcloudCalls({ state: prepared.state, },))
        .filter(isInstancesList,)
        .length;
      return (listings >= (before + 2))
        && (!(await sweepLockStands(sandbox,)));
    },
    what: 'the gone-run sweep to finish',
  },);
}

/**
 Runs one gcloud `list` command in the case.

 @param input - prepared case and sandbox

 @returns the command's result
 */
async function runList({
  prepared,
  sandbox,
}: {
  readonly prepared: EndedRunCase;
  readonly sandbox: Sandbox;
}) {
  return await runCli({
    args: ['list',],
    backendWords: ['--backend', 'gcloud',],
    cwd: prepared.work,
    env: prepared.env,
    sandbox,
  },);
}

//endregion Helpers

await describe({
  name: 'a run-commit leaves a machine Google is still deleting to Google',
  concurrency: 1,
  children: [
    it({
      name: 'the next run waits for it to go instead of removing the kept template disk it boots from',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await plantHostMark(sandbox,);
        /**
         Prepared case whose world holds the kept template disk and a machine
         Google is still deleting on its way out.
         */
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers(),
            disks: [{
              labels: { 'mvm-run-commit': ENDED_RUN_NAME, 'mvm-template': ENDED_RUN_NAME, mvm: 'true', },
              name: KEPT_DISK,
              zone: ENDED_RUN_ZONE,
            },],
            instances: [{
              disks: [KEPT_DISK,],
              labels: { 'mvm-run-commit': ENDED_RUN_NAME, 'mvm-run-host': HOST_MARK, mvm: 'true', },
              machineType: 'n4-highcpu-4',
              name: STOPPING_MACHINE,
              status: 'STOPPING',
              zone: ENDED_RUN_ZONE,
            },],
          },
        },);
        /**
         The run after the earlier one.
         */
        const run = startEndedRun({
          prepared,
          sandbox,
        },);
        /**
         Whether the run ended before it said it waits.
         */
        const endedNow = { ended: false, };
        void (async function watchEnd() {
          await run.ended;
          endedNow.ended = true;
        })();
        /**
         Sentence the run says while it waits for the stopping machine.
         */
        const waitingLine = `waiting for ${STOPPING_MACHINE}`;
        /**
         When this wait gives up.
         */
        const deadline = Date.now() + WAITING_LINE_WAIT_MS;
        while ((!endedNow.ended)
          && (!run.said.stderr.includes(waitingLine,))
          && (Date.now() < deadline)) {
          // oxlint-disable-next-line no-await-in-loop -- one poll of the run's output per interval
          await delay(POLL_MS,);
        }
        if (run.said.stderr.includes(waitingLine,)) {
          /**
           World as it stands while the run waits.
           */
          const standing = await readGcloudWorld({ state: prepared.state, },);
          await writeGcloudWorld({
            state: prepared.state,
            world: {
              ...standing,
              instances: (standing.instances ?? []).filter(function keepsOthers(instance,) {
                return instance.name !== STOPPING_MACHINE;
              },),
            },
          },);
        }
        /**
         How the run ended.
         */
        const finished = await run.ended;
        expect(finished.code,).toBe(0,);
        expect(run.said.stderr,).toContain(waitingLine,);
        /**
         Commands the stand-in recorded.
         */
        const calls = await gcloudCalls({ state: prepared.state, },);
        expect(calls.some(function deletesTheStoppingMachine(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances')
            && (call[2] === 'delete') && call.includes(STOPPING_MACHINE,);
        },),).toBe(false,);
        expect(calls.some(function bootsFromTheKeptDisk(call,) {
          return call.join(' ',)
            .startsWith('compute instances create',)
            && call.join(' ',)
              .includes(`--disk=name=${KEPT_DISK},`,);
        },),).toBe(true,);
        expect(await disksOf(prepared.state,),).toEqual([`${KEPT_DISK} ${ENDED_RUN_ZONE}`,],);
      },
    },),
    it({
      name: 'the gone-run sweep leaves the stopping machine standing',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await plantHostMark(sandbox,);
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers(),
            instances: [{
              labels: { 'mvm-run-commit': SWEEP_RUN, 'mvm-run-host': HOST_MARK, mvm: 'true', },
              machineType: 'n4-highcpu-4',
              name: SWEEP_MACHINE,
              status: 'STOPPING',
              zone: ENDED_RUN_ZONE,
            },],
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
        expect(await machineNames(prepared,),).toContain(SWEEP_MACHINE,);
        expect(await sweepMessages(sandbox,),).toEqual([],);
        expect((await gcloudCalls({ state: prepared.state, },)).some(function deletesIt(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances')
            && (call[2] === 'delete') && call.includes(SWEEP_MACHINE,);
        },),).toBe(false,);
      },
    },),
  ],
},);

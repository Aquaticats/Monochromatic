/**
 The detached worker that ends Google Cloud machines a killed `run-commit`
 left on any worktree of this data folder, whose run name no living process
 holds, and leaves one line for the next gcloud command to print on standard
 error.

 The sweep runs beside a command's own setup and never fails that command: a
 listing failure leaves one line and changes no machine.

 @module
 */

import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  scriptOfTheMvmCommand,
  startDetachedProcess,
  writeBackgroundMessage,
} from '../background-process.ts';
import {
  providerRecordsDir,
} from '../provider-records.ts';
import {
  INTERNAL_GCLOUD_GONE_RUN_SWEEP_FLAG,
} from '../../background-sweeps-for-a-command.ts';
import {
  RUN_SWEEP_LOCK_DIRECTORY_NAME,
  RUN_SWEEP_MESSAGE_DIRECTORY_NAME,
} from '../run-owned-machines.ts';
import {
  acquireRunCommitLock,
  RunCommitMachineBusyError,
} from '../run-commit/run-commit-lock.ts';
import { gcloudGoneRunSweepIsDue, } from './gone-run-machine-sweep-when.ts';
import { isRecord, } from './record-fields.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Key under which the worker leaves its lines, printed by the next gcloud
 command through the run sweep's pending lines.
 */
const GCLOUD_SWEEP_MESSAGE_KEY = 'gcloud';

/**
 Folder under the provider-record folder holding the run sweep's pending lines.
 */
const MESSAGE_DIRECTORY_NAME = RUN_SWEEP_MESSAGE_DIRECTORY_NAME;

/**
 Lock name that keeps one gone-run sweep worker running at a time.
 */
const GCLOUD_GONE_RUN_SWEEP_LOCK = 'sweep-gcloud-gone-run';

//endregion Constants

//region Pending lines

/**
 Folder holding lines the sweep leaves for the next gcloud command.

 @returns folder path
 */
function sweepMessagesDir(): string {
  return join(
    providerRecordsDir(),
    MESSAGE_DIRECTORY_NAME,
  );
}

//endregion Pending lines

//region Starting and worker

/**
 Starts one detached sweep of abandoned run-commit machines beside the
 caller's work when the ten-minute stamp allows it, returning without waiting
 for the worker and swallowing a refusal to start. A command inside the
 ten-minute window starts no process.

 @param hostMark - mark of this data folder, or omitted to read it in the worker

 @param zones - zones searched, or omitted to resolve them in the worker

 @example
 ```ts
 await startGcloudGoneRunMachineSweep({ hostMark, zones });
 ```
 */
export async function startGcloudGoneRunMachineSweep({
  hostMark,
  zones,
}: {
  readonly hostMark?: string;
  readonly zones?: readonly string[];
} = {},): Promise<void> {
  /**
   Script of the mvm command, which the detached worker runs again.
   */
  const entry = await scriptOfTheMvmCommand();
  if (entry === '')
    return;
  if (!(await gcloudGoneRunSweepIsDue()))
    return;
  startDetachedProcess({
    args: [
      entry,
      INTERNAL_GCLOUD_GONE_RUN_SWEEP_FLAG,
      JSON.stringify({
        ...(hostMark === undefined ? {} : { hostMark, }),
        ...(zones === undefined ? {} : { zones, }),
      },),
    ],
    executable: process.execPath,
  },);
}

/**
 Runs one disappeared-run machine sweep in this detached process: reads the
 project, zones and host mark when the task omitted them, ends each eligible
 machine, and leaves one line per machine or one line for a failure.

 @param taskJson - JSON naming the host mark and zones when the caller knew them

 @example
 ```ts
 await runGcloudGoneRunMachineSweepWorker({ taskJson: '{}' });
 ```
 */
export async function runGcloudGoneRunMachineSweepWorker({
  taskJson,
}: {
  readonly taskJson: string;
},): Promise<void> {
  /**
   Parsed task, or an empty object when it names none.
   */
  const parsed: unknown = taskJson.trim() === '' ? {} : JSON.parse(taskJson,);
  if (!isRecord(parsed,))
    throw new Error('the gone-run machine sweep task is not an object',);
  /**
   Host mark the task names, or the one read below.
   */
  const namedHostMark = (typeof parsed.hostMark) === 'string'
    ? parsed.hostMark
    : undefined;
  /**
   Zones the task names, or the ones resolved below.
   */
  const namedZones = Array.isArray(parsed.zones,)
    ? parsed.zones
      .filter(function isText(word,): word is string {
        return (typeof word) === 'string';
      },)
    : undefined;
  /**
   Logger scoped to this sweep worker.
   */
  const rl = tagged({
    tag: runGcloudGoneRunMachineSweepWorker.name,
    l,
  },);
  /**
   Sweep work, loaded only inside the detached worker and never by a command that only starts it.
   */
  const [{ removeAbandonedRunMachines, }, { runCommitHostMark, }, { resolveGcloudProject, }, { resolveGcloudZones, },] = await Promise.all([
    import('./run-commit-gone-run-machines.ts'),
    import('./run-commit-disk-owner.ts'),
    import('./runner.ts'),
    import('./zones.ts'),
  ],);
  try {
    /**
     Whether another gone-run sweep worker holds the lock now.
     */
    const held = await (async function heldLock(): Promise<{
      readonly lock: Awaited<ReturnType<typeof acquireRunCommitLock>>;
    } | { readonly lock?: undefined; }> {
      try {
        return {
          lock: await acquireRunCommitLock({
            lockDirectory: join(
              providerRecordsDir(),
              RUN_SWEEP_LOCK_DIRECTORY_NAME,
            ),
            name: GCLOUD_GONE_RUN_SWEEP_LOCK,
          },),
        };
      }
      catch (error: unknown) {
        if (error instanceof RunCommitMachineBusyError)
          return {};
        throw error;
      }
    })();
    if (held.lock === undefined)
      return;
    /**
     Held worker lock, disposed when the sweep finishes.
     */
    await using _held = held.lock;
    /**
     Project the commands run in.
     */
    const project = await resolveGcloudProject();
    /**
     Zones searched, from the task when named or resolved now.
     */
    const zones = namedZones ?? await resolveGcloudZones({ project, },);
    /**
     Mark of this data folder, from the task when named or read now.
     */
    const hostMark = namedHostMark ?? await runCommitHostMark();
    await removeAbandonedRunMachines({
      hostMark,
      async onLine(line,) {
        await writeBackgroundMessage({
          dir: sweepMessagesDir(),
          key: GCLOUD_SWEEP_MESSAGE_KEY,
          text: line,
        },);
      },
      project,
      rl,
      zones,
    },);
  }
  catch (error: unknown) {
    // A sweep that cannot read its listing says so once and changes nothing.
    try {
      await writeBackgroundMessage({
        dir: sweepMessagesDir(),
        key: GCLOUD_SWEEP_MESSAGE_KEY,
        text: `could not read the Google Cloud machine listing to end machines gone run-commits left: ${caughtValueText(error,)}`,
      },);
    }
    catch (writeError: unknown) {
      // A line that cannot be written never fails the command that started this worker.
      rl.debug(`could not leave the gone-run sweep line: ${caughtValueText(writeError,)}`,);
    }
  }
}

//endregion Starting and worker

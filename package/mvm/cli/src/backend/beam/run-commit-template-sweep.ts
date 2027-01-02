/**
 Removing the kept Beam `run-commit` worktree templates older than 24 hours in
 the background of the next `run-commit`, every expired one and eight at once,
 so a run never waits for them; a removal that fails is logged with its reason
 and stops no other removal, and never fails the person's own command.

 A template is this program's kept `run-commit` template when its description
 begins with `mvm worktree ` and its name carries no dev-tools prefix; a
 template a machine boots from, or whose local lock a live run holds, stays.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  scriptOfTheMvmCommand,
  startDetachedProcess,
} from '../background-process.ts';
import { VM_PREFIX, } from '../../config.ts';
import {
  STORED_IMAGE_LIFETIME_MS,
} from '../stored-cloud-images/index.ts';
import {
  acquireRunCommitLock,
  isRunCommitLockHeld,
} from '../run-commit/run-commit-lock.ts';
import { listBeamMachines, } from './machine-presence.ts';
import {
  isBeamDevToolsTemplateName,
  type BeamTemplateRecord,
} from './stored-image-names.ts';
import {
  listBeamTemplateRecords,
  removeBeamTemplateRecord,
} from './stored-image-store.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Description prefix every kept Beam `run-commit` template carries, before its
 worktree words.
 */
export const BEAM_RUN_COMMIT_TEMPLATE_DESCRIPTION_PREFIX = 'mvm worktree ';

/**
 Hidden command-line word that runs the detached template sweep worker in its
 own process.
 */
export const INTERNAL_BEAM_RUN_COMMIT_TEMPLATE_SWEEP_FLAG = '--internal-beam-run-commit-template-sweep';

/**
 Sweeps this process already started beside a run-commit, by their lock name: one is enough.
 */
const startedSweeps = new Set<string>();

/**
 Removals the worker runs at once: with each Beam CLI call measured at 1.6 s,
 eight at once clears a backlog without crowding the account's other Beam
 calls.
 */
const REMOVALS_AT_ONCE = 8;

/**
 Lock name that keeps two sweep workers of one data folder from removing at
 once; longer than any Beam template name can be.
 */
const SWEEP_LOCK_NAME = 'sweep-beam-run-commit-templates';

//endregion Constants

//region Selection

/**
 Whether one listed template is a kept `run-commit` worktree template this
 program made: no dev-tools name and a description beginning
 `mvm worktree ` with worktree words after it.

 @param record - template record from a listing

 @returns whether this program's `run-commit` made the template

 @example
 ```ts
 isRunCommitWorktreeTemplateRecord({ createdAtMs: 0, description: 'mvm worktree x', name: 'x' }); // true
 ```
 */
function isRunCommitWorktreeTemplateRecord(record: BeamTemplateRecord,): boolean {
  if (isBeamDevToolsTemplateName(record.name,))
    return false;
  if (!record.description
    .startsWith(BEAM_RUN_COMMIT_TEMPLATE_DESCRIPTION_PREFIX,))
    return false;
  /**
   Worktree words after the description prefix.
   */
  const worktree = record.description
    .slice(BEAM_RUN_COMMIT_TEMPLATE_DESCRIPTION_PREFIX.length,);
  return (worktree !== '') && (!worktree.includes('\n',));
}

/**
 Whether one kept `run-commit` template is 24 hours old or older at one time.

 @param record - template record from a listing

 @param nowMs - current time in milliseconds since the Unix epoch

 @returns whether the record is this program's worktree template and expired

 @example
 ```ts
 isExpiredRunCommitTemplateRecord({ nowMs: Date.now(), record }); // false while it is under a day old
 ```
 */
export function isExpiredRunCommitTemplateRecord({
  nowMs,
  record,
}: {
  readonly nowMs: number;
  readonly record: BeamTemplateRecord;
},): boolean {
  if (!isRunCommitWorktreeTemplateRecord(record,))
    return false;
  if (!Number.isFinite(record.createdAtMs,))
    return false;
  return (nowMs - record.createdAtMs) >= STORED_IMAGE_LIFETIME_MS;
}

/**
 Template names a machine of one listing still boots from, both as written and
 without mvm's prefix.

 @param machines - every mvm-owned Beam machine the listing named

 @returns names whose template must stay

 @example
 ```ts
 const used = templateNamesInUse([{ fullName: 'mvm-a', templateName: 'wt-a' }]);
 ```
 */
function templateNamesInUse(machines: readonly {
  readonly templateName?: string;
}[],): ReadonlySet<string> {
  /**
   Template names machines use, as written and without the prefix.
   */
  const used = new Set<string>();
  for (const machine of machines) {
    /**
     Template name the machine boots from.
     */
    const name = machine.templateName;
    if (name === undefined)
      continue;
    used.add(name,);
    if (name.startsWith(VM_PREFIX,))
      used.add(name.slice(VM_PREFIX.length,),);
  }
  return used;
}

//endregion Selection

//region Sweeping

/**
 Removes every expired kept `run-commit` template this program made, eight at
 once, skipping any machine uses or live local run locks. A failed removal is
 logged with its reason and template name; the rest still go.

 @param nowMs - current time in milliseconds since the Unix epoch

 @example
 ```ts
 await sweepExpiredRunCommitTemplates({ nowMs: Date.now() });
 ```
 */
async function sweepExpiredRunCommitTemplates({
  nowMs,
}: {
  readonly nowMs: number;
},): Promise<void> {
  /**
   Every template record and every mvm machine Beam lists now, read together.
   */
  const [records, machines,] = await Promise.all([
    listBeamTemplateRecords(),
    listBeamMachines(),
  ],);
  /**
   Template names a machine uses, which stay.
   */
  const used = templateNamesInUse(machines,);
  /**
   Expired own templates no machine uses, oldest first.
   */
  const expired = records
    .filter(function expiredOwn(record,) {
      return isExpiredRunCommitTemplateRecord({
        nowMs,
        record,
      },)
        && (!used.has(record.name,))
        && (!used.has(`${VM_PREFIX}${record.name}`,));
    },)
    .toSorted(function oldestFirst(
      left,
      right,
    ) {
      return left.createdAtMs - right.createdAtMs;
    },);
  /**
   Templates chosen for removal, skipping locks.
   */
  const chosen: BeamTemplateRecord[] = [];
  for (const record of expired) {
    // oxlint-disable-next-line no-await-in-loop -- one local lock check before the next template is chosen
    if (await isRunCommitLockHeld({ name: record.name, },))
      continue;
    chosen.push(record,);
  }
  for (let index = 0; index < chosen.length; index += REMOVALS_AT_ONCE) {
    /**
     Templates removed side by side in this turn.
     */
    const batch = chosen.slice(
      index,
      index + REMOVALS_AT_ONCE,
    );
    // oxlint-disable-next-line no-await-in-loop -- one batch of removals before the next batch
    await Promise.all(batch.map(async function remove(record,) {
      /**
       Logger scoped to this removal.
       */
      const rl = tagged({
        tag: remove.name,
        l,
      },);
      try {
        await removeBeamTemplateRecord({ name: record.name, },);
      }
      catch (error: unknown) {
        rl.info(`could not remove the expired run-commit template ${record.name}: ${caughtValueText(error,)}`,);
      }
    },),);
  }
}

/**
 Runs the detached sweep worker: takes the sweep lock, removes expired kept
 `run-commit` templates, and logs every failure it catches so no command line
 fails because of it.

 @example
 ```ts
 await runBeamRunCommitTemplateSweepWorker();
 ```
 */
export async function runBeamRunCommitTemplateSweepWorker(): Promise<void> {
  /**
   Logger scoped to this worker.
   */
  const rl = tagged({
    tag: runBeamRunCommitTemplateSweepWorker.name,
    l,
  },);
  try {
    /**
     Sweep lock held for this worker's life.
     */
    await using _lock = await acquireRunCommitLock({ name: SWEEP_LOCK_NAME, },);
    await sweepExpiredRunCommitTemplates({ nowMs: Date.now(), },);
  }
  catch (error: unknown) {
    rl.info(`could not sweep the expired run-commit templates: ${caughtValueText(error,)}`,);
  }
  // The command line exits this worker as soon as it returns, before a batched log flush.
  await rl.flush();
}

/**
 Starts one detached sweep beside the next `run-commit` at Beam, at most once
 per process, never waiting for it and never failing the run if it cannot
 start.

 @example
 ```ts
 await startBeamRunCommitTemplateSweep();
 ```
 */
export async function startBeamRunCommitTemplateSweep(): Promise<void> {
  if (startedSweeps.has(SWEEP_LOCK_NAME,))
    return;
  startedSweeps.add(SWEEP_LOCK_NAME,);
  try {
    /**
     Script of the mvm command, which the detached worker runs again.
     */
    const entry = await scriptOfTheMvmCommand();
    if (entry === '')
      return;
    startDetachedProcess({
      args: [
        entry,
        INTERNAL_BEAM_RUN_COMMIT_TEMPLATE_SWEEP_FLAG,
      ],
      executable: process.execPath,
    },);
  }
  catch (error: unknown) {
    /**
     Logger scoped to this start.
     */
    const rl = tagged({
      tag: startBeamRunCommitTemplateSweep.name,
      l,
    },);
    rl.info(`could not start the expired run-commit template sweep: ${caughtValueText(error,)}`,);
  }
}

//endregion Sweeping

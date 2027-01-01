/**
 The record a run writes for a machine it makes for itself, and the sweep a later
 command for that provider runs: a record names the provider, full machine name,
 owner process with its start time, and creation date, and is written before the
 machine is made and removed only after the provider confirmed its end. A later
 command of the same provider ends a machine whose recorded owner has ended and
 removes the record; an unrecorded or person-made machine is never touched.

 @module
 */

import { randomUUID, } from 'node:crypto';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../config.ts';
import type {
  Backend,
  BackendKind,
  CreatedMachine,
} from './types.ts';
import {
  printBackgroundMessages,
  scriptOfTheMvmCommand,
  startDetachedProcess,
  writeBackgroundMessage,
} from './background-process.ts';
import { createTimeLimitMsOf, } from './create-timeout.ts';
import {
  acquireRunCommitLock,
  RunCommitMachineBusyError,
} from './run-commit/run-commit-lock.ts';
import { isoWithOffset, } from './iso-with-offset.ts';
import {
  createProviderRecordStore,
  isChainPlaceName,
  NO_PROVIDER_RECORD,
  type ProviderRecord,
  type ProviderRecordStore,
  type RecordProviderName,
} from './provider-records.ts';
import {
  providerRecordOf,
  readyProviderRecordOf,
} from './provider-record-construction.ts';
import type { RunCommitPort, } from './run-commit/port.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 Writes one line to standard error, never to standard output a caller may read.

 @param text - text to write
 */
function writeToStderr(text: string,): void {
  process.stderr
    .write(text,);
}

//region The run-owned record

/**
 Writes the record of one machine a run makes before asking a provider to make
 it, marks it ready once the provider answers, removes it after a confirmed
 destroy, and removes it again when a create refuses before making anything.

 @param provider - concrete provider that makes the machine

 @param port - run-commit port of that provider

 @param records - record store, defaulting to this account's folder

 @returns the wrapped port

 @example
 ```ts
 const port = ownedRunRecordPort({ port: beamRunCommitPort, provider: 'beam' });
 ```
 */
export function ownedRunRecordPort({
  port,
  provider,
  records = createProviderRecordStore(),
}: {
  readonly port: RunCommitPort;
  readonly provider: RecordProviderName;
  readonly records?: ProviderRecordStore;
},): RunCommitPort {
  return {
    ...port,
    async createMachine(request,): Promise<CreatedMachine> {
      /**
       Record of this run's machine, written before the provider is asked.
       */
      const creating = providerRecordOf({
        attempt: randomUUID(),
        ...(request.commandUser === undefined ? {} : { commandUser: request.commandUser, }),
        createdAt: isoWithOffset(new Date(),),
        identity: await records.identity(),
        name: request.name,
        owner: 'run',
        provider,
        providerName: port.fullNameOf(request.name,),
        ...(request.rental === undefined ? {} : { rental: request.rental, }),
        state: 'creating',
        ...((request.worktree === undefined) ? {} : { worktree: request.worktree, }),
      },);
      await records.writeCreating(creating,);
      // A failed create may have left a machine behind, so the record stays for
      // the sweep of a later command this provider.
      /**
       What the provider create answered.
       */
      const created = await port.createMachine(request,);
      /**
       The record marked ready with the provider's own name when it gave one.
       */
      const ready = readyProviderRecordOf({
        creating,
        ...(created.providerName === undefined ? {} : { providerName: created.providerName, }),
        ...(created.project === undefined ? {} : { project: created.project, }),
        ...((created.rental ?? request.rental) === undefined ? {} : { rental: created.rental ?? request.rental, }),
        ...(created.zone === undefined ? {} : { zone: created.zone, }),
      },);
      await records.writeReplacing(ready,);
      return created;
    },
    async destroyMachine(input,): Promise<void> {
      await port.destroyMachine(input,);
      await records.remove(input.name,);
    },
  };
}

//endregion The run-owned record

//region The sweep

/**
 Hidden command-line word that runs the sweep worker in its own process.
 */
export const INTERNAL_RUN_OWNED_SWEEP_FLAG = '--internal-run-owned-machine-sweep';

/**
 Folder under the provider-record folder holding the per-provider worker locks.
 */
export const RUN_SWEEP_LOCK_DIRECTORY_NAME = 'run-sweep-locks';

/**
 Folder under the provider-record folder holding lines for the next command.
 */
export const RUN_SWEEP_MESSAGE_DIRECTORY_NAME = 'run-sweep-messages';

/**
 Lock name that keeps one sweep worker per provider.

 @param kind - backend kind the worker sweeps

 @returns lock name

 @example
 ```ts
 const lock = runSweepLockName('beam');
 ```
 */
export function runSweepLockName(kind: BackendKind,): string {
  return `sweep-${kind}`;
}

/**
 Records that name a run-owned machine of one provider on this computer.

 @param computer - mark of this computer

 @param kind - backend kind the command named

 @param records - record store

 @returns matching records
 */
async function runOwnedRecordsHere({
  computer,
  kind,
  records,
}: {
  readonly computer: string;
  readonly kind: BackendKind;
  readonly records: ProviderRecordStore;
},): Promise<readonly ProviderRecord[]> {
  return (await records.list()).filter(function isRelevant(record,) {
    if ((record.owner !== 'run') || ((record.computer ?? '') !== computer))
      return false;
    if (kind === 'auto')
      return isChainPlaceName(record.provider,);
    return record.provider === kind;
  },);
}

/**
 Starts one detached sweep worker when a record on this computer has an ended
 owner, and prints the lines earlier workers left for this provider. No provider
 is asked here.

 @param kind - backend kind the command named

 @param records - record store, defaulting to this account's folder

 @example
 ```ts
 await sweepEndedRunMachines({ kind: 'beam' });
 ```
 */
export async function sweepEndedRunMachines({
  kind,
  records = createProviderRecordStore(),
}: {
  readonly kind: BackendKind;
  readonly records?: ProviderRecordStore;
},): Promise<void> {
  /**
   Logger scoped to this sweep.
   */
  const rl = tagged({
    tag: sweepEndedRunMachines.name,
    l,
  },);
  /**
   Folder lines for later commands live in.
   */
  const messagesDir = join(
    records.dir,
    RUN_SWEEP_MESSAGE_DIRECTORY_NAME,
  );
  try {
    await printBackgroundMessages({
      dir: messagesDir,
      key: kind,
      write: writeToStderr,
    },);
  }
  catch (error: unknown) {
    rl.info(`could not print earlier sweep lines: ${caughtValueText(error,)}`,);
  }
  /**
   Mark of this computer, so a record copied from another computer is skipped.
   */
  const identity = await records.identity();
  /**
   Records written on this computer and not another.
   */
  const onThisComputer = await runOwnedRecordsHere({
    computer: identity.computer ?? '',
    kind,
    records,
  },);
  if (onThisComputer.length === 0) return;
  /**
   Whether any record has an owner that is no longer alive.
   */
  const state = { hasEndedOwner: false, };
  for (const record of onThisComputer) {
    // oxlint-disable-next-line no-await-in-loop -- check owners before any provider is asked
    if (await records.ownerIsAlive(record,))
      continue;
    state.hasEndedOwner = true;
    break;
  }
  if (!state.hasEndedOwner) return;
  /**
   Folder holding per-provider worker locks.
   */
  const lockDirectory = join(
    records.dir,
    RUN_SWEEP_LOCK_DIRECTORY_NAME,
  );
  /**
   Whether another sweep worker of this provider holds its lock now.
   */
  const running = await (async function sweepWorkerRunning(): Promise<boolean> {
    try {
      /**
       A lock acquired only to ask whether another worker is alive.
       */
      const probe = await acquireRunCommitLock({
        lockDirectory,
        name: runSweepLockName(kind,),
      },);
      await probe[Symbol.asyncDispose]();
      return false;
    }
    catch (error: unknown) {
      if (error instanceof RunCommitMachineBusyError)
        return true;
      throw error;
    }
  })();
  if (running) return;
  /**
   Script of the mvm command, which the detached worker runs again.
   */
  const entry = await scriptOfTheMvmCommand();
  if (entry === '')
    return;
  startDetachedProcess({
    args: [
      entry,
      INTERNAL_RUN_OWNED_SWEEP_FLAG,
      kind,
    ],
    executable: process.execPath,
  },);
}

/**
 Ends every machine of this provider whose run-owned record names an owner
 process that has ended, removes its record, and leaves a line for the next
 command on standard error. A record whose owner still runs, a record that is
 not run-owned, a machine with no record, a record in `creating` whose create
 bound has not passed, and a listing failure keep the machine and its record
 for the next look.

 @param backend - backend of the command that sweeps

 @param kind - backend kind the command named

 @param records - record store, defaulting to this account's folder

 @param nowMs - current time in milliseconds since the Unix epoch

 @example
 ```ts
 await workOnEndedRunMachines({ backend: beamBackend, kind: 'beam' });
 ```
 */
export async function workOnEndedRunMachines({
  backend,
  kind,
  nowMs = Date.now(),
  records = createProviderRecordStore(),
}: {
  readonly backend: Backend;
  readonly kind: BackendKind;
  readonly nowMs?: number;
  readonly records?: ProviderRecordStore;
},): Promise<void> {
  /**
   Logger scoped to this worker.
   */
  const rl = tagged({
    tag: workOnEndedRunMachines.name,
    l,
  },);
  /**
   Folder lines for later commands live in.
   */
  const messagesDir = join(
    records.dir,
    RUN_SWEEP_MESSAGE_DIRECTORY_NAME,
  );
  /**
   Mark of this computer, so a record copied from another computer is skipped.
   */
  const identity = await records.identity();
  /**
   Records that name a run-owned machine of this provider on this computer.
   */
  const onThisComputer = await runOwnedRecordsHere({
    computer: identity.computer ?? '',
    kind,
    records,
  },);
  if (onThisComputer.length === 0) return;
  /**
   Whether any record has an owner that is no longer alive.
   */
  const state = { hasEndedOwner: false, };
  for (const record of onThisComputer) {
    // oxlint-disable-next-line no-await-in-loop -- check owners before any provider is asked
    if (await records.ownerIsAlive(record,))
      continue;
    state.hasEndedOwner = true;
    break;
  }
  if (!state.hasEndedOwner)
    return;
  /**
   Machines the provider lists now, or the failure to read its listing.
   */
  const listing = await (async function listOrFailure(): Promise<
    | {
      readonly ok: true;
      readonly machines: Awaited<ReturnType<Backend['list']>>;
    }
      | {
        readonly ok: false;
        readonly error: unknown;
      }
    > {
    try {
      return {
        machines: await backend.list(),
        ok: true,
      };
    }
    catch (error: unknown) {
      return {
        error,
        ok: false,
      };
    }
  })();
  if (!listing.ok) {
    /**
     Line telling a later command the listing failed and the records stayed.
     */
    const text = `could not read the ${kind} listing to find machines a run left: ${caughtValueText(listing.error,)}; their records are kept for the next command`;
    rl.info(text,);
    try {
      await writeBackgroundMessage({
        dir: messagesDir,
        key: kind,
        text,
      },);
    }
    catch (writeError: unknown) {
      rl.info(`could not leave the sweep line for the next command: ${caughtValueText(writeError,)}`,);
    }
    return;
  }
  for (const record of onThisComputer) {
    // oxlint-disable-next-line no-await-in-loop -- one machine at a time, each confirmed gone
    if (await records.ownerIsAlive(record,))
      continue;
    /**
     Whether a row of the provider's listing still names the machine.
     */
    const stands = listing.machines
      .some(function sameName(machine,) {
        return machine.name === record.name;
      },);
    /**
     The record as it stands now, which a new run may have replaced meanwhile.
     */
    // oxlint-disable-next-line no-await-in-loop -- read the current record before acting on the old one
    const current = await records.read(record.name,);
    if ((current === NO_PROVIDER_RECORD)
      || (current.attempt !== record.attempt)
      || (current.state !== record.state)
      || (current.owner !== 'run'))
      continue;
    if (!stands) {
      if (current.provider === 'libvirt') {
        /**
         Libvirt module removing gone machines' stale backing links, loaded only
         for a libvirt record so other commands load no libvirt code.
         */
        // oxlint-disable-next-line no-await-in-loop -- load the remover once, then remove one machine's links at a time
        const { removeLocalRunCommitBackingLinksOfGoneMachine, } = await import('./libvirt/run-commit-template-use.ts');
        // oxlint-disable-next-line no-await-in-loop -- one machine's stale backing links at a time
        await removeLocalRunCommitBackingLinksOfGoneMachine({ machineName: current.name, },);
      }
      if (current.state === 'creating') {
        /**
         When the record's create began, in milliseconds since the Unix epoch.
         */
        const createdMs = Date.parse(current.createdAt,);
        /**
         Longest the provider's create may still be making the machine.
         */
        // oxlint-disable-next-line no-await-in-loop -- one stale record at a time
        const createLimitMs = await createTimeLimitMsOf(current.provider,);
        if ((!Number.isFinite(createdMs,))
          || ((nowMs - createdMs) < createLimitMs))
          continue;
      }
      // oxlint-disable-next-line no-await-in-loop -- one stale record removal at a time
      await records.remove(record.name,);
      continue;
    }
    try {
      // oxlint-disable-next-line no-await-in-loop -- one machine at a time, each confirmed gone
      await backend.destroy({ word: record.name, },);
      /**
       Line a later command reads on standard error.
       */
      const text = `ended ${record.providerName ?? `${VM_PREFIX}${record.name}`} on the ${record.provider} backend, which a run that ended left behind`;
      rl.info(text,);
      // oxlint-disable-next-line no-await-in-loop -- leave the line before the record goes
      await writeBackgroundMessage({
        dir: messagesDir,
        key: kind,
        text,
      },);
      // oxlint-disable-next-line no-await-in-loop -- remove the record once the destroy confirmed the end
      await records.remove(record.name,);
    }
    catch (error: unknown) {
      /**
       Line telling the next command the destroy failed and the record stayed.
       */
      const text = `could not end ${record.providerName ?? `${VM_PREFIX}${record.name}`} on the ${record.provider} backend: ${caughtValueText(error,)}; its record is kept for the next command`;
      rl.info(text,);
      // oxlint-disable-next-line no-await-in-loop -- leave the failure line for the next command
      await writeBackgroundMessage({
        dir: messagesDir,
        key: kind,
        text,
      },);
    }
  }
}

//endregion The sweep

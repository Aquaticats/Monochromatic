/**
 The record a run writes for a machine it makes for itself, and the sweep a later
 command for that provider runs: a record names the provider, full machine name,
 owner process with its start time, and creation date, and is written before the
 machine is made and removed only after the provider confirmed its end. A later
 command of the same provider ends a machine whose recorded owner has ended,
 says so in one line, and removes the record; a machine without such a record or
 made by a person's create is never touched.

 @module
 */

import { randomUUID, } from 'node:crypto';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../config.ts';
import type {
  Backend,
  BackendKind,
  CreatedMachine,
} from './types.ts';
import { isoWithOffset, } from './local-beam-gcloud/chain-records.ts';
import {
  createProviderRecordStore,
  isProviderName,
  NO_PROVIDER_RECORD,
  PROVIDER_RECORD_VERSION,
  type ProviderRecord,
  type ProviderRecordStore,
  type RecordProviderName,
} from './provider-records.ts';
import type { RunCommitPort, } from './run-commit/port.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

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
       This process's identity, including its start time.
       */
      const identity = await records.identity();
      /**
       Record of this run's machine, written before the provider is asked.
       */
      const creating: ProviderRecord = {
        attempt: randomUUID(),
        ...(identity.computer === undefined ? {} : { computer: identity.computer, }),
        createdAt: isoWithOffset(new Date(),),
        name: request.name,
        owner: 'run',
        pid: identity.pid,
        processStart: identity.processStart,
        provider,
        providerName: port.fullNameOf(request.name,),
        state: 'creating',
        version: PROVIDER_RECORD_VERSION,
      };
      await records.writeCreating(creating,);
      try {
        /**
         What the provider create answered.
         */
        const created = await port.createMachine(request,);
        /**
         The record marked ready with the provider's own name when it gave one.
         */
        const ready: ProviderRecord = {
          ...creating,
          ...(created.providerName === undefined ? {} : { providerName: created.providerName, }),
          ...(created.project === undefined ? {} : { project: created.project, }),
          state: 'ready',
          ...(created.zone === undefined ? {} : { zone: created.zone, }),
        };
        await records.writeReplacing(ready,);
        return created;
      }
      catch (error: unknown) {
        // A failed create may have left a machine behind; the record stays so a
        // later command of this provider ends it. A create that left none is
        // removed by the next command's sweep of stale records.
        throw error;
      }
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
 Ends every machine of this provider whose run-owned record names an owner
 process that has ended, says each one in a line, and removes its record. A
 record whose owner still runs, a record that is not run-owned, a machine with
 no record and a listing failure keep the machine and its record for the next
 command.

 @param backend - backend of the command that sweeps

 @param kind - backend kind the command named

 @param records - record store, defaulting to this account's folder

 @example
 ```ts
 await sweepEndedRunMachines({ backend: beamBackend, kind: 'beam' });
 ```
 */
export async function sweepEndedRunMachines({
  backend,
  kind,
  records = createProviderRecordStore(),
}: {
  readonly backend: Backend;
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
   Records that name a run-owned machine of this command's provider.
   */
  const relevant = (await records.list()).filter(function isRelevant(record,) {
    if (record.owner !== 'run')
      return false;
    if (kind === 'local-beam-gcloud')
      return isProviderName(record.provider,);
    return record.provider === kind;
  },);
  if (relevant.length === 0)
    return;
  /**
   Mark of this computer, so a record copied from another computer is skipped.
   */
  const computer = await records.identity();
  /**
   Records written on this computer and not another.
   */
  const onThisComputer = relevant.filter(function here(record,) {
    return (record.computer ?? '') === (computer.computer ?? '');
  },);
  if (onThisComputer.length === 0)
    return;
  /**
   Machines the provider lists now.
   */
  let machines: Awaited<ReturnType<Backend['list']>>;
  try {
    machines = await backend.list();
  }
  catch (error: unknown) {
    rl.info(
      `could not read the ${kind} listing to find machines a run left: ${caughtValueText(error,)}; their records are kept for the next command`,
    );
    return;
  }
  for (const record of onThisComputer) {
    // oxlint-disable-next-line no-await-in-loop -- one machine at a time, each confirmed gone
    if (await records.ownerIsAlive(record,))
      continue;
    /**
     Whether a row of the provider's listing still names the machine.
     */
    const stands = machines.some(function sameName(machine,) {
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
      // oxlint-disable-next-line no-await-in-loop -- one stale record removal at a time
      await records.remove(record.name,);
      continue;
    }
    try {
      // oxlint-disable-next-line no-await-in-loop -- one machine at a time, each confirmed gone
      await backend.destroy({ word: record.name, },);
      /**
       Full name the provider knows the machine by.
       */
      const fullName = record.providerName ?? `${VM_PREFIX}${record.name}`;
      rl.info(
        `ended ${fullName} on the ${record.provider} backend, which a run that ended left behind`,
      );
      // oxlint-disable-next-line no-await-in-loop -- remove the record once the destroy confirmed the end
      await records.remove(record.name,);
    }
    catch (error: unknown) {
      rl.info(
        `could not end ${record.providerName ?? `${VM_PREFIX}${record.name}`} on the ${record.provider} backend: ${caughtValueText(error,)}; its record is kept for the next command`,
      );
    }
  }
}

//endregion The sweep

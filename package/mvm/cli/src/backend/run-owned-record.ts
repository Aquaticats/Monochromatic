/**
 The record a run writes for a machine it makes for itself: written before the
 provider is asked, marked ready once the provider answers, removed after a
 confirmed destroy, and removed again when a create refuses before making
 anything.

 @module
 */

import { randomUUID, } from 'node:crypto';

import { isoWithOffset, } from './iso-with-offset.ts';
import type { CreatedMachine, } from './types.ts';
import {
  createProviderRecordStore,
  type RecordProviderName,
  type ProviderRecordStore,
} from './provider-records.ts';
import {
  providerRecordOf,
  readyProviderRecordOf,
} from './provider-record-construction.ts';
import type { RunCommitPort, } from './run-commit/port.ts';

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

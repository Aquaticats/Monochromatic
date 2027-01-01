/**
 The `--end-with-process` create option: parse the process number, resolve that
 process's identity from this computer, and wrap a backend so a record naming
 the process stands before the provider is asked and the next command ends the
 machine once the process is gone.

 @module
 */

import { randomUUID, } from 'node:crypto';

import { VM_PREFIX, } from '../config.ts';
import type {
  Backend,
  BackendKind,
} from './types.ts';
import {
  createProviderRecordStore,
  NO_PROVIDER_RECORD,
  type ProviderRecord,
  type ProviderRecordStore,
  type RecordProviderName,
} from './provider-records.ts';
import {
  providerRecordOf,
  readyProviderRecordOf,
  type RecordOwnerIdentity,
} from './provider-record-construction.ts';
import { isoWithOffset, } from './iso-with-offset.ts';

//region Process number

/**
 Reads a whole positive process number, refusing anything else before a machine
 is made.

 @param candidate - number or text the option gave

 @returns the process number

 @throws Error when it is not a whole positive number

 @example
 ```ts
 const pid = wholePositiveProcessNumber('42');
 ```
 */
export function wholePositiveProcessNumber(candidate: number | string,): number {
  /**
   Text form of the candidate, so digits alone decide.
   */
  const text = String(candidate,);
  /**
   Whether every character of the text is an ASCII digit.
   */
  let digits = text.length > 0;
  for (const character of text) {
    if ((character < '0') || (character > '9')) {
      digits = false;
      break;
    }
  }
  if (!digits) {
    throw new Error(
      `--end-with-process needs the number of a running process, a whole positive number, and "${text}" is not one; nothing was created`,
    );
  }
  /**
   Parsed process number.
   */
  const pid = Number(text,);
  if ((!Number.isSafeInteger(pid,)) || (pid <= 0)) {
    throw new Error(
      `--end-with-process needs the number of a running process, a whole positive number, and "${text}" is not one; nothing was created`,
    );
  }
  return pid;
}

/**
 Resolves the process a record names, refusing a process that is not running on
 this computer before a machine is made.

 @param pid - process number the create named

 @param records - record store whose process table answers the check

 @returns owner identity carrying that process's start time and this computer

 @throws Error when the process number is not whole and positive, or no such process exists

 @example
 ```ts
 const identity = await processIdentityOf({ pid: 42, records });
 ```
 */
export async function processIdentityOf({
  pid,
  records,
}: {
  readonly pid: number;
  readonly records: ProviderRecordStore;
},): Promise<RecordOwnerIdentity> {
  /**
   Checked process number.
   */
  const checked = wholePositiveProcessNumber(pid,);
  return await records.identity(checked,);
}

/**
 Reads the create option into the argument a backend takes, refusing an invalid
 process number and refusing the option beside a source machine to clone.

 @param args - create command arguments carrying the option, when given

 @returns the argument to pass, or an empty object when the option was omitted

 @throws Error when the number is not whole and positive, or `--from` was also named

 @example
 ```ts
 const arg = endWithProcessArgOfCreate({ endWithProcess: '42' });
 ```
 */
export function endWithProcessArgOfCreate(args: {
  readonly endWithProcess?: string;
  readonly from?: string;
},): { readonly endWithProcess?: number } {
  if (args.endWithProcess === undefined)
    return {};
  /**
   Checked process number.
   */
  const pid = wholePositiveProcessNumber(args.endWithProcess,);
  if (args.from !== undefined) {
    throw new Error(
      `--end-with-process ends a machine with a process, and --from clones ${args.from} into a machine of its own: drop --end-with-process, or create a fresh machine to end with this process; nothing was created`,
    );
  }
  return { endWithProcess: pid, };
}

//endregion Process number

//region Backends

/**
 Whether the record standing under a machine's name is the one an earlier create
 of the same process left when it failed. The process still lives, so no sweep
 takes that record away, and a second try under the same name goes on from it.

 @param creating - record the new create wants to write

 @param records - record store to look in

 @returns whether the new create may take the standing record's place
 */
async function holdsAFailedCreateOf({
  creating,
  records,
}: {
  readonly creating: ProviderRecord;
  readonly records: ProviderRecordStore;
},): Promise<boolean> {
  /**
   Record under this name, when one stands.
   */
  const standing = await records.read(creating.name,);
  return (standing !== NO_PROVIDER_RECORD)
    && (standing.state === 'creating')
    && (standing.provider === creating.provider)
    && (standing.computer === creating.computer)
    && (standing.pid === creating.pid)
    && (standing.processStart === creating.processStart);
}

/**
 Refuses `--end-with-process` on a backend that keeps no provider record and has
 no sweep, before its create is called.

 @param backend - backend to wrap

 @param kind - backend's name, as a person types it

 @returns the same backend refusing the option

 @example
 ```ts
 const backend = refusingEndWithProcessOnBackend({ backend: windowsSandboxBackend, kind: 'windows-sandbox' });
 ```
 */
export function refusingEndWithProcessOnBackend({
  backend,
  kind,
}: {
  readonly backend: Backend;
  readonly kind: BackendKind;
},): Backend {
  return {
    ...backend,
    create: async function createUnlessEndWithProcess(args,): ReturnType<Backend['create']> {
      if (args.endWithProcess !== undefined) {
        wholePositiveProcessNumber(args.endWithProcess,);
        throw new Error(
          `--end-with-process needs a provider record and a sweep that ends a machine after its process, and the ${kind} backend keeps neither, so nothing was created: drop --end-with-process`,
        );
      }
      return await backend.create(args,);
    },
  };
}

/**
 Removes the provider record of a machine a destroy just ended, when a record of
 that provider stands under the name.

 @param kind - concrete provider that ended the machine

 @param name - machine name without mvm's prefix

 @param records - record store, defaulting to this account's folder

 @example
 ```ts
 await removeProviderRecord({ kind: 'gcloud', name: 'dev-01' });
 ```
 */
export async function removeProviderRecord({
  kind,
  name,
  records = createProviderRecordStore(),
}: {
  readonly kind: RecordProviderName;
  readonly name: string;
  readonly records?: ProviderRecordStore;
},): Promise<void> {
  /**
   Record of the machine the destroy just ended, when one stands.
   */
  const existing = await records.read(name,);
  if ((existing !== NO_PROVIDER_RECORD) && (existing.provider === kind))
    await records.remove(name,);
}

/**
 Wraps one concrete backend so a create naming `--end-with-process` writes its
 record before the backend's first request goes out, marks it ready with the
 provider's answer, and removes it after a confirmed destroy.

 @param backend - backend whose create and destroy are wrapped

 @param kind - concrete provider the backend is

 @param records - record store, defaulting to this account's folder

 @returns the same backend with process-owned records in front

 @example
 ```ts
 const backend = processOwnedBackend({ backend: beamBackend, kind: 'beam' });
 ```
 */
export function processOwnedBackend({
  backend,
  kind,
  records = createProviderRecordStore(),
}: {
  readonly backend: Backend;
  readonly kind: RecordProviderName;
  readonly records?: ProviderRecordStore;
},): Backend {
  return {
    ...backend,
    create: async function createWithEndWithProcess(args,): ReturnType<Backend['create']> {
      if (args.endWithProcess === undefined)
        return await backend.create(args,);
      /**
       Owner identity of the process the caller named.
       */
      const identity = await processIdentityOf({
        pid: args.endWithProcess,
        records,
      },);
      /**
       Record written before the provider is asked for the machine.
       */
      const creating = providerRecordOf({
        attempt: randomUUID(),
        createdAt: isoWithOffset(new Date(),),
        ...(args.host === undefined ? {} : { host: args.host, }),
        identity,
        name: args.name,
        owner: 'run',
        provider: kind,
        providerName: `${VM_PREFIX}${args.name}`,
        ...(args.rental === undefined ? {} : { rental: args.rental, }),
        state: 'creating',
      },);
      /**
       Whether a create of this process and name failed before and left its record.
       */
      const secondTry = await holdsAFailedCreateOf({
        creating,
        records,
      },);
      await (secondTry ? records.writeReplacing(creating,) : records.writeCreating(creating,));
      // A failed create may have left a machine behind, so the record stays for
      // the sweep of a later command of this provider.
      /**
       What the provider create answered.
       */
      const created = await backend.create(args,);
      /**
       The record marked ready with what the provider reported.
       */
      const ready = readyProviderRecordOf({
        creating,
        ...(created.project === undefined ? {} : { project: created.project, }),
        ...(created.providerName === undefined ? {} : { providerName: created.providerName, }),
        ...((created.rental ?? args.rental) === undefined ? {} : { rental: created.rental ?? args.rental, }),
        ...(created.zone === undefined ? {} : { zone: created.zone, }),
      },);
      await records.writeReplacing(ready,);
      return created;
    },
    destroy: async function destroyWithRecordRemoved(target,): ReturnType<Backend['destroy']> {
      await backend.destroy(target,);
      if ((target.by === 'id') || (target.by === 'run-name'))
        return;
      await removeProviderRecord({
        kind,
        name: target.word,
        records,
      },);
    },
  };
}

//endregion Backends

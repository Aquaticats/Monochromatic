/**
 Ending a list of machines one at a time, going on after one fails, and naming
 every machine that may still stand with the provider's reason.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  cloudLeftoverNames,
  sweepCloudMachineFolders,
} from './cloud-machine-folder.ts';

//region The sweep

/**
 Ends each machine in turn, continuing past a failure.

 @param end - operation ending one machine

 @param machines - machines to end, in listing order

 @param nameOf - machine name its failure names

 @returns one `name: reason` sentence for every machine whose end failed

 @example
 ```ts
 const failures = await endEveryMachine({ end, machines, nameOf: (m) => m.name });
 ```
 */
export async function endEveryMachine<Machine>({
  end,
  machines,
  nameOf,
}: {
  readonly end: (machine: Machine,) => Promise<void>;
  readonly machines: readonly Machine[];
  readonly nameOf: (machine: Machine,) => string;
},): Promise<readonly string[]> {
  /**
   Sentences naming each machine whose end failed and its reason.
   */
  const failures: string[] = [];
  for (const machine of machines) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one machine at a time, so a failure names its own machine
      await end(machine,);
    }
    catch (error: unknown) {
      failures.push(`${nameOf(machine,)}: ${caughtValueText(error,)}`,);
    }
  }
  return failures;
}

/**
 The sentence naming every machine that may still stand with its reason.

 @param failures - `name: reason` sentences from {@link endEveryMachine}

 @returns the sentence a failed sweep throws

 @example
 ```ts
 throw new Error(standingMachinesSentence(failures));
 ```
 */
export function standingMachinesSentence(failures: readonly string[],): string {
  return `could not end every machine; these may still stand: ${failures.join('; ',)}`;
}

/**
 Throws the one sentence naming every machine whose end failed, if any did.

 @param failures - `name: reason` sentences from {@link endEveryMachine}

 @throws Error naming every machine that may still stand

 @example
 ```ts
 throwForStandingMachines(failures);
 ```
 */
export function throwForStandingMachines(failures: readonly string[],): void {
  if (failures.length > 0)
    throw new Error(standingMachinesSentence(failures,),);
}

/**
 Reads the machines of each source, continuing past a source whose read fails.

 @param list - sources to read, in order

 @param machinesOn - read of one source's machines

 @param nameOf - source name its read failure names

 @returns machines read and one sentence for every source not read

 @example
 ```ts
 const { failures, machines } = await collectEveryMachine({ list: hosts, machinesOn, nameOf });
 ```
 */
export async function collectEveryMachine<Source, Machine>({
  list,
  machinesOn,
  nameOf,
}: {
  readonly list: readonly Source[];
  readonly machinesOn: (source: Source) => Promise<readonly Machine[]>;
  readonly nameOf: (source: Source) => string;
},): Promise<{
  readonly failures: readonly string[];
  readonly machines: readonly Machine[];
}> {
  /**
   Sentences naming each source whose machines could not be read.
   */
  const failures: string[] = [];
  /**
   Machines every readable source listed.
   */
  const machines: Machine[] = [];
  for (const source of list) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- sources are read in listing order
      machines.push(...await machinesOn(source,),);
    }
    catch (error: unknown) {
      failures.push(`${nameOf(source,)}: ${caughtValueText(error,)}`,);
    }
  }
  return {
    failures,
    machines,
  };
}

/**
 The sentence naming every snapshot whose delete failed.

 @param failures - `name: reason` sentences for snapshots not deleted

 @returns the sentence naming those snapshots

 @example
 ```ts
 throw new Error(unremovedSnapshotsSentence(failures));
 ```
 */
export function unremovedSnapshotsSentence(failures: readonly string[],): string {
  return `could not delete every snapshot: ${failures.join('; ',)}`;
}

/**
 Waits for the deletes the provider accepted, returning why the wait failed.

 @param acceptedLine - sentence logged when every delete was accepted

 @param deleteFailures - sentences naming each delete that failed

 @param rl - tagged logger the sweep reports through

 @param waitForDeleted - waits for the accepted deletes

 @returns why the wait failed in its `failure` field, absent when it confirmed every delete

 @example
 ```ts
 const { failure } = await waitForAcceptedDeletes({ acceptedLine, deleteFailures, rl, waitForDeleted });
 ```
 */
async function waitForAcceptedDeletes({
  acceptedLine,
  deleteFailures,
  rl,
  waitForDeleted,
}: {
  readonly acceptedLine: string;
  readonly deleteFailures: readonly string[];
  readonly rl: { readonly info: (message: string,) => void; };
  readonly waitForDeleted: () => Promise<void>;
},): Promise<{ readonly failure?: string }> {
  if (deleteFailures.length === 0)
    rl.info(acceptedLine,);
  try {
    await waitForDeleted();
    return {};
  }
  catch (error: unknown) {
    return { failure: caughtValueText(error,), };
  }
}

/**
 Deletes every snapshot in turn, naming each whose delete failed or why the
 listing failed.

 @param deleteSnapshot - operation deleting one snapshot

 @param snapshots - reads the snapshots to sweep

 @param snapshotNameOf - snapshot name its delete failure names

 @returns one sentence for every snapshot whose delete failed, or one naming
 the listing failure

 @example
 ```ts
 const failures = await sweepSnapshots({ deleteSnapshot, snapshots, snapshotNameOf });
 ```
 */
async function sweepSnapshots<Snapshot>({
  deleteSnapshot,
  snapshots,
  snapshotNameOf,
}: {
  readonly deleteSnapshot: (snapshot: Snapshot,) => Promise<void>;
  readonly snapshots: () => Promise<readonly Snapshot[]>;
  readonly snapshotNameOf: (snapshot: Snapshot,) => string;
},): Promise<readonly string[]> {
  try {
    /**
     Sentences naming each snapshot whose delete failed.
     */
    const failures = await endEveryMachine({
      end: async function deleteOne(snapshot,) {
        await deleteSnapshot(snapshot,);
      },
      machines: await snapshots(),
      nameOf: snapshotNameOf,
    },);
    return (failures.length === 0) ? [] : [unremovedSnapshotsSentence(failures,),];
  }
  catch (error: unknown) {
    return [`could not list the snapshots to sweep: ${caughtValueText(error,)}`,];
  }
}

/**
 Sweeps one cloud provider's machines: deletes each in turn, waits for the
 accepted deletes, deletes the provider's snapshots, removes folders no machine
 carries, and throws one error naming every machine and snapshot left and why.

 @param acceptedLine - sentence logged when every delete was accepted

 @param deleteMachine - operation deleting one machine

 @param deleteSnapshot - operation deleting one snapshot

 @param machines - machines to delete, in listing order

 @param nameOf - machine name without the mvm- prefix

 @param rl - tagged logger the sweep reports through

 @param snapshots - reads the snapshots to sweep

 @param snapshotNameOf - snapshot name its delete failure names

 @param waitForDeleted - waits for the accepted deletes, reading the caller's own record of them

 @throws Error naming every machine that may still stand, every snapshot not deleted, any snapshot listing or wait failure

 @example
 ```ts
 await sweepCloudMachines({ acceptedLine, deleteMachine, deleteSnapshot, machines, nameOf, rl, snapshots, snapshotNameOf, waitForDeleted });
 ```
 */
export async function sweepCloudMachines<Machine, Snapshot>({
  acceptedLine,
  deleteMachine,
  deleteSnapshot,
  machines,
  nameOf,
  rl,
  snapshots,
  snapshotNameOf,
  waitForDeleted,
}: {
  readonly acceptedLine: string;
  readonly deleteMachine: (machine: Machine,) => Promise<void>;
  readonly deleteSnapshot: (snapshot: Snapshot,) => Promise<void>;
  readonly machines: readonly Machine[];
  readonly nameOf: (machine: Machine,) => string;
  readonly rl: {
    readonly debug: (message: string,) => void;
    readonly info: (message: string,) => void;
  };
  readonly snapshots: () => Promise<readonly Snapshot[]>;
  readonly snapshotNameOf: (snapshot: Snapshot,) => string;
  readonly waitForDeleted: () => Promise<void>;
},): Promise<void> {
  /**
   Names of machines whose delete the provider accepted, in listing order.
   */
  const deletedNames: string[] = [];
  if (machines.length === 0) {
    rl.info('no VMs to destroy',);
  }
  else {
    rl.info(`destroying all ${String(machines.length,)} VMs`,);
  }
  /**
   Sentences naming each machine whose delete failed.
   */
  const deleteFailures = await endEveryMachine({
    end: async function deleteOne(machine,) {
      await deleteMachine(machine,);
      deletedNames.push(nameOf(machine,),);
    },
    machines,
    nameOf,
  },);
  /**
   Why the wait did not confirm the accepted deletes, when it failed.
   */
  const waited = (deletedNames.length === 0)
    ? {}
    : await waitForAcceptedDeletes({
      acceptedLine,
      deleteFailures,
      rl,
      waitForDeleted,
    },);
  /**
   Sentences naming every snapshot failure.
   */
  const snapshotFailures = await sweepSnapshots({
    deleteSnapshot,
    snapshots,
    snapshotNameOf,
  },);
  /**
   Names of machines whose delete the wait confirmed gone.
   */
  const confirmed = (waited.failure === undefined) ? deletedNames : [];
  /**
   Folders this host kept under names no machine carried before the deletes.
   */
  const leftovers = await cloudLeftoverNames({ machines: machines.map(function named(machine,) {
    return nameOf(machine,);
  },), },);
  await sweepCloudMachineFolders({
    names: [
      ...confirmed,
      ...leftovers,
    ],
    rl,
  },);
  if (leftovers.length === 0)
    rl.info('this host keeps no folder for a machine the project no longer holds',);
  /**
   Sentences naming every failure this sweep reports.
   */
  const parts = [
    ...((deleteFailures.length === 0) ? [] : [standingMachinesSentence(deleteFailures,),]),
    ...snapshotFailures,
    ...((waited.failure === undefined) ? [] : [waited.failure,]),
  ];
  if (parts.length > 0)
    throw new Error(parts.join('. ',),);
}

/**
 Throws one error naming unread hosts and every machine that may still stand.

 @param standing - `name: reason` sentences for machines whose end failed

 @param unread - `host: reason` sentences for hosts whose notes could not be read

 @throws Error when either list is not empty

 @example
 ```ts
 throwForSweep({ standing, unread });
 ```
 */
export function throwForSweep({
  standing,
  unread,
}: {
  readonly standing: readonly string[];
  readonly unread: readonly string[];
},): void {
  /**
   Sentences of every failure this sweep reports.
   */
  const parts: string[] = [];
  if (unread.length > 0)
    parts.push(`could not read machines on these hosts: ${unread.join('; ',)}`,);
  if (standing.length > 0)
    parts.push(standingMachinesSentence(standing,),);
  if (parts.length > 0)
    throw new Error(parts.join('. ',),);
}

//endregion The sweep

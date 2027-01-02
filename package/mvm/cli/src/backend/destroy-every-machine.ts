/**
 Ending a list of machines one at a time, going on after one fails, and naming
 every machine that may still stand with the provider's reason.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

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
  const failures: string[] = [];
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
  const parts: string[] = [];
  if (unread.length > 0)
    parts.push(`could not read machines on these hosts: ${unread.join('; ',)}`,);
  if (standing.length > 0)
    parts.push(standingMachinesSentence(standing,),);
  if (parts.length > 0)
    throw new Error(parts.join('. ',),);
}

//endregion The sweep

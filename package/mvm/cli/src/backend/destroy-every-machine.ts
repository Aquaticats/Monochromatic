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

//endregion The sweep

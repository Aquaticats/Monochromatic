/**
 What the steps on and around a rented machine decide, apart from the machine itself (doc/decision/ci-provider.md).

 Imports only sibling files that need no package, because both steps run with a Node that has none installed yet.

 @module
 */

import { cratesAtOnceOf, } from './ci-push-checks-rust-crates-at-once.ts';

/**
 What the machine's program ends with when a step before the tests failed there. Another machine would fail the same way.
 `mvm` hands it on as the command's own status.
 */
export const PREPARATION_FAILED_STATUS = 90;

/**
 What `mvm run-commit` ends with when no machine could be rented, so the command never started.
 */
export const NO_MACHINE_STATUS = 120;

/**
 What a package list or shard may hold, since both go into a command line.
 */
const SAFE_CHARACTERS: ReadonlySet<string> = new Set('abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_./ -',);

/**
 What stands between the name and the end mark of a value over several lines in one of the runner's files.
 */
const SEVERAL_LINES = '<<';

/**
 Whether a value holds nothing but package folders, spaces and a shard, so a shell reads it as words.

 @param value - the value that is to go into a command line

 @returns true when it may

 @example
 ```ts
 isSafeInACommandLine('package/fy/cli-rust'); // true
 ```
 */
export function isSafeInACommandLine(value: string,): boolean {
  for (const character of value) {
    if (!SAFE_CHARACTERS.has(character,)) return false;
  }
  return value !== '';
}

/**
 A machine as `mvm` takes it: processors, and GiB of memory.
 */
export type MachineSize = {
  readonly processors: string;
  readonly memory: string;
};

/**
 The machine for a few crates. Its 16 processors used at most 44 GiB when all 107 crates ran on it, six at once, on
 2027-01-01.
 */
export const SMALL_MACHINE: MachineSize = {
  processors: '16',
  memory: '64',
};

/**
 The machine for more crates than the small one tests at once. All 107 crates took 24.5 minutes of testing on it and 38 on
 the small one, both times six at once, for $0.074 and $0.054 on 2027-01-01. An agent waits for the end, so the time is
 worth more than the difference. A still larger one is not measured.
 */
export const LARGE_MACHINE: MachineSize = {
  processors: '32',
  memory: '128',
};

/**
 The bytes of one GiB.
 */
const GIBIBYTE = 1_073_741_824;

/**
 The size of the machine for a leg.

 @param crates - how many crates the leg tests

 @returns the small machine as long as it tests all of them at once

 @example
 ```ts
 machineFor(1); // SMALL_MACHINE
 ```
 */
export function machineFor(crates: number,): MachineSize {
  /**
   How many crates the pool runs at once on the small machine.
   */
  const atOnce = cratesAtOnceOf({
    processors: Number(SMALL_MACHINE.processors,),
    totalMemoryBytes: Number(SMALL_MACHINE.memory,) * GIBIBYTE,
  },);
  return crates > atOnce ? LARGE_MACHINE : SMALL_MACHINE;
}

/**
 What the job says when `mvm` ended and no test result came back.

 @param status - what `mvm` ended with

 @returns the error line, which says that the crates are not to blame and what helps

 @example
 ```ts
 withoutAResult(90); // '::error::The rented machine could not be prepared …'
 ```
 */
export function withoutAResult(status: number,): string {
  if (status === PREPARATION_FAILED_STATUS)
    return '::error::The rented machine could not be prepared for these crates, so no test ran. The step that failed stands above, and another machine would fail the same way.';
  return `::error::No rented machine brought a test result (mvm ended with ${String(status,)}), so this says nothing about the crates. Start the run again, or set the repository variable RENT_MACHINES_FOR_BRANCH_RUNS to false to use the other machines.`;
}

/**
 Reads the lines `name=value` a step appended to one of the runner's files.

 @param text - what the file holds

 @returns the values by name, the last one when a name stands there twice

 @throws Error when a value spans several lines, which no step of this leg writes and this reading would cut

 @example
 ```ts
 valuesOfRunnerFile('tools=nextest pwsh\n'); // { tools: 'nextest pwsh' }
 ```
 */
export function valuesOfRunnerFile(text: string,): Readonly<Record<string, string>> {
  /**
   The values found so far.
   */
  const values = new Map<string, string>();
  for (const line of text.split('\n',)) {
    /**
     Where the name ends, or minus one.
     */
    const end = line.indexOf('=',);
    /**
     Where a value over several lines would begin.
     */
    const several = line.indexOf(SEVERAL_LINES,);
    /**
     Whether the line names a value.
     */
    const hasName = line.includes('=',);
    /**
     The end of that name, or of the line.
     */
    const nameEnd = hasName ? end : line.length;
    if ((several > 0) && (several < nameEnd))
      throw new Error(`A step wrote a value over several lines, which a rented machine cannot hand on yet: ${line}`,);
    if (end > 0)
      values.set(
        line.slice(
          0,
          end,
        ),
        line.slice(end + 1,),
      );
  }
  return Object.fromEntries(values,);
}

/**
 The machines of one ZFS suite that a listing of `mvm` names. The suite puts its own name and a hyphen in front of every
 machine's name.

 @param listing - what `mvm list` printed, one machine to a line with its name first

 @param name - the suite's name

 @returns their names, in the order of the listing

 @example
 ```ts
 machinesOfTheSuite({ listing: 'zfs-suite-1-1-part-1  running', name: 'zfs-suite-1-1' }); // ['zfs-suite-1-1-part-1']
 ```
 */
export function machinesOfTheSuite({
  listing,
  name,
}: {
  readonly listing: string;
  readonly name: string;
},): readonly string[] {
  return listing.split('\n',)
    .map(function firstWord(line,): string {
      /**
       The line up to its first blank.
       */
      const [word = '',] = line.split(' ',);
      return word;
    },)
    .filter(function isOfTheSuite(word,): boolean {
      return word.startsWith(`${name}-`,);
    },);
}

/**
 What the steps on and around a rented machine decide, apart from the machine itself (doc/decision/ci-provider.md).

 Imports nothing, because both steps run with a Node that has no package installed yet.

 @module
 */

/**
 How many machines one leg may use up. Nothing measured yet says how often a second one is taken back too.
 */
export const MOST_MACHINES = 3;

/**
 What the machine's program ends with when a step before the tests failed there. Another machine would fail the same way.
 No step of the leg ends with it, and `mvm` hands it on as the command's own status.
 */
export const PREPARATION_FAILED_STATUS = 90;

/**
 How a machine is rented. A spot machine costs about a tenth, and its provider may take it back at any moment.
 */
export type Rental = 'spot' | 'on-demand';

/**
 How the leg rents a machine: the last one is one that nobody takes back.

 @param machine - which machine of the leg it is, counted from one

 @returns the kind, in `mvm`'s words

 @example
 ```ts
 rentalOf(1); // 'spot'
 ```
 */
export function rentalOf(machine: number,): Rental {
  return machine < MOST_MACHINES ? 'spot' : 'on-demand';
}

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
 What a leg does after `mvm` has ended.

 @param status - what `mvm` ended with

 @param tested - whether the tests on the machine ran to their end, red or green

 @param machine - which machine of the leg this was, counted from one

 @returns `ended` when the status is the tests' own, `cannot-be-prepared` when a step before them failed on the machine,
 otherwise whether there is another machine to rent: this one was not to be had or was taken back

 @example
 ```ts
 afterAMachine({ status: 121, tested: false, machine: 1 }); // 'rent-the-next'
 ```
 */
export function afterAMachine({
  status,
  tested,
  machine,
}: {
  readonly status: number;
  readonly tested: boolean;
  readonly machine: number;
},): 'ended' | 'cannot-be-prepared' | 'rent-the-next' | 'give-up' {
  if (tested || (status === 0)) return 'ended';
  if (status === PREPARATION_FAILED_STATUS) return 'cannot-be-prepared';
  return machine < MOST_MACHINES ? 'rent-the-next' : 'give-up';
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

/**
 What the steps on and around a rented machine decide, apart from the machine itself (doc/decision/ci-provider.md).

 Imports nothing, because both steps run with a Node that has no package installed yet.

 @module
 */

/**
 What `mvm run-commit` ends with when the machine is gone and the command's own status with it, as the trial of
 2026-12-31 showed.
 */
export const MACHINE_GONE_STATUS = 121;

/**
 How many machines one leg may use up. Nothing measured yet says how often a second one is taken back too.
 */
export const MOST_MACHINES = 3;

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

 @param machine - which machine of the leg this was, counted from one

 @returns `ended` when the status is the tests' own, otherwise whether there is another machine to rent

 @example
 ```ts
 afterAMachine({ status: 121, machine: 1 }); // 'rent-the-next'
 ```
 */
export function afterAMachine({
  status,
  machine,
}: {
  readonly status: number;
  readonly machine: number;
},): 'ended' | 'rent-the-next' | 'give-up' {
  if (status !== MACHINE_GONE_STATUS) return 'ended';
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

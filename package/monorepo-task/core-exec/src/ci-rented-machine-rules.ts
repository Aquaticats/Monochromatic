/**
 What the steps on and around a rented machine decide, apart from the machine itself (doc/decision/ci-provider.md).

 Imports nothing, because both steps run with a Node that has no package installed yet.

 @module
 */

/**
 What the machine's program ends with when a step before the tests failed there. Another machine would fail the same way.
 `mvm` hands it on as the command's own status.
 */
export const PREPARATION_FAILED_STATUS = 90;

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
  return `::error::No rented machine brought a test result (mvm ended with ${String(status,)}), so this says nothing about the crates. Start the run again, or set the repository variable BRANCH_RUNS_ON_RENTED_MACHINES to false to use the other machines.`;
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

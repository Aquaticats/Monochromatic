/**
 Reads the time of each target from the output of one Pants call that ran several of a package's tasks.

 Pants prints one completed line per target as `Completed: Running the `adhoc_tool` at <address> (<duration>)`, which
 the joint call reads so each task keeps its own measured time. Pants may leave a cached or empty wrapper target out of
 the lines, so the caller looks for the task itself or one of the targets it runs after.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { pantsTargetAddressOf, } from './pants-task-invocation.ts';

//region Constants

/**
 What every completed target line of a Pants run holds before the target's address.
 */
const COMPLETED_MARK = 'Completed: Running the ';

/**
 What separates the completed target's address from its duration.
 */
const DURATION_OPEN = ' (';

/**
 Milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Milliseconds one minute holds.
 */
const MILLISECONDS_PER_MINUTE = 60_000;

/**
 Milliseconds one hour holds.
 */
const MILLISECONDS_PER_HOUR = 3_600_000;

//endregion Constants

//region Parsing one completed line

/**
 One address written without its leading double slash, so Pants' own spelling and a task reference compare.

 @param address - a Pants target address, with or without leading double slash

 @returns the address without its leading double slash
 */
function normalizedAddressOf(address: string,): string {
  return address.startsWith('//',) ? address.slice('//'.length,) : address;
}

/**
 The Pants address one task reference names, without its leading double slash.

 @param task - a task reference such as `//package/a/b:test:scripts`

 @returns the normalized Pants address, as `package/a/b:test.scripts`

 @example
 ```ts
 taskTargetAddressOf({ task: '//package/a/b:test:scripts' }); // 'package/a/b:test.scripts'
 ```
 */
export function taskTargetAddressOf({ task, }: { readonly task: string; },): string {
  return normalizedAddressOf(pantsTargetAddressOf({ task, },),);
}

/**
 Milliseconds of one Pants duration such as `0.6s`, `1m 2.3s` or `1h 2m 3.4s`.

 @param text - the duration between the completed line's parentheses

 @returns milliseconds, or `NaN` when the text is no duration

 @example
 ```ts
 millisecondsOfPantsDuration('0.6s'); // 600
 ```
 */
function millisecondsOfPantsDuration(text: string,): number {
  /**
   Total milliseconds and whether any part was read.
   */
  const state = {
    total: 0,
    seen: false,
  };
  for (const part of text.trim()
    .split(' ',)) {
    if (part === '') continue;
    /**
     The unit ending this part.
     */
    const unit = part.slice(-1,);
    /**
     Milliseconds one of the unit holds.
     */
    const unitMilliseconds = unit === 'h'
      ? MILLISECONDS_PER_HOUR
      : unit === 'm'
        ? MILLISECONDS_PER_MINUTE
        : unit === 's'
          ? MILLISECONDS_PER_SECOND
          : Number.NaN;
    if (Number.isNaN(unitMilliseconds,)) return Number.NaN;
    /**
     The number before the unit.
     */
    const value = Number(part.slice(
      0,
      (-1),
    ),);
    if (!Number.isFinite(value,)) return Number.NaN;
    state.total += value * unitMilliseconds;
    state.seen = true;
  }
  return state.seen ? state.total : Number.NaN;
}

/**
 Milliseconds of each target in a Pants call's output, from the completed line naming its address.

 @param output - everything the call printed

 @returns each normalized Pants address with its milliseconds

 @example
 ```ts
 completedTargetMillisecondsOf({
   output: 'Completed: Running the `adhoc_tool` at package/a/b:test.x (0.3s)\n',
 }).get('package/a/b:test.x'); // 300
 ```
 */
export function completedTargetMillisecondsOf({
  output,
}: {
  readonly output: string;
},): ReadonlyMap<string, number> {
  /**
   Times found, by normalized Pants address.
   */
  const times = new Map<string, number>();
  for (const line of output.split('\n',)) {
    /**
     Where the completed mark stands in this line.
     */
    const markAt = line.indexOf(COMPLETED_MARK,);
    if (markAt === (-1)) continue;
    /**
     Where the address begins after everything before ` at `.
     */
    const addressAt = line.indexOf(
      ' at ',
      markAt + COMPLETED_MARK.length,
    );
    if (addressAt === (-1)) continue;
    /**
     Where the address ends and its duration opens.
     */
    const openAt = line.indexOf(
      DURATION_OPEN,
      addressAt,
    );
    if (openAt === (-1)) continue;
    /**
     The line's address without its leading double slash.
     */
    const address = normalizedAddressOf(line.slice(
      addressAt + ' at '.length,
      openAt,
    ),);
    /**
     Where the duration ends.
     */
    const closeAt = line.indexOf(
      ')',
      openAt + DURATION_OPEN.length,
    );
    if (closeAt === (-1)) continue;
    /**
     The duration text between the completed line's parentheses.
     */
    const duration = line.slice(
      openAt + DURATION_OPEN.length,
      closeAt,
    );
    /**
     Milliseconds the duration names, or `NaN` for text that is no duration.
     */
    const milliseconds = millisecondsOfPantsDuration(duration,);
    if (!Number.isNaN(milliseconds,)) {
      times.set(
        address,
        Math.round(milliseconds,),
      );
    }
  }
  return times;
}

//endregion Parsing one completed line

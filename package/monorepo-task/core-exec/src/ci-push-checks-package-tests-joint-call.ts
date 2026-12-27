/**
 Reads the time of each task from the output of one Pants call that ran several of a package's tasks.

 Pants prints one completed line per target as `Completed: Running the `adhoc_tool` at <address> (<duration>)`, which
 the joint call reads so each task keeps its own measured time. An address the call did not print a completed line for
 ran nothing, which a green status does not show when another address matched.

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

/**
 Answer of {@link millisecondsOfPantsDuration} for text that is no Pants duration.
 */
const NOT_A_DURATION: unique symbol = Symbol('an unrecognised time format printed on a Pants target line',);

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
 Milliseconds of one Pants duration such as `0.6s`, `1m 2.3s` or `1h 2m 3.4s`.

 @param text - the duration between the completed line's parentheses

 @returns milliseconds, or {@link NOT_A_DURATION} when the text is no duration

 @example
 ```ts
 millisecondsOfPantsDuration('0.6s'); // 600
 ```
 */
function millisecondsOfPantsDuration(text: string,): number | typeof NOT_A_DURATION {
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
          : NOT_A_DURATION;
    if (unitMilliseconds === NOT_A_DURATION) return NOT_A_DURATION;
    /**
     The number before the unit.
     */
    const value = Number(part.slice(
      0,
      (-1),
    ),);
    if (!Number.isFinite(value,)) return NOT_A_DURATION;
    state.total += value * unitMilliseconds;
    state.seen = true;
  }
  return state.seen ? state.total : NOT_A_DURATION;
}

/**
 Milliseconds of each task in a Pants call's output, from the completed line naming its address.

 @param output - everything the call printed

 @param tasks - the task references in the call

 @returns each task's milliseconds, absent for a task whose address printed no completed line

 @example
 ```ts
 completedTaskMillisecondsOf({
   output: 'Completed: Running the `adhoc_tool` at package/a/b:test.x (0.3s)\n',
   tasks: ['//package/a/b:test:x'],
}).get('//package/a/b:test:x'); // 300
 ```
 */
export function completedTaskMillisecondsOf({
  output,
  tasks,
}: {
  readonly output: string;
  readonly tasks: readonly string[];
},): ReadonlyMap<string, number> {
  /**
   Each task by its normalized Pants address.
   */
  const taskByAddress = new Map<string, string>();
  for (const task of tasks) {
    /**
     The Pants address the task reference names, without its leading double slash.
     */
    const address = normalizedAddressOf(pantsTargetAddressOf({ task, },),);
    taskByAddress.set(
      address,
      task,
    );
  }
  /**
   Times found, by task reference.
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
     The task this line names, or nothing for another target.
     */
    const task = taskByAddress.get(address,);
    if (task === undefined) continue;
    /**
     Where the duration ends.
     */
    const closeAt = line.indexOf(
      ')',
      openAt + DURATION_OPEN.length,
    );
    if (closeAt === (-1)) continue;
    /**
     Milliseconds the line states for the task.
     */
    const duration = line.slice(
      openAt + DURATION_OPEN.length,
      closeAt,
    );
    /**
     Milliseconds the duration names, or the sentinel for text that is no duration.
     */
    const milliseconds = millisecondsOfPantsDuration(duration,);
    if (milliseconds !== NOT_A_DURATION) {
      times.set(
        task,
        Math.round(milliseconds,),
      );
    }
  }
  return times;
}

//endregion Parsing one completed line

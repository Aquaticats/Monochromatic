/**
 The one plain line mvm prints when the guest's memory-kill count grew while the
 command ran, saying how much memory the machine had and which option gives more.

 @module
 */

//region Constants

/**
 Returned when no process was killed for memory, so the caller has no line to print.
 */
export const NO_MEMORY_KILL_LINE: unique symbol = Symbol(
  'returned when no process was killed for memory',
);

//endregion Constants

//region The line

/**
 Builds the line telling the caller the machine ran out of memory, or returns
 {@link NO_MEMORY_KILL_LINE} when no process was killed for memory.

 @param memoryGiB - memory the machine had, in gibibytes, when the create knows it

 @param memoryKills - how many times a process was killed for memory during the run

 @returns the line, without its trailing newline, or {@link NO_MEMORY_KILL_LINE}

 @example
 ```ts
 memoryKillLineIfAny({ memoryGiB: 2, memoryKills: 1 });
 ```
 */
export function memoryKillLineIfAny({
  memoryGiB,
  memoryKills,
}: {
  readonly memoryGiB?: number;
  readonly memoryKills: number;
},): string | typeof NO_MEMORY_KILL_LINE {
  if (memoryKills < 1)
    return NO_MEMORY_KILL_LINE;
  /**
   How much memory the machine had, in words.
   */
  const had = (memoryGiB === undefined)
    ? 'the memory it was made with'
    : `${String(memoryGiB,)} GiB of memory`;
  return `mvm: the machine ran out of memory while the command ran: it had ${had}, so a process was killed for memory; pass --memory with a larger number to give it more`;
}

//endregion The line

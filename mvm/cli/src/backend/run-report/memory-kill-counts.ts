/**
 Reading the guest's count of processes killed for memory from the metrics file
 and saying whether it grew while the command ran.

 @module
 */

//region Constants

/**
 Metrics field holding the kernel or control group's memory-kill count before
 the command ran.
 */
const MEMORY_KILL_COUNT_START_FIELD = 'memory_kill_count_start';

/**
 Metrics field holding the count after the command ran.
 */
const MEMORY_KILL_COUNT_END_FIELD = 'memory_kill_count_end';

/**
 Character code of the digit zero.
 */
const ZERO_CODE = 48;

/**
 Character code of the digit nine.
 */
const NINE_CODE = 57;

/**
 Returned for a metrics field that is absent or not a whole nonnegative number.
 */
const NO_COUNT: unique symbol = Symbol('returned for a metrics field that is absent or not a whole number');

//endregion Constants

//region Shapes

/**
 The two memory-kill counts a guest metrics file carries, when it carried them.
 */
export type MemoryKillCounts = {
  readonly memoryKillCountStart?: number;
  readonly memoryKillCountEnd?: number;
};

//endregion Shapes

//region Reading

/**
 Whether one field is a whole nonnegative number in ASCII digits.

 @param raw - field text

 @returns whether it holds one or more digits and nothing else
 */
function isWholeCount(raw: string,): boolean {
  if (raw.length === 0)
    return false;
  for (const character of raw) {
    /**
     Character code of this digit candidate.
     */
    const code = character.codePointAt(0,);
    if ((code === undefined)
      || (code < ZERO_CODE)
      || (code > NINE_CODE))
      return false;
  }
  return true;
}

/**
 Reads one whole-number field from the metrics lines.

 @param lines - metrics file lines

 @param name - field name to read

 @returns the whole count, or {@link NO_COUNT} when the field was absent or not whole

 @example
 ```ts
 wholeFieldOf(['a=2'], 'a'); // 2
 ```
 */
function wholeFieldOf({
  lines,
  name,
}: {
  readonly lines: readonly string[];
  readonly name: string;
},): number | typeof NO_COUNT {
  for (const line of lines) {
    /**
     Position of the field's equals sign.
     */
    const equals = line.indexOf('=',);
    if (equals <= 0)
      continue;
    /**
     Field name before the equals sign.
     */
    const key = line.slice(
      0,
      equals,
    )
      .trim();
    if (key !== name)
      continue;
    /**
     Field text after the equals sign.
     */
    const raw = line.slice(equals + 1,)
      .trim();
    if (isWholeCount(raw,))
      return Number(raw,);
  }
  return NO_COUNT;
}

/**
 Reads the two memory-kill counts from metrics text, ignoring a field that is
 absent or not a whole number.

 @param text - metrics file contents

 @returns the counts the text stated

 @example
 ```ts
 memoryKillCountsFromMetrics('memory_kill_count_start=2\nmemory_kill_count_end=3\n');
 ```
 */
export function memoryKillCountsFromMetrics(text: string,): MemoryKillCounts {
  /**
   Lines of the metrics file.
   */
  const lines = text.split('\n',);
  /**
   Count before the command ran, when the file stated one.
   */
  const start = wholeFieldOf({
    lines,
    name: MEMORY_KILL_COUNT_START_FIELD,
  },);
  /**
   Count after the command ran, when the file stated one.
   */
  const end = wholeFieldOf({
    lines,
    name: MEMORY_KILL_COUNT_END_FIELD,
  },);
  return {
    ...(((typeof end) === 'symbol') ? {} : { memoryKillCountEnd: end, }),
    ...(((typeof start) === 'symbol') ? {} : { memoryKillCountStart: start, }),
  };
}

/**
 How many memory kills the command added, zero when the guest offered no count
 or the count did not grow.

 @param counts - counts the metrics file stated

 @returns the growth, never below zero

 @example
 ```ts
 memoryKillsOf({ memoryKillCountEnd: 3, memoryKillCountStart: 2 }); // 1
 ```
 */
export function memoryKillsOf(counts: MemoryKillCounts,): number {
  if ((counts.memoryKillCountStart === undefined)
    || (counts.memoryKillCountEnd === undefined)
    || (counts.memoryKillCountEnd <= counts.memoryKillCountStart))
    return 0;
  return counts.memoryKillCountEnd - counts.memoryKillCountStart;
}

//endregion Reading

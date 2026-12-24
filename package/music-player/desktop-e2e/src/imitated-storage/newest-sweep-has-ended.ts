/**
 Tells from the app's log whether its measuring is over.

 The app starts a new sweep when the list changes, and the earlier one then ends at once without having measured the
 rest, so one "finished" line says nothing about the whole.

 This file imports nothing: the guest of the imitated storage run gets this folder alone.

 @packageDocumentation
 */

/**
 What a sweep writes first.
 */
export const SWEEP_STARTED = 'warming sweep started';

/**
 What a sweep writes last, also when another took over.
 */
const SWEEP_FINISHED = 'warming sweep finished';

/**
 What a sweep writes when it leaves the rest to a newer one.
 */
const SWEEP_TAKEN_OVER = 'a newer sweep took over';

/**
 Name of the field that tells sweeps apart.
 */
const GENERATION = 'generation=';

/**
 Gives the word of a sweep's first line that tells it apart, such as `generation=2`.

 @param start - line a sweep wrote first, without color codes

 @returns the word

 @throws Error when the line names no generation, so the app's log changed its form
 */
function tagOf(start: string,): string {
  /**
   The word, when the line has it.
   */
  const tag = start.split(' ',)
    .find(function tells(word,): boolean {
      return word.startsWith(GENERATION,);
    },);
  if (tag === undefined)
    throw new Error(`a sweep started without naming its generation: ${start}`,);
  return tag;
}

/**
 Tells whether the sweep that started last has ended by itself.

 @param lines - log lines without color codes, oldest first

 @returns whether nothing is left to measure; false before the first sweep

 @example
 ```ts
 newestSweepHasEnded(app.log(),);
 ```
 */
export function newestSweepHasEnded(lines: readonly string[],): boolean {
  /**
   Start of the newest sweep.
   */
  const start = lines.findLast(function starts(line,): boolean {
    return line.includes(SWEEP_STARTED,);
  },);
  if (start === undefined)
    return false;
  /**
   Word that tells the newest sweep apart.
   */
  const tag = tagOf(start,);
  /**
   Lines that sweep wrote.
   */
  const own = lines.filter(function ofNewest(line,): boolean {
    return line.split(' ',)
      .includes(tag,);
  },);
  /**
   Whether it gave the rest to another one.
   */
  const takenOver = own.some(function givesUp(line,): boolean {
    return line.includes(SWEEP_TAKEN_OVER,);
  },);
  if (takenOver)
    return false;
  return own.some(function ends(line,): boolean {
    return line.includes(SWEEP_FINISHED,);
  },);
}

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
 Picks the tag of the newest sweep. A sweep's first line can be logged after that of the sweep that replaces it, so the
 highest number is the newest, not the line logged last.

 @param starts - lines sweeps wrote first, without color codes

 @returns the tag, such as `generation=2`

 @throws Error when a line names no generation, so the app's log changed its form
 */
function newestTagOf(starts: readonly string[],): string {
  /**
   Numbers of the generations that started.
   */
  const numbers = starts.map(function numberOf(start,): number {
    /**
     The number, as the line writes it.
     */
    const digits = tagOf(start,)
      .slice(GENERATION.length,);
    return Number(digits,);
  },);
  return `${GENERATION}${Math.max(...numbers,)}`;
}

/**
 Counts the lines that say something.

 @param lines - lines to look through

 @param said - words the counted lines hold

 @returns how many hold them
 */
function countSaying({
  lines,
  said,
}: {
  readonly lines: readonly string[];
  readonly said: string;
},): number {
  return lines.filter(function holds(line,): boolean {
    return line.includes(said,);
  },)
    .length;
}

/**
 Tells whether every sweep of the newest generation has ended by itself. One generation can have several: beside the
 full sweep, a small one measures what was listed, and its end says nothing about the full one.

 @param lines - log lines without color codes, oldest first

 @returns whether nothing is left to measure; false before the first sweep

 @example
 ```ts
 newestSweepHasEnded(app.log(),);
 ```
 */
export function newestSweepHasEnded(lines: readonly string[],): boolean {
  /**
   Starts of all sweeps.
   */
  const starts = lines.filter(function begins(line,): boolean {
    return line.includes(SWEEP_STARTED,);
  },);
  if (starts.length === 0)
    return false;
  /**
   Word that tells the newest sweeps apart.
   */
  const tag = newestTagOf(starts,);
  /**
   Lines those sweeps wrote.
   */
  const own = lines.filter(function ofNewest(line,): boolean {
    return line.split(' ',)
      .includes(tag,);
  },);
  /**
   Whether they gave the rest to others.
   */
  const takenOver = own.some(function givesUp(line,): boolean {
    return line.includes(SWEEP_TAKEN_OVER,);
  },);
  if (takenOver)
    return false;
  /**
   How many of them started.
   */
  const begun = countSaying({
    lines: own,
    said: SWEEP_STARTED,
  },);
  /**
   How many of them finished.
   */
  const done = countSaying({
    lines: own,
    said: SWEEP_FINISHED,
  },);
  return done === begun;
}

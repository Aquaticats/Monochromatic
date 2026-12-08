/**
 The lines the command `the-first-answer-of-every-run-started-since-a-time` prints: one per run, saying when it started, its name,
 its time to first answer or that it gave none, and whether that is over the bound the search's criterion gives; one naming what the
 reading left out of the runs folder; one holding the counts; and one naming the command that reads the other half of the criterion.

 @module
 */

import {
  type FirstAnswers,
  type RunLeftOut,
  type RunStartedSince,
  pastTheBound,
} from './first-answers-of-runs-started-since.ts';
import { ageTextOf, } from './turns-of-running-runs.ts';

/**
 How many of the names a line left out it prints, enough for a reader to recognise the runs it did not read and short enough to stay
 one line a person reads. The count the line carries is the whole of what was left out.
 */
const LEFT_OUT_NAMES_PRINTED = 8;

/**
 Prints one run's line, which names when it started, its name, its time to first answer or that it gave none, and whether it is over
 the bound.

 @param run - the run

 @param boundMilliseconds - the bound the search's criterion gives

 @returns the line

 @example
 ```ts
 const line = firstAnswerLineOf({ run, boundMilliseconds: FIRST_ANSWER_BOUND_MILLISECONDS });
 ```
 */
export function firstAnswerLineOf({
  run,
  boundMilliseconds,
}: {
  readonly run: RunStartedSince;
  readonly boundMilliseconds: number;
},): string {
  /**
   When the run started, as a reader of the record reads a time, or that nobody can read it.
   */
  const started = (run.startedAtMilliseconds === undefined)
    ? 'start unknown'
    : new Date(run.startedAtMilliseconds,)
      .toISOString();
  /**
   What the run's own feed says of its first answer.
   */
  const { reading, } = run;
  if (reading.kind === 'not read') {
    return `${started}\t${run.folder}\tno answer read: ${reading.why}`;
  }
  /**
   Whether it is past the bound, which the line says of every run whose answer or wait it can count.
   */
  const over = pastTheBound({
    run,
    boundMilliseconds,
  },);
  /**
   The bound, as the line says it.
   */
  const bound = `${String(boundMilliseconds,)} ms`;
  if (reading.kind === 'answered') {
    return `${started}\t${run.folder}\tfirst answer ${String(reading.answerMilliseconds,)} ms, ${
      over ? 'over' : 'within'
    } the bound of ${bound}`;
  }
  if (reading.kind === 'no answer, and the run ended') {
    return `${started}\t${run.folder}\tno answer, and the run ended: list-runs-that-ended-since names when and how it ended`;
  }
  /**
   How long the run has been up, in the unit a person reads and in the milliseconds the feed counts.
   */
  const up = `${ageTextOf(reading.upMilliseconds,)} (${String(reading.upMilliseconds,)} ms)`;
  return `${started}\t${run.folder}\tno answer yet, up ${up}, ${over ? 'over' : 'within'} the bound of ${bound}`;
}

/**
 Prints the line saying what the reading left out of one runs folder.

 @param leftOut - the names left out, and why each was

 @returns the line, or empty text when nothing was left out

 @example
 ```ts
 const line = leftOutLineOf({ leftOut: [{ folder: 'a-batch.json', why: 'it is no folder, so it is no run' }] });
 ```
 */
export function leftOutLineOf({ leftOut, }: { readonly leftOut: readonly RunLeftOut[] },): string {
  if (leftOut.length === 0) {
    return '';
  }
  /**
   The names left out, by the reason each was, in the order the file system gave them.
   */
  const byReason = new Map<string, string[]>();
  for (const name of leftOut) {
    byReason.set(
      name.why,
      [
        ...(byReason.get(name.why,) ?? []),
        name.folder,
      ],
    );
  }
  /**
   One line per reason, because a reason is what a reader acts on.
   */
  const lines: string[] = [];
  for (const [why, folders,] of byReason) {
    /**
     The names printed on the line.
     */
    const printed = folders.slice(
      0,
      LEFT_OUT_NAMES_PRINTED,
    );
    /**
     How many of the names the line does not print.
     */
    const rest = folders.length - printed.length;
    /**
     Whether the line speaks of one name or more.
     */
    const names = `name${((folders.length === 1) ? '' : 's')}`;
    /**
     What the line says of the names it does not print.
     */
    const more = (rest === 0) ? '' : `, and ${String(rest,)} more`;
    lines.push(
      `left out ${String(folders.length,)} ${names} of the runs folder because ${why}: ${printed.join(', ',)}${more}`,
    );
  }
  return lines.join('\n',);
}

/**
 Prints the counts of the runs the reading holds.

 @param read - the reading

 @param since - the time the caller asked from

 @param boundMilliseconds - the bound the search's criterion gives

 @returns one line holding the count of runs, the count answered, the slowest answer and the count over the bound

 @example
 ```ts
 const line = firstAnswersSummaryLineOf({ read, since: 0, boundMilliseconds: FIRST_ANSWER_BOUND_MILLISECONDS });
 ```
 */
export function firstAnswersSummaryLineOf({
  read,
  since,
  boundMilliseconds,
}: {
  readonly read: FirstAnswers;
  readonly since: number;
  readonly boundMilliseconds: number;
},): string {
  /**
   The answers the reading holds.
   */
  const answers: number[] = [];
  for (const run of read.runs) {
    if (run.reading
      .kind
      === 'answered') {
      answers.push(run.reading
        .answerMilliseconds,);
    }
  }
  /**
   The count over the bound: a run that answered past it, and a run whose wait has already passed it.
   */
  const over = read.runs
    .filter(function overTheBound(run,) {
      return pastTheBound({
        run,
        boundMilliseconds,
      },);
    },)
    .length;
  /**
   The count of runs the reading holds.
   */
  const count = read.runs
    .length;
  /**
   The slowest answer, or that the reading holds none.
   */
  const slowest = (answers.length === 0) ? 'none' : `${String(Math.max(...answers,),)} ms`;
  return `${String(count,)} Pi run${((count === 1) ? '' : 's')} started since ${
    new Date(since,)
      .toISOString()
  }: ${String(answers.length,)} answered, slowest ${slowest}, ${String(over,)} over the bound of ${
    String(boundMilliseconds,)
  } ms`;
}

/**
 Prints the line saying which command reads the other half of the criterion.

 @returns the sentence, which names the command and the file it reads

 @example
 ```ts
 const line = otherHalfLineOf();
 ```
 */
export function otherHalfLineOf(): string {
  return 'the other half of the criterion, whether a run ended and why, is list-runs-that-ended-since\'s reading of each '
    + 'run\'s summary.json, and no part of it is said here';
}

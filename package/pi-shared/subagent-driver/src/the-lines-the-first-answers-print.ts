/**
 The lines the command `the-first-answer-of-every-run-started-since-a-time` prints: one per run, saying when it started, its name,
 its time to first answer or that it gave none, and whether that is over the bound the search's criterion gives; one per reason
 counting what the reading left out of the runs folder; one per left-out name when the caller asks for them; one holding the counts;
 and one naming the command that reads the other half of the criterion.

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
 Prints one line per reason, each holding how many names the reading left out for it and no name at all: a reader who wants the
 names asks the command for them, and a count is what a level's hour is read by.

 @param leftOut - the names left out, and why each was

 @returns the lines, one per reason in the order the reasons first appear, or empty text when nothing was left out

 @example
 ```ts
 const lines = leftOutLineOf({ leftOut: [{ folder: 'a-batch.json', why: 'it is no folder, so it is no run' }] });
 ```
 */
export function leftOutLineOf({ leftOut, }: { readonly leftOut: readonly RunLeftOut[] },): string {
  if (leftOut.length === 0) {
    return '';
  }
  /**
   How many names were left out for each reason, in the order the reasons first appear.
   */
  const byReason = new Map<string, number>();
  for (const name of leftOut) {
    byReason.set(
      name.why,
      (byReason.get(name.why,) ?? 0) + 1,
    );
  }
  /**
   One line per reason, because a reason is what a reader acts on.
   */
  const lines: string[] = [];
  for (const [why, count,] of byReason) {
    /**
     Whether the line speaks of one name or more.
     */
    const names = `name${((count === 1) ? '' : 's')}`;
    lines.push(`left out ${String(count,)} ${names} of the runs folder because ${why}`,);
  }
  return lines.join('\n',);
}

/**
 Prints every name the reading left out, one to a line, each with the reason it was left out.

 The command prints these only when its caller asks for them: a level's hour is read by the count, and a person who needs to know
 which names they were names them here rather than reading them out of a line that also holds a count.

 @param leftOut - the names left out, and why each was

 @returns one line per name, tab-separated into the name and its reason, or empty text when nothing was left out

 @example
 ```ts
 const lines = leftOutNameLinesOf({ leftOut: [{ folder: 'a-batch.json', why: 'it is no folder, so it is no run' }] });
 ```
 */
export function leftOutNameLinesOf({ leftOut, }: { readonly leftOut: readonly RunLeftOut[] },): string {
  return leftOut.map(function lineOf(name,) {
    return `${name.folder}\t${name.why}`;
  },)
    .join('\n',);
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
  return 'the other half of the criterion, whether a run ended on a disk error, is list-runs-that-ended-since\'s reading of '
    + 'each run\'s summary.json';
}

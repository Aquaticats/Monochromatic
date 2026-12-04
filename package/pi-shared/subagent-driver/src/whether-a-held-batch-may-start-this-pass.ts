/**
 Whether a held batch may start in this pass: the test the starter of held batches puts to the writer pools before it takes the
 next held batch out of the queue.

 A batch started by hand goes into the writer pool whatever the pool is doing, and on 2026-12-01 the pool cut runs faster than the
 rounds going could use it. A new batch may start only when the pool has cut no run in the last quarter of an hour (the same count
 the resume loop paces itself by), the resume loop left no cut round waiting in its last pass, and fewer rounds run than the
 session's ceiling: a round that was cut holds a rented machine and half-done work, so it goes before a round not begun, and a pool
 nobody bounded took the session's rounds from twenty-five to four on 2026-12-02.

 The answer is two lines: `yes` or `no`, then one line that says why. Every part of it is read from a file, a runs folder and the
 service manager, so a test hands each one over.

 @module
 */

import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';

import {
  readdir,
  readFile,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { roundsGoingOf, } from './a-batch-started-in-turn.ts';
import { errorCodeOf, } from './error-code-of.ts';
import type {
  CommandOutput,
  RunCommand,
} from './run-command.ts';
import { unitStateNow, } from './the-line-a-launcher-ends-with.ts';

/**
 The window the pool's cuts are counted over, in seconds: the resume loop's own window, which is the count it paces itself by.
 */
export const CUT_WINDOW_SECONDS = 900;

/**
 How old the resume loop's newest line about a cut round may be, in seconds, and still say what its last pass found. The loop
 writes a line a pass when a cut round waits, and a pass comes every five minutes or so; the window is that plus the room a
 loaded host adds.
 */
export const CUT_LINE_AGE_SECONDS = 420;

/**
 The count of rounds running at which this gate refuses a held batch, which a session sets with `--ceiling-rounds`.

 Twenty is the count the record of 2026-12-02 states, from the session's own tools: the loop that starts cut rounds again now starts
 none in the five minutes after a cut, then up to six a pass, "and never past twenty rounds running, where it had started none for a
 quarter of an hour and then two a pass", and "neither it nor the starter of held batches goes past twenty rounds running"
 (`doc/troubleshooting/pi-virtual-writer-a-request-that-finds-every-member-held-ends-the-run.md`, "What a day of rounds showed on
 2026-12-02, measured at 2026-12-02T21:23:30-05:00";
 `doc/handover/cli-git-rust-implementation.md`, the entry of 2026-12-02T21:23:30-05:00). That day the virtual writer ended 41 runs of
 the session's rounds on one state, 19 of them within three minutes, "which left four rounds running of twenty-five"
 (`doc/handover/questions-for-the-owner.md`, the same entry).

 The session's own scratch script later read 22 from seven readings of 2026-12-02T23:37:50, and no record of this repository holds
 that measurement. So twenty is the record's count and not a measurement this code made: a session sets the number from the unit's
 command line rather than this package inventing one.
 */
export const CEILING_ROUNDS = 20;

/**
 Seconds in one minute, which a window is printed in.
 */
const SECONDS_PER_MINUTE = 60;

/**
 The words `systemctl` is given for the rounds running, which is the listing `roundsGoingOf` counts and the question
 `start-held-batches-at-the-writers-pace.ts` puts with the same words.
 */
const RUNNING_UNITS_WORDS: readonly string[] = [
  '--user',
  'list-units',
  '--type=service',
  '--state=running',
  '--no-legend',
  '--plain',
];

/**
 The two answers a pass was refused by a provider with, which the pool's cuts are counted by. Both are the producers' own text: a
 virtual writer whose every member is held ends a run with `There is no eligible writer-pool member: ` and a clause per member
 (`doc/troubleshooting/pi-virtual-writer-a-request-that-finds-every-member-held-ends-the-run.md`), and a flex pool refuses a
 request over its account's limit with `concurrent flex request limit` in the provider's own 429 body
 (`src/retries-of-a-model-error.unit.test.ts`).
 */
export const CUT_TEXTS: readonly string[] = [
  'no eligible writer-pool member',
  'concurrent flex request limit',
];

/**
 Says whether the error a run ended on is one of the two a pass counts a cut by, which is the one test a cut is told by: the
 provider's own text, wherever it stands in the error.

 @param modelError - the error a run ended on, or an empty string for a run that named none

 @returns whether the pool cut that run

 @example
 ```ts
 const cut = cutByItsError({ modelError: '429: {"message":"You\'ve hit your concurrent flex request limit"}' },);
 ```
 */
export function cutByItsError({ modelError, }: { readonly modelError: string },): boolean {
  return CUT_TEXTS.some(function refuses(wanted,) {
    return modelError.includes(wanted,);
  },);
}

/**
 What one pass of the starter asks its gate for.
 */
export type GateRequest = {
  /**
   The runs folder whose summaries say how each run ended.
   */
  readonly runsFolder: string;

  /**
   The resume loop's log.
   */
  readonly resumeLog: string;

  /**
   The resume loop's unit, as systemd knows it.
   */
  readonly resumeUnit: string;

  /**
   The clock the window and the line's age are read from.
   */
  readonly nowSeconds: number;

  /**
   The window the pool's cuts are counted over.
   */
  readonly windowSeconds: number;

  /**
   How old the resume loop's line may be and still speak for its last pass.
   */
  readonly lineAgeSeconds: number;
};

/**
 One run folder's summary, as the gate reads it.
 */
export type ReadSummary = {
  /**
   When the driver last wrote the summary, in seconds, or nothing when the folder holds none.
   */
  readonly writtenAtSeconds?: number;

  /**
   The error the provider answered the run with, when it ended on one.
   */
  readonly modelError?: string;
};

/**
 Counts the pool's cuts among the summaries written inside the window.

 @param summaries - the summaries of the runs folder

 @param nowSeconds - the clock the window is read from

 @param windowSeconds - the window's length

 @returns how many runs the pool cut

 @example
 ```ts
 const cuts = cutsInWindow({ summaries: [{ writtenAtSeconds: 10, modelError: 'concurrent flex request limit', },], nowSeconds: 20, windowSeconds: 900 },);
 ```
 */
export function cutsInWindow({
  summaries,
  nowSeconds,
  windowSeconds,
}: {
  readonly summaries: readonly ReadSummary[];
  readonly nowSeconds: number;
  readonly windowSeconds: number;
},): number {
  return summaries
    .filter(function isInsideTheWindow(summary,) {
      return (summary.writtenAtSeconds !== undefined) && (summary.writtenAtSeconds >= (nowSeconds - windowSeconds));
    },)
    .filter(function isACut(summary,) {
      /**
       The error the run ended on, which is empty when it ended on none.
       */
      const error = summary.modelError ?? '';
      return cutByItsError({ modelError: error, },);
    },)
    .length;
}

/**
 The words the resume loop's line about a cut round holds, which are its own: a time, then the pool's count, then how many of the
 cut rounds it kept.
 */
const CUT_LINE_LEAD = ' the pool cut ';

/**
 The words before the two counts a cut round's line keeps.
 */
const KEPT_LEAD = ' keeps ';

/**
 The words between the two counts.
 */
const OF_LEAD = ' of ';

/**
 The words after the second count.
 */
const ROUNDS_TAIL = ' round';

/**
 What one of the resume loop's lines says about a cut round.
 */
type CutRoundLine = {
  /**
   The time the line was written, as it wrote it.
   */
  readonly writtenAt: string;

  /**
   How many cut rounds the loop kept.
   */
  readonly kept: number;

  /**
   How many cut rounds there were.
   */
  readonly ofRounds: number;
};

/**
 Reads the first number at the start of one text.

 @param text - the text to read

 @returns the number and where it ends, or nothing when the text begins with no number

 @example
 ```ts
 const read = numberAt({ text: '12 round(s)' },);
 ```
 */
function numberAt({ text, }: { readonly text: string },): {
  readonly number?: number;
  readonly end: number;
} {
  /**
   Where the digits end, which is the first place a character is no digit, or the text's length when every character is one.
   */
  const firstNoDigit = text
    .split('',)
    .findIndex(function isNoDigit(character,) {
      return (character < '0') || (character > '9');
    },);
  /**
   The end of the digits.
   */
  const end = (firstNoDigit === (-1)) ? text.length : firstNoDigit;
  if (end === 0) {
    return { end, };
  }
  return {
    number: Number(text.slice(
      0,
      end,
    ),),
    end,
  };
}

/**
 Reads what one line of the resume loop's log says about a cut round, from the words the loop itself writes.

 @param line - one line of the log

 @returns what it says, or nothing when it is no line about a cut round

 @example
 ```ts
 const read = readOfCutRoundLine({ line: '2026-12-01T21:04:00Z the pool cut 3 run(s) and keeps 1 of 3 round(s) after the loop' },);
 ```
 */
function readOfCutRoundLine({ line, }: { readonly line: string },): { readonly cut?: CutRoundLine } {
  /**
   Where the line's own words about a cut begin.
   */
  const cut = line.indexOf(CUT_LINE_LEAD,);
  if (cut <= 0) {
    return {};
  }
  /**
   Where the counted rounds begin.
   */
  const kept = line.indexOf(
    KEPT_LEAD,
    cut,
  );
  if (kept === (-1)) {
    return {};
  }
  /**
   How many rounds the loop kept, as the line writes it.
   */
  const keptCount = numberAt({ text: line.slice(kept + KEPT_LEAD.length,), },);
  if (keptCount.number === undefined) {
    return {};
  }
  /**
   Where the kept count ends, and where the two numbers' words begin.
   */
  const afterKept = kept + KEPT_LEAD.length
    + keptCount.end;
  if (!line.startsWith(
    OF_LEAD,
    afterKept,
  )) {
    return {};
  }
  /**
   How many cut rounds there were, as the line writes it.
   */
  const ofCount = numberAt({ text: line.slice(afterKept + OF_LEAD.length,), },);
  if (ofCount.number === undefined) {
    return {};
  }
  if (!line.startsWith(
    ROUNDS_TAIL,
    afterKept + OF_LEAD.length
      + ofCount.end,
  )) {
    return {};
  }
  return {
    cut: {
      writtenAt: line.slice(
        0,
        cut,
      ),
      kept: keptCount.number,
      ofRounds: ofCount.number,
    },
  };
}

/**
 Reads what the resume loop's newest line about a cut round says, when its last pass left one waiting.

 @param lines - the log's lines

 @param nowSeconds - the clock the line's age is read from

 @param lineAgeSeconds - how old the line may be and still speak for the loop's last pass

 @returns how many cut rounds the loop kept waiting, and the words a reader is given when it kept none

 @example
 ```ts
 const waiting = waitingRoundsOf({ lines: ['2026-12-01T16:04:01-05:00 the pool cut 3 run(s) and keeps 1 of 3 round(s) after the loop',], nowSeconds: Date.parse('2026-12-01T21:04:30Z') / 1_000, lineAgeSeconds: 420 },);
 ```
 */
export function waitingRoundsOf({
  lines,
  nowSeconds,
  lineAgeSeconds,
}: {
  readonly lines: readonly string[];
  readonly nowSeconds: number;
  readonly lineAgeSeconds: number;
},): {
  readonly waiting: number;
  readonly said: string;
} {
  /**
   What the last pass said, when it said anything about a cut round.
   */
  const kept = 'the resume loop wrote no line about a cut round in its last pass';
  for (let index = lines.length - 1; index >= 0; index -= 1) {
    /**
     The line at this place, which this reads from the newest one back.
     */
    const line = lines[index] ?? '';
    /**
     What the line says, when it is a line about a cut round.
     */
    const { cut: read, } = readOfCutRoundLine({ line, },);
    if (read === undefined) {
      continue;
    }
    /**
     How long ago the line was written, in seconds.
     */
    const age = nowSeconds - (new Date(read.writtenAt,).getTime() / MILLISECONDS_PER_SECOND);
    if (age > lineAgeSeconds) {
      return {
        waiting: 0,
        said: kept,
      };
    }
    return {
      waiting: read.ofRounds - read.kept,
      said: `the resume loop's last pass kept ${String(read.kept,)} of ${String(read.ofRounds,)} cut round(s)`,
    };
  }
  return {
    waiting: 0,
    said: kept,
  };
}

/**
 Reads whether a pass may start a held batch.

 @param cuts - how many runs the pool cut inside the window

 @param waiting - how many cut rounds the resume loop kept in its last pass

 @param rounds - how many rounds are running, or what the service manager said instead of a count

 @param ceiling - the count of rounds running at which no batch may start

 @param resumeLoopActive - whether the resume loop's unit is active

 @returns whether a batch may start

 @example
 ```ts
 const yes = mayStartThisPass({ cuts: 0, waiting: 0, rounds: { running: 19 }, ceiling: 20, resumeLoopActive: true },);
 ```
 */
export function mayStartThisPass({
  cuts,
  waiting,
  rounds,
  ceiling,
  resumeLoopActive,
}: {
  readonly cuts: number;
  readonly waiting: number;
  readonly rounds: RoundsRunning;
  readonly ceiling: number;
  readonly resumeLoopActive: boolean;
},): boolean {
  return (cuts === 0)
    && (waiting === 0)
    && ('running' in rounds)
    && (rounds.running < ceiling)
    && resumeLoopActive;
}

/**
 Reads the line that says why a pass answered what it did.

 @param cuts - how many runs the pool cut inside the window

 @param windowSeconds - the window those cuts were counted over

 @param said - what the resume loop's newest line about a cut round said, or the words for its silence

 @param rounds - how many rounds are running, or what the service manager said instead of a count

 @param ceiling - the count of rounds running at which no batch may start

 @param resumeLoopActive - whether the resume loop's unit is active

 @returns the line

 @example
 ```ts
 const line = whyLineOf({ cuts: 0, windowSeconds: 900, said: 'the resume loop wrote no line about a cut round in its last pass', rounds: { running: 20 }, ceiling: 20, resumeLoopActive: true },);
 ```
 */
export function whyLineOf({
  cuts,
  windowSeconds,
  said,
  rounds,
  ceiling,
  resumeLoopActive,
}: {
  readonly cuts: number;
  readonly windowSeconds: number;
  readonly said: string;
  readonly rounds: RoundsRunning;
  readonly ceiling: number;
  readonly resumeLoopActive: boolean;
},): string {
  /**
   The count of rounds running and the ceiling, or what the service manager answered instead of a count.
   */
  const counts = ('running' in rounds)
    ? `${String(rounds.running,)} round(s) are running and the ceiling is ${String(ceiling,)}`
    : `the rounds running could not be read (${rounds.said}), and the ceiling is ${String(ceiling,)}`;
  return `the pool cut ${String(cuts,)} run(s) in the last ${String(Math.trunc(windowSeconds / SECONDS_PER_MINUTE,),)} minutes; ${said}; ${counts}; the resume loop is ${resumeLoopActive ? 'active' : 'not answering'}`;
}

/**
 The name the driver writes a run's summary under.
 */
const SUMMARY_FILE_NAME = 'summary.json';

/**
 Reads the summaries written inside the window, with the error each run ended on.

 A summary outside the window is not read at all: the runs folder holds thousands of them, and a pass of the starter asks this
 question every five minutes.

 @param runsFolder - the folder the driver writes one run folder per run into

 @param nowSeconds - the clock the window is read from

 @param windowSeconds - the window's length

 @returns the summaries written inside the window

 @example
 ```ts
 const summaries = await summariesInWindow({ runsFolder: '/runs', nowSeconds: 100, windowSeconds: 900 },);
 ```
 */
export async function summariesInWindow({
  runsFolder,
  nowSeconds,
  windowSeconds,
}: {
  readonly runsFolder: string;
  readonly nowSeconds: number;
  readonly windowSeconds: number;
},): Promise<readonly ReadSummary[]> {
  /**
   The entries of the runs folder.
   */
  const entries = await readdir(
    runsFolder,
    { withFileTypes: true, },
  );
  /**
   The summaries written inside the window, one per run folder.
   */
  const read = await Promise.all(entries
    .filter(function isARunFolder(entry,) {
      return entry.isDirectory();
    },)
    .map(async function readOne(entry,): Promise<{ readonly summary?: ReadSummary }> {
      /**
       The run's summary. A file a run folder does not hold yet is a run still going, which is no cut.
       */
      const file = join(
        runsFolder,
        entry.name,
        SUMMARY_FILE_NAME,
      );
      try {
        /**
         When the driver last wrote the summary, in seconds.
         */
        const written = await stat(file,);
        if (written.mtimeMs < ((nowSeconds - windowSeconds) * MILLISECONDS_PER_SECOND)) {
          return {};
        }
        /**
         The summary as the driver wrote it.
         */
        const summary: unknown = JSON.parse(await readFile(
          file,
          'utf8',
        ),);
        /**
         The error the run ended on, when the summary names one.
         */
        const modelError = ((typeof summary) === 'object') && (summary !== null)
          && ('modelError' in summary)
          && ((typeof summary.modelError) === 'string')
          ? summary.modelError
          : '';
        return {
          summary: {
            writtenAtSeconds: Math.floor(written.mtimeMs / MILLISECONDS_PER_SECOND,),
            modelError,
          },
        };
      }
      catch (error) {
        // A summary that is not there is a run still going, and one that is not whole is no evidence of a cut: the run it
        // describes was not read as one by the pool, so counting it would hold every batch for ever.
        if (
          (errorCodeOf(error,) === 'ENOENT')
            || (error instanceof SyntaxError)
        ) {
          return {};
        }
        throw error;
      }
    },));
  return read.flatMap(function summaryOf(readOne,) {
    return (readOne.summary === undefined) ? [] : [readOne.summary,];
  },);
}

/**
 What the service manager answered about the rounds running: the count it listed, or the words for an answer that names no count.

 One of the two is always there, and neither is an absence this code invents: a count nobody could read is never a count of zero.
 */
export type RoundsRunning =
  | { readonly running: number }
    | { readonly said: string };

/**
 Reads what the service manager answered a failed listing with, in words the gate's one line can print.

 @param answered - what the listing command answered

 @returns what it said, or why it never ran

 @example
 ```ts
 const said = managerAnswerIn({ answered: { status: 1, stdout: '', stderr: 'Failed to connect to bus\n' } },);
 ```
 */
function managerAnswerIn({ answered, }: { readonly answered: CommandOutput },): string {
  if (answered.problem !== undefined) {
    return `systemctl could not be run (${answered.problem})`;
  }
  /**
   Its first line, which is where a manager that cannot answer says why.
   */
  const [firstLine = '',] = answered.stderr
    .split('\n',);
  /**
   That line, without the space around it.
   */
  const complaint = firstLine.trim();
  /**
   The status it ended with.
   */
  const status = `systemctl exited ${String(answered.status,)}`;
  return (complaint === '') ? status : `${status}: ${complaint}`;
}

/**
 Reads how many rounds are running now, from the manager that holds them, which is the same seam `unitStateNow` asks a unit's state
 through.

 A listing the manager did not answer is no count at all: its silence is never read as no rounds running, which would be a `yes` at
 a pool nobody can see.

 @param run - how a command is run, which a test replaces

 @returns the count it listed, or what it answered instead

 @example
 ```ts
 const rounds = await roundsRunningNow({ run: runCommandWithChildProcess },);
 ```
 */
export async function roundsRunningNow({
  run,
}: {
  readonly run: RunCommand;
},): Promise<RoundsRunning> {
  /**
   What the manager answered the listing with.
   */
  const listed = await run({
    command: 'systemctl',
    words: RUNNING_UNITS_WORDS,
  },);
  if (listed.status !== 0) {
    return { said: managerAnswerIn({ answered: listed, },), };
  }
  return { running: roundsGoingOf({ listing: listed.stdout, },), };
}

/**
 Reads the state the service manager gives one unit, which is what tells a gate that the resume loop answers at all.

 @param run - how a command is run, which a test replaces

 @param resumeUnit - the resume loop's unit, as systemd knows it

 @returns whether the unit is active

 @example
 ```ts
 const active = await resumeLoopIsActive({ run: runCommandWithChildProcess, resumeUnit: 'pi-resume.service', },);
 ```
 */
export async function resumeLoopIsActive({
  run,
  resumeUnit,
}: {
  readonly run: RunCommand;
  readonly resumeUnit: string;
},): Promise<boolean> {
  return (await unitStateNow({
    run,
    unitName: resumeUnit.endsWith('.service',) ? resumeUnit : `${resumeUnit}.service`,
  },)) === 'active';
}

/**
 One pass of the loop that starts the rounds a provider cut again, and names every running round whose feed has been silent: the
 lines that pass writes, the numbers the gate of held batches reads out of them, and the rounds it finds silent.

 The loop was the session's scratch script `resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes.sh.txt`,
 under `~/temp/agent`, which the day-old cleaner removes. The session's answer of 2026-12-07 kept it away from the rounds that
 ended idle with a branch that conflicts with `main` (`doc/handover/questions-for-the-owner.md`, the entry of
 2026-12-07T11:20:03-05:00): only the resume of a provider-cut round becomes a command, and the helper for the other kind of
 round is absent until a session records its rule (`gh issue view 6893`).

 A round the pool cut stays with this loop, so no branch ever has two writers, and a round the pool cuts still ends and is started
 again here (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`).

 The line a pass writes about the cut rounds is not free to change: `say-whether-a-held-batch-may-start-this-pass` reads it from
 the log's newest line back, and `waitingRoundsOf` in `whether-a-held-batch-may-start-this-pass.ts` takes the two numbers out of
 the words ` the pool cut `, ` keeps `, ` of ` and ` round`. A line of another shape reads as no round waiting, which lets a held
 batch start, so the numbers are printed by this module in that shape and a pass that may start none prints `keeps 0 of N`, never
 the pace command's own words for a list left whole.

 @module
 */

import {
  appendFile,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { errorCodeOf, } from './error-code-of.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import type {
  CommandOutput,
  RunCommand,
} from './run-command.ts';
import {
  NO_RUN_FOLDER,
  latestRunFolderOf,
} from './run-folder-of-a-unit.ts';
import { runNameOfUnit, } from './running-pi-units.ts';
import { firstWordOf, } from './text-of-an-option.ts';
import { complaintAndStatusOf, } from './the-complaint-of-a-failed-command.ts';
import { isoSecondsOf, } from './the-clock-a-reading-carries.ts';
import { feedOfARunningRun, } from './turns-of-running-runs.ts';

//region Constants

/**
 Seconds between two passes, which is the session's unit's own five-minute timetable and the interval the script slept.
 */
export const PASS_SECONDS = 300;

/**
 How long one run of the command may last, in seconds, when the caller names none: a day, which is the longest a batch's own unit
 may last, so the loop is never the thing that ends before the work it started.

 The caller's own bound is what decides this: the session's unit gives the loop the unit's `RuntimeMaxUSec`.
 */
export const RUN_DEADLINE_SECONDS = 86_400;

/**
 How long a running round's feed may stay unwritten before the loop names the round, in seconds: forty-five minutes, which is the
 session's own mark and the one its record states.

 The record (`doc/handover/cli-git-rust-implementation.md`, section "How the work is run now", where the loop's own paragraphs
 say what it does), its three lines joined:

 > It also writes one line,
 > to `silent-rounds.txt` in the watches' folder,
 > for a running round whose feed has been silent for 45 minutes.
 */
export const SILENT_ROUND_SECONDS = 2_700;

/**
 How long one command the loop starts may take before the loop ends it, in seconds.
 */
export const COMMAND_SECONDS = 300;

/**
 Seconds in one minute, which a silence is printed in.
 */
const SECONDS_PER_MINUTE = 60;

/**
 The prefix of every unit a run of this machine is started as.
 */
const PI_UNIT_PREFIX = 'pi-';

/**
 The name of a run's feed inside its run folder.
 */
const FEED_FILE_NAME = 'feed.jsonl';

/**
 The words `systemctl` is given for the rounds running: the listing the script read, with the flag every `systemctl` of an
 unattended command carries.
 */
const RUNNING_UNITS_WORDS: readonly string[] = [
  '--user',
  '--no-ask-password',
  'list-units',
  '--type=service',
  '--state=running',
  '--no-legend',
  '--plain',
];

/**
 The start of the line `resume-every-round-a-provider-error-ended` prints for each round it resumes.
 */
const RESUMES_LEAD = 'resumes:';

/**
 The start of the line that names the batch list the rounds it named are written to.
 */
const BATCH_LEAD = 'BATCH ';

/**
 The words a silent round's line carries, which are the script's own.
 */
const SILENT_LEAD = 'A RUNNING ROUND HAS BEEN SILENT FOR';

//endregion Constants

//region What one pass of the resume command said

/**
 What the resume command of this package said about the rounds a provider error ended.
 */
export type ResumeAnswer = {
  /**
   How many rounds it named, which is how many entries the batch list it wrote holds.
   */
  readonly rounds: number;

  /**
   The batch list's name, as its `BATCH` line printed it, absent when it wrote no such line.
   */
  readonly batch?: string;
};

/**
 Reads what `resume-every-round-a-provider-error-ended` printed: the rounds it named, and the batch list it wrote for them.

 A pass that names no round prints `nothing to resume`, which is a line of its own and no batch: the numbers a cut round's line
 carries are then printed by nobody, and the gate reads the loop's silence rather than a count of nothing.

 @param printed - what the command printed on its standard output

 @returns the count of rounds it named and the batch it wrote

 @example
 ```ts
 const answer = resumeAnswerOf({ printed: 'resumes: a | ended 17:50\nBATCH rounds-resumed-at-175045\n' },);
 ```
 */
export function resumeAnswerOf({ printed, }: { readonly printed: string },): ResumeAnswer {
  /**
   The lines that hold something, in the order the command printed them.
   */
  const lines = printed.split('\n',)
    .map(function trimmed(line,) {
      return line.trim();
    },)
    .filter(function saysSomething(line,) {
      return line !== '';
    },);
  /**
   The line that names the batch list, when the command wrote one.
   */
  const named = lines.find(function namesTheBatch(line,) {
    return line.startsWith(BATCH_LEAD,);
  },);
  /**
   The lines that name one round each.
   */
  const resumed = lines.filter(function resumesOne(line,) {
    return line.startsWith(RESUMES_LEAD,);
  },);
  return {
    rounds: resumed.length,
    ...((named === undefined) ? {} : { batch: named.slice(BATCH_LEAD.length,), }),
  };
}

//endregion What one pass of the resume command said

//region The lines a pass writes

/**
 Reads the line a pass writes about the cut rounds of the batch list it was given, in the shape the gate of held batches reads.

 The two counts are the rounds this pass keeps for starting and the rounds the list held before the pass cut it, so a pass that
 may start none of them prints `keeps 0 of <the rounds it held>` and the gate answers that all of them wait.

 @param at - the clock reading the line is written at

 @param why - the pace command's own line that says why it answered what it did, which begins `the pool cut`

 @param file - the batch list's path

 @param kept - how many of its rounds this pass keeps for starting

 @param ofRounds - how many rounds it held before this pass cut it

 @returns the line, which the gate of held batches reads as `kept` of `ofRounds`

 @example
 ```ts
 const line = cutLineOf({ at: new Date('2026-12-07T19:00:00-05:00'), why: 'the pool cut 0 run(s) in the last 5 minutes; this pass starts at most 2', file: '/runs/batch-of-2026-12-07-a.json', kept: 2, ofRounds: 3 },);
 ```
 */
export function cutLineOf({
  at,
  why,
  file,
  kept,
  ofRounds,
}: {
  readonly at: Date;
  readonly why: string;
  readonly file: string;
  readonly kept: number;
  readonly ofRounds: number;
},): string {
  return `${isoSecondsOf(at,)} ${why}; the batch list ${file} keeps ${String(kept,)} of ${String(ofRounds,)} round(s)`;
}

/**
 Reads the line a pass writes when the pace command left the whole list for the pass after it: the two numbers are in
 {@link cutLineOf}'s line, and this says in words that nothing of the list started.

 @param at - the clock reading the line is written at

 @param file - the batch list's path

 @param ofRounds - how many rounds it holds

 @returns the line

 @example
 ```ts
 const line = keepingNoneLineOf({ at: new Date('2026-12-07T19:00:00-05:00'), file: '/runs/batch-of-2026-12-07-a.json', ofRounds: 3 },);
 ```
 */
export function keepingNoneLineOf({
  at,
  file,
  ofRounds,
}: {
  readonly at: Date;
  readonly file: string;
  readonly ofRounds: number;
},): string {
  return `${isoSecondsOf(at,)} this pass starts none of the ${String(ofRounds,)} round(s) of ${file}, and the list is left whole for the next pass`;
}

/**
 Reads the line a pass writes when the resume command answered that it found nothing and printed no line of its own about it.

 The resume command prints `nothing to resume` for such a pass, and this command prints every line of that command whole; this line
 is for the case a later shape of that command, or a stand-in, answers with silence, so that a pass which resumes nothing is never
 silence in the log. A reader of this loop's log cannot tell a pass that found nothing from a pass that never ran, unless the pass
 says so.

 @param at - the clock reading the line is written at

 @returns the line

 @example
 ```ts
 const line = resumeCommandSaidNothingLineOf({ at: new Date('2026-12-07T19:00:00-05:00') },);
 ```
 */
export function resumeCommandSaidNothingLineOf({ at, }: { readonly at: Date },): string {
  return `${isoSecondsOf(at,)} the resume command printed no line at all, so this pass found nothing to resume and starts nothing`;
}

/**
 Reads the line a pass writes when the launcher it started ended without starting its batch.

 @param at - the clock reading the line is written at

 @param batch - the batch list's name

 @param reason - why it did not start, as the launcher's own words give it

 @returns the line

 @example
 ```ts
 const line = batchNotStartedLineOf({ at: new Date('2026-12-07T19:00:00-05:00'), batch: 'a', reason: 'Error: Cannot find module /x.ts' },);
 ```
 */
export function batchNotStartedLineOf({
  at,
  batch,
  reason,
}: {
  readonly at: Date;
  readonly batch: string;
  readonly reason: string;
},): string {
  return `${isoSecondsOf(at,)} NOT STARTED: ${batch} (${reason}); nothing was started for it, and the next pass resumes its rounds again`;
}

/**
 Reads the line a pass writes when the rounds of the list it was asked to start could not be counted, which is the pass that
 starts nothing and says so.

 The line still carries the shape the gate reads, with no round kept: a loop that cannot count is no loop that found nothing
 waiting, and a held batch must not start on its silence.

 @param at - the clock reading the line is written at

 @param said - what the counting met, in one line

 @param file - the batch list's path, or the pattern its name is under when no list was found

 @param ofRounds - how many rounds the pass was asked to resume

 @returns the line

 @example
 ```ts
 const line = uncountedBatchLineOf({ at: new Date('2026-12-07T19:00:00-05:00'), said: 'systemctl exited 1', file: '/runs/batch-of-*-a.json', ofRounds: 3 },);
 ```
 */
export function uncountedBatchLineOf({
  at,
  said,
  file,
  ofRounds,
}: {
  readonly at: Date;
  readonly said: string;
  readonly file: string;
  readonly ofRounds: number;
},): string {
  return `${isoSecondsOf(at,)} the pool cut could not be counted (${said}); the batch list ${file} keeps 0 of ${String(ofRounds,)} round(s)`;
}

/**
 Reads the line a pass writes when it could not read the batch list the resume command named.

 @param at - the clock reading the line is written at

 @param file - the batch list's path

 @param said - what reading it met, in one line

 @returns the line

 @example
 ```ts
 const line = batchListUnreadableLineOf({ at: new Date('2026-12-07T19:00:00-05:00'), file: '/runs/batch-of-2026-12-07-a.json', said: 'ENOENT: no such file' },);
 ```
 */
export function batchListUnreadableLineOf({
  at,
  file,
  said,
}: {
  readonly at: Date;
  readonly file: string;
  readonly said: string;
},): string {
  return `${isoSecondsOf(at,)} the batch list ${file} could not be read (${said}), so this pass starts none of its rounds`;
}

/**
 Reads the line a pass writes for a running round whose feed has been silent, in the words the script wrote it.

 @param at - the clock reading the line is written at

 @param silenceSeconds - how long the round's feed has been unwritten

 @param name - the round's name

 @returns the line

 @example
 ```ts
 const line = silentRoundLineOf({ at: new Date('2026-12-07T19:00:00-05:00'), silenceSeconds: 2_760, name: 'a-round' },);
 ```
 */
export function silentRoundLineOf({
  at,
  silenceSeconds,
  name,
}: {
  readonly at: Date;
  readonly silenceSeconds: number;
  readonly name: string;
},): string {
  /**
   The silence in whole minutes, which is the unit the script printed it in.
   */
  const minutes = Math.trunc(silenceSeconds / SECONDS_PER_MINUTE,);
  return `${isoSecondsOf(at,)} ${SILENT_LEAD} ${String(minutes,)} MINUTES: ${name}`;
}

/**
 Reads what a failed command said, in one line: the reason it never ran, or the status it exited with and the first and the last
 thing it printed.

 @param answered - what the command answered

 @returns the line

 @example
 ```ts
 const said = whatAFailedCommandSaid({ answered: { status: 1, stdout: '', stderr: 'fatal: no remote\n' } },);
 ```
 */
export function whatAFailedCommandSaid({ answered, }: { readonly answered: CommandOutput },): string {
  return answered.problem ?? complaintAndStatusOf({ answered, },);
}

//endregion The lines a pass writes

//region The rounds whose feed fell silent

/**
 One running round whose feed has not been written for longer than {@link SILENT_ROUND_SECONDS}.
 */
export type SilentRound = {
  /**
   The round's name, which is its unit's name without the prefix and the suffix.
   */
  readonly name: string;

  /**
   How long its feed has been silent, in seconds.
   */
  readonly silenceSeconds: number;
};

/**
 What one pass read of the rounds running: the ones whose feed fell silent, and what it met where it could not tell.
 */
export type SilentRounds = {
  /**
   The rounds that are silent, in the order the service manager listed them.
   */
  readonly rounds: readonly SilentRound[];

  /**
   What a read met that kept this pass from telling, in one line, absent when every read answered.
   */
  readonly said?: string;
};

/**
 One running round's silence, or what reading it met.
 */
type SilenceRead = {
  /**
   The round, when its feed has been silent for longer than the mark.
   */
  readonly round?: SilentRound;

  /**
   What reading its feed met, when it could not be read.
   */
  readonly said?: string;
};

/**
 Reads the names of the rounds running, out of the listing the service manager gives: every unit whose name begins `pi-`, with the
 prefix and the `.service` suffix taken off.

 @param listing - what `systemctl list-units` printed, one unit a line

 @returns the rounds' names, in the order it printed them

 @example
 ```ts
 const names = runningRoundNamesOf({ listing: 'pi-a-round.service loaded active running a run\n' },);
 ```
 */
export function runningRoundNamesOf({ listing, }: { readonly listing: string },): readonly string[] {
  return listing.split('\n',)
    .map(function trimmed(line,) {
      return line.trim();
    },)
    .filter(function isARun(line,) {
      return line.startsWith(PI_UNIT_PREFIX,);
    },)
    .map(function nameOf(line,) {
      return runNameOfUnit({ unitName: firstWordOf(line,), },);
    },);
}

/**
 A running round whose feed could not be read, so this pass cannot tell whether it is silent.
 */
export class SilentRoundUnreadableError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'SilentRoundUnreadableError';
}

/**
 Reads how long one round's feed has been silent, or nothing when the round has no feed to tell by.

 The newest attempt of the round's name is the one going now, which is what `latestRunFolderOf` answers; a round with no run
 folder and a round that has written no feed are both rounds this pass says nothing about, since a feed that is not there yet is
 no silence.

 @param runsFolder - the folder the driver writes one run folder per run into

 @param name - the round's name

 @param now - where the silence is read from, as milliseconds since the epoch

 @returns the silence in seconds, or nothing when there is no feed to read

 @throws SilentRoundUnreadableError when the round's folder is there and its feed cannot be read

 @example
 ```ts
 const silenceSeconds = await silenceOfARound({ runsFolder: '/runs', name: 'a-round', now: Date.now },);
 ```
 */
async function silenceOfARound({
  runsFolder,
  name,
  now,
}: {
  readonly runsFolder: string;
  readonly name: string;
  readonly now: () => number;
},): Promise<{ readonly silenceSeconds?: number }> {
  try {
    /**
     The folder of the attempt going now.
     */
    const folder = await latestRunFolderOf({
      runsFolder,
      runName: name,
    },);
    if (folder === NO_RUN_FOLDER) {
      return {};
    }
    /**
     What that attempt's feed says.
     */
    const { said, } = await feedOfARunningRun({
      feedFile: join(
        folder,
        FEED_FILE_NAME,
      ),
      now,
    },);
    if (said === undefined) {
      return {};
    }
    return { silenceSeconds: said.quietMilliseconds / MILLISECONDS_PER_SECOND, };
  }
  catch (error) {
    throw new SilentRoundUnreadableError(`${name}'s feed could not be read (${caughtValueText(error,)})`,);
  }
}

/**
 Reads the running rounds whose feed has been silent for longer than {@link SILENT_ROUND_SECONDS}, asking the service manager and
 the runs folder.

 @param run - how a command is run, which a test replaces

 @param runsFolder - the folder the driver writes one run folder per run into

 @param now - where the silence is read from, as milliseconds since the epoch

 @returns the silent rounds, and what a read met where it could not tell

 @example
 ```ts
 const read = await silentRoundsOf({ run: runCommandWithChildProcess, runsFolder: '/runs', now: Date.now },);
 ```
 */
export async function silentRoundsOf({
  run,
  runsFolder,
  now,
}: {
  readonly run: RunCommand;
  readonly runsFolder: string;
  readonly now: () => number;
},): Promise<SilentRounds> {
  /**
   What the service manager printed.
   */
  const listed = await run({
    command: 'systemctl',
    words: RUNNING_UNITS_WORDS,
  },);
  if (listed.status !== 0) {
    return {
      rounds: [],
      said: whatAFailedCommandSaid({ answered: listed, },),
    };
  }
  /**
   Each running round's silence, or what reading it met.
   */
  const read = await Promise.all(runningRoundNamesOf({ listing: listed.stdout, },)
    .map(async function oneRound(name,): Promise<SilenceRead> {
      try {
        /**
         How long its feed has been silent.
         */
        const { silenceSeconds, } = await silenceOfARound({
          runsFolder,
          name,
          now,
        },);
        if ((silenceSeconds === undefined) || (silenceSeconds <= SILENT_ROUND_SECONDS)) {
          return {};
        }
        return {
          round: {
            name,
            silenceSeconds,
          },
        };
      }
      catch (error) {
        // A feed one round does not answer about is said once, and the rounds beside it are still read: one unreadable folder must
        // not keep every other silent round from being named.
        if (!(error instanceof SilentRoundUnreadableError)) {
          throw error;
        }
        return { said: error.message, };
      }
    },));
  /**
   The first read that did not answer, which is the one line this pass says about it.
   */
  const complained = read.find(function complains(readOne,) {
    return readOne.said !== undefined;
  },);
  /**
   What that read met.
   */
  const said = complained?.said;
  return {
    rounds: read.flatMap(function roundOf(readOne,) {
      return (readOne.round === undefined) ? [] : [readOne.round,];
    },),
    ...((said === undefined) ? {} : { said, }),
  };
}

/**
 Says whether a round is already named in the file the silent rounds are written to.

 The file is the loop's own record and the format is the script's: one line per round, ending with the round's name after a colon.
 A round the file already names is never named again, so one silence is one line however many passes see it. The name is compared
 with what follows the last colon, so a round called `a` is not read as named by a line about `a-round`.

 @param text - the file's whole text

 @param name - the round's name

 @returns whether the file names it

 @example
 ```ts
 const named = roundIsNamedIn({ text: '2026-12-07T19:00:00-05:00 A RUNNING ROUND HAS BEEN SILENT FOR 46 MINUTES: a-round\n', name: 'a-round' },);
 ```
 */
export function roundIsNamedIn({
  text,
  name,
}: {
  readonly text: string;
  readonly name: string;
},): boolean {
  return text.split('\n',)
    .some(function namesIt(line,) {
      /**
       Where the line's last colon stands, which is where the record puts the name.
       */
      const colon = line.lastIndexOf(':',);
      if (colon === (-1)) {
        return false;
      }
      /**
       What follows that colon, which is the name the line records.
       */
      const recorded = line.slice(colon + 1,)
        .trim();
      return recorded === name;
    },);
}

/**
 Reads the file the silent rounds are written to, which a pass that has never named one has not made yet.

 @param file - the file's path

 @returns its whole text, or empty text when it is not there

 @example
 ```ts
 const text = await silentRoundsFileTextOf({ file: '/w/silent-rounds.txt' },);
 ```
 */
export async function silentRoundsFileTextOf({ file, }: { readonly file: string },): Promise<string> {
  try {
    return await readFile(
      file,
      'utf8',
    );
  }
  catch (error) {
    // A file no pass has written yet is no record at all, and one this pass may not read is the caller's to mend: both answer with
    // no round named, and the append that follows names the failure when it cannot write.
    if (errorCodeOf(error,) === 'ENOENT') {
      return '';
    }
    throw error;
  }
}

/**
 Adds one line to the file the silent rounds are written to, making it when it is not there.

 @param file - the file's path

 @param line - the line, without its line ending

 @example
 ```ts
 await nameASilentRound({ file: '/w/silent-rounds.txt', line: '2026-12-07T19:00:00-05:00 A RUNNING ROUND HAS BEEN SILENT FOR 46 MINUTES: a-round' },);
 ```
 */
export async function nameASilentRound({
  file,
  line,
}: {
  readonly file: string;
  readonly line: string;
},): Promise<void> {
  await appendFile(
    file,
    `${line}\n`,
  );
}

//endregion The rounds whose feed fell silent

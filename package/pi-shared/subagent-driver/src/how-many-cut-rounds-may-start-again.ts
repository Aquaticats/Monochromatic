/**
 How many of the cut rounds one pass of the loop that starts cut rounds again may start, and the batch list it keeps to that many.

 A round that was cut holds a rented machine and half-done work, and the member that cut it is held for a while, so a pass that
 starts every cut round again puts each of them back into a pool that is still full. The pace answers that: none in the five minutes
 after a cut, then up to the step a pass, and never past the ceiling the gate of held batches holds, which one number in this
 package owns (`CEILING_ROUNDS` in `whether-a-held-batch-may-start-this-pass.ts`).

 The window is 300 seconds, which is one pass of the loop, and longer than the two-minute hold the provider gave on 2026-12-02 that
 cut twenty-three runs (`doc/troubleshooting/pi-virtual-writer-a-request-that-finds-every-member-held-ends-the-run.md`, "What a day
 of rounds showed on 2026-12-02, measured at 2026-12-02T21:23:30-05:00"). The step is six and the ceiling twenty, from the
 session's own change of that hour: "its loop that starts cut rounds again now starts none in the five minutes after a cut, then up
 to six a pass, and never past twenty rounds running" (same section; `doc/handover/cli-git-rust-implementation.md`, the entry of
 2026-12-02T21:23:30-05:00).

 The pool's cuts are counted by the two texts the gate already counts them by, over the summaries the runs folder holds, and the
 rounds running are counted by `roundsGoingOf` from the listing the service manager gives: this module reads neither question a
 second way.

 @module
 */

import {
  rename,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  join,
} from 'node:path';
import {
  type BatchEntry,
  batchEntriesIn,
} from './batch-list.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import {
  NO_FINISHED_RUN_OF_THAT_NAME,
  newestFinishedRunOf,
  SUMMARY_FILE_NAME,
} from './newest-finished-run-of-a-name.ts';

/**
 The window a pass counts the pool's cuts over, in seconds: one pass of the loop, which is five minutes, and longer than the
 two-minute hold the provider gave on 2026-12-02 that cut twenty-three runs.

 It is not the gate's window: a held batch waits a quarter of an hour after a cut, while a pass that starts cut rounds again waits
 only the five minutes after one, which is the hold's own length.
 */
export const RESUME_WINDOW_SECONDS = 300;

/**
 How many cut rounds one pass starts again, when the pool cut nothing and the ceiling leaves room for that many.

 It is the record's "then up to six a pass", and the session's own reading of 2026-12-02 has not been measured again since the
 plugin began waiting a short window out (`commit afcd6680dc` of that evening), which the README says.
 */
export const RESUME_STEP_ROUNDS = 6;

/**
 Seconds in one minute, which a window is printed in.
 */
const SECONDS_PER_MINUTE = 60;

/**
 The character a file is dotted with while it is being written, which a launcher skips.
 */
const DOTTED = '.';

/**
 The spaces one level of a written batch list is indented by.
 */
const JSON_INDENT = 2;

/**
 A batch list this command cannot read as the list it was given.
 */
export class BatchFileError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'BatchFileError';
}

/**
 How many of the cut rounds this pass may start again.

 A cut inside the window is the five minutes after a cut, which have not passed: the pass starts none. Otherwise the ceiling bounds
 the pass as well as the pool does, and a pool with no room left starts none rather than a negative count.

 @param cuts - how many runs the pool cut inside the window

 @param rounds - how many rounds are running now

 @param ceiling - the count of rounds running at which no round starts

 @param step - the most cut rounds one pass starts when the ceiling leaves room for them

 @returns how many cut rounds this pass may start again

 @example
 ```ts
 const answer = roundsToStartAgain({ cuts: 0, rounds: 19, ceiling: 20, step: 6 },);
 ```
 */
export function roundsToStartAgain({
  cuts,
  rounds,
  ceiling,
  step,
}: {
  readonly cuts: number;
  readonly rounds: number;
  readonly ceiling: number;
  readonly step: number;
},): number {
  if (cuts > 0) {
    return 0;
  }
  return Math.max(
    0,
    Math.min(
      step,
      ceiling - rounds,
    ),
  );
}

/**
 Reads the line that says why a pass answered what it did: the cuts, the window in minutes, the rounds running, the ceiling, the
 step and the number.

 @param cuts - how many runs the pool cut inside the window

 @param windowSeconds - the window those cuts were counted over

 @param rounds - how many rounds are running now

 @param ceiling - the count of rounds running at which no round starts

 @param step - the most cut rounds one pass starts when the ceiling leaves room for them

 @param answer - how many cut rounds this pass may start again

 @returns the line

 @example
 ```ts
 const line = cutRoundsLineOf({ cuts: 0, windowSeconds: 300, rounds: 19, ceiling: 20, step: 6, answer: 1 },);
 ```
 */
export function cutRoundsLineOf({
  cuts,
  windowSeconds,
  rounds,
  ceiling,
  step,
  answer,
}: {
  readonly cuts: number;
  readonly windowSeconds: number;
  readonly rounds: number;
  readonly ceiling: number;
  readonly step: number;
  readonly answer: number;
},): string {
  /**
   The window in minutes, which is the unit the record states it in.
   */
  const minutes = Math.trunc(windowSeconds / SECONDS_PER_MINUTE,);
  /**
   What the cuts come to, which a reader needs before the counts that follow.
   */
  const counted = `the pool cut ${String(cuts,)} run(s) in the last ${String(minutes,)} minutes`;
  return (cuts > 0)
    ? `${counted}, so the ${String(minutes,)} minutes after a cut have not passed; ${String(rounds,)} round(s) are running against a ceiling of ${String(ceiling,)} and a step of ${String(step,)}; this pass starts at most ${String(answer,)}`
    : `${counted}; ${String(rounds,)} round(s) are running against a ceiling of ${String(ceiling,)} and a step of ${String(step,)}; this pass starts at most ${String(answer,)}`;
}

/**
 Reads the rounds of a batch list in the order a pass takes them: the round that has waited longest first.

 A round's wait is the moment of its newest finished run, and a round with no finished run has waited since the beginning, which is
 before every moment a run ended.

 @param entries - the batch list's entries

 @param waitedSeconds - the moment each round waited since, in seconds, by the round's name

 @returns the entries, longest wait first

 @example
 ```ts
 const ordered = longestWaitingFirst({ entries, waitedSeconds: { 'r-old': 10, 'r-new': 90 }, },);
 ```
 */
export function longestWaitingFirst({
  entries,
  waitedSeconds,
}: {
  readonly entries: readonly BatchEntry[];
  readonly waitedSeconds: Readonly<Record<string, number>>;
},): readonly BatchEntry[] {
  return entries.toSorted(function byWait(
    left: BatchEntry,
    right: BatchEntry,
  ) {
    return (waitedSeconds[left.name] ?? 0) - (waitedSeconds[right.name] ?? 0);
  },);
}

/**
 Reads the entries a pass keeps in a batch list: the longest-waiting rounds, as many as the pass may start again.

 A pass that may start none keeps the whole list, because the list is the queue a later pass starts and a file cut to nothing would
 lose every round of it. The answer already tells a launcher to start none, so the list says what waits, not what starts.

 @param entries - the batch list's entries

 @param answer - how many cut rounds this pass may start again

 @param waitedSeconds - the moment each round waited since, in seconds, by the round's name

 @returns the entries the list holds after this pass

 @example
 ```ts
 const kept = roundsKeptInBatch({ entries, answer: 6, waitedSeconds: { 'r-old': 10, 'r-new': 90 }, },);
 ```
 */
export function roundsKeptInBatch({
  entries,
  answer,
  waitedSeconds,
}: {
  readonly entries: readonly BatchEntry[];
  readonly answer: number;
  readonly waitedSeconds: Readonly<Record<string, number>>;
},): readonly BatchEntry[] {
  if (answer === 0) {
    return entries;
  }
  /**
   The whole list in the order a pass takes it, of which this pass starts the first ones.
   */
  const longestFirst = longestWaitingFirst({
    entries,
    waitedSeconds,
  },);
  return longestFirst.slice(
    0,
    answer,
  );
}

/**
 Reads the line a pass prints about the batch list it was given.

 @param file - the batch list's path

 @param kept - the entries the list holds after this pass

 @param ofRounds - how many entries the list held before it

 @param answer - how many cut rounds this pass may start again

 @returns the line

 @example
 ```ts
 const line = batchKeptLineOf({ file: '/runs/batch.json', kept, ofRounds: 9, answer: 6 },);
 ```
 */
export function batchKeptLineOf({
  file,
  kept,
  ofRounds,
  answer,
}: {
  readonly file: string;
  readonly kept: readonly BatchEntry[];
  readonly ofRounds: number;
  readonly answer: number;
},): string {
  if (answer === 0) {
    return `the batch list ${file} is left whole with ${String(ofRounds,)} round(s), because this pass may start none of them`;
  }
  /**
   The names of the rounds the list keeps, in the order a pass takes them.
   */
  const namesKept = kept.map(function nameOf(entry,) {
    return entry.name;
  },);
  /**
   Those names as one line holds them.
   */
  const names = namesKept.join(', ');
  return `the batch list ${file} keeps ${String(kept.length,)} of ${String(ofRounds,)} round(s), the longest wait first: ${names}`;
}

/**
 Reads the moment each round of a batch list waited since: its newest finished run, or the beginning for a round that has never
 finished one.

 @param runsFolder - the folder the driver writes one run folder per run into

 @param names - the run names the batch list names

 @returns the moment each round waited since, in seconds, by the round's name

 @throws the error a read gave, other than a folder that is not there

 @example
 ```ts
 const waited = await waitedSecondsOfRounds({ runsFolder: '/runs', names: ['r-1', 'r-2'], },);
 ```
 */
export async function waitedSecondsOfRounds({
  runsFolder,
  names,
}: {
  readonly runsFolder: string;
  readonly names: readonly string[];
},): Promise<Readonly<Record<string, number>>> {
  /**
   The moment each round waited since, in seconds.
   */
  const waitedSeconds: Record<string, number> = {};
  await Promise.all(names.map(async function waitOf(name,) {
    /**
     The folder of the round's newest finished run.
     */
    const newest = await newestFinishedRunOf({
      runsFolder,
      runName: name,
    },);
    if (newest === NO_FINISHED_RUN_OF_THAT_NAME) {
      waitedSeconds[name] = 0;
      return;
    }
    waitedSeconds[name] = Math.floor((await stat(join(
      runsFolder,
      newest,
      SUMMARY_FILE_NAME,
    ),)).mtimeMs / MILLISECONDS_PER_SECOND,);
  },));
  return waitedSeconds;
}

/**
 Reads the entries of a batch list, and refuses a list whose entry names no run.

 The fields are read by the reading the launcher's own list gets, so a field this command would drop is refused here as it is
 there, and the one line names the file and what is wrong with it rather than printing the stack of a parse.

 @param shown - the list as it was written

 @param file - the file the list came from, for the message

 @returns the entries

 @throws BatchFileError when the file is no JSON, is no array of entries, or holds an entry that names no run

 @example
 ```ts
 const entries = batchEntriesOf({ shown: '[{"name":"r-1","branch":"feat/r-1"}]', file: '/runs/batch.json', },);
 ```
 */
export function batchEntriesOf({
  shown,
  file,
}: {
  readonly shown: string;
  readonly file: string;
}): readonly BatchEntry[] {
  /**
   The entries the file holds, read by the reading a list the launcher starts gets.
   */
  const entries = entriesByTheLaunchersReading({
    shown,
    file,
  },);
  for (const [index, entry,] of entries.entries()) {
    if (((typeof entry.name) !== 'string') || (entry.name === '')) {
      throw new BatchFileError(`${file}: entry ${String(index + 1,)} names no run, so how long its round has waited cannot be read.`,);
    }
  }
  return entries;
}

/**
 Reads a batch list by the reading a list the launcher starts gets, and answers a list it refused as one line naming the file.

 @param shown - the list as it was written

 @param file - the file the list came from, for the message

 @returns the entries

 @throws BatchFileError when the file is no JSON, or is no array of entries

 @example
 ```ts
 const entries = entriesByTheLaunchersReading({ shown: '[]', file: '/runs/batch.json', },);
 ```
 */
function entriesByTheLaunchersReading({
  shown,
  file,
}: {
  readonly shown: string;
  readonly file: string;
}): readonly BatchEntry[] {
  try {
    return batchEntriesIn({
      shown,
      listFile: file,
    },);
  }
  catch (error) {
    if (error instanceof SyntaxError) {
      throw new BatchFileError(`${file} is no JSON (${error.message}), so no round of it is kept.`,);
    }
    // The reading that refused the list already names the file and says what it holds instead, which is the one line a reader
    // needs; a refusal this cannot name keeps the file's own path in front of it.
    throw new BatchFileError(Error.isError(error,)
      ? error.message
      : `${file} could not be read as a batch list.`,);
  }
}

/**
 Writes a batch list whole, under a dotted name renamed into place, so a launcher reads a whole list or the one it read before.

 @param file - the batch list's path, which is written over

 @param entries - the entries the list holds

 @throws the error the write or the rename gave

 @example
 ```ts
 await writeBatchFileWhole({ file: '/runs/batch.json', entries },);
 ```
 */
export async function writeBatchFileWhole({
  file,
  entries,
}: {
  readonly file: string;
  readonly entries: readonly BatchEntry[];
}): Promise<void> {
  /**
   The dotted name the list is written under before it is renamed into place.
   */
  const written = join(
    dirname(file,),
    `${DOTTED}${basename(file,)}`,
  );
  await writeFile(
    written,
    `${JSON.stringify(
      entries,
      null,
      JSON_INDENT,
    )}\n`,
    'utf8',
  );
  await rename(
    written,
    file,
  );
}

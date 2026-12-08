/**
 The first answer of every run started since a time: when each run's feed was made, how long that run took to answer the first
 prompt it was given, and which runs answered later than the bound the search for how many agents this machine carries judges a
 level by.

 The reading is three facts of one run folder and nothing else: the creation time of its `feed.jsonl`, which is when the run started;
 the `t` of the first `assistant` line of that feed, which is when the run answered; and now. A run's `summary.json` belongs to
 another command: whether a run ended, and why, is `list-runs-that-ended-since`'s line, so nothing here says anything of its own
 about an ending, and the summary's being there is read only to tell a run that ended from one still going.

 The runs are given oldest first by the creation time of their feeds, and two runs whose feeds were made in the same millisecond are
 ordered by their names, so the order of a reading is decided here rather than by the order the file system lists.

 The lines the command prints are `the-lines-the-first-answers-print.ts`.

 @module
 */

import {
  readFile,
  readdir,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { birthTimeOf, } from './a-session-file-this-run-may-rewrite.ts';
import { errorCodeOf, } from './error-code-of.ts';
import { SUMMARY_FILE_NAME, } from './newest-finished-run-of-a-name.ts';
import { isRecord, } from './read-pi-fields.ts';
import { wholeLinesOf, } from './whole-lines-of-a-feed.ts';

/**
 The bound a run's first answer is judged by: past it, the level of the search fails.

 `doc/handover/agents-at-once-on-this-machine.md:305` states it as the record's own: "a Pi run gets no answer to its first prompt in
 120 s". The figure is the page's and not this package's to choose, so it stands here once, and a caller may pass another.
 */
export const FIRST_ANSWER_BOUND_MILLISECONDS = 120_000;

/**
 The name the driver writes a run's feed under, which every run's folder holds from its start to its end.
 */
const FEED_FILE_NAME = 'feed.jsonl';

/**
 The kind of feed line the driver notes for each answer, which is what a run says when it has answered a prompt.
 */
const ANSWER_LINE_KIND = 'assistant';

/**
 The field of a feed line that holds the milliseconds since the run started.
 */
const TIME_FIELD = 't';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 When one run answered the first prompt it was given, or that it did not.
 */
export type ReadingOfARun =
  | {
    /**
     That the run answered, in the milliseconds the feed counted.
     */
    readonly kind: 'answered';

    /**
     When the first answer came, as milliseconds since the run started.
     */
    readonly answerMilliseconds: number;
  }
    | {
    /**
     That the run has no answer yet, and is still going.
     */
      readonly kind: 'no answer yet';

    /**
     How long it has been up, as milliseconds from its feed's creation time to the moment the caller asked.
     */
      readonly upMilliseconds: number;
    }
    | {
    /**
     That the run gave no answer and ended. When it ended, and why, are `list-runs-that-ended-since`'s line, which reads the run's
     summary: this reading says only that the summary is there, which is every reader's mark that a run ended.
     */
      readonly kind: 'no answer, and the run ended';
    }
    | {
    /**
     That the run's first answer cannot be stated: its feed could not be read, or nothing says when it started.
     */
      readonly kind: 'not read';

    /**
     Why it cannot be stated, in the words the line prints.
     */
      readonly why: string;
    };

/**
 One run started since the caller's time, with what its own feed says, or the reason it could not be timed.
 */
export type RunStartedSince = {
  /**
   The run's folder name, which is its name and the attempt's number.
   */
  readonly folder: string;

  /**
   When the run started: the creation time of its feed, which is what
   `doc/handover/agents-at-once-on-this-machine.md:838-839` counts a run by, or nothing when that time cannot be read.
   */
  readonly startedAtMilliseconds?: number;

  /**
   When it answered, or that it did not.
   */
  readonly reading: ReadingOfARun;
};

/**
 A name in the runs folder this reading left out, and why it could not be read as a run.
 */
export type RunLeftOut = {
  /**
   The name in the runs folder.
   */
  readonly folder: string;

  /**
   Why it was left out, in the words the line prints.
   */
  readonly why: string;
};

/**
 Every run of a runs folder that started since the caller's time.
 */
export type FirstAnswers = {
  /**
   The runs that started since then, oldest first.
   */
  readonly runs: readonly RunStartedSince[];

  /**
   The names in the runs folder this reading left out, and why each was, in the order the file system lists them.
   */
  readonly leftOut: readonly RunLeftOut[];
};

/**
 What one line of a feed holds.
 */
type LineOfAFeed =
  | {
    /**
     The value the line holds.
     */
    readonly held: unknown;
  }
    | {
    /**
     That the line holds no JSON at all.
     */
      readonly notJson: true;
    };

/**
 Reads a value as the milliseconds it holds.

 @param value - the value a feed line gives

 @returns the milliseconds, or nothing when the value is no number

 @example
 ```ts
 const milliseconds = millisecondsIn(12956);
 ```
 */
function millisecondsIn(value: unknown,): { readonly at?: number } {
  return (((typeof value) === 'number') && Number.isFinite(value,)) ? { at: value, } : {};
}

/**
 Reads one line of a feed as the value it holds.

 The parser's message is not kept and never printed: it quotes the text it could not read, which is a run's own words.

 @param line - the line, as the feed holds it

 @returns the value the line holds, or that it is not JSON

 @throws whatever the parse threw when that is no refusal of the text, such as a failure of the parser itself

 @example
 ```ts
 const read = lineOfAFeed({ line: '{}' });
 ```
 */
function lineOfAFeed({ line, }: { readonly line: string },): LineOfAFeed {
  try {
    return { held: JSON.parse(line,) as unknown, };
  }
  catch (error) {
    if (!(error instanceof SyntaxError)) {
      throw error;
    }
    return { notJson: true, };
  }
}

/**
 Reads the first answer of one feed.

 @param shown - the feed's text as it was read

 @returns when the first answer came, or nothing when the feed holds none

 @example
 ```ts
 const answer = firstAnswerIn({ shown: '{"t":12956,"kind":"assistant"}\n' });
 ```
 */
export function firstAnswerIn({ shown, }: { readonly shown: string },): { readonly answerMilliseconds?: number } {
  for (const line of wholeLinesOf({ shown, },)) {
    if (line === '') {
      continue;
    }
    /**
     What the line holds.
     */
    const read = lineOfAFeed({ line, },);
    if ('notJson' in read) {
      // A line the writer noted but no reader can parse is no answer: this run is read as one that gave none, and what the feed's
      // damage is belongs to whoever reads the feed rather than to an answer invented here.
      continue;
    }
    if ((!isRecord(read.held,)) || ((read.held
      .kind)
      !== ANSWER_LINE_KIND)) {
      continue;
    }
    /**
     When the answer came, which is the first such line of the feed.
     */
    const answer = millisecondsIn(read.held[TIME_FIELD],);
    if (answer.at !== undefined) {
      return { answerMilliseconds: answer.at, };
    }
  }
  return {};
}

/**
 Reads whether the driver wrote this run's summary, which is the mark that the run ended.

 @param folder - the run's own folder

 @returns whether the summary is there, or why the folder could not be read

 @example
 ```ts
 const ended = await endedInFolder('/runs/a-1');
 ```
 */
async function endedInFolder(folder: string,): Promise<{ readonly ended: boolean } | { readonly why: string }> {
  try {
    await stat(join(
      folder,
      SUMMARY_FILE_NAME,
    ),);
    return { ended: true, };
  }
  catch (error) {
    /**
     The operating system's own answer.
     */
    const code = errorCodeOf(error,);
    return (code === MISSING_PATH_CODE) ? { ended: false, } : { why: `the operating system answered ${code}` };
  }
}

/**
 Reads whether a run's feed is there at all, which the operating system's own answer tells apart from one it could not open.

 @param feed - the run's feed

 @returns whether the feed is there, or that it is there and could not be opened

 @example
 ```ts
 const there = await feedIsThere({ feed: '/runs/a-1/feed.jsonl' });
 ```
 */
async function feedIsThere({ feed, }: { readonly feed: string },): Promise<boolean> {
  try {
    await stat(feed,);
    return true;
  }
  catch (error) {
    return errorCodeOf(error,) !== MISSING_PATH_CODE;
  }
}

/**
 Reads a feed's text, or the code that kept it from being read.

 @param feed - the run's feed

 @returns the feed's text, or the operating system's own answer

 @example
 ```ts
 const read = await feedTextOf({ feed: '/runs/a-1/feed.jsonl' });
 ```
 */
async function feedTextOf({ feed, }: { readonly feed: string },): Promise<{ readonly shown: string } | { readonly code: string }> {
  try {
    return {
      shown: await readFile(
        feed,
        'utf8',
      ),
    };
  }
  catch (error) {
    return { code: errorCodeOf(error,), };
  }
}

/**
 Reads one run folder as what its feed says of its first answer.

 @param folder - the run's own folder

 @param name - the run's name, which is the folder's own name

 @param now - the clock the age of a run with no answer is counted from

 @returns the run, or why the name is not one this reading can time

 @example
 ```ts
 const read = await runInFolder({ folder: '/runs/a-1', name: 'a-1', now: Date.now });
 ```
 */
async function runInFolder({
  folder,
  name,
  now,
}: {
  readonly folder: string;
  readonly name: string;
  readonly now: () => number;
},): Promise<{ readonly run: RunStartedSince } | { readonly why: string }> {
  /**
   The run's feed, whose creation time is when the run started.
   */
  const feed = join(
    folder,
    FEED_FILE_NAME,
  );
  /**
   When the feed came into being, which is when the run started.
   */
  const birth = await birthTimeOf({ path: feed, },);
  if ('couldNot' in birth) {
    // A launcher makes the run's folder before the driver writes its feed, so a folder without one is a run that has not started,
    // and a folder that was cleaned out keeps its name and no run.
    return {
      why: (await feedIsThere({ feed, },))
        ? `when its feed was made could not be read (${birth.couldNot})`
        : 'its folder holds no feed yet, so no start of it can be read',
    };
  }
  /**
   The run's feed, when it can be read at all.
   */
  const text = await feedTextOf({ feed, },);
  if ('unknown' in birth) {
    // A bound counted from a time nobody can read is no bound, and zero would read as a run started in 1970.
    return {
      run: {
        folder: name,
        reading: {
          kind: 'not read',
          why: 'the file system keeps no creation time for its feed',
        },
      },
    };
  }
  /**
   When the run started, as every line and every count of this reading takes it.
   */
  const startedAtMilliseconds = birth.at
    .getTime();
  if ('code' in text) {
    return {
      run: {
        folder: name,
        startedAtMilliseconds,
        reading: {
          kind: 'not read',
          why: `the feed could not be read (${text.code})`,
        },
      },
    };
  }
  /**
   The first answer of the feed, when it holds one.
   */
  const { answerMilliseconds, } = firstAnswerIn({ shown: text.shown, },);
  if (answerMilliseconds !== undefined) {
    return { run: {
      folder: name,
      startedAtMilliseconds,
      reading: {
        kind: 'answered',
        answerMilliseconds,
      },
    }, };
  }
  /**
   Whether the run ended, which its summary's being there says.
   */
  const ended = await endedInFolder(folder,);
  if ('why' in ended) {
    return {
      run: {
        folder: name,
        startedAtMilliseconds,
        reading: {
          kind: 'not read',
          why: `whether it ended could not be read (${ended.why})`,
        },
      },
    };
  }
  if (ended.ended) {
    return {
      run: {
        folder: name,
        startedAtMilliseconds,
        reading: { kind: 'no answer, and the run ended', },
      },
    };
  }
  return {
    run: {
      folder: name,
      startedAtMilliseconds,
      reading: {
        kind: 'no answer yet',
        upMilliseconds: Math.max(
          0,
          now() - startedAtMilliseconds,
        ),
      },
    },
  };
}

/**
 Prints one name in the order names are compared by, as the bytes of the name, so two readings of one folder agree on a machine
 whatever the locale.

 @param left - one run's name

 @param right - the other run's name

 @returns a negative number when the first name sorts first, a positive one when the second does, and zero when they are the same

 @example
 ```ts
 const order = nameOrderOf({ left: 'a-1', right: 'b-1' });
 ```
 */
function nameOrderOf({
  left,
  right,
}: {
  readonly left: string;
  readonly right: string;
}): number {
  if (left < right) {
    return -1;
  }
  return (left > right) ? 1 : 0;
}

/**
 Puts the runs in the order the command prints them: oldest first by the creation time of each feed, and two runs whose feeds were
 made in the same millisecond by their names.

 Two feeds made in one millisecond are common enough to meet: a pair a control writes back to back often lands in one millisecond,
 and a run folder made beside another is not made a millisecond later. The order of such a pair must therefore be decided by
 something a reader can see, which is the run's name, and never by the order the file system lists them.

 @param runs - the runs the reading holds, in the order the file system gave them

 @returns the same runs, oldest first, and by name where two started in the same millisecond

 @example
 ```ts
 const ordered = firstAnswersOldestFirst({ runs: [{ folder: 'b-1', startedAtMilliseconds: 0, reading }, { folder: 'a-1', startedAtMilliseconds: 0, reading }] });
 ```
 */
export function firstAnswersOldestFirst({ runs, }: { readonly runs: readonly RunStartedSince[] },): readonly RunStartedSince[] {
  return runs.toSorted(function oldestFirst(
    left,
    right,
  ) {
    /**
     How the two compare by the creation time of their feeds.
     */
    const byStart = (left.startedAtMilliseconds ?? 0) - (right.startedAtMilliseconds ?? 0);
    /**
     The two names, as the tie is decided by them.
     */
    const names = {
      left: left.folder,
      right: right.folder,
    };
    return (byStart === 0) ? nameOrderOf(names,) : byStart;
  },);
}

/**
 Reads every run of a runs folder that started since a time.

 @param runsFolder - the folder the driver writes one run folder per run into

 @param since - the time to read from, as milliseconds since the epoch

 @param now - the clock the age of a run with no answer is counted from

 @returns the runs that started since then, oldest first and by name where two feeds were made in one millisecond, and the names
 left out

 @example
 ```ts
 const read = await firstAnswersOfRunsStartedSince({ runsFolder: '/runs', since: 0, now: Date.now });
 ```
 */
export async function firstAnswersOfRunsStartedSince({
  runsFolder,
  since,
  now,
}: {
  readonly runsFolder: string;
  readonly since: number;
  readonly now: () => number;
},): Promise<FirstAnswers> {
  /**
   The runs read so far.
   */
  const runs: RunStartedSince[] = [];
  /**
   The names left out so far.
   */
  const leftOut: RunLeftOut[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- one run folder after another, each feed read before the next, so a feed that could not
     be read names its own run. See doc/lint/sequential-awaits.md. */
  for (const entry of await readdir(
    runsFolder,
    { withFileTypes: true, },
  )) {
    if ((!entry.isDirectory()) && (!entry.isSymbolicLink())) {
      leftOut.push({
        folder: entry.name,
        why: 'it is no folder, so it is no run',
      },);
      continue;
    }
    /**
     The name's own folder.
     */
    const folder = join(
      runsFolder,
      entry.name,
    );
    /**
     What that run's own feed says.
     */
    const read = await runInFolder({
      folder,
      name: entry.name,
      now,
    },);
    if ('run' in read) {
      if ((read.run
        .startedAtMilliseconds
        ?? since) >= since) {
        runs.push(read.run,);
      }
      continue;
    }
    /**
     When the name's own folder came into being, which is the only moment a name with no feed has.
     */
    const birth = await birthTimeOf({ path: folder, },);
    /**
     When that name was made, which is the caller's own time when nothing says.
     */
    const madeAt = ('at' in birth) ? birth.at
      .getTime() : since;
    // A name made before the caller's time is no name the caller asked about, and the day-old cleaner leaves many such names
    // behind; one that new is a start this reading cannot time, and the line says so.
    if (madeAt >= since) {
      leftOut.push({
        folder: entry.name,
        why: read.why,
      },);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return {
    runs: firstAnswersOldestFirst({ runs, },),
    leftOut,
  };
}

/**
 Prints whether a run's answer, or its wait so far, is past the bound the search's criterion gives.

 @param run - the run

 @param boundMilliseconds - the bound

 @returns whether it is past the bound

 @example
 ```ts
 const over = pastTheBound({ run, boundMilliseconds: FIRST_ANSWER_BOUND_MILLISECONDS });
 ```
 */
export function pastTheBound({
  run,
  boundMilliseconds,
}: {
  readonly run: RunStartedSince;
  readonly boundMilliseconds: number;
},): boolean {
  if (run.reading
    .kind
    === 'answered') {
    return run.reading
      .answerMilliseconds
      > boundMilliseconds;
  }
  return (run.reading
    .kind
    === 'no answer yet') && (run.reading
      .upMilliseconds
      > boundMilliseconds);
}

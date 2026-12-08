/**
 The first answer of every run started since a time, read out of the feed of each run folder: how long a run took to answer, which
 runs went past the bound of the search's criterion, and which gave no answer at all.

 Every fixture here is a folder a test hands over, so no real runs folder is read and no Pi session file is opened.

 The reading is reached through the package entry rather than a named import, because this file was committed before the module it
 tests: a control that ran where the module is not exported still fails by its own name, on its own assertion, rather than at load.
 A repo run after the module landed proves nothing extra by that: the first assertion of every control says the name is there.

 @module
 */

import {
  link,
  mkdir,
  mkdtemp,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import * as packageEntry from '../dist/final/node/index.mjs';

/**
 The bound the criterion gives the first answer, which every fixture here derives its instants from so no figure is written twice.
 */
const BOUND = packageEntry.FIRST_ANSWER_BOUND_MILLISECONDS;

/**
 Milliseconds slept between a run folder the reading leaves out and one it prints, so the file system's own clock separates them
 whatever resolution it keeps.
 */
const WAIT_FOR_A_LATER_CREATION_MILLISECONDS = 5;

/**
 The feed of a run, which the driver writes from the start of the run to its end.
 */
const FEED_FILE_NAME = 'feed.jsonl';

/**
 The file the driver writes last, which every reader of the runs folder takes as the mark that a run ended.
 */
const {SUMMARY_FILE_NAME} = packageEntry;

/**
 One line of a feed: the milliseconds since the run started, and what the driver noted then.
 */
type FeedLine = {
  readonly t: number;
  readonly kind: string;
  readonly stop?: string;
};

/**
 A folder a test throws away.

 @returns the folder, and how to remove it

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'first-answer-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Names the lines of the names a reading left out, so a control that runs where they are not there fails on its own name and
 assertion, as the reading's own guard does.
 */
function leftOutNamesOf() {
  expect(packageEntry.leftOutNameLinesOf,).toBeTypeOf('function',);
  return packageEntry.leftOutNameLinesOf;
}

/**
 Names the ordering under test, so a control that runs where it is not there fails on its own name and assertion, as the reading's
 own guard does.
 */
function orderingOf() {
  expect(packageEntry.firstAnswersOldestFirst,).toBeTypeOf('function',);
  return packageEntry.firstAnswersOldestFirst;
}

/**
 Names the reading under test, so a control that runs where the module is not there fails on its own name and assertion.

 @returns the reading, once the package entry is shown to export it
 */
function readingOf() {
  expect(packageEntry.firstAnswersOfRunsStartedSince,).toBeTypeOf('function',);
  return packageEntry.firstAnswersOfRunsStartedSince;
}

/**
 Writes one run folder holding a feed of the given lines, and a summary when the run ended.

 @param runsFolder - the runs folder the folder goes in

 @param name - the run's folder name, which is its name

 @param lines - the feed's lines, in order

 @param endReason - why the run ended, or nothing when it has not

 @example
 ```ts
 await writeRunFolder({ runsFolder, name: 'a-1', lines: [{ t: 0, kind: 'turn_start' }] });
 ```
 */
async function writeRunFolder({
  runsFolder,
  name,
  lines,
  endReason,
}: {
  readonly runsFolder: string;
  readonly name: string;
  readonly lines: readonly FeedLine[];
  readonly endReason?: string;
}): Promise<void> {
  /**
   The run's folder.
   */
  const folder = join(runsFolder, name,);
  await mkdir(folder, { recursive: true, },);
  await writeFile(
    join(folder, FEED_FILE_NAME,),
    `${lines.map(function lineOf(line,) {
      return JSON.stringify(line,);
    },)
      .join('\n',)}\n`,
  );
  if (endReason !== undefined) {
    await writeFile(join(folder, SUMMARY_FILE_NAME,), `${JSON.stringify({ endReason, },)}\n`,);
  }
}

/**
 Reads the first answer of every run the given folder holds from the time the caller gives.

 @param options - the runs folder, the time to read from, and the clock the reading is given

 @returns the reading

 @example
 ```ts
 const read = await readOf({ runsFolder, since });
 ```
 */
async function readOf({
  runsFolder,
  since,
  now,
}: {
  readonly runsFolder: string;
  readonly since: number;
  readonly now?: () => number;
}) {
  return readingOf()({
    runsFolder,
    since,
    now: now ?? Date.now,
  },);
}

/**
 Prints the line of every run the reading holds.

 @param read - the reading

 @returns the run lines, in the order the reading gives them

 @example
 ```ts
 const lines = linesOfRead(read);
 ```
 */
function linesOfRead(read: Awaited<ReturnType<typeof readOf>>,): readonly string[] {
  return read.runs.map(function lineOf(run,) {
    return packageEntry.firstAnswerLineOf({ run, boundMilliseconds: BOUND, },);
  },);
}

await describe({
  name: '',
  children: [
    describe({
      name: 'the first answers of the runs started since a time',
      children: [
        it({
          name: 'prints an answer inside the bound as within it, and an answer past the bound as over it',
          fn: async () => {
            await using folder = await makeFolder();
        /**
         The runs folder, which holds one run that answered inside the bound and one that answered past it.
         */
            const runsFolder = join(folder.path, 'runs',);
        /**
         The first answer inside the bound, and the first answer past it.
         */
            const inside = BOUND - 1;
            const over = BOUND + 1;
            await writeRunFolder({
              runsFolder,
              name: 'inside-1',
              lines: [
                { t: 0, kind: 'turn_start', },
                { t: inside, kind: 'assistant', stop: 'toolUse', },
              ],
            },);
            // A wait between the two writes, so the pair asserts the order the command reads by time. Two feeds made in one
            // millisecond are ordered by the runs' names, which is a control of its own below.
            await wait(WAIT_FOR_A_LATER_CREATION_MILLISECONDS,);
            await writeRunFolder({
              runsFolder,
              name: 'over-1',
              lines: [
                { t: 0, kind: 'turn_start', },
                { t: over, kind: 'assistant', stop: 'toolUse', },
              ],
            },);
        /**
         The reading of the two.
         */
            const read = await readOf({ runsFolder, since: 0, },);
        /**
         The lines, oldest first.
         */
            const lines = linesOfRead(read,);
            expect(lines,).toHaveLength(2,);
            expect(lines[0],).toBe(
              `${new Date((await stat(join(runsFolder, 'inside-1', FEED_FILE_NAME,),)).birthtimeMs,)
            .toISOString()}\tinside-1\tfirst answer ${String(inside,)} ms, within the bound of ${String(BOUND,)} ms`,
            );
            expect(lines[1],).toContain(`over-1\tfirst answer ${String(over,)} ms, over the bound of ${String(BOUND,)} ms`,);
          },
        },),
        it({
          name: 'orders two runs whose feeds were made in the same millisecond by their names',
          fn: async () => {
        /**
         The same moment written for two runs, which is what a pair of feeds made in one millisecond carries.
         */
            const sameMoment = BOUND;
        /**
         The ordering under test, given two runs of one moment whose names sort the other way round from the order they arrive in.
         */
            const ordered = orderingOf()({
              runs: [
                { folder: 'zeta-1', startedAtMilliseconds: sameMoment, reading: { kind: 'no answer, and the run ended', }, },
                { folder: 'alpha-1', startedAtMilliseconds: sameMoment, reading: { kind: 'no answer, and the run ended', }, },
              ],
            },);
            expect(ordered.map(function nameOf(run,) {
              return run.folder;
            },),).toEqual(['alpha-1', 'zeta-1',],);
        /**
         A runs folder whose two feeds are one file, so the file system itself gives them one creation time: no test can set a
         creation time, and a hard link is how a reader gets the pair a busy machine makes by accident.
         */
            await using folder = await makeFolder();
            const runsFolder = join(folder.path, 'runs',);
            await writeRunFolder({
              runsFolder,
              name: 'zeta-2',
              lines: [{ t: 1, kind: 'assistant', stop: 'toolUse', },],
            },);
            await mkdir(join(runsFolder, 'alpha-2',), { recursive: true, },);
            await link(
              join(runsFolder, 'zeta-2', FEED_FILE_NAME,),
              join(runsFolder, 'alpha-2', FEED_FILE_NAME,),
            );
        /**
         The creation times the two feeds carry, which must be one moment for this control to say anything about a tie.
         */
            const zetaBirth = (await stat(join(runsFolder, 'zeta-2', FEED_FILE_NAME,),)).birthtimeMs;
            const alphaBirth = (await stat(join(runsFolder, 'alpha-2', FEED_FILE_NAME,),)).birthtimeMs;
            expect(alphaBirth,).toBe(zetaBirth,);
        /**
         The reading of that folder, whose lines name the two runs in name order whatever order the file system lists them in.
         */
            const read = await readOf({ runsFolder, since: 0, },);
            expect(linesOfRead(read,).map(function startOf(line,) {
              return line.split('\t',)[1];
            },),).toEqual(['alpha-2', 'zeta-2',],);
          },
        },),
        it({
          name: 'says in one line that a run with no answer gave none, and says how long one still going has been up',
          fn: async () => {
            await using folder = await makeFolder();
        /**
         The runs folder, which holds a run still going, one that ended before it answered, and one whose first assistant line is a
         model error.
         */
            const runsFolder = join(folder.path, 'runs',);
        /**
         How long the run still going has been up, which is past the bound.
         */
            const up = BOUND * 2;
            await writeRunFolder({
              runsFolder,
              name: 'going-1',
              lines: [
                { t: 0, kind: 'prompt_sent', },
                { t: 1, kind: 'turn_start', },
              ],
            },);
            // A wait between the two writes, so this pair asserts the order the command reads by time rather than the order the
            // file system lists two feeds made in one millisecond.
            await wait(WAIT_FOR_A_LATER_CREATION_MILLISECONDS,);
            await writeRunFolder({
              runsFolder,
              name: 'ended-1',
              lines: [{ t: 0, kind: 'prompt_sent', },],
              endReason: 'pi-exited-before-prompt',
            },);
        /**
         The reading, whose clock is far enough past the start that the run going has waited over the bound.
         */
            const read = await readOf({
              runsFolder,
              since: 0,
              now: function twoBoundsLater() {
                return Date.now() + up;
              },
            },);
        /**
         The lines of the three.
         */
            const lines = linesOfRead(read,);
            expect(lines,).toHaveLength(2,);
            expect(lines[0],).toContain('going-1\tno answer yet, up ',);
            expect(lines[0],).toContain(`, over the bound of ${String(BOUND,)} ms`,);
            expect(lines[1],).toContain('ended-1\tno answer, and the run ended: list-runs-that-ended-since names when and how it ended',);
          },
        },),
        it({
          name: 'leaves out a run folder older than the time given, and its count is not in the summary line',
          fn: async () => {
            await using folder = await makeFolder();
        /**
         The runs folder, whose older run is written before the time the caller gives and whose newer one is written after it.
         */
            const runsFolder = join(folder.path, 'runs',);
            await writeRunFolder({
              runsFolder,
              name: 'older-1',
              lines: [{ t: BOUND, kind: 'assistant', stop: 'toolUse', },],
            },);
        /**
         The time the caller asks from, which is one millisecond after the older run's feed was made.
         */
            const since = (await stat(join(runsFolder, 'older-1', FEED_FILE_NAME,),)).birthtimeMs + 1;
            await wait(WAIT_FOR_A_LATER_CREATION_MILLISECONDS,);
            await writeRunFolder({
              runsFolder,
              name: 'newer-1',
              lines: [{ t: 1, kind: 'assistant', stop: 'toolUse', },],
            },);
        /**
         The moment the newer run's feed was made, which the reading prints.
         */
            const startedAt = (await stat(join(runsFolder, 'newer-1', FEED_FILE_NAME,),)).birthtimeMs;
            expect(startedAt,).toBeGreaterThan(since,);
        /**
         The reading of the two.
         */
            const read = await readOf({ runsFolder, since, },);
        /**
         The lines, which name the newer run alone.
         */
            const lines = linesOfRead(read,);
            expect(lines,).toEqual([
              `${new Date(startedAt,)
            .toISOString()}\tnewer-1\tfirst answer 1 ms, within the bound of ${String(BOUND,)} ms`,
            ],);
            expect(
              packageEntry.firstAnswersSummaryLineOf({ read, since, boundMilliseconds: BOUND, },),
            ).toBe(`1 Pi run started since ${new Date(since,).toISOString()}: 1 answered, slowest 1 ms, 0 over the bound of ${
          String(BOUND,)
        } ms`,);
          },
        },),
        it({
          name: 'says what it left out when a name in the runs folder is not a run, and reads the runs beside it',
          fn: async () => {
            await using folder = await makeFolder();
        /**
         The runs folder, which holds a batch list, a folder that was a run and holds no feed, one run, and a run folder whose feed
         is not written yet.
         */
            const runsFolder = join(folder.path, 'runs',);
            await mkdir(join(runsFolder, 'was-a-run-1',), { recursive: true, },);
        /**
         The time the caller asks from, which is one millisecond after the folder that holds no feed was made.
         */
            const since = (await stat(join(runsFolder, 'was-a-run-1',),)).birthtimeMs + 1;
            await wait(WAIT_FOR_A_LATER_CREATION_MILLISECONDS,);
            await writeRunFolder({
              runsFolder,
              name: 'a-run-1',
              lines: [{ t: 1, kind: 'assistant', stop: 'toolUse', },],
            },);
            await mkdir(join(runsFolder, 'feed-not-written-1',), { recursive: true, },);
            await writeFile(join(runsFolder, 'a-batch.json',), '[]\n',);
        /**
         The reading of that runs folder.
         */
            const read = await readOf({ runsFolder, since, },);
        /**
         The lines of the runs it read, and the line saying what it left out.
         */
            const lines = linesOfRead(read,);
            expect(read.runs,).toHaveLength(1,);
            expect(lines,).toHaveLength(1,);
            expect(lines[0],).toContain('a-run-1\tfirst answer 1 ms, within the bound of ');
        /**
         The line counting what the reading left out, which names no run: the names are the control below's.
         */
            const leftOutLine = packageEntry.leftOutLineOf({ leftOut: read.leftOut, },);
            expect(leftOutLine,)
              .toBe('left out 1 name of the runs folder because it is no folder, so it is no run\n'
                + 'left out 1 name of the runs folder because its folder holds no feed yet, so no start of it can be read',);
            expect(leftOutLine,).not.toContain('a-batch.json',);
            expect(leftOutLine,).not.toContain('feed-not-written-1',);
            expect(
              packageEntry.firstAnswersSummaryLineOf({ read, since, boundMilliseconds: BOUND, },),
            ).toContain('1 Pi run started since ',);
          },
        },),
        it({
          name: 'counts the names it left out in one line per reason, and prints every one of them when the caller asks',
          fn: async () => {
        /**
         What a reading left out: a batch list beside the runs, and a run folder whose feed is not written yet.
         */
            const leftOut = [
              { folder: 'a-batch.json', why: 'it is no folder, so it is no run', },
              { folder: 'feed-not-written-1', why: 'its folder holds no feed yet, so no start of it can be read', },
            ];
        /**
         The lines the command prints for that reading.
         */
            const counted = packageEntry.leftOutLineOf({ leftOut, },);
        /**
         The names the caller can ask for instead of the count.
         */
            const named = leftOutNamesOf()({ leftOut, },);
            expect(counted,)
              .toBe('left out 1 name of the runs folder because it is no folder, so it is no run\n'
                + 'left out 1 name of the runs folder because its folder holds no feed yet, so no start of it can be read',);
            expect(counted,).not.toContain('a-batch.json',);
            expect(named,)
              .toBe('a-batch.json\tit is no folder, so it is no run\n'
                + 'feed-not-written-1\tits folder holds no feed yet, so no start of it can be read',);
            expect(packageEntry.leftOutLineOf({ leftOut: [], },),).toBe('',);
            expect(leftOutNamesOf()({ leftOut: [], },),).toBe('',);
          },
        },),
        it({
          name: 'says a feed it could not read as such, and never counts that run as answered',
          fn: async () => {
            await using folder = await makeFolder();
        /**
         The runs folder, which holds one run whose feed is a folder rather than a file.
         */
            const runsFolder = join(folder.path, 'runs',);
            await mkdir(join(runsFolder, 'unreadable-1', FEED_FILE_NAME,), { recursive: true, },);
        /**
         The reading of it.
         */
            const read = await readOf({ runsFolder, since: 0, },);
        /**
         Its one line, which says the feed could not be read and names the operating system's own answer.
         */
            const lines = linesOfRead(read,);
            expect(lines,).toHaveLength(1,);
            expect(lines[0],).toContain('unreadable-1\tno answer read: the feed could not be read (EISDIR)',);
            expect(
              packageEntry.firstAnswersSummaryLineOf({ read, since: 0, boundMilliseconds: BOUND, },),
            ).toBe(`1 Pi run started since 1970-01-01T00:00:00.000Z: 0 answered, slowest none, 0 over the bound of ${
          String(BOUND,)
        } ms`,);
          },
        },),
      ],
    },),
  ],
},);

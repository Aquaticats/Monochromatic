/**
 One round of the write-and-sync probe: each arm timed once on each dataset by hyperfine, the milliseconds it took, the line the
 round writes, and the fail rule's reading of the sync sample.

 hyperfine 2.0.0 has no interleave option, so each round runs one call per arm and the control run follows the measured one inside
 the round rather than swapping places with it. Each call's JSON is kept beside the readings file, so the numbers a line holds can
 be checked against what hyperfine itself wrote.

 @module
 */

import {
  basename,
  dirname,
  join,
} from 'node:path';
import { parsedJSON, } from './text-of-a-file.ts';
import type { RunCommand, } from './run-command.ts';

//region Constants

/**
 One of the two arms a round times.
 */
export type Arm = 'sync' | 'no-sync';

/**
 The word of the arm that syncs, which is also how the readings file names it.
 */
export const SYNC_ARM: Arm = 'sync';

/**
 The word of the control arm, which writes the same bytes and does not sync.
 */
export const NO_SYNC_ARM: Arm = 'no-sync';

/**
 The folder every round's hyperfine JSON is kept in, beside the readings file.
 */
const HYPERFINE_JSON_FOLDER: string = 'hyperfine-json-of-each-round';

/**
 The shell hyperfine is told not to use, so the timed words are the probe's own and no shell starts inside a measurement.
 */
const NO_SHELL: string = '--shell=none';

/**
 How many runs of each arm one round makes, which is one: the round's sample is a single run, as the page records.
 */
const RUNS_A_ROUND: string = '1';

/**
 Milliseconds in one second, which hyperfine's own unit is turned into.
 */
const MILLISECONDS_PER_SECOND: number = 1_000;

/**
 Decimals a millisecond figure is kept to: hyperfine answers seconds as a float, and three decimals of a millisecond is finer
 than any reading this probe takes.
 */
const MILLISECOND_DECIMALS: number = 1_000;

/**
 How many rounds in a row a dataset's sync may take over the bound before the level fails.
 */
const ROUNDS_OVER_THE_BOUND_IN_A_ROW_THAT_FAIL_A_LEVEL: number = 2;

/**
 The arms of one round, in the order each round times them: the measured arm first, its control second.
 */
const ARMS: readonly Arm[] = [
  SYNC_ARM,
  NO_SYNC_ARM,
];

/**
 The four numbers one round takes: each arm on each dataset, in milliseconds.
 */
export type ArmMilliseconds = Readonly<Record<string, Readonly<Record<Arm, number>>>>;

/**
 A reading a round could not take, so the hold must end rather than keep a line of guesses.
 */
export class AReadingFailedError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'AReadingFailedError';
}

//endregion Constants

//region Reading hyperfine's own answer

/**
 Names the folder that holds every round's hyperfine JSON, which sits beside the readings file.

 @param readingsFile - the file one reading a minute is written to

 @returns the folder a round's JSON goes in, which a hold makes before its first round

 @example
 ```ts
 const folder = hyperfineJsonFolderOf({ readingsFile: '/a/b.jsonl', },);
 ```
 */
export function hyperfineJsonFolderOf({ readingsFile, }: { readonly readingsFile: string },): string {
  return join(
    dirname(readingsFile,),
    HYPERFINE_JSON_FOLDER,
  );
}

/**
 Names one round's hyperfine JSON, which is kept beside the readings file.

 @param readingsFile - the file one reading a minute is written to

 @param round - the round's number, counted from one

 @param dataset - the dataset the reading is taken on

 @param arm - the arm the reading is of

 @returns the JSON file's path, beside the readings file

 @example
 ```ts
 const path = hyperfineJsonPathOf({ readingsFile: '/a/b.jsonl', round: 1, dataset: 'home', arm: 'sync', },);
 ```
 */
export function hyperfineJsonPathOf({
  readingsFile,
  round,
  dataset,
  arm,
}: {
  readonly readingsFile: string;
  readonly round: number;
  readonly dataset: string;
  readonly arm: Arm;
},): string {
  return join(
    hyperfineJsonFolderOf({ readingsFile, },),
    `${basename(readingsFile,)}-round-${String(round,)}-${dataset}-${arm}.json`,
  );
}

/**
 Reads one object field of a value this cannot name.

 @param holder - the object the field belongs to

 @param key - the field's name

 @param what - what the answer was, for the message a missing field is named with

 @returns the field's value, as an object

 @throws AReadingFailedError when the field holds no object

 @example
 ```ts
 const results = objectFieldIn({ holder: printed, key: 'results', what: 'the answer', },);
 ```
 */
function objectFieldIn({
  holder,
  key,
  what,
}: {
  readonly holder: object;
  readonly key: string;
  readonly what: string;
},): object {
  /**
   The field's value.
   */
  const value: unknown = Reflect.get(
    holder,
    key,
  );
  if (((typeof value) !== 'object') || (value === null)) {
    throw new AReadingFailedError(`${what} holds no ${key} object`,);
  }
  return value;
}

/**
 Reads one number field of a value this cannot name.

 @param holder - the object the field belongs to

 @param key - the field's name

 @param what - what the answer was, for the message a missing field is named with

 @returns the field's number

 @throws AReadingFailedError when the field holds no number

 @example
 ```ts
 const value = numberFieldIn({ holder: { value: 0.8, }, key: 'value', what: 'the clock', },);
 ```
 */
function numberFieldIn({
  holder,
  key,
  what,
}: {
  readonly holder: object;
  readonly key: string;
  readonly what: string;
},): number {
  /**
   The field's value.
   */
  const value: unknown = Reflect.get(
    holder,
    key,
  );
  if ((typeof value) !== 'number') {
    throw new AReadingFailedError(`${what} holds no ${key} number`,);
  }
  return value;
}

/**
 Reads one item of a list field of a value this cannot name.

 @param holder - the object the field belongs to

 @param key - the field's name

 @param what - what the answer was, for the message a missing field is named with

 @returns the field's first item, as an object

 @throws AReadingFailedError when the field holds no list or an empty one

 @example
 ```ts
 const first = firstObjectIn({ holder: printed, key: 'results', what: 'the answer', },);
 ```
 */
function firstObjectIn({
  holder,
  key,
  what,
}: {
  readonly holder: object;
  readonly key: string;
  readonly what: string;
},): object {
  /**
   The field's value.
   */
  const value: unknown = Reflect.get(
    holder,
    key,
  );
  if (!Array.isArray(value,)) {
    throw new AReadingFailedError(`${what} holds no ${key} list`,);
  }
  /**
   The list's first item.
   */
  const first: unknown = value[0];
  if (((typeof first) !== 'object') || (first === null)) {
    throw new AReadingFailedError(`${what} holds no ${key} item`,);
  }
  return first;
}

/**
 Reads one arm's milliseconds out of what hyperfine exported.

 hyperfine 2.0.0 answers `results[0].measurements[0].time_wall_clock.value` in seconds, which is the shape a capture of its own
 output holds (`keep/hyperfine-2.0.0-json-shape-capture-2026-12-07.json` of the round that measured this probe).

 @param shown - what the exported file holds

 @returns the run's time, in milliseconds

 @throws AReadingFailedError when the answer is no JSON or holds no wall-clock measurement

 @example
 ```ts
 const milliseconds = millisecondsOfAHyperfineJson({ shown: '{"results":[...]}', },);
 ```
 */
export function millisecondsOfAHyperfineJson({ shown, }: { readonly shown: string },): number {
  /**
   The file's text as data, or why it is no JSON.
   */
  const parsed = parsedJSON({ text: shown, },);
  if (!('value' in parsed)) {
    throw new AReadingFailedError(`hyperfine's JSON could not be read: ${parsed.why}`,);
  }
  if (((typeof parsed.value) !== 'object') || (parsed.value === null)) {
    throw new AReadingFailedError(`hyperfine's JSON is not an object: ${shown}`,);
  }
  /**
   The one measurement this round took, since a round runs each arm once.
   */
  const measurement = firstObjectIn({
    holder: firstObjectIn({
      holder: parsed.value,
      key: 'results',
      what: "hyperfine's JSON",
    },),
    key: 'measurements',
    what: "hyperfine's first result",
  },);
  /**
   The measurement of the wall clock, which is the time the arm took.
   */
  const wallClock = objectFieldIn({
    holder: measurement,
    key: 'time_wall_clock',
    what: "hyperfine's measurement",
  },);
  /**
   The seconds that measurement holds.
   */
  const seconds = numberFieldIn({
    holder: wallClock,
    key: 'value',
    what: "hyperfine's wall-clock measurement",
  },);
  return Math.round(seconds * MILLISECONDS_PER_SECOND
    * MILLISECOND_DECIMALS,) / MILLISECOND_DECIMALS;
}

//endregion Reading hyperfine's own answer

//region One round's four numbers

/**
 Builds one dataset's two numbers, under the words the readings file names each arm by.

 @param measured - the measured arm's milliseconds

 @param control - the control arm's milliseconds

 @returns both numbers, keyed by the arm words

 @example
 ```ts
 const arms = bothArmsOf({ measured: 0.82, control: 0.75, },);
 ```
 */
function bothArmsOf({
  measured,
  control,
}: {
  readonly measured: number;
  readonly control: number;
},): Readonly<Record<Arm, number>> {
  return {
    sync: measured,
    'no-sync': control,
  };
}

/**
 Times one run of one arm on one dataset with hyperfine, and reads the milliseconds it took.

 @param run - how a command is run

 @param readText - how a file is read, which the exported JSON is read with

 @param programPath - the compiled probe

 @param dataset - the dataset the run writes on

 @param arm - the arm the run takes

 @param jsonPath - the file this round's JSON is exported to

 @returns the run's time, in milliseconds

 @throws AReadingFailedError when hyperfine failed or the JSON could not be read

 @example
 ```ts
 const milliseconds = await millisecondsOfOneArm({ run, readText, programPath, dataset, arm, jsonPath, },);
 ```
 */
async function millisecondsOfOneArm({
  run,
  readText,
  programPath,
  dataset,
  arm,
  jsonPath,
}: {
  readonly run: RunCommand;
  readonly readText: (path: string) => Promise<string>;
  readonly programPath: string;
  readonly dataset: string;
  readonly arm: Arm;
  readonly jsonPath: string;
},): Promise<number> {
  /**
   What hyperfine printed.

   hyperfine 2.0.0 takes its benchmarked command as ONE word: a second word is a second command to compare against the first, and
   with no shell it splits that one word on whitespace. So the three words of the probe's own call are joined here, and neither the
   program's path nor the dataset's folder may hold a space.
   */
  const timed = await run({
    command: 'hyperfine',
    words: [
      '--runs',
      RUNS_A_ROUND,
      NO_SHELL,
      '--export-json',
      jsonPath,
      '--',
      `${programPath} ${dataset} ${arm}`,
    ],
  },);
  if (timed.status !== 0) {
    /**
     Why hyperfine failed, in its own words.
     */
    const why = timed.problem ?? timed.stderr;
    throw new AReadingFailedError(`hyperfine could not time ${arm} on ${dataset}: ${why.trim()}`,);
  }
  /**
   What the exported file holds.
   */
  const shown = await readText(jsonPath,);
  return millisecondsOfAHyperfineJson({ shown, },);
}

/**
 Times both arms on both datasets, which is one round's four numbers.

 The arms are timed one after another and never at once: the round's numbers are what each run took on the dataset beside the other
 arm's run, and two runs writing into one dataset at the same moment would measure each other.

 @param round - the round's number, which names its JSON files

 @param readingsFile - the file one reading a minute is written to

 @param programPath - the compiled probe

 @param datasets - the datasets the round writes on

 @param run - how a command is run

 @param readText - how a file is read

 @returns each dataset's two arms, in milliseconds

 @throws AReadingFailedError when one arm's measurement could not be taken

 @example
 ```ts
 const milliseconds = await armMillisecondsOfARound({ round: 1, readingsFile, programPath, datasets, run, readText, },);
 ```
 */
export async function armMillisecondsOfARound({
  round,
  readingsFile,
  programPath,
  datasets,
  run,
  readText,
}: {
  readonly round: number;
  readonly readingsFile: string;
  readonly programPath: string;
  readonly datasets: readonly {
    readonly name: string;
    readonly folder: string
  }[];
  readonly run: RunCommand;
  readonly readText: (path: string) => Promise<string>;
},): Promise<ArmMilliseconds> {
  /**
   The numbers every dataset has answered so far, as pairs in the order the arms were timed.
   */
  const measured = new Map<string, Readonly<Record<Arm, number>>>();
  // A round times its four runs one after another, which the rule against awaiting in a loop would forbid: the runs are serial
  // because two of them writing into one dataset at the same moment would measure each other.
  /* oxlint-disable no-await-in-loop -- the four runs of a round are serial by design */
  for (const dataset of datasets) {
    /**
     This dataset's arms as they are measured.
     */
    const arms = new Map<Arm, number>();
    for (const arm of ARMS) {
      arms.set(
        arm,
        await millisecondsOfOneArm({
          run,
          readText,
          programPath,
          dataset: dataset.folder,
          arm,
          jsonPath: hyperfineJsonPathOf({
            readingsFile,
            round,
            dataset: dataset.name,
            arm,
          },),
        },),
      );
    }
    /* oxlint-enable no-await-in-loop */
    /**
     The measured arm's time.
     */
    const measuredArm = arms.get(SYNC_ARM,);
    /**
     The control arm's time.
     */
    const controlArm = arms.get(NO_SYNC_ARM,);
    if ((measuredArm === undefined) || (controlArm === undefined)) {
      throw new AReadingFailedError(`round ${String(round,)} measured no both arms on ${dataset.name}`,);
    }
    measured.set(
      dataset.name,
      bothArmsOf({
        measured: measuredArm,
        control: controlArm,
      },),
    );
  }
  return Object.fromEntries(measured,);
}

//endregion One round's four numbers

//region The line and the fail rule

/**
 One line of the readings file: what one round measured, and what the machine looked like while it measured.
 */
export type ReadingLine = {
  /**
   The round's number, counted from one at the hold's start.
   */
  readonly round: number;

  /**
   When the round started, as `date --iso-8601=seconds` prints it.
   */
  readonly startedAt: string;

  /**
   The search level the reading belongs to.
   */
  readonly level: string;

  /**
   Each dataset's two arms, in milliseconds.
   */
  readonly datasets: ArmMilliseconds;

  /**
   The kernel's I/O pressure lines, verbatim.
   */
  readonly ioPressure: {
    readonly some: string;
    readonly full: string;
  };

  /**
   The load average at the reading's start.
   */
  readonly loadAverage: {
    readonly one: number;
    readonly five: number;
    readonly fifteen: number;
  };

  /**
   How many `pi-*` units were going at the reading's start, which is the count the page's readings carry.
   */
  readonly piUnits: number;
};

/**
 Builds the line one round writes.

 @param reading - what the round measured and read

 @returns the line, as the JSON one line of the readings file holds

 @example
 ```ts
 const line = readingLineOf({ round: 1, startedAt, level: '20', datasets, ioPressure, loadAverage, piUnits: 0, },);
 ```
 */
export function readingLineOf(reading: ReadingLine,): string {
  return JSON.stringify(reading,);
}

/**
 Reads how many rounds in a row each dataset's sync has taken over the bound.

 @param before - the streaks going into this round, by dataset's name

 @param milliseconds - what this round measured

 @param boundMilliseconds - the bound a level fails on

 @returns the streaks after this round, which start again at zero for a sample under the bound

 @example
 ```ts
 const streaks = streaksAfter({ before: new Map(), milliseconds, boundMilliseconds: 5000, },);
 ```
 */
export function streaksAfter({
  before,
  milliseconds,
  boundMilliseconds,
}: {
  readonly before: ReadonlyMap<string, number>;
  readonly milliseconds: ArmMilliseconds;
  readonly boundMilliseconds: number;
},): ReadonlyMap<string, number> {
  /**
   The streaks this round leaves behind.
   */
  const after = new Map<string, number>();
  for (const [dataset, arms,] of Object.entries(milliseconds,)) {
    /**
     The rounds in a row this dataset's sync had taken over the bound before this one.
     */
    const going = before.get(dataset,) ?? 0;
    after.set(
      dataset,
      (arms[SYNC_ARM] > boundMilliseconds) ? going + 1 : 0,
    );
  }
  return after;
}

/**
 Reads whether a dataset's sync has taken over the bound often enough in a row to fail the level.

 @param streaks - the streaks after the round

 @returns whether the level fails on this round

 @example
 ```ts
 const failed = failedOn({ streaks, },);
 ```
 */
export function failedOn({ streaks, }: { readonly streaks: ReadonlyMap<string, number> },): boolean {
  for (const going of streaks.values()) {
    if (going >= ROUNDS_OVER_THE_BOUND_IN_A_ROW_THAT_FAIL_A_LEVEL) {
      return true;
    }
  }
  return false;
}

//endregion The line and the fail rule

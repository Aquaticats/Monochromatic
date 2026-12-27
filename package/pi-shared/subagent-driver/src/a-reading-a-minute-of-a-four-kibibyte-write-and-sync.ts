/**
 One reading a minute of a four-kibibyte write-and-sync on each of two datasets, with a no-sync arm beside it, until a hold ends or
 a dataset's sync takes over the bound twice in a row.

 This is the instrument the search for how many agents this machine carries reads its disk half with
 (`doc/handover/agents-at-once-on-this-machine.md`, "What counts as the ceiling"): a 4 KiB write-and-sync on either drive that
 takes over 5 s twice in a row fails a level. The page's own record of the probe
 (`doc/handover/agents-at-once-on-this-machine.md:421-473`) gives its shape, which this module keeps: hyperfine times one run of
 each arm on each dataset per round, each round's JSON is kept beside the readings, one line a minute goes into the readings file,
 and one sync sample per dataset per round is judged, so the fail rule fires as often as the Node probe's did.

 The four numbers of a round are measured by `a-round-of-the-write-and-sync-probe.ts`, the options by `the-options-a-reading-takes.ts`,
 the clock's readings by `the-clock-a-reading-carries.ts`, and the kernel's own answer by `what-the-kernel-says-about-waiting.ts`.

 @module
 */

import {
  appendFile,
  mkdir,
  readFile,
} from 'node:fs/promises';
import {
  type ArmMilliseconds,
  armMillisecondsOfARound,
  hyperfineJsonFolderOf,
  failedOn,
  readingLineOf,
  streaksAfter,
  type ReadingLine,
} from './a-round-of-the-write-and-sync-probe.ts';
import { startRunningPiUnits, } from './running-pi-units.ts';
import type { RunCommand, } from './run-command.ts';
import { shellWordOf, } from './shell-word-of-a-path.ts';
import {
  isoSecondsOf,
  unitStampOf,
} from './the-clock-a-reading-carries.ts';
import type { TheReadingOptions, } from './the-options-a-reading-takes.ts';
import type { DatasetAsFound, } from './the-two-datasets-a-reading-is-taken-on.ts';
import {
  LOAD_AVERAGE_RECORD,
  loadAverageOf,
  PRESSURE_IO_RECORD,
  pressureOf,
} from './what-the-kernel-says-about-waiting.ts';

//region Constants

/**
 The status the loop ends with when a dataset's sync took over the bound twice in a row, which is the fail rule's own status.
 */
export const FAILED_LEVEL_EXIT_STATUS: number = 3;

/**
 The status a hold that measured every round it was asked for ends with.
 */
const HELD_TO_THE_END_EXIT_STATUS: number = 0;

/**
 Milliseconds in one second, which the hold's own seconds are counted in.
 */
const MILLISECONDS_PER_SECOND: number = 1_000;

/**
 Seconds of a hold that the unit's own bound leaves spare, so a unit that is killed names the hold rather than a slow last round.
 */
const UNIT_RUNTIME_SLACK_SECONDS: number = 900;

/**
 The memory the hold unit may use: the loop reads two kernel records, starts hyperfine and asks systemd one question a round.

 The swap it may hold is this same value, so the probe's whole allowance is twice what it needs. A probe whose arm was killed for
 memory would report a level from a reading taken beside a dead arm, so this unit keeps the default `OOMPolicy=stop`: a kill ends
 the probe loudly instead of writing a number, and the hold's own fail rule is what a reader sees.
 */
const UNIT_MEMORY_MAX: string = '512M';

/**
 The processor time the hold unit may use, which is what the page's own example gives it.
 */
const UNIT_CPU_QUOTA: string = '100%';

/**
 The processes and threads the hold unit may start, which is what the page's own example gives it.
 */
const UNIT_TASKS_MAX: string = '64';

/**
 The disk weight the hold unit is given, which `AGENTS.md` rule `RXI` requires of every command an agent starts.
 */
const UNIT_IO_WEIGHT: string = '1';

//endregion Constants

//region The start line

/**
 The command a session runs to hold the probe as its own unit.

 The shape is the page's own (`doc/handover/agents-at-once-on-this-machine.md:470-473`), with the two changes later rules made: the
 slice every agent unit names (`AGENTS.md`, rule `RXI`), and `--expand-environment=no`, without which the manager expands a `${NAME}`
 before the shell ever reads the command (`AGENTS.md`, rule `RNX`). Every word after the command separator that carries a value the
 caller or a path gave is quoted as one shell word, so a pasted line keeps a space, quote or dollar sign in it.

 @param options - what the hold is asked for

 @param commandPath - the command's own file, which the unit runs

 @param nodePath - the Node the unit runs the command with

 @param now - the clock, whose reading the unit's name carries

 @returns the one command line, ready to paste

 @example
 ```ts
 const line = startLineOf({ options, commandPath, nodePath: '/usr/bin/node', now: new Date(), },);
 ```
 */
export function startLineOf({
  options,
  commandPath,
  nodePath,
  now,
}: {
  readonly options: TheReadingOptions;
  readonly commandPath: string;
  readonly nodePath: string;
  readonly now: Date;
},): string {
  /**
   The unit's name, which carries the level and the clock's reading, as the page's example does.
   */
  const unitName = `disk-ceiling-probe-${unitNamePartOf(options.level,)}-${unitStampOf(now,)}`;
  return [
    'systemd-run',
    '--user',
    `--unit=${unitName}`,
    '--collect',
    '--slice=agent-work.slice',
    '--expand-environment=no',
    `--property=MemoryMax=${UNIT_MEMORY_MAX}`,
    `--property=MemorySwapMax=${UNIT_MEMORY_MAX}`,
    `--property=CPUQuota=${UNIT_CPU_QUOTA}`,
    `--property=TasksMax=${UNIT_TASKS_MAX}`,
    `--property=IOWeight=${UNIT_IO_WEIGHT}`,
    `--property=RuntimeMaxSec=${String(options.holdSeconds + UNIT_RUNTIME_SLACK_SECONDS,)}`,
    '--',
    shellWordOf({ word: nodePath, }),
    shellWordOf({ word: commandPath, }),
    shellWordOf({ word: `--level=${options.level}`, }),
    shellWordOf({ word: `--hold-seconds=${String(options.holdSeconds,)}`, }),
    shellWordOf({ word: `--bound-milliseconds=${String(options.boundMilliseconds,)}`, }),
    shellWordOf({ word: `--period-seconds=${String(options.periodSeconds,)}`, }),
    shellWordOf({ word: `--readings-file=${options.readingsFile}`, }),
    shellWordOf({ word: `--program=${options.programPath}`, }),
    shellWordOf({ word: `--home-folder=${options.homeFolder}`, }),
  ].join(' ',);
}

/**
 Reads a level's name as a unit name's part: every character a unit name refuses becomes a dash.

 A unit name takes letters, digits, `_`, `.` and `-`, so a level named after a sentence keeps its words apart instead of breaking the
 manager's own name for the unit.

 @param level - the level's name, as the session wrote it

 @returns the name a unit's own name may carry

 @example
 ```ts
 const part = unitNamePartOf('level 20, second run');
 ```
 */
function unitNamePartOf(level: string,): string {
  return level.split('',)
    .map(function asAUnitNameCharacter(character,) {
      return UNIT_NAME_CHARACTERS.has(character,) ? character : '-';
    },)
    .join('');
}

/**
 The characters a systemd unit name takes, which are the letters, the digits and the three marks a level's name keeps.
 */
const UNIT_NAME_CHARACTERS: ReadonlySet<string> = new Set('abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_.-',);

//endregion The start line

//region The hold

/**
 What one run of the hold needs beyond its options.

 A test hands over every one of these seams, so no reading of the real machine is taken by a test.
 */
export type TheReadingRequest = {
  /**
   What the hold was asked for.
   */
  readonly options: TheReadingOptions;

  /**
   The datasets found at run time, which the round writes on.
   */
  readonly datasets: readonly DatasetAsFound[];

  /**
   How a command is run.
   */
  readonly run: RunCommand;

  /**
   How a file is read.
   */
  readonly readText: (path: string) => Promise<string>;

  /**
   How text is appended to a file.
   */
  readonly appendText: (request: {
    readonly path: string;
    readonly text: string
  }) => Promise<void>;

  /**
   How a folder is made, which the folder of each round's hyperfine JSON needs before the first round.
   */
  readonly makeFolder: (path: string) => Promise<void>;

  /**
   How the hold waits between two rounds.
   */
  readonly wait: (milliseconds: number) => Promise<void>;

  /**
   The clock.
   */
  readonly now: () => Date;

  /**
   Where a line is printed as it is written, so a unit's journal holds the same readings as the file.
   */
  readonly print: (line: string) => void;
};

/**
 Takes one round of the hold, then either answers the fail rule or goes on to the next one.

 The rounds are taken one after another and never at once, and each round's own end is what the hold's length is checked against.

 @param request - what the hold was asked for, and every seam it reads the machine through

 @param round - the round's number, counted from one

 @param startedAt - when the whole hold started

 @param streaks - the rounds in a row each dataset's sync has taken over the bound

 @returns the status the hold ends with

 @throws AReadingFailedError when a round's measurement could not be taken

 @example
 ```ts
 const status = await takeRounds({ request, round: 1, startedAt: new Date(), streaks: new Map(), },);
 ```
 */
async function takeRounds({
  request,
  round,
  startedAt,
  streaks,
}: {
  readonly request: TheReadingRequest;
  readonly round: number;
  readonly startedAt: Date;
  readonly streaks: ReadonlyMap<string, number>;
},): Promise<number> {
  /**
   What the hold was asked for.
   */
  const {
    options,
    datasets,
    run,
    readText,
    appendText,
    wait,
    now,
    print,
  } = request;
  /**
   The units going now, read the way every other command of this package reads them.
   */
  const runningPiUnits = startRunningPiUnits({
    run,
    nowMicroseconds: function microsecondsOfTheClock(): number {
      return now()
        .getTime()
        * MILLISECONDS_PER_SECOND;
    },
  },);
  /**
   When this round started.
   */
  const roundStartedAt = now();
  /**
   This round's four numbers, taken one arm after another.
   */
  const milliseconds = await armMillisecondsOfARound({
    round,
    readingsFile: options.readingsFile,
    programPath: options.programPath,
    datasets,
    run,
    readText,
  },);
  /**
   The kernel's pressure lines, verbatim.
   */
  const ioPressure = pressureOf({ shown: await readText(PRESSURE_IO_RECORD,), },);
  /**
   The load average at this round's start.
   */
  const loadAverage = loadAverageOf({ shown: await readText(LOAD_AVERAGE_RECORD,), },);
  /**
   The line this round writes.
   */
  const line = readingLineOf({
    round,
    startedAt: isoSecondsOf(roundStartedAt,),
    level: options.level,
    datasets: milliseconds,
    ioPressure,
    loadAverage,
    piUnits: (await runningPiUnits()).length,
  },);
  await appendText({
    path: options.readingsFile,
    text: `${line}\n`,
  },);
  print(line,);
  /**
   The streaks this round leaves behind.
   */
  const afterwards: ReadonlyMap<string, number> = streaksAfter({
    before: streaks,
    milliseconds,
    boundMilliseconds: options.boundMilliseconds,
  },);
  if (failedOn({ streaks: afterwards, },)) {
    return FAILED_LEVEL_EXIT_STATUS;
  }
  if ((roundStartedAt.getTime() - startedAt.getTime()) >= (options.holdSeconds * MILLISECONDS_PER_SECOND)) {
    return HELD_TO_THE_END_EXIT_STATUS;
  }
  /**
   How long this round took.
   */
  const spentMilliseconds = now()
    .getTime()
    - roundStartedAt.getTime();
  await wait(Math.max(
    0,
    (options.periodSeconds * MILLISECONDS_PER_SECOND) - spentMilliseconds,
  ),);
  return takeRounds({
    request,
    round: round + 1,
    startedAt,
    streaks: afterwards,
  },);
}

/**
 Takes one reading a minute until the hold ends, and ends with the fail rule's own status when a dataset's sync took over the bound
 twice in a row.

 @param request - what the hold was asked for, and every seam it reads the machine through

 @returns the status the command ends with: the fail rule's, or the one a hold that ran out answers

 @throws AReadingFailedError when a round's measurement could not be taken

 @example
 ```ts
 const status = await startTheReadingMinute({ options, datasets, run, readText, appendText, wait, now, print, },);
 ```
 */
export async function startTheReadingMinute(request: TheReadingRequest,): Promise<number> {
  /**
   The folder each round's hyperfine JSON is written into.
   */
  const jsonFolder = hyperfineJsonFolderOf({ readingsFile: request.options
    .readingsFile, },);
  await request.makeFolder(jsonFolder,);
  return await takeRounds({
    request,
    round: 1,
    startedAt: request.now(),
    streaks: new Map<string, number>(),
  },);
}

//endregion The hold

//region The seams the command runs with

/**
 Waits, which is what the hold does between two rounds.

 A timer is a callback the runtime calls, so the promise around it is the one place this package bridges a callback to `await`
 (`AGENTS.md`, rule `PP1`).

 @param milliseconds - how long to wait

 @example
 ```ts
 await waitMilliseconds(1_000);
 ```
 */
export async function waitMilliseconds(milliseconds: number,): Promise<void> {
  /* oxlint-disable promise/avoid-new -- a timer is a callback API, the one bridge PP1 allows */
  await new Promise(function resolveAfterTheWait(resolve,) {
    setTimeout(
      resolve,
      milliseconds,
    );
  },);
  /* oxlint-enable promise/avoid-new */
}

/**
 Appends text to a file, which is how the readings file grows one line a round.

 @param path - the file

 @param text - what to add to its end

 @example
 ```ts
 await appendToFile({ path: '/a/b.jsonl', text: '{}\n', });
 ```
 */
export async function appendToFile({
  path,
  text,
}: {
  readonly path: string;
  readonly text: string;
},): Promise<void> {
  await appendFile(
    path,
    text,
    'utf8',
  );
}

/**
 Makes a folder, which the folder of each round's hyperfine JSON is made with.

 @param path - the folder

 @example
 ```ts
 await makeFolder('/a/hyperfine-json-of-each-round');
 ```
 */
export async function makeFolder(path: string,): Promise<void> {
  await mkdir(
    path,
    { recursive: true, },
  );
}

/**
 Reads a file as text, which is how the kernel's records and each round's JSON are read.

 @param path - the file

 @returns what it holds

 @example
 ```ts
 const shown = await readTextFile('/proc/loadavg');
 ```
 */
export async function readTextFile(path: string,): Promise<string> {
  return await readFile(
    path,
    'utf8',
  );
}

//endregion The seams the command runs with

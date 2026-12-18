/**
 The two quiet findings of the agent watch: an agent whose feed has been silent for twenty minutes, named once in forty, and a
 program that has kept more than one and a half processors busy on average for ten minutes in a run's worktree, named once.

 The findings are `wait-leaving-out-the-ended.py`'s own, in the words that script printed: both incidents it was written after
 are the reason the watch exists beside the wait for endings.

 @module
 */

import {
  readdir,
  readlink,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';
import { MILLISECONDS_PER_MINUTE, } from './overdue-constants.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import {
  firstWordOf,
  isDigitsOnly,
} from './text-of-an-option.ts';
import { wordsInProse, } from './words-of-a-text.ts';

//region Constants

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 Seconds in a minute.
 */
const SECONDS_PER_MINUTE = 60;

/**
 The minutes an agent's feed may stay unwritten before the watch names it.
 */
export const SILENT_MINUTES = 20;

/**
 The minutes between two namings of the same silent agent: forty, so a forgotten one is repeated about twice an hour.
 */
export const SILENT_TELL_MINUTES = 40;

/**
 The seconds between two namings of the same silent agent.
 */
const SILENT_TELL_SECONDS = SILENT_TELL_MINUTES * SECONDS_PER_MINUTE;

/**
 The seconds a program must have run before the watch judges its processor average.
 */
export const SPINNING_MINIMUM_SECONDS = 600;

/**
 The average processors a program must pass before the watch names it as spinning.
 */
export const SPINNING_AVERAGE_PROCESSORS = 1.5;

/**
 How many named programs the spinning-told state keeps.
 */
export const SPINNING_KEPT_TELLS = 200;

/**
 The text a process's working folder carries for the watch to judge it a run's work.
 */
export const SPINNING_WORKTREE_MARKER = '/.claude/worktrees/pi-';

/**
 The divider whose text after it a spinning line prints.
 */
const SPINNING_WORKTREE_DIVIDER = '/.claude/worktrees/';

/**
 How much of the worktree path a spinning line prints, in characters.
 */
const SPINNING_WORKTREE_CHARACTERS = 70;

/**
 The file a run's feed is written to.
 */
const FEED_FILE_NAME = 'feed.jsonl';

/**
 The columns of a `ps` line before the program's name: the process number, its age and its processor time.
 */
const WORDS_BEFORE_THE_NAME = 3;

/**
 The columns of a `ps` line a program line needs, the name included.
 */
const WORDS_OF_A_PROGRAM_LINE = WORDS_BEFORE_THE_NAME + 1;

/**
 The start of every unit a run is started as.
 */
const PI_UNIT_PREFIX = 'pi-';

/**
 The unit suffix every service unit name carries.
 */
const SERVICE_SUFFIX = '.service';

/**
 The word in a unit's name that marks the plugin refresh, which is no agent's unit.
 */
const PLUGINS_REFRESH_MARK = 'plugins-refresh';

//endregion Constants

//region Silent agents

/**
 Reads the newest write time of one agent's feeds, or nothing when no feed of it is there.

 @param runsFolder - the folder the driver writes one run folder per run into

 @param name - the agent's name

 @returns the newest feed's modification time, in milliseconds since the epoch

 @example
 ```ts
 const newest = await newestFeedWriteOf({ runsFolder: '/runs', name: 'a-agent' },);
 ```
 */
async function newestFeedWriteOf({
  runsFolder,
  name,
}: {
  readonly runsFolder: string;
  readonly name: string;
},): Promise<{ readonly mtimeMs?: number }> {
  /**
   The entries of the runs folder, or none for a folder that is not there yet.
   */
  const entries = await entriesOrNothingIn(runsFolder,);
  /**
   The feed folders of this agent, whose suffix after its name is a run number.
   */
  const folders = entries.filter(function isARunOfThisName(entry,) {
    return entry.startsWith(`${name}-`,) && isDigitsOnly(entry.slice(name.length + 1,),);
  },);
  /**
   Each feed's write time, or nothing for a feed not written yet.
   */
  const times = await Promise.all(folders.map(async function feedTime(folder,) {
    try {
      /**
       The feed's metadata.
       */
      const metadata = await stat(join(
        runsFolder,
        folder,
        FEED_FILE_NAME,
      ),);
      return metadata.mtimeMs;
    }
    catch (error) {
      // A run folder with no feed yet is a run that has written nothing this watch judges.
      if (errorCodeOf(error,) === MISSING_PATH_CODE) {
        return undefined;
      }
      throw error;
    }
  },));
  /**
   The write times that exist.
   */
  const written = times.filter(function isATime(time,): time is number {
    return time !== undefined;
  },);
  return (written.length === 0) ? {} : { mtimeMs: Math.max(...written,), };
}

/**
 Reads the entries of a runs folder, or none for a folder that is not there.

 @param runsFolder - the folder to list

 @returns its entries, or none

 @example
 ```ts
 const entries = await entriesOrNothingIn('/runs',);
 ```
 */
async function entriesOrNothingIn(runsFolder: string,): Promise<readonly string[]> {
  try {
    return await readdir(runsFolder,);
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return [];
    }
    throw error;
  }
}

/**
 Reads the agents whose feed has been silent long enough to name, and the new state of what was told.

 @param unitsText - what the manager printed for the active units

 @param runsFolder - the folder the driver writes one run folder per run into

 @param told - when each silent agent was last named, in epoch seconds

 @param now - the clock reading the look is taken at

 @returns the lines to print and the told state to keep when they are not empty

 @example
 ```ts
 const found = await silentLinesOf({ unitsText: 'pi-a.service active', runsFolder: '/runs', told: {}, now: new Date() },);
 ```
 */
export async function silentLinesOf({
  unitsText,
  runsFolder,
  told,
  now,
}: {
  readonly unitsText: string;
  readonly runsFolder: string;
  readonly told: Readonly<Record<string, number>>;
  readonly now: Date;
},): Promise<{
  readonly lines: readonly string[];
  readonly told: Readonly<Record<string, number>>;
}> {
  /**
   The agents the manager lists as running, each once, in the listing's order.
   */
  const names: string[] = [];
  for (const line of unitsText.split(
    '\n',
  )) {
    /**
     The unit's name, which is the line's first word.
     */
    const unitName = firstWordOf(line,);
    if ((!unitName.startsWith(PI_UNIT_PREFIX,)) || unitName.includes(PLUGINS_REFRESH_MARK,)) {
      continue;
    }
    /**
     The agent's name, which the unit name carries between its prefix and its service suffix.
     */
    const name = unitName.slice(
      PI_UNIT_PREFIX.length,
      -SERVICE_SUFFIX.length,
    );
    if ((name !== '') && (!names.includes(name,))) {
      names.push(name,);
    }
  }
  /**
   Each agent's newest feed write time, or nothing when it has no feed.
   */
  const newest = await Promise.all(names.map(function feedOf(name,) {
    return newestFeedWriteOf({
      runsFolder,
      name,
    },);
  },));
  /**
   The told state with this look's namings added.
   */
  const updated: Record<string, number> = { ...told, };
  /**
   The lines to print.
   */
  const lines: string[] = [];
  /**
   The clock reading in epoch seconds, as the state file writes it.
   */
  const nowSeconds = now.getTime() / MILLISECONDS_PER_SECOND;
  for (let index = 0; index < names.length; index += 1) {
    /**
     The agent's name.
     */
    const name = names[index] ?? '';
    /**
     Its newest feed write time.
     */
    const mtimeMs = newest[index]
      ?.mtimeMs;
    if (mtimeMs === undefined) {
      continue;
    }
    /**
     How many minutes the feed has been silent.
     */
    const minutes = (now.getTime() - mtimeMs) / MILLISECONDS_PER_MINUTE;
    if ((minutes < SILENT_MINUTES) || ((nowSeconds - (updated[name] ?? 0)) < SILENT_TELL_SECONDS)) {
      continue;
    }
    updated[name] = nowSeconds;
    lines.push(`SILENT ${minutes.toFixed(0,)} min ${name}: read its open command and end it when it does nothing`,);
  }
  return {
    lines,
    told: updated,
  };
}

//endregion Silent agents

//region Spinning programs

/**
 One program line of what `ps` printed.
 */
type ProgramLine = {
  /**
   The process number.
   */
  readonly pid: number;

  /**
   How long it has been running, in seconds.
   */
  readonly ageSeconds: number;

  /**
   The whole processor seconds it has used.
   */
  readonly cpuSeconds: number;

  /**
   The program's short name, as `comm` prints it.
   */
  readonly name: string;
};

/**
 Reads one line of what `ps` printed for the spinning check.

 @param line - one line of `ps -eo pid=,etimes=,cputimes=,comm=`

 @returns the program, or nothing for a line that does not describe one

 @example
 ```ts
 const program = programOfPsLine(' 42 601 1000 node',);
 ```
 */
export function programOfPsLine(line: string,): { readonly program?: ProgramLine } {
  /**
   The line's whitespace-separated words, which keep the name's own spaces when joined back.
   */
  const words = wordsInProse(line,);
  if (words.length < WORDS_OF_A_PROGRAM_LINE) {
    return {};
  }
  /**
   The process number's text.
   */
  const pidText = words[0] ?? '';
  /**
   The age's text.
   */
  const ageText = words[1] ?? '';
  /**
   The processor time's text.
   */
  const cpuText = words[2] ?? '';
  if ((!isDigitsOnly(pidText,)) || (!isDigitsOnly(ageText,))
    || (!isDigitsOnly(cpuText,))) {
    return {};
  }
  return {
    program: {
      pid: Number(pidText,),
      ageSeconds: Number(ageText,),
      cpuSeconds: Number(cpuText,),
      name: words.slice(WORDS_BEFORE_THE_NAME,)
        .join(' ',),
    },
  };
}

/**
 Reads the lines of the programs that have kept more than one and a half processors busy for ten minutes, and the new state of
 what was told.

 @param psOutput - what `ps` printed for the spinning check

 @param processFolder - the folder holding the machine's process records, `/proc` here

 @param told - the programs already named, each `pid comm`

 @returns the lines to print and the told state to keep when they are not empty

 @example
 ```ts
 const found = await spinningLinesOf({ psOutput: '', processFolder: '/proc', told: [] },);
 ```
 */
export async function spinningLinesOf({
  psOutput,
  processFolder,
  told,
}: {
  readonly psOutput: string;
  readonly processFolder: string;
  readonly told: readonly string[];
},): Promise<{
  readonly lines: readonly string[];
  readonly told: readonly string[];
}> {
  /**
   The programs past both bars.
   */
  const candidates: ProgramLine[] = [];
  for (const line of psOutput.split(
    '\n',
  )) {
    /**
     The program this line describes, when it describes one.
     */
    const { program, } = programOfPsLine(line,);
    if (program === undefined) {
      continue;
    }
    if ((program.ageSeconds < SPINNING_MINIMUM_SECONDS)
      || (program.cpuSeconds < (SPINNING_AVERAGE_PROCESSORS * program.ageSeconds))) {
      continue;
    }
    candidates.push(program,);
  }
  /**
   Each candidate's working folder, read from the process record.
   */
  const folders = await Promise.all(candidates.map(async function cwdOf(program,) {
    try {
      return await readlink(join(
        processFolder,
        String(program.pid,),
        'cwd',
      ),);
    }
    catch (_error: unknown) {
      // A process that ended while its record was read has no working folder to judge.
      return '';
    }
  },));
  /**
   The told state with this look's namings added.
   */
  const updated: string[] = [...told,];
  /**
   The lines to print.
   */
  const lines: string[] = [];
  for (let index = 0; index < candidates.length; index += 1) {
    /**
     The program past the bars.
     */
    const program = candidates[index];
    if (program === undefined) {
      continue;
    }
    /**
     Its working folder.
     */
    const folder = folders[index] ?? '';
    if (!folder.includes(SPINNING_WORKTREE_MARKER,)) {
      continue;
    }
    /**
     The entry the told state keeps for this program.
     */
    const entry = `${String(program.pid,)} ${program.name}`;
    if (updated.includes(entry,)) {
      continue;
    }
    updated.push(entry,);
    /**
     Where the divider's text starts in the working folder.
     */
    const divider = folder.indexOf(SPINNING_WORKTREE_DIVIDER,);
    /**
     The worktree part the line prints.
     */
    const where = folder.slice(divider + SPINNING_WORKTREE_DIVIDER.length,)
      .slice(
      0,
      SPINNING_WORKTREE_CHARACTERS,
      );
    lines.push(`SPINNING ${String(Math.floor(program.ageSeconds / SECONDS_PER_MINUTE,),)} min, ${(program.cpuSeconds / program.ageSeconds).toFixed(1,)} processors: ${String(program.pid,)} ${program.name} in ${where}: read its command and end it when it cannot finish`,);
  }
  return {
    lines,
    told: (lines.length === 0) ? updated : updated.slice(-SPINNING_KEPT_TELLS,),
  };
}

//endregion Spinning programs

/**
 Carries the old `--cpu` option over to `--cpu-percent` for a run that a launcher started before the rename is waking or
 resuming, and refuses it everywhere else.

 The rename of 2026-12-20 changed `--cpu` to `--cpu-percent`. A launcher process that loaded the old code before the change keeps
 the command line it parsed and starts a new launcher with those words when it wakes a run whose own work outlived its turn
 (`wakeResumeWordsOf` included `--cpu`), and a run continued with `--session-of` or resumed from a finished run arrives with the
 old name as well. That would lose the wake or resume, so the old name is accepted only for a run whose own record (the
 `session.json` or `summary.json` of a folder of that run's name under the runs folder) names the session file given with
 `--session`.

 This bridge is not trust in the caller: a fresh start that names `--cpu` has no such record naming its session and is refused.
 Remove it once no launcher started before 2026-12-20 can still be running: a launcher lives no longer than its run's wall clock,
 and a wake chain ends after `WAKE_LIMIT` wakes, so no process started on the old command line remains after those bounds.

 @module
 */

import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';
import { oldCpuOptionRefusalOf, } from './minimum-cpu-percent-of-a-run.ts';
import {
  oldCpuOptionIn,
  optionValueIn,
  wordsWithOldCpuRenamed,
} from './old-cpu-option-words.ts';
import {
  WORKTREE_LAUNCHER_USAGE,
  WorktreeLauncherOptionsError,
} from './parse-worktree-launcher-options.ts';
import { isRecord, } from './read-pi-fields.ts';
import { DEFAULT_RUNS_FOLDER_IN_HOME, } from './reviewer-of-a-change.ts';
import { isDigitsOnly, } from './text-of-an-option.ts';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 The name of the record a run writes of its session file.
 */
const SESSION_RECORD_NAME = 'session.json';

/**
 The name of the summary a finished run writes.
 */
const SUMMARY_RECORD_NAME = 'summary.json';

/**
 Reads one JSON object of a run folder's record, or nothing when it is not there or holds no JSON object.

 @param file - the record's path

 @returns the record, or nothing when it names no JSON object

 @example
 ```ts
 const record = await recordObjectIn({ file: '/runs/a-1/session.json', });
 ```
 */
async function recordObjectIn({ file, }: { readonly file: string },): Promise<{
  readonly record?: Readonly<Record<string, unknown>>;
}> {
  try {
    /**
     What the record holds, of any shape.
     */
    const held: unknown = JSON.parse(await readFile(
      file,
      'utf8',
    ),);
    return isRecord(held,) ? { record: held, } : {};
  }
  catch (error) {
    // A record that is not there or is not JSON names no session file; another error is a record this reading cannot call a match.
    if ((errorCodeOf(error,) === MISSING_PATH_CODE) || (error instanceof SyntaxError)) {
      return {};
    }
    throw error;
  }
}

/**
 Reads the session file a run folder's own record names, from `session.json` or `summary.json`.

 @param runFolder - the run folder whose record is read

 @returns the session file the record names, or nothing when neither record names one this code reads

 @example
 ```ts
 const named = await recordedSessionFileIn({ runFolder: '/runs/a-1', });
 ```
 */
async function recordedSessionFileIn({ runFolder, }: { readonly runFolder: string },): Promise<{
  readonly file?: string;
}> {
  /**
   Both records read at once, each as its JSON object or nothing.
   */
  const [sessionRecord, summaryRecord,] = await Promise.all([
    recordObjectIn({ file: join(
      runFolder,
      SESSION_RECORD_NAME,
    ), },),
    recordObjectIn({ file: join(
      runFolder,
      SUMMARY_RECORD_NAME,
    ), },),
  ],);
  if (sessionRecord.record !== undefined) {
    /**
     The session file the run's record names.
     */
    const { sessionFile, } = sessionRecord.record;
    if (((typeof sessionFile) === 'string') && (sessionFile !== '')) {
      return { file: sessionFile, };
    }
  }
  if (summaryRecord.record !== undefined) {
    /**
     Pi's session statistics as the summary holds them.
     */
    const { sessionStats, } = summaryRecord.record;
    if (isRecord(sessionStats,)) {
      /**
       The session file the summary names.
       */
      const { sessionFile, } = sessionStats;
      if (((typeof sessionFile) === 'string') && (sessionFile !== '')) {
        return { file: sessionFile, };
      }
    }
  }
  return {};
}

/**
 Reads the entries of a runs folder, or none when the folder is not there.

 @param runsFolder - the folder the run folders live in

 @returns the folder's entries

 @example
 ```ts
 const entries = await runEntriesIn({ runsFolder: '/runs', });
 ```
 */
async function runEntriesIn({ runsFolder, }: { readonly runsFolder: string },): Promise<readonly string[]> {
  try {
    return await readdir(runsFolder,);
  }
  catch (error) {
    // A runs folder that is not there holds no record that names the session, so the old option is refused rather than trusted.
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return [];
    }
    throw error;
  }
}

/**
 Says whether the run's own record in the runs folder, under the run's own name, names this session file.

 @param runsFolder - the folder the run folders live in

 @param runName - the run's name, which its run folders start with

 @param sessionFile - the session file the launcher was given

 @returns whether a run folder of that name has a record naming that session file

 @example
 ```ts
 const allowed = await runRecordNamesSession({ runsFolder: '/runs', runName: 'a', sessionFile: '/s/a.jsonl', });
 ```
 */
async function runRecordNamesSession({
  runsFolder,
  runName,
  sessionFile,
}: {
  readonly runsFolder: string;
  readonly runName: string;
  readonly sessionFile: string;
}): Promise<boolean> {
  /**
   The runs folder's entries, or none when the folder cannot be read as a list of runs.
   */
  const entries = await runEntriesIn({ runsFolder, },);
  /**
   The folders of this run name's numbered attempts.
   */
  const attempts = entries.filter(function isAnAttemptOfThisRun(entry,) {
    return entry.startsWith(`${runName}-`,)
      && isDigitsOnly(entry.slice(runName.length + 1,),);
  },);
  /**
   Whether each attempt's own record names the session file.
   */
  const named = await Promise.all(attempts.map(async function matches(attempt,) {
    /**
     What the record names.
     */
    const { file, } = await recordedSessionFileIn({ runFolder: join(
      runsFolder,
      attempt,
    ), },);
    return file === sessionFile;
  },));
  return named.some(function isNamed(match,) {
    return match;
  },);
}

/**
 Reads the launcher's command line with an old `--cpu` option carried over to `--cpu-percent` when the run's own record names
 the session file the launcher is resuming, and refuses the old option otherwise.

 @param commandLine - arguments after the program name

 @param defaultRunsFolder - the runs folder when the command line names none

 @returns the command line with the old option renamed, or the command line unchanged when it names no old option

 @throws WorktreeLauncherOptionsError when the old option is given and no run record of that name names the session file

 @example
 ```ts
 const words = await carriedOverOldCpuOptionIn({ commandLine: ['--name=a', '--cpu=400', '--session=/s/a.jsonl', '--runs-folder=/runs',], });
 ```
 */
export async function carriedOverOldCpuOptionIn({
  commandLine,
  defaultRunsFolder,
}: {
  readonly commandLine: readonly string[];
  readonly defaultRunsFolder?: string;
}): Promise<readonly string[]> {
  /**
   The value the old option was given, or nothing when the command line names no old option.
   */
  const old = oldCpuOptionIn({ commandLine, },);
  if (old.value === undefined) {
    return commandLine;
  }
  /**
   The run's name, when the command line names one.
   */
  const runName = optionValueIn({
    commandLine,
    name: 'name',
  },)
    .value;
  /**
   The session file the run resumes, when the command line names one.
   */
  const sessionFile = optionValueIn({
    commandLine,
    name: 'session',
  },)
    .value;
  /**
   The runs folder the command line names, or the package's own default.
   */
  const givenRunsFolder = optionValueIn({
    commandLine,
    name: 'runs-folder',
  },);
  /**
   The runs folder the command line names, or the package's own default.
   */
  const runsFolder = givenRunsFolder.value ?? (defaultRunsFolder ?? join(
    homedir(),
    ...DEFAULT_RUNS_FOLDER_IN_HOME,
  ));
  /**
   The run's name, or empty text when the command line names none.
   */
  const namedRun = runName ?? '';
  /**
   The session file, or empty text when the command line names none.
   */
  const namedSession = sessionFile ?? '';
  if ((namedRun === '') || (namedSession === '')) {
    throw new WorktreeLauncherOptionsError(`${oldCpuOptionRefusalOf({ value: old.value, },)}\nUsage: ${WORKTREE_LAUNCHER_USAGE}`,);
  }
  if (await runRecordNamesSession({
    runsFolder,
    runName: namedRun,
    sessionFile: namedSession,
  },)) {
    return wordsWithOldCpuRenamed({ commandLine, },);
  }
  throw new WorktreeLauncherOptionsError(`${oldCpuOptionRefusalOf({ value: old.value, },)}\nUsage: ${WORKTREE_LAUNCHER_USAGE}`,);
}

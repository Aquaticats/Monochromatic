/**
 The words the pool gate hands the worktree launcher: the caller's own, with the pool a run was given written into them and a
 resumed run's folder turned into its session file.

 @module
 */

import {
  isAboveTheTaskTimeLimit,
} from './the-time-limit-of-one-task.ts';
import {
  MODEL_OPTION,
  PROVIDER_OPTION,
  RUNS_FOLDER_OPTION,
  SESSION_OF_OPTION,
  WALL_OPTION,
} from './parse-pool-gate-options.ts';
import type { ProviderPool, } from './pool-limits.ts';
import {
  LAUNCHER_OPTION_NAMES,
  type OptionWordValues,
  optionWordsOf,
} from './run-settings-of-one-run.ts';

/**
 What the launcher is given, and what a reader should be told about it.
 */
export type LauncherArguments = {
  /**
   The launcher's words, in the order they were written.
   */
  readonly words: readonly string[];

  /**
   The options the gate appended, in words, or empty text when it appended nothing.
   */
  readonly addedOptions: string;
};

/**
 Says how long a run on a pool that answers more slowly may last.

 @param wallSeconds - the wall clock the caller asked for

 @param wallFactor - how many times longer a run on the pool may last

 @returns the wall clock the launcher is given, in seconds

 @example
 ```ts
 const doubled = wallSecondsOn({ wallSeconds: 1_800, wallFactor: 2, },);
 ```
 */
export function wallSecondsOn({
  wallSeconds,
  wallFactor,
}: {
  readonly wallSeconds: number;
  readonly wallFactor: number;
},): number {
  return wallSeconds * wallFactor;
}

/**
 Writes one option's word through the shared serializer.

 @param values - the one setting and its value

 @returns the whole word, with its leading dashes

 @example
 ```ts
 const word = optionWordOf({ session: '/sessions/a.jsonl', });
 ```
 */
function optionWordOf(values: OptionWordValues,): string {
  return optionWordsOf({
    names: LAUNCHER_OPTION_NAMES,
    values,
  },)
    .join('',);
}

/**
 Says what the launcher is given: the caller's words, with the pool the run took written into the ones that name it, and the
 options the caller left out appended.

 A run that took the first pool with room gets that pool's provider and model, and its wall clock multiplied by how much slower
 that pool answers. A run on a virtual selection keeps the provider and model it named, so its router can still move a request on,
 and gets the largest wall factor of the pools that router may take. A run that resumes a session, or that names a model only one
 pool takes, keeps what its caller wrote and no wall factor is applied: it stays on the pool it named.

 @param commandLine - the words the caller wrote

 @param pool - the pool the run goes on, when it goes on one

 @param movesTheRun - whether the gate chose the pool rather than the caller

 @param wallFactor - how much longer a run on a virtual selection may last, when the run takes one

 @param wallSeconds - the wall clock the caller asked for, when it asked for one

 @param sessionFile - the session file of the run this one resumes, when it resumes one

 @param runsFolder - the folder the runs live in

 @returns the launcher's words, and the options that were appended

 @example
 ```ts
 const words = launcherArgumentsOf({ commandLine: ['--name=a',], pool: NEURALWATT_DEEPSEEK_FLEX, movesTheRun: true, wallSeconds: 600, sessionFile: '', runsFolder: '/runs', },);
 ```
 */
export function launcherArgumentsOf({
  commandLine,
  pool,
  movesTheRun,
  wallFactor,
  wallSeconds,
  sessionFile,
  runsFolder,
}: {
  readonly commandLine: readonly string[];
  readonly pool?: ProviderPool;
  readonly movesTheRun: boolean;
  readonly wallFactor?: number;
  readonly wallSeconds?: number;
  readonly sessionFile?: string;
  readonly runsFolder: string;
}): LauncherArguments {
  /**
   How much longer the run may last: the pool's own factor when the gate moved the run onto it, the factor a caller hands over for
   a run that keeps the virtual selection it named, and none at all for a run whose wall clock stays as its caller wrote it.
   */
  const factor = wallFactor ?? (((movesTheRun) && (pool !== undefined)) ? pool.wallFactor : undefined);
  /**
   The pool the gate moved the run onto, when it moved it.
   */
  const chosenPool = (movesTheRun) ? pool : undefined;
  /**
   The wall clock the run is given, when a pool factor scales it.
   */
  const scaledWallSeconds = ((wallSeconds === undefined) || (factor === undefined))
    ? undefined
    : wallSecondsOn({
      wallSeconds,
      wallFactor: factor,
    },);
  /**
   The words written so far.
   */
  const words = commandLine.map(function rewritten(word,) {
    if (word.startsWith(SESSION_OF_OPTION,)) {
      return optionWordOf({ session: sessionFile ?? '', },);
    }
    if (chosenPool !== undefined) {
      if (word.startsWith(PROVIDER_OPTION,)) {
        return optionWordOf({ provider: chosenPool.provider, },);
      }
      if (word.startsWith(MODEL_OPTION,)) {
        return optionWordOf({ model: chosenPool.model, },);
      }
    }
    return (word.startsWith(WALL_OPTION,) && (scaledWallSeconds !== undefined))
      ? optionWordOf({ wallSeconds: scaledWallSeconds, },)
      : word;
  },);
  /**
   Whether the caller's own limit fits one task and the slower pool's time for it needs the exception.
   */
  const addsTheTimeLimitException = (wallSeconds !== undefined) && (scaledWallSeconds !== undefined)
    && (!isAboveTheTaskTimeLimit(wallSeconds,))
    && isAboveTheTaskTimeLimit(scaledWallSeconds,);
  /**
   Whether the caller already named the provider.
   */
  const namesProvider = commandLine.some(function namesProvider(word,) {
    return word.startsWith(PROVIDER_OPTION,);
  },);
  /**
   Whether the caller already named the model.
   */
  const namesModel = commandLine.some(function namesModel(word,) {
    return word.startsWith(MODEL_OPTION,);
  },);
  /**
   Whether the caller already named the runs folder.
   */
  const namesRunsFolder = commandLine.some(function namesRunsFolder(word,) {
    return word.startsWith(RUNS_FOLDER_OPTION,);
  },);
  /**
   The options the caller left out, which the run cannot be started without.
   */
  const added = optionWordsOf({
    names: LAUNCHER_OPTION_NAMES,
    values: {
      ...((chosenPool === undefined) || namesProvider ? {} : { provider: chosenPool.provider, }),
      ...((chosenPool === undefined) || namesModel ? {} : { model: chosenPool.model, }),
      ...(namesRunsFolder ? {} : { runsFolder, }),
      ...(addsTheTimeLimitException ? { noEnforceTaskTimeLimit: true, } : {}),
    },
  },);
  return {
    words: [
      ...words,
      ...added,
    ],
    addedOptions: added.join(' ',),
  };
}

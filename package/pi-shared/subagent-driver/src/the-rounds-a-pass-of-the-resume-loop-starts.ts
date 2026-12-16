/**
 The rounds one pass of the resume loop starts: the pace command's answer, the batch list it keeps to that many, and the launcher
 the list is handed to.

 A pass that may start none of its cut rounds writes `keeps 0 of N` for the gate of held batches, never the pace command's own words
 for a list left whole: the gate reads the two numbers out of that line, and a pass that kept every cut round waiting must not read
 as one that found nothing waiting.

 @module
 */

import { join, } from 'node:path';
import {
  type ResumeAnswer,
  COMMAND_SECONDS,
  batchListUnreadableLineOf,
  cutLineOf,
  keepingNoneLineOf,
  uncountedBatchLineOf,
  whatAFailedCommandSaid,
} from './a-pass-of-the-resume-loop.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import {
  batchListPatternOf,
} from './name-of-a-batch-list.ts';
import {
  type PassSettings,
  askTheResumeCommand,
  fetchOriginOfTheLoop,
  linesOf,
  startTheBatch,
} from './the-commands-a-pass-of-the-resume-loop-starts.ts';
import { nameTheSilentRounds, } from './the-silent-rounds-a-pass-of-the-resume-loop-names.ts';
import {
  type RoundsInAList,
  batchFileOf,
  roundsInAList,
} from './the-batch-list-a-resume-names.ts';
import { isDigitsOnly, } from './text-of-an-option.ts';
import { isoSecondsOf, } from './the-clock-a-reading-carries.ts';

//region The rounds this pass may start

/**
 Starts the rounds a pass may start again, at the pace the pool's own answers allow.

 The pace command cuts the batch list to the rounds this pass may start, so the launcher it is handed starts that many and the
 rounds left out wait in the list for a later pass. The line this pass writes about them names the two counts the gate of held
 batches reads, and that line is written before the launcher runs, because a launcher can wait forty minutes for its rounds.

 @param settings - the commands, the folders and the lines of this pass

 @param batch - the batch list's name, as the resume command printed it

 @param namedRounds - how many rounds the resume command named, which is how many the pass was asked to resume

 @example
 ```ts
 await startWhatThisPassMay({ settings, batch: 'rounds-resumed-at-175045', namedRounds: 3 },);
 ```
 */
export async function startWhatThisPassMay({
  settings,
  batch,
  namedRounds,
}: {
  readonly settings: PassSettings;
  readonly batch: string;
  readonly namedRounds: number;
},): Promise<void> {
  /**
   The clock reading this step's lines are written at.
   */
  const at = new Date();
  /**
   The batch list the name carries.
   */
  const list = await batchFileOf({
    runsFolder: settings.runsFolder,
    batch,
  },);
  if (list.file === undefined) {
    /**
     What kept the list from being found.
     */
    const unfound = list.said ?? 'the batch list could not be found';
    settings.write(`${isoSecondsOf(at,)} ${unfound}, so this pass starts none of its rounds`,);
    settings.write(uncountedBatchLineOf({
      at,
      said: unfound,
      file: join(
        settings.runsFolder,
        batchListPatternOf({ batch, },),
      ),
      ofRounds: namedRounds,
    },),);
    return;
  }
  /**
   The batch list's path.
   */
  const { file, } = list;
  /**
   How many rounds the list held before this pass cut it.
   */
  const before = await roundsInAList({ file, },);
  if (before.rounds === undefined) {
    /**
     What reading it met.
     */
    const unreadable = before.said ?? 'the list is no list of entries';
    settings.write(batchListUnreadableLineOf({
      at,
      file,
      said: unreadable,
    },),);
    settings.write(uncountedBatchLineOf({
      at,
      said: unreadable,
      file,
      ofRounds: namedRounds,
    },),);
    return;
  }
  /**
   How many rounds it held.
   */
  const ofRounds = before.rounds;
  /**
   What the pace command answered.
   */
  const paced = await settings.run({
    command: process.execPath,
    words: [
      settings.pace,
      `--runs-folder=${settings.runsFolder}`,
      ...((settings.ceilingRounds === '') ? [] : [`--ceiling-rounds=${settings.ceilingRounds}`,]),
      `--batch-file=${file}`,
    ],
    environment: settings.environment,
    timeoutMilliseconds: COMMAND_SECONDS * MILLISECONDS_PER_SECOND,
  },);
  /**
   The pace command's own lines: its answer, then the line that says why.
   */
  const pacedLines = linesOf({ printed: paced.stdout, },);
  /**
   Its answer, which is a whole number when it answered.
   */
  const answer = pacedLines[0] ?? '';
  /**
   The reason that says why it could not be counted, absent when it answered.
   */
  const uncounted = (paced.status !== 0)
    ? whatAFailedCommandSaid({ answered: paced, },)
    : (isDigitsOnly(answer,) && (pacedLines.length >= 2))
      ? ''
      : 'the pace command printed no answer and the line that says why';
  if (uncounted !== '') {
    settings.write(uncountedBatchLineOf({
      at,
      said: uncounted,
      file,
      ofRounds,
    },),);
    settings.write(keepingNoneLineOf({
      at,
      file,
      ofRounds,
    },),);
    return;
  }
  /**
   How many rounds this pass may start, as the pace command answered it.
   */
  const mostToStart = Number(answer,);
  /**
   The list after the pace command kept it, which is what the launcher will be handed; a pass that may start none leaves it whole.
   */
  const after: RoundsInAList = (mostToStart === 0)
    ? { rounds: 0, }
    : await roundsInAList({ file, },);
  /**
   How many of the rounds this pass keeps for starting.
   */
  const kept = Math.min(
    after.rounds ?? 0,
    ofRounds,
  );
  settings.write(cutLineOf({
    at,
    why: pacedLines[1] ?? '',
    file,
    kept,
    ofRounds,
  },),);
  if (after.rounds === undefined) {
    settings.write(batchListUnreadableLineOf({
      at,
      file,
      said: after.said ?? 'the list is no list of entries',
    },),);
    return;
  }
  if (kept === 0) {
    settings.write(keepingNoneLineOf({
      at,
      file,
      ofRounds,
    },),);
    return;
  }
  await startTheBatch({
    settings,
    batch,
  },);
}

//endregion The rounds this pass may start

//region The pass

/**
 One pass: fetch, resume the rounds a provider error ended, and name the running rounds that fell silent.

 @param settings - the commands, the folders and the lines of this pass

 @example
 ```ts
 await onePassOfTheResumeLoop({ settings },);
 ```
 */
export async function onePassOfTheResumeLoop({ settings, }: { readonly settings: PassSettings },): Promise<void> {
  await fetchOriginOfTheLoop({ settings, },);
  /**
   What the resume command said about the rounds and the list it wrote, absent when it named none.
   */
  const { answer, } = await askTheResumeCommand({ settings, },);
  if (answer?.batch !== undefined) {
    await startWhatThisPassMay({
      settings,
      batch: answer.batch,
      namedRounds: answer.rounds,
    },);
  }
  await nameTheSilentRounds({ settings, },);
}

//endregion The pass

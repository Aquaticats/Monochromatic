/**
 The plays a scenario makes of a prompt around a compaction: one Pi finishes before it answers, one it never finishes, and one
 that fails before Pi says anything more. Every play is started without waiting for it, because a real Pi goes on answering
 other commands while its compaction runs and the stand-in has to keep reading them.

 @module
 */

import { setTimeout as wait, } from 'node:timers/promises';
import {
  answer,
  compactionStart,
  emit,
  failedCompaction,
  finishRun,
  finishedCompaction,
} from './stand-in-pi-records-fixture.ts';

/**
 Milliseconds a compaction takes in the scenarios that finish one, far above the silence bound a test asks for and far above the
 time the stand-in takes to report a compaction, so a wait that counted the compaction as silence would end mid-way through it.
 */
export const COMPACTION_MILLISECONDS = 1_000;

/**
 What Pi reports when its summarisation request is larger than its model will take, shaped as a failed `compaction_end` writes
 it.
 */
export const COMPACTION_FAILURE_TEXT = 'Auto-compaction failed: the request is larger than the model window';

/**
 Finishes the compaction and answers the prompt it held, once the compaction has run its course.

 @param id - command's identifier
 */
async function finishCompactionAndAnswer(id: unknown,): Promise<void> {
  await wait(COMPACTION_MILLISECONDS,);
  emit(finishedCompaction(),);
  answer({ id, },);
  finishRun('done',);
}

/**
 Compacts, leaving the prompt to be answered once the compaction ends.

 @param id - command's identifier

 @example
 ```ts
 compactThenAnswer('c1',);
 ```
 */
export function compactThenAnswer(id: unknown,): void {
  emit(compactionStart(),);
  void finishCompactionAndAnswer(id,);
}

/**
 Compacts and never finishes, then answers nothing: a compaction whose request no bound of Pi's own ever ends.

 @example
 ```ts
 void startCompactionNeverEnding();
 ```
 */
export function startCompactionNeverEnding(): void {
  emit(compactionStart(),);
}

/**
 Reports the failed compaction, once it has run its course, and answers nothing.

 The prompt the compaction held is never answered, which is the point: the session cannot be summarised, so Pi says nothing more.
 */
async function failAfterWaiting(): Promise<void> {
  await wait(COMPACTION_MILLISECONDS,);
  emit(failedCompaction({ errorMessage: COMPACTION_FAILURE_TEXT, },),);
}

/**
 Compacts, fails, and answers nothing more: the session cannot be summarised, so the model window is still overfull when the
 prompt would reach it.

 The prompt is never answered, so this play takes no identifier of one: nothing is emitted that an answer would name.

 @example
 ```ts
 failCompactionThenStaySilent();
 ```
 */
export function failCompactionThenStaySilent(): void {
  emit(compactionStart(),);
  void failAfterWaiting();
}


/**
 Milliseconds the first of two reports of one compaction runs before Pi reports the same compaction again, short enough that a
 wait which counted it twice would still have the bound left after the compaction ends.
 */
const SPLIT_REPORT_MILLISECONDS = 250;

/**
 Finishes the compaction whose start Pi reported twice, and answers the prompt it held.

 @param id - command's identifier
 */
async function finishSplitCompactionAndAnswer(id: unknown,): Promise<void> {
  await wait(COMPACTION_MILLISECONDS,);
  emit(finishedCompaction(),);
  answer({ id, },);
  finishRun('done',);
}

/**
 Reports one compaction twice, as a Pi that repeats itself would, then finishes it and answers the prompt.

 @param id - command's identifier

 @example
 ```ts
 reportCompactionTwice('c1',);
 ```
 */
export function reportCompactionTwice(id: unknown,): void {
  emit(compactionStart(),);
  void (async function reportAgain(): Promise<void> {
    await wait(SPLIT_REPORT_MILLISECONDS,);
    emit(compactionStart(),);
    await finishSplitCompactionAndAnswer(id,);
  })();
}
/**
 What each compaction scenario does with a prompt, by scenario name.
 */
export const compactionPlays: ReadonlyMap<string, (id: unknown,) => void> = new Map<
  string,
  (id: unknown,) => void
  >([
    [
      'compaction-then-answer',
      compactThenAnswer,
    ],
    [
      'compaction-never-ends',
      startCompactionNeverEnding,
    ],
    [
      'compaction-fails',
      failCompactionThenStaySilent,
    ],
    [
      'compaction-reported-twice',
      reportCompactionTwice,
    ],
  ],);

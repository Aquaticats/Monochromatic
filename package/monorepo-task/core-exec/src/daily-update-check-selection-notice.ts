/**
 The plain-language notice and journal lines for what the daily update's check pass selected and skipped.

 @module
 */

import type { CheckSelection, } from './daily-update-check-selection.ts';
import type { DailyUpdateEffects, } from './daily-update-run-types.ts';

/**
 Selected checks named in the run's notice; the journal lists all of them.
 */
export const LISTED_SELECTED_CHECKS = 12;

/**
 Skipped checks named in the run's notice; the journal and the report list all of them.
 */
export const LISTED_SKIPPED_CHECKS = 4;

/**
 The plain words telling the owner what the run selected and skipped and when the last full Rust pass ran.

 @param selection - the run's selection

 @returns the notice text

 @example
 ```ts
 const notice = selectionNotice(selection,);
 ```
 */
export function selectionNotice(selection: CheckSelection,): string {
  /**
   The selection's parts, read once.
   */
  const {
    selected,
    skipped,
    fullPass,
    fullPassReason,
    rustFullPass,
    lastFullRustPassAtBefore,
    compilerMoves,
    linterMoves,
    rustCompilerMoved,
  } = selection;
  /**
   The full-pass words, empty on a normal night.
   */
  const fullPassWords = fullPass ? ` (${fullPassReason})` : '';
  /**
   The last full Rust pass time, or that none was recorded.
   */
  const lastPassWords = lastFullRustPassAtBefore === '' ? 'no recorded time' : lastFullRustPassAtBefore;
  /**
   The words saying whether the weekly pass ran now.
   */
  const dueWords = rustFullPass ? ', and is due now, so every Rust check ran' : '';
  /**
   The opening line with the counts and the last full Rust pass.
   */
  const opening = `Selected ${String(selected.length,)} package check(s)${fullPassWords}, skipped ${
    String(skipped.length,)
  }; the last full Rust pass ran at ${lastPassWords}${dueWords}.`;
  /**
   The selected checks shown in the notice.
   */
  const shownSelected = selected.slice(
    0,
    LISTED_SELECTED_CHECKS,
  );
  /**
   Lines naming the selected checks and their reasons, capped for the notice.
   */
  const selectedLines = shownSelected.map(function lineOf(entry,) {
    /**
     The check's reasons as one phrase.
     */
    const { reasons, } = entry;
    /**
     Their words joined for one line.
     */
    const reasonsWords = reasons.join('; ',);
    return `  selected ${entry.package} ${entry.task}: ${reasonsWords}`;
  },);
  if (selected.length > LISTED_SELECTED_CHECKS) {
    selectedLines.push(
      `  and ${String(selected.length - LISTED_SELECTED_CHECKS,)} more selected checks; the journal lists them all.`,
    );
  }
  /**
   The skipped checks shown in the notice.
   */
  const shownSkipped = skipped.slice(
    0,
    LISTED_SKIPPED_CHECKS,
  );
  /**
   Lines naming the skipped checks and the reason they were skipped, capped for the notice.
   */
  const skippedLines = shownSkipped.map(function lineOf(entry,) {
    return `  skipped ${entry.package} ${entry.task}: ${entry.reason}`;
  },);
  if (skipped.length > LISTED_SKIPPED_CHECKS) {
    skippedLines.push(
      `  and ${String(skipped.length - LISTED_SKIPPED_CHECKS,)} more skipped checks; the journal lists them all.`,
    );
  }
  /**
   Writes one move in words.

   @param move - one lock move

   @returns the move in words
   */
  function moveWords(move: (typeof compilerMoves)[number],): string {
    return `${move.name} ${move.from} to ${move.to}`;
  }
  /**
   The compiler move line, absent when the compiler did not move.
   */
  const compilerMoveLines = compilerMoves.map(moveWords,);
  /**
   The compiler move words joined.
   */
  const compilerWords = compilerMoveLines.join('; ',);
  /**
   The linter move words.
   */
  const linterMoveLines = linterMoves.map(moveWords,);
  /**
   The linter move words joined.
   */
  const linterWords = linterMoveLines.join('; ',);
  return [
    opening,
    ...selectedLines,
    ...skippedLines,
    ...(compilerMoves.length === 0 ? [] : [
      `  the TypeScript compiler moved, so every TypeScript check was selected: ${compilerWords}`,
    ]),
    ...(linterMoves.length === 0 ? [] : [
      `  the linter moved, so every package that declares lint:oxlint runs it: ${linterWords}`,
    ]),
    ...(
      (rustCompilerMoved) && (!rustFullPass) ? [
        '  the Rust compiler moved, which alone selects no Rust check; only the weekly full Rust pass checks every Rust package',
      ] : []
    ),
  ].join('\n',);
}

/**
 Writes the selection summary and each selected and skipped line to the journal.

 @param effects - the outside world of the update

 @param selection - the run's selection

 @example
 ```ts
 logSelection({ effects, selection, });
 ```
 */
export function logSelection({
  effects,
  selection,
}: {
  readonly effects: DailyUpdateEffects;
  readonly selection: CheckSelection;
},): void {
  for (const entry of selection.selected) {
    /**
     The check's reasons.
     */
    const { reasons, } = entry;
    /**
     The check's reasons as one phrase.
     */
    const reasonsWords = reasons.join('; ',);
    effects.log(`selected check ${entry.package} ${entry.task}: ${reasonsWords}`,);
  }
  for (const entry of selection.skipped) {
    effects.log(`skipped check ${entry.package} ${entry.task}: ${entry.reason}`,);
  }
  /**
   The last full Rust pass time, or that none was recorded.
   */
  const lastPassWords = selection.lastFullRustPassAtBefore === ''
    ? 'no recorded time'
    : selection.lastFullRustPassAtBefore;
  /**
   The words saying whether the weekly pass ran now.
   */
  const dueWords = selection.rustFullPass ? ', and every Rust check runs now' : '';
  effects.log(`the last full Rust pass ran at ${lastPassWords}${dueWords}`,);
}

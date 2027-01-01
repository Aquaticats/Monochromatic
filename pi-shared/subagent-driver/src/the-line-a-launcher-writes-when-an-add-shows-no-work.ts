/**
 The line a launcher writes when it ended a worktree add because the add showed no sign of work.

 It names what happened, the step the add last said it was in, the window that held and where that window comes from, and what a
 reader can do, because an add ended while the machine was only slow is the cost the owner's answer of 2026-11-29 accepts
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "How a slow `git worktree add` is judged: a bound on silence").

 @module
 */

import {
  classWordsOf,
  QUIET_WINDOW_VARIABLE,
  type GitStepClass,
} from './quiet-windows-of-the-git-wrapper.ts';

//region Constants

/**
 Milliseconds in one second, for the figures the line says.
 */
const MILLISECONDS_PER_SECOND = 1_000;

//endregion Constants

/**
 What the launcher saw when it ended an add for showing no sign of work.
 */
export type QuietEnding = {
  /**
   How long the add showed nothing, in milliseconds.
   */
  readonly quietMilliseconds: number;

  /**
   How long the add ran, in milliseconds, which is longer than the silence whenever it worked first.
   */
  readonly ranMilliseconds: number;

  /**
   The window that held, in milliseconds.
   */
  readonly windowMilliseconds: number;

  /**
   Which of the wrapper's two windows that was.
   */
  readonly stepClass: GitStepClass;

  /**
   What the add last said it was doing, or nothing when it printed no notice naming a step.
   */
  readonly stepWords?: string;
};

/**
 Says a window's length to a reader, in the words an amount of seconds takes.

 @param milliseconds - the window's length

 @returns the length as the words after a length read

 @example
 ```ts
 const said = windowInWords(300_000);
 ```
 */
function windowInWords(milliseconds: number,): string {
  /**
   The whole seconds the window lasts, which every window is a whole number of.
   */
  const seconds = Math.round(milliseconds / MILLISECONDS_PER_SECOND,);
  return `${String(seconds,)} second${(seconds === 1) ? '' : 's'}`;
}

/**
 The line a launcher writes when it ended an add because the add showed no sign of work.

 @param ending - what the launcher saw

 @returns the sentence a reader gets, and that the start's own failure line carries

 @example
 ```ts
 const line = theQuietEndingLine({ ending });
 ```
 */
export function theQuietEndingLine({ ending, }: { readonly ending: QuietEnding },): string {
  /**
   What the add was doing, as it last said, or the fact that it never said.
   */
  const doing = (ending.stepWords === undefined)
    ? 'and it printed no notice naming a step it is in'
    : `while ${ending.stepWords}`;
  return `\`git worktree add\` showed no sign of work for ${windowInWords(ending.quietMilliseconds,)}, ${doing}, so this command `
    + `stopped waiting after ${windowInWords(ending.ranMilliseconds,)} and left the add running to its end. The `
    + `${windowInWords(ending.windowMilliseconds,)} is the window the Git policy wrapper gives `
    + `${classWordsOf({ stepClass: ending.stepClass, })}, the rule it applies to every Git process it starts, and `
    + `${QUIET_WINDOW_VARIABLE} changes both of its windows. A step is working while its lines move (another step, another `
    + 'process it waits for, a count that restarts) or while it moves bytes on the disk; a notice that is only a clock counting '
    + 'is not work, or a copy that stopped would print one for ever. If this add was only slow, start it again with a longer '
    + `${QUIET_WINDOW_VARIABLE}: this command killed nothing, so the add still running will finish on its own, and the `
    + 'worktree and branch it makes are left for a reader to check with `git worktree list` and `git branch`.';
}

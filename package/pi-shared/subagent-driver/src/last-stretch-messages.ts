/**
 What the last-stretch steering messages and report prompts say: the minutes left of the wall clock, the turns left before the
 turn cap, what to finish before either limit ends the run, and the calls a report reserve or turn cap cut.

 @module
 */

import type { CutCall, } from './driver-types.ts';

/**
 The phrase for minutes left, singular for one minute.

 @param minutesLeft - the minutes of wall clock left, at least one

 @returns the phrase with its verb
 */
function minutesLeftTextOf(minutesLeft: number,): string {
  return (minutesLeft === 1) ? '1 minute is' : `${String(minutesLeft,)} minutes are`;
}

/**
 The phrase for turns left, singular for one turn.

 @param turnsLeft - the turns left before the cap, at least one

 @returns the phrase with its verb
 */
function turnsLeftTextOf(turnsLeft: number,): string {
  return (turnsLeft === 1) ? '1 turn is' : `${String(turnsLeft,)} turns are`;
}

/**
 The sentence both steering messages carry: whichever limit is reached first ends the run.

 @returns the sentence
 */
function whicheverEndsFirstText(): string {
  return 'The run ends at whichever of its wall clock and its turn cap is reached first.';
}

/**
 The actions every last-stretch message asks of the run.

 @returns the actions, in order
 */
function finishTheRunText(): string {
  return 'Commit what you have and say in the message what is unfinished, start nothing long any more, end every rented machine you started and check that it is gone, and write your report as your last message.';
}

/**
 What the wall-clock last-stretch steering message says: how many minutes are left of the wall clock, how many turns are left
 before the turn cap, and what the run must do before either limit ends it.

 @param minutesLeft - the minutes of wall clock left, at least one

 @param turnsLeft - the turns left before the turn cap, when the message names them

 @returns the message the run is steered with

 @example
 ```ts
 const message = lastStretchMessageOf({ minutesLeft: 25, turnsLeft: 60, });
 ```
 */
export function lastStretchMessageOf({
  minutesLeft,
  turnsLeft,
}: {
  readonly minutesLeft: number;
  readonly turnsLeft?: number;
},): string {
  if (turnsLeft === undefined) {
    return `About ${minutesLeftTextOf(minutesLeft,)} left of this run's wall clock. ${finishTheRunText()}`;
  }
  return `About ${minutesLeftTextOf(minutesLeft,)} left of this run's wall clock and ${turnsLeftTextOf(turnsLeft,)} left before its turn cap. ${whicheverEndsFirstText()} ${finishTheRunText()}`;
}

/**
 What the turn-cap last-stretch steering message says: how many turns are left before the cap, how many minutes are left of the
 wall clock, and what the run must do before either limit ends it.

 @param turnsLeft - the turns left before the cap, at least one

 @param minutesLeft - the minutes of wall clock left, at least one

 @returns the message the run is steered with

 @example
 ```ts
 const message = turnStretchMessageOf({ turnsLeft: 12, minutesLeft: 25, });
 ```
 */
export function turnStretchMessageOf({
  turnsLeft,
  minutesLeft,
}: {
  readonly turnsLeft: number;
  readonly minutesLeft: number;
},): string {
  return `About ${turnsLeftTextOf(turnsLeft,)} left before this run's turn cap and about ${minutesLeftTextOf(minutesLeft,)} left of its wall clock. ${whicheverEndsFirstText()} ${finishTheRunText()}`;
}

/**
 One cut call as a report prompt names it: the tool and the command or arguments it ran.

 @param call - the call the report reserve or turn cap cut

 @returns the tool and what it ran
 */
function describedCutCallOf(call: CutCall,): string {
  /**
   What the call ran, whole when it named a command and otherwise its arguments preview.
   */
  const what = call.command ?? call.argumentsPreview;
  return (what === '')
    ? `${call.tool} (no arguments recorded)`
    : `${call.tool} (${what})`;
}

/**
 The calls as a report prompt names them.

 @param calls - the calls the reserve or cap cut

 @returns each call described, joined in order
 */
function describedCallsOf(calls: readonly CutCall[],): string {
  return calls.map(describedCutCallOf,)
    .join('; ',);
}

/**
 What the prompt after the report reserve cut says: that the call was cut, what it was, and that the report is now the only
 thing to write.

 @param calls - the calls the report reserve cut

 @returns the message asking for the report

 @example
 ```ts
 const message = reportAfterCutMessageOf({ calls: [{ tool: 'bash', argumentsPreview: '', openMilliseconds: 1, },], });
 ```
 */
export function reportAfterCutMessageOf({ calls, }: { readonly calls: readonly CutCall[] },): string {
  return `The report reserve was reached, so the tool call that was still open was cut: ${describedCallsOf(calls)}. Write your report now as your last message, starting nothing long and making no tool call.`;
}

/**
 What the prompt after the turn cap was reached says: that the cap was reached, which call was cut when one was open, and that
 the report is now the only thing to write.

 @param calls - the calls the turn cap cut, empty when none stood open

 @returns the message asking for the report

 @example
 ```ts
 const message = reportAtTurnCapMessageOf({ calls: [], });
 ```
 */
export function reportAtTurnCapMessageOf({ calls, }: { readonly calls: readonly CutCall[] },): string {
  if (calls.length === 0) {
    return 'The turn cap was reached, so this run ends now. Write your report now as your last message, starting nothing long and making no tool call.';
  }
  return `The turn cap was reached, so the tool call that was still open was cut: ${describedCallsOf(calls)}. Write your report now as your last message, starting nothing long and making no tool call.`;
}

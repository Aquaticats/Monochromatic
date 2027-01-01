/**
 Waiting for expected terminal output or for the recorded program's exit.

 Both waits reject at their deadline with an error naming the scenario step;
 output waits also reject at once when the program exits before the expected
 text appears.
 */

import {
  exitWords,
  stepFailure,
  type PtyExit,
} from './pty-types.ts';
import type {
  Scenario,
  ScenarioStep,
} from './scenario.ts';

/**
 Characters of recent output quoted in a timeout error.
 */
const LAST_OUTPUT_CHARS = 200;

/**
 Driver state shared across scenario steps.
 */
export type DriverState = {
  buffer: string;
  searchFrom: number;
  /**
   Where the output after the last Enter begins. A prompt program may draw the
   earlier prompt again until then.
   */
  promptFrom: number;
  exit?: PtyExit;
};

/**
 Waits until the accumulated output contains the step's text.

 @param state - output buffer and search cursor shared across steps
 
 @param dataHandlers - listeners notified when output arrives
 
 @param exitHandlers - listeners notified when the process exits
 
 @param scenario - scenario whose step is running
 
 @param step - wait step, named in an error

 @param text - expected output
 
 @param index - zero-based step position
 
 @param timeoutMs - deadline for the expected output


 @example
 ```ts
 await waitForText({ state, dataHandlers, exitHandlers, scenario, step, text: step.text, index, timeoutMs: 1000 });
 ```
 */
export async function waitForText({
  state,
  dataHandlers,
  exitHandlers,
  scenario,
  step,
  text,
  index,
  timeoutMs,
}: {
  readonly state: DriverState;
  readonly dataHandlers: Set<(data: string) => void>;
  readonly exitHandlers: Set<(event: PtyExit) => void>;
  readonly scenario: Scenario;
  readonly step: Extract<ScenarioStep, { kind: 'waitFor' | 'waitForPrompt' }>;
  /**
   Text to wait for: the step's own, or the prompt of the recorded shell.
   */
  readonly text: string;
  readonly index: number;
  readonly timeoutMs: number;
},): Promise<void> {
  /**
   Where the search begins.
   */
  const from = step.kind === 'waitForPrompt'
    ? Math.max(
      state.searchFrom,
      state.promptFrom,
    )
    : state.searchFrom;
  /**
   Position of the expected text in the output buffer, when present.
   */
  const foundAt = state.buffer
    .indexOf(
    text,
    from,
    );
  if (foundAt !== (-1)) {
    state.searchFrom = foundAt + text.length;
    return;
  }
  /**
   Pending resolution of this wait.
   */
  const pending = Promise.withResolvers<undefined>();
  /**
   Whether this wait settled already.
   */
  const settled = {
    done: false,
  };
  /**
   Removes this waiter's listeners and timer.
   */
  function cleanup(): void {
    clearTimeout(timer,);
    dataHandlers.delete(check,);
    exitHandlers.delete(onExit,);
  }
  /**
   Checks the buffer whenever new output arrives.
   */
  function check(): void {
    if (settled.done)
      return;
    /**
     Position of the expected text in the output buffer, when present.
     */
    const at = state.buffer
      .indexOf(
      text,
      from,
      );
    if (at === (-1))
      return;
    settled.done = true;
    cleanup();
    state.searchFrom = at + text.length;
    pending.resolve(undefined,);
  }
  /**
   Rejects when the program exits before the expected output appears.
   
   @param event - exit event of the program
   */
  function onExit(event: PtyExit,): void {
    if (settled.done)
      return;
    settled.done = true;
    cleanup();
    pending.reject(
      stepFailure({
        scenario,
        step,
        index,
        detail: `the recorded program ${exitWords(event,)} before the expected output appeared`,
      },),
    );
  }
  /**
   Timer rejecting the wait at its deadline.
   */
  const timer = setTimeout(
    function onTimeout(): void {
      if (settled.done)
        return;
      settled.done = true;
      cleanup();
      pending.reject(
        stepFailure({
          scenario,
          step,
          index,
          detail: `timed out after ${String(timeoutMs,)} ms waiting for expected output; last output: ${JSON.stringify(state.buffer
            .slice(-LAST_OUTPUT_CHARS,),)}`,
        },),
      );
    },
    timeoutMs,
  );
  dataHandlers.add(check,);
  exitHandlers.add(onExit,);
  await pending.promise;
}

/**
 Waits for the program's exit event.

 @param state - driver state holding the exit event once seen
 
 @param exitHandlers - listeners notified when the process exits
 
 @param scenario - scenario whose step is running
 
 @param step - exit wait step
 
 @param index - zero-based step position
 
 @param timeoutMs - deadline for the exit event

 @returns the exit event

 @example
 ```ts
 const exit = await waitForExit({ state, exitHandlers, scenario, step, index, timeoutMs: 1000 });
 ```
 */
export async function waitForExit({
  state,
  exitHandlers,
  scenario,
  step,
  index,
  timeoutMs,
}: {
  readonly state: DriverState;
  readonly exitHandlers: Set<(event: PtyExit) => void>;
  readonly scenario: Scenario;
  readonly step: Extract<ScenarioStep, { kind: 'waitForExit' }>;
  readonly index: number;
  readonly timeoutMs: number;
},): Promise<PtyExit> {
  /**
   Exit event recorded so far, when the process already ended.
   */
  const current = state.exit;
  if (current !== undefined)
    return current;
  /**
   Pending resolution of this wait.
   */
  const pending = Promise.withResolvers<PtyExit>();
  /**
   Whether this wait settled already.
   */
  const settled = {
    done: false,
  };
  /**
   Removes this waiter's listener and timer.
   */
  function cleanup(): void {
    clearTimeout(timer,);
    exitHandlers.delete(onExit,);
  }
  /**
   Resolves when the exit event arrives.
   
   @param event - exit event of the program
   */
  function onExit(event: PtyExit,): void {
    if (settled.done)
      return;
    settled.done = true;
    cleanup();
    pending.resolve(event,);
  }
  /**
   Timer rejecting the wait at its deadline.
   */
  const timer = setTimeout(
    function onTimeout(): void {
      if (settled.done)
        return;
      settled.done = true;
      cleanup();
      pending.reject(
        stepFailure({
          scenario,
          step,
          index,
          detail: `timed out after ${String(timeoutMs,)} ms waiting for the recorded program to exit`,
        },),
      );
    },
    timeoutMs,
  );
  exitHandlers.add(onExit,);
  return await pending.promise;
}

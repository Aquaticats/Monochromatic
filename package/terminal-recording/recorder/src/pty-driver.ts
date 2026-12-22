/**
 Driving a scenario over a pseudo-terminal.

 The driver writes keys only after the scenario's expected output arrived and
 never on a fixed delay. It stops writing before the recorded program exits
 and waits for the exit event (the `node-pty` vet condition for open issue
 #987). Every failure names the scenario and the step that failed.
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { ScenarioStepError, } from './errors.ts';
import {
  exitWords,
  stepFailure,
  type PtyDisposable,
  type PtyExit,
  type PtyLike,
} from './pty-types.ts';
import {
  type DriverState,
  waitForExit,
  waitForText,
} from './pty-waits.ts';
import {
  DEFAULT_STEP_TIMEOUT_MS,
  keyBytesOf,
  type Scenario,
  type ScenarioStep,
} from './scenario.ts';

/**
 Drives one scenario over an already spawned pseudo-terminal.

 @param scenario - validated scenario to type
 
 @param pty - pseudo-terminal handle running the recorded program

 @returns the exit event of the recorded program, after `waitForExit` checks it

 @throws ScenarioStepError when a prompt never appears, the program exits
   before an expected output arrives, a step times out or the exit status
   differs from the scenario's expected code

 @example
 ```ts
 const exit = await driveScenario({ scenario, pty });
 ```
 */
export async function driveScenario({
  scenario,
  pty,
}: {
  readonly scenario: Scenario;
  readonly pty: PtyLike;
},): Promise<PtyExit> {
  /**
   Output and exit state shared by the step waits.
   */
  const state: DriverState = {
    buffer: '',
    searchFrom: 0,
  };
  /**
   Listeners called when the terminal emits output.
   */
  const dataHandlers = new Set<(data: string) => void>();
  /**
   Listeners called when the recorded program exits.
   */
  const exitHandlers = new Set<(event: PtyExit) => void>();
  /**
   Subscriptions disposed after the scenario ends.
   */
  const subscriptions: PtyDisposable[] = [];
  /**
   Whether the process was killed or the subscriptions disposed.
   */
  const stopped = {
    killed: false,
    disposed: false,
  };

  subscriptions.push(
    pty.onData(function onData(data,): void {
      state.buffer += data;
      for (const handler of dataHandlers)
        handler(data,);
    },),
    pty.onExit(function onExit(event,): void {
      state.exit = event;
      for (const handler of exitHandlers)
        handler(event,);
    },),
  );

  /**
   Disposes both pseudo-terminal subscriptions once.
   */
  function disposeSubscriptions(): void {
    if (stopped.disposed)
      return;
    stopped.disposed = true;
    for (const subscription of subscriptions)
      subscription.dispose();
  }

  /**
   Kills the recorded process after a failed step and releases subscriptions.
   */
  function stopForFailure(): void {
    if (!stopped.killed) {
      stopped.killed = true;
      pty.kill('SIGKILL',);
    }
    disposeSubscriptions();
  }

  /**
   Writes text only while the program is still running.
   
   @param data - bytes to write to the terminal
   
   @param step - step being executed
   
   @param index - zero-based step index
   */
  function writeWhileAlive({
    data,
    step,
    index,
  }: {
    readonly data: string;
    readonly step: ScenarioStep;
    readonly index: number;
  },): void {
    /**
     Current exit event, when the program already ended.
     */
    const {exit} = state;
    if (exit !== undefined) {
      throw stepFailure({
        scenario,
        step,
        index,
        detail: `the recorded program had already ${exitWords(exit,)} before writing keys`,
      },);
    }
    try {
      pty.write(data,);
    }
    catch (error) {
      throw stepFailure({
        scenario,
        step,
        index,
        detail: `writing keys failed: ${caughtValueText(error,)}`,
      },);
    }
  }

  try {
    for (const [index, step,] of scenario.steps
      .entries()) {
      if (step.kind === 'type') {
        /**
         Whether the step presses Enter after its text.
         */
        const enter = step.enter ?? true;
        writeWhileAlive({
          data: enter ? `${step.text}\r` : step.text,
          step,
          index,
        },);
        continue;
      }
      if (step.kind === 'key') {
        writeWhileAlive({
          data: keyBytesOf(step.key,)
            .repeat(step.repeat ?? 1,),
          step,
          index,
        },);
        continue;
      }
      if (step.kind === 'waitFor') {
        // oxlint-disable-next-line eslint/no-await-in-loop -- scenario steps run in order; each waits for the previous step's output.
        await waitForText({
          state,
          dataHandlers,
          exitHandlers,
          scenario,
          step,
          index,
          timeoutMs: step.timeoutMs ?? DEFAULT_STEP_TIMEOUT_MS,
        },);
        continue;
      }
      /**
       Exit event of the recorded program.
       */
      // oxlint-disable-next-line eslint/no-await-in-loop -- the exit wait is the last step of the scenario.
      const exit = await waitForExit({
        state,
        exitHandlers,
        scenario,
        step,
        index,
        timeoutMs: step.timeoutMs ?? DEFAULT_STEP_TIMEOUT_MS,
      },);
      /**
       Exit code the scenario expects.
       */
      const expectedCode = step.code ?? 0;
      if (exit.exitCode !== expectedCode) {
        throw stepFailure({
          scenario,
          step,
          index,
          detail: `the recorded program ${exitWords(exit,)}, expected code ${String(expectedCode,)}`,
        },);
      }
      disposeSubscriptions();
      return exit;
    }
    // Validation requires a final waitForExit, so the loop always returns.
    throw new ScenarioStepError(
      `scenario "${scenario.name}": no waitForExit step ended the scenario`,
    );
  }
  catch (error) {
    stopForFailure();
    throw error;
  }
}

/**
 Driving a scenario over a pseudo-terminal.

 The driver writes keys only after the scenario's expected output arrived
 and applies a viewing pace (typed characters, reading pauses) on top of that
 wait. It stops writing before the recorded program exits and waits for the
 exit event (the `node-pty` vet condition for open issue #987). Every failure
 names the scenario and the step that failed.
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { createColorChangeRemover, } from './color-change-remover.ts';
import { INVENTED_IDENTITY, } from './environment-arguments.ts';
import { ScenarioStepError, } from './errors.ts';
import {
  writeSampleFileFromOutside,
  type ScenarioCaptionWriter,
} from './pty-write-file.ts';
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
import { recordedShellOf, } from './recorded-shell.ts';
import {
  DEFAULT_END_PAUSE_MS,
  DEFAULT_READING_PAUSE_MS,
  DEFAULT_STEP_TIMEOUT_MS,
  DEFAULT_TYPE_CHARACTER_INTERVAL_MS,
  DEFAULT_TYPE_ENTER_PAUSE_MS,
  type Scenario,
  type ScenarioStep,
} from './scenario.ts';
import {
  scenarioColumns,
  scenarioRows,
} from './scenario-dimensions.ts';
import { keyBytesOf, } from './scenario-keys.ts';
import {
  createTerminalCursorAnswerer,
} from './terminal-cursor-position.ts';

/**
 Delay sink used by the viewing pace; tests inject one that records delays
 without waiting.
 */
export type ScenarioSleep = (ms: number) => Promise<unknown>;

/**
 Waits for a delay with a timer, the default viewing-pace clock.

 @param ms - delay in milliseconds

 @returns promise resolved after the delay
 */
function waitForDelay(ms: number,): Promise<undefined> {
  /**
   Deferred resolution of the delay.
   */
  const {
    promise,
    resolve: resolveDelay,
  } = Promise.withResolvers<undefined>();
  setTimeout(
    function resolveAfterDelay(): void {
      resolveDelay(undefined,);
    },
    ms,
  );
  return promise;
}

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
  sleep = waitForDelay,
  homeDirectory = INVENTED_IDENTITY.home,
  writeCaption,
}: {
  readonly scenario: Scenario;
  readonly pty: PtyLike;
  readonly sleep?: ScenarioSleep;
  readonly homeDirectory?: string;
  readonly writeCaption?: ScenarioCaptionWriter;
},): Promise<PtyExit> {
  /**
   Output and exit state shared by the step waits.
   */
  const state: DriverState = {
    buffer: '',
    searchFrom: 0,
    promptFrom: 0,
  };
  /**
   Listeners called when the terminal emits output.
   */
  const dataHandlers = new Set<(data: string) => void>();
  /**
   Tracks the cursor for terminal programs that ask where it stands.
   */
  const cursorAnswerer = createTerminalCursorAnswerer({
    columns: scenarioColumns(scenario,),
    rows: scenarioRows(scenario,),
  },);
  /**
   Keeps color changes out of the text the waits search.
   */
  const removeColorChanges = createColorChangeRemover();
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
      for (const reply of cursorAnswerer.feed(data,)) {
        if ((state.exit === undefined) && (!stopped.killed))
          pty.write(reply,);
      }
      state.buffer += removeColorChanges(data,);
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

  /**
   Exit wait step whose pause setting applies before the end.
   */
  const exitStep = scenario.steps
    .at(-1,);
  /**
   Longer pause before the recording ends, from the exit step, scenario or default.
   */
  const endPauseMs = exitStep?.kind === 'waitForExit'
    ? exitStep.endPauseMs ?? scenario.endPauseMs
      ?? DEFAULT_END_PAUSE_MS
    : DEFAULT_END_PAUSE_MS;
  /**
   Index of the last step before the required waitForExit.
   */
  const finalStepBeforeExitIndex = scenario.steps
    .length
    - 2;
  /**
   Whether the longer end pause already ran before the final input step.
   */
  const progress = {
    endPauseApplied: false,
  };
  try {
    for (const [index, step,] of scenario.steps
      .entries()) {
      if ((!progress.endPauseApplied)
        && (index === finalStepBeforeExitIndex)
        && ((step.kind === 'type') || (step.kind === 'key'))
        && (state.exit === undefined)
        && (endPauseMs > 0)) {
        // oxlint-disable-next-line eslint/no-await-in-loop -- the end pause runs once before the last input step.
        await sleep(endPauseMs,);
        progress.endPauseApplied = true;
      }
      if (step.kind === 'type') {
        /**
         Whether the step presses Enter after its text.
         */
        const enter = step.enter ?? true;
        /**
         Delivery interval between typed characters.
         */
        const characterIntervalMs = step.characterIntervalMs
          ?? scenario.characterIntervalMs
          ?? DEFAULT_TYPE_CHARACTER_INTERVAL_MS;
        /**
         Short pause after the last character and before Enter.
         */
        const enterPauseMs = step.enterPauseMs
          ?? scenario.enterPauseMs
          ?? DEFAULT_TYPE_ENTER_PAUSE_MS;
        /**
         Characters sent one at a time so the viewer can follow the typing.
         */
        const characters = Array.from(step.text,);
        for (let characterIndex = 0; characterIndex < characters.length; characterIndex += 1) {
          /**
           Character sent in this write.
           */
          const character = characters[characterIndex];
          if (character === undefined)
            continue;
          writeWhileAlive({
            data: character,
            step,
            index,
          },);
          if (characterIndex < (characters.length - 1)) {
            if (characterIntervalMs > 0) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- each character waits before the next is typed.
              await sleep(characterIntervalMs,);
            }
          }
          else if (enter && (enterPauseMs > 0)) {
            // oxlint-disable-next-line eslint/no-await-in-loop -- pause before Enter lets the viewer read the command.
            await sleep(enterPauseMs,);
          }
        }
        if (enter) {
          state.promptFrom = state.buffer
            .length;
          writeWhileAlive({
            data: '\r',
            step,
            index,
          },);
        }
        continue;
      }
      if (step.kind === 'key') {
        if (step.key === 'Enter')
          state.promptFrom = state.buffer
            .length;
        writeWhileAlive({
          data: keyBytesOf(step.key,)
            .repeat(step.repeat ?? 1,),
          step,
          index,
        },);
        continue;
      }
      if (step.kind === 'writeFile') {
        // oxlint-disable-next-line eslint/no-await-in-loop -- outside changes run in scenario order between other steps.
        await writeSampleFileFromOutside({
          homeDirectory,
          step,
          index,
          scenario,
          ...writeCaption === undefined ? {} : { writeCaption, },
        },);
        continue;
      }
      if ((step.kind === 'waitFor') || (step.kind === 'waitForPrompt')) {
        // oxlint-disable-next-line eslint/no-await-in-loop -- scenario steps run in order; each waits for the previous step's output.
        await waitForText({
          state,
          dataHandlers,
          exitHandlers,
          scenario,
          step,
          text: step.kind === 'waitFor' ? step.text : recordedShellOf(scenario.shell,)
            .promptText,
          index,
          timeoutMs: step.timeoutMs ?? DEFAULT_STEP_TIMEOUT_MS,
        },);
        /**
         Pause after expected output so a reader can see it before the next step.
         */
        const readingPauseMs = step.readingPauseMs
          ?? scenario.readingPauseMs
          ?? DEFAULT_READING_PAUSE_MS;
        if (readingPauseMs > 0) {
          // oxlint-disable-next-line eslint/no-await-in-loop -- the reading pause follows this wait's output.
          await sleep(readingPauseMs,);
        }
        continue;
      }
      if ((!progress.endPauseApplied) && (state.exit === undefined)
        && (endPauseMs > 0)) {
        // oxlint-disable-next-line eslint/no-await-in-loop -- pause before waiting for the end of the recording.
        await sleep(endPauseMs,);
        progress.endPauseApplied = true;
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

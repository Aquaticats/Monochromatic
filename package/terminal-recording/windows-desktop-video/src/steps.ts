/**
 Running scenario steps against a guest: typing, keys, waits and terminal
 preparation before recording starts.
 */

import {
  WindowsDesktopVideoError,
} from './errors.ts';
import {
  namedKeyOf,
  typeKeyOf,
} from './keys.ts';
import type {
  CapturedFrame,
  GuestCommandResult,
  RecordingEnvironment,
} from './recording-types.ts';
import {
  DEFAULT_ENTER_PAUSE_MS,
  DEFAULT_STABLE_SCREEN_MS,
  DEFAULT_TYPE_INTERVAL_MS,
  DEFAULT_WAIT_TIMEOUT_MS,
  type Scenario,
  type ScenarioStep,
} from './scenario.ts';

/**
 Pause between polls of a guest command or a stable screen, in milliseconds.
 */
const POLL_PAUSE_MS = 250;

/**
 Pause between checks of a stable screen, in milliseconds.
 */
const STABLE_POLL_MS = 100;

/**
 Whether an abort signal has fired.

 @param signal - optional abort signal

 @returns whether recording should stop


 @example
 ```ts
 isAborted(controller.signal);
 ```
  */
export function isAborted(signal?: AbortSignal,): boolean {
  return signal?.aborted === true;
}

/**
 Throws the interruption error.

 @returns never returns

 @example
 ```ts
 abortError();
 ```
 */
export function abortError(): WindowsDesktopVideoError {
  throw new WindowsDesktopVideoError({ detail: 'recording was interrupted', },);
}

/**
 Delays for one delay, stopping early when the signal aborts.

 @param environment - environment carrying the clock

 @param ms - milliseconds to wait

 @param signal - abort signal

 @throws WindowsDesktopVideoError when the signal is aborted


 @example
 ```ts
 await pause({ environment, ms: 100 });
 ```
  */
export async function pause({
  environment,
  ms,
  signal,
}: {
  readonly environment: RecordingEnvironment;
  readonly ms: number;
  readonly signal?: AbortSignal;
},): Promise<void> {
  if (isAborted(signal))
    abortError();
  await environment.sleep({
    ms,
    ...signal === undefined ? {} : { signal, },
  },);
  if (isAborted(signal))
    abortError();
}

/**
 Waits until a guest command exits zero and, when given, prints the expected text.

 @param command - PowerShell command to run in the guest

 @param contains - required stdout substring, if any

 @param environment - guest operations

 @param guestName - guest to ask

 @param signal - abort signal

 @param timeoutMs - deadline in milliseconds

 @returns the last command result

 @throws WindowsDesktopVideoError when the deadline passes


 @example
 ```ts
 await waitForCommandAnswer({ environment, guestName, command: 'whoami', timeoutMs: 30_000 });
 ```
  */
export async function waitForCommandAnswer({
  command,
  contains,
  environment,
  guestName,
  signal,
  timeoutMs,
}: {
  readonly command: string;
  readonly contains?: string;
  readonly environment: RecordingEnvironment;
  readonly guestName: string;
  readonly signal?: AbortSignal;
  readonly timeoutMs: number;
},): Promise<GuestCommandResult> {
  /**
   Clock time after which polling gives up.
   */
  const deadline = environment.now() + timeoutMs;
  for (;;) {
    if (isAborted(signal))
      abortError();
    // oxlint-disable-next-line no-await-in-loop -- polling a guest command waits for its answer.
    const result = await environment.exec({
      command,
      name: guestName,
    },);
    if ((result.exitCode === 0)
      && ((contains === undefined)
        || result.stdout
          .includes(contains,))) {
      return result;
    }
    if (environment.now() >= deadline) {
      throw new WindowsDesktopVideoError({
        detail: `guest command did not answer in ${String(timeoutMs,)} ms: ${command}`,
      },);
    }
    // oxlint-disable-next-line no-await-in-loop -- polling waits between attempts.
    await pause({
      environment,
      ms: POLL_PAUSE_MS,
      ...signal === undefined ? {} : { signal, },
    },);
  }
}

/**
 Runs one scenario step while the capture loop records the screen.

 @param environment - guest operations

 @param frames - frames captured so far, newest last

 @param guestName - guest being recorded

 @param scenario - scenario carrying pacing defaults

 @param signal - abort signal

 @param step - step to run


 @example
 ```ts
 await runStep({ environment, frames, guestName, scenario, step });
 ```
  */
export async function runStep({
  environment,
  frames,
  guestName,
  scenario,
  signal,
  step,
}: {
  readonly environment: RecordingEnvironment;
  readonly frames: readonly CapturedFrame[];
  readonly guestName: string;
  readonly scenario: Scenario;
  readonly signal?: AbortSignal;
  readonly step: ScenarioStep;
},): Promise<void> {
  if (isAborted(signal))
    abortError();
  if (step.kind === 'type') {
    /**
     Pause between typed characters.
     */
    const intervalMs = scenario.typeIntervalMs ?? DEFAULT_TYPE_INTERVAL_MS;
    for (const character of step.text) {
      if (isAborted(signal))
        abortError();
      // oxlint-disable-next-line no-await-in-loop -- characters are typed in order.
      await environment.sendKey({
        name: guestName,
        qemuKey: typeKeyOf(character,),
      },);
      // oxlint-disable-next-line no-await-in-loop -- characters keep a viewing pace.
      await pause({
        environment,
        ms: intervalMs,
        ...signal === undefined ? {} : { signal, },
      },);
    }
    if (step.enter !== false) {
      await pause({
        environment,
        ms: DEFAULT_ENTER_PAUSE_MS,
        ...signal === undefined ? {} : { signal, },
      },);
      await environment.sendKey({
        name: guestName,
        qemuKey: 'ret',
      },);
    }
    return;
  }
  if (step.kind === 'key') {
    /**
     Number of times to press the named key.
     */
    const repeat = step.repeat ?? 1;
    for (let index = 0; index < repeat; index += 1) {
      if (isAborted(signal))
        abortError();
      // oxlint-disable-next-line no-await-in-loop -- repeated presses happen in order.
      await environment.sendKey({
        name: guestName,
        qemuKey: namedKeyOf(step.key,),
      },);
    }
    return;
  }
  if (step.kind === 'wait') {
    await pause({
      environment,
      ms: step.ms,
      ...signal === undefined ? {} : { signal, },
    },);
    return;
  }
  if (step.kind === 'waitUntilCommand') {
    await waitForCommandAnswer({
      command: step.command,
      ...step.contains === undefined ? {} : { contains: step.contains, },
      environment,
      guestName,
      timeoutMs: step.timeoutMs ?? DEFAULT_WAIT_TIMEOUT_MS,
      ...signal === undefined ? {} : { signal, },
    },);
    return;
  }
  /**
   Time the screen must stay unchanged.
   */
  const stableMs = step.stableMs ?? DEFAULT_STABLE_SCREEN_MS;
  /**
   Deadline for observing a stable screen.
   */
  const timeoutMs = step.timeoutMs ?? DEFAULT_WAIT_TIMEOUT_MS;
  /**
   Clock time after which the stability wait gives up.
   */
  const deadline = environment.now() + timeoutMs;
  for (;;) {
    if (isAborted(signal))
      abortError();
    /**
     Most recent captured frame, when one exists.
     */
    const latest = frames.at(-1,);
    if (latest !== undefined) {
      /**
       Earliest frame of the current unchanged run.
       */
      let first = latest;
      for (let index = frames.length - 2; index >= 0; index -= 1) {
        /**
         Earlier frame inspected while walking back.
         */
        const frame = frames[index];
        if ((frame === undefined) || (frame.hash !== latest.hash))
          break;
        first = frame;
      }
      if ((environment.now() - first.timeMs) >= stableMs)
        return;
    }
    if (environment.now() >= deadline) {
      throw new WindowsDesktopVideoError({
        detail: `screen did not stand still for ${String(stableMs,)} ms within ${String(timeoutMs,)} ms`,
      },);
    }
    // oxlint-disable-next-line no-await-in-loop -- stability is observed over time.
    await pause({
      environment,
      ms: STABLE_POLL_MS,
      ...signal === undefined ? {} : { signal, },
    },);
  }
}

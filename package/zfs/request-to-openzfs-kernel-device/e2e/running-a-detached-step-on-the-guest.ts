// Running one long guest step that outlives a dropped connection to this computer.
//
// What:  starts the step through the detached guest runner `package/mvm/cli` already uses for `run-commit`, reads
//        its framed output and status through successive `mvm exec` calls, asks again from the last committed byte
//        when a connection drops, ends soon with mvm's words when the machine is gone, and stops the guest's step when
//        this computer's time limit passes or the runner itself is ended on purpose.

import { randomUUID, } from 'node:crypto';
import {
  open,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';
import type { ChildProcess, } from 'node:child_process';

import {
  machineGoneErrorOf,
  machineGoneWordsOf,
  namesNoMissingMachine,
} from './reading-a-gone-machine-from-an-mvm-answer.ts';
import {
  runDetachedAttempt,
  type DetachedAttemptAnswer,
} from './sending-a-detached-step-through-the-guest.ts';
import { cancelGuestStep, } from './stopping-a-guest-step-this-run-started.ts';
import {
  guestCommandOf,
  type GuestScript,
} from './the-command-a-guest-is-sent.ts';

//region Bounds

/**
 The mode every log of this recipe is written with, so another account on this host reads none of it.
 */
const LOG_FILE_MODE = 0o600;

/**
 Delay before the first reconnection after a dropped attempt, as `run-commit-detached-stream.ts` uses.
 */
const RECONNECT_DELAY_MS = 250;

/**
 Longest delay between two reconnection attempts, as `run-commit-detached-stream.ts` uses.
 */
const RECONNECT_MAX_DELAY_MS = 5_000;

/**
 Answers in a row that ended without an end record and brought no new byte before the step fails.
 */
export const NO_PROGRESS_ATTEMPT_LIMIT = 3;

//endregion Bounds

//region Answers

/**
 The text one answer left, for a failure that names what mvm said.

 @param attempt - what one connection attempt answered

 @returns the last answer text, or a note that it wrote none
 */
function lastAnswerTextOf(attempt: DetachedAttemptAnswer,): string {
  /**
   Standard error and the unfinished last standard-output line that carried text.
   */
  const parts = [
    attempt.stderr
      .trim(),
    attempt.unfinished
      .trim(),
  ].filter(function hasText(text,) { return text !== ''; },);
  if (parts.length === 0)
    return '(no text)';
  return parts.join('\n',);
}

//endregion Answers

//region Running one detached step

/**
 Runs one guest script detached in the guest and waits for its result, reconnecting when a connection drops.

 @param log - the host log name under the run's log directory

 @param options - the run's options, whose guest and backend the commands name

 @param script - the shell text the guest step runs

 @param timeout - the bound in milliseconds the step is given, as it is for `guest`

 @throws Error when the step's own status is nonzero, the step runs past its bound, the machine is gone, or `mvm exec`
 cannot be started

 @example
 ```ts
 await detachedGuest({ options, script, log: 'step10-suite.log', timeout: SUITE_TIMEOUT_MS });
 ```
 */
export async function detachedGuest({
  log,
  options,
  script,
  timeout,
}: GuestScript,): Promise<void> {
  /**
   The run folder id shared by every attempt of this step, as `run-commit` uses one per streamed command.
   */
  const runId = randomUUID()
    .replaceAll(
    '-',
    ''
    );
  /**
   The step's command line, its guest name checked and its time bound inside, as the foreground runner sends it.
   */
  const guestCommand = guestCommandOf({
    options,
    script,
    timeout,
  },);
  /**
   The host log the committed output records are written to.
   */
  await using output = await open(
    join(
      options.logDir,
      log,
    ),
    'w',
    LOG_FILE_MODE,
  );
  /**
   Byte offsets of the output the host log has committed.
   */
  const offsets = {
    output: 0,
    error: 0,
  };
  /**
   The moment past which the step is over.
   */
  const deadline = Date.now() + timeout;
  /**
   What this call keeps across attempts and signals.
   */
  const state: {
    readonly active: Set<ChildProcess>;
    readonly stopped: { signal?: NodeJS.Signals; };
    readonly cleaning: { task?: Promise<void>; };
    noProgressAttempts: number;
    reconnectDelayMs: number;
  } = {
    active: new Set(),
    stopped: {},
    cleaning: {},
    noProgressAttempts: 0,
    reconnectDelayMs: RECONNECT_DELAY_MS,
  };
  /**
   Removes this call's signal listeners.
   */
  function disposeSignals(): void {
    for (const signal of [
      'SIGINT',
      'SIGTERM',
      'SIGHUP',
    ] as const)
      process.removeListener(
        signal,
        onSignal,
      );
  }
  /**
   Stops the guest's step and then ends this process by the signal that arrived.

   @param signal - signal that arrived
   */
  async function stopThenEnd(signal: NodeJS.Signals,): Promise<void> {
    await cancelGuestStep({
      options,
      runId,
    },);
    disposeSignals();
    process.kill(
      process.pid,
      signal,
    );
  }
  /**
   Handles a signal that asks this runner itself to end: stops the attempt and the guest's step, then ends this
   process by the same signal.

   @param signal - signal that arrived
   */
  function onSignal(signal: NodeJS.Signals,): void {
    if (state.stopped
      .signal
      !== undefined)
      return;
    state.stopped
      .signal = signal;
    for (const child of state.active)
      child.kill('SIGKILL',);
    state.cleaning
      .task = stopThenEnd(signal,);
  }
  for (const signal of [
    'SIGINT',
    'SIGTERM',
    'SIGHUP',
  ] as const)
    process.on(
      signal,
      onSignal,
    );
  /**
   Removes this call's signal listeners when it returns or throws.
   */
  using _signals = {
    [Symbol.dispose](): void {
      disposeSignals();
    },
  };
  for (;;) {
    if (state.stopped
      .signal
      !== undefined) {
      // oxlint-disable-next-line no-await-in-loop -- waits for the one cleanup a signal started
      await state.cleaning
        .task;
      return;
    }
    /**
     Milliseconds left before the step's bound is over.
     */
    const remaining = deadline - Date.now();
    if (remaining <= 0) {
      // oxlint-disable-next-line no-await-in-loop -- stops the guest step before the timeout is reported
      await cancelGuestStep({
        options,
        runId,
      },);
      throw new Error(`the detached step did not finish within ${String(timeout,)} ms; see ${log}`,);
    }
    /**
     Output bytes already committed before this attempt, to tell an answer that brought progress.
     */
    const committedBefore = offsets.output + offsets.error;
    /**
     What one connection attempt answered.
     */
    // oxlint-disable-next-line no-await-in-loop -- one connection attempt at a time, from the last committed offsets
    const attempt = await runDetachedAttempt({
      active: state.active,
      guestCommand,
      offsets,
      options,
      output,
      runId,
      timeout: remaining,
    },);
    if (state.stopped
      .signal
      !== undefined) {
      // oxlint-disable-next-line no-await-in-loop -- waits for the one cleanup a signal started
      await state.cleaning
        .task;
      return;
    }
    if (attempt.sawEnd) {
      if (attempt.endStatus === 0)
        return;
      throw new Error(`mvm exec exited ${String(attempt.endStatus,)}; see ${log}`,);
    }
    /**
     mvm's own words naming a missing machine, or the sentinel for another failure.
     */
    const goneWords = machineGoneWordsOf(attempt.stderr,);
    if (!namesNoMissingMachine(goneWords,))
      throw machineGoneErrorOf({
        mvmWords: goneWords,
        options,
      },);
    if ((offsets.output + offsets.error) > committedBefore)
      state.noProgressAttempts = 0;
    else {
      state.noProgressAttempts += 1;
      if (state.noProgressAttempts >= NO_PROGRESS_ATTEMPT_LIMIT) {
        /**
         How mvm exec ended, in words for the failure.
         */
        const ending = attempt.endedBySignal ? 'ended by signal' : `exit ${String(attempt.exitStatus,)}`;
        throw new Error(
          `mvm exec ended ${String(state.noProgressAttempts,)} times in a row without an end record and brought no new byte (${ending}); last answer: ${lastAnswerTextOf(attempt,)}`,
        );
      }
    }
    // A connection that dropped, a silent attempt the deadline ended or a guest that answered late is asked again
    // from the bytes already committed.
    process.stderr
      .write(
      `the connection to ${options.name} broke off before the detached step ended; asking again (exit ${
        attempt.endedBySignal ? 'by signal' : String(attempt.exitStatus,)
      })\n`,
      );
    /**
     The pause before the next attempt, no longer than the time the step has left.
     */
    const pause = Math.min(
      state.reconnectDelayMs,
      Math.max(
        0,
        deadline - Date.now(),
      ),
    );
    if (pause > 0) {
      // oxlint-disable-next-line no-await-in-loop -- deliberate pause before reconnecting
      await delay(pause,);
    }
    state.reconnectDelayMs = Math.min(
      state.reconnectDelayMs * 2,
      RECONNECT_MAX_DELAY_MS,
    );
  }
}

//endregion Running one detached step

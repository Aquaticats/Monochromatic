/**
 Watches one Beam guest phase for output or its exclusive start claim, asks the
 machine whether the claim exists after each wait, sends a phase that never
 started once more, and decides which sending's stream end is the command's own
 answer.

 A question that reaches its own bound without an answer decides nothing: mvm
 says once that the machine did not answer and goes on waiting for the sending
 until that sending's own one-hour bound ends. Only an answer that the claim is
 absent after the last sending refuses the run. After a resend a sending's end
 counts only when the claim file names its sending token, or when every sending
 has ended.

 @module
 */

import {
  shellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import {
  millisecondsFromEnv,
  wholeSecondsOf,
} from './beam-command-timing.ts';
import { createChangeWait, } from './beam-command-change-wait.ts';
import {
  askBeamMachine,
  claimTokenOf,
} from './beam-machine-question.ts';
import { RUN_COMMIT_PHASE_CLAIM_TAKEN_EXIT_STATUS, } from '../run-commit/command-start-claim.ts';
import {
  spawnBeamSending,
  type BeamSending,
} from './beam-command-sending.ts';
import {
  createBeamStreams,
  type BeamStreams,
} from './beam-stream-stderr.ts';

//region Constants

/**
 Milliseconds to wait after sending a guest phase for output or its start
 claim before asking the machine whether the claim exists.

 Five real Beam `run-commit` starts measured on 2026-12-28 from the host send
 to the first question confirming the claim took 3539, 4010, 4256, 4938 and
 5048 ms for the command mark, and 4226, 4262, 4648, 6057 and 7245 ms for the
 setup mark. Twenty seconds is about four times the slowest command start and
 under three times the slowest setup start.
 */
export const COMMAND_START_WAIT_MS = 20_000;

/**
 Environment variable overriding {@link COMMAND_START_WAIT_MS} for tests whose
 stand-in decides the wait's outcome without a real machine.
 */
export const COMMAND_START_WAIT_ENV: string = 'MVM_BEAM_COMMAND_START_WAIT_MS';

/**
 How many sendings one guest phase may take: the first and one sent again.
 */
const PHASE_SENDING_LIMIT = 2;

/**
 Text the watch logs once when a start question got no answer.
 */
const NO_ANSWER_SENTENCE = 'the machine did not answer the question whether the command started; mvm goes on waiting for it';

//endregion Constants

//region Shapes

/**
 Logger surface the watch reports its two lines through.
 */
export type StartWatchReporter = {
  readonly info: (message: string) => void;
};

/**
 The watch's handle: start it, then await the command's answer.
 */
export type BeamStartWatch = {
  readonly result: Promise<number>;
  readonly start: () => void;
  readonly streams: BeamStreams;
};

//endregion Shapes

//region Watch

/**
 Kills a sending that has not exited yet.

 @param sending - sending to stop
 */
function stopSending(sending: BeamSending,): void {
  if (sending.exited)
    return;
  sending.child
    .kill('SIGKILL',);
}

/**
 Starts one guest phase with the start claim and builds the watch that follows
 its sendings, answers whether it started, and resolves with the exit status of
 the sending that owns the claim.

 @param executable - beam command executable

 @param fullName - full machine name Beam knows the machine by

 @param leading - arguments before the executable's own words

 @param name - machine name without mvm's prefix

 @param questionTimeoutMs - bound of one short question to the machine

 @param report - logger the resend and no-answer lines go through

 @param signal - abort signal that stops the sendings when the run is interrupted

 @param startClaimPath - guest file the phase claims exclusively, omitted when there is no claim

 @param startWaitMs - wait for output or the claim before asking the machine

 @param words - phase words the port built

 @returns the watch handle

 @example
 ```ts
 const watch = createBeamStartWatch({ executable: 'beam', fullName: 'mvm-dev', leading: [], name: 'dev', questionTimeoutMs: 15_000, report: rl, startClaimPath: '/root/.claim', startWaitMs: 20_000, words: ['sh', '-c', 'true'] });
 ```
 */
export function createBeamStartWatch({
  executable,
  fullName,
  leading,
  name,
  questionTimeoutMs,
  report,
  signal,
  startClaimPath,
  startWaitMs,
  words,
}: {
  readonly executable: string;
  readonly fullName: string;
  readonly leading: readonly string[];
  readonly name: string;
  readonly questionTimeoutMs: number;
  readonly report: StartWatchReporter;
  readonly signal?: AbortSignal;
  readonly startClaimPath?: string;
  readonly startWaitMs: number;
  readonly words: readonly string[];
},): BeamStartWatch {
  /**
   Sendings begun so far, oldest first.
   */
  const sendings: BeamSending[] = [];
  /**
   Watched state of the phase and its sendings.
   */
  const state = {
    noAnswerReported: false,
    sendingCount: 0,
    settled: false,
    started: false,
  };
  /**
   The phase's final exit answer.
   */
  const result = Promise.withResolvers<number>();
  /**
   Stream record shared by every sending of this phase.
   */
  const streams: BeamStreams = createBeamStreams();
  /**
   Change waits shared by the sendings and the watch.
   */
  const changes = createChangeWait({
    isSettled: function isSettled(): boolean {
      return state.settled;
    },
  },);
  /**
   Resolves the phase with one exit status and stops the other sendings.

   @param code - exit status the phase answers with
   */
  function resolveResult(code: number,): void {
    if (state.settled)
      return;
    state.settled = true;
    changes.wake();
    for (const sending of sendings)
      stopSending(sending,);
    result.resolve(code,);
  }
  /**
   Rejects the phase with one error and stops every sending.

   @param error - failure the phase ends with
   */
  function failResult(error: unknown,): void {
    if (state.settled)
      return;
    state.settled = true;
    changes.wake();
    for (const sending of sendings)
      stopSending(sending,);
    result.reject(error,);
  }
  /**
   Whether every sending begun has ended.

   @returns whether all sendings have ended
   */
  function allSendingsEnded(): boolean {
    return sendings.every(function hasEnded(sending: BeamSending,): boolean {
      return sending.exited;
    },);
  }
  /**
   Says once for the whole phase that a machine question got no answer.
   */
  function reportNoAnswerOnce(): void {
    if (state.noAnswerReported)
      return;
    state.noAnswerReported = true;
    report.info(NO_ANSWER_SENTENCE,);
  }
  /**
   Resolves the phase once every sending has ended, using the status of the
   sending the claim file names when it can be read and otherwise the first
   sending whose status is not the claim-taken one.

   @param fallbackSending - sending whose end triggered this resolution
   */
  async function resolveAllEnded(fallbackSending: BeamSending,): Promise<void> {
    if (startClaimPath === undefined) {
      resolveResult(fallbackSending.code ?? 1,);
      return;
    }
    /**
     Who holds the claim, read with one bounded question when every sending
     has ended.
     */
    const claim = await claimTokenOf({
      deadlineMs: questionTimeoutMs,
      name,
      path: startClaimPath,
    },);
    if (state.settled)
      return;
    if (claim.kind === 'token') {
      /**
       Sending whose token the claim file names, when one still stands.
       */
      const owner = sendings.find(function ownsToken(sending: BeamSending,): boolean {
        return sending.token === claim.token;
      },);
      if (owner !== undefined) {
        resolveResult(owner.code ?? 1,);
        return;
      }
    }
    /**
     First sending whose status is not the duplicate's claim-taken status.
     */
    const runner = sendings.find(function notDuplicate(sending: BeamSending,): boolean {
      return sending.code !== RUN_COMMIT_PHASE_CLAIM_TAKEN_EXIT_STATUS;
    },);
    resolveResult(runner?.code ?? fallbackSending.code
      ?? 1,);
  }
  /**
   One step that asks who holds the claim for an ended sending, waits once
   when the answer did not come, and reports what to do next.

   @param sending - sending whose stream end is being interpreted

   @param code - exit status the sending reported

   @returns `done` when the asking ends, or `again` to ask after the wait
   */
  async function interpretClaimStep({
    claimPath,
    code,
    sending,
  }: {
    readonly claimPath: string;
    readonly code: number;
    readonly sending: BeamSending;
  },): Promise<'again' | 'done'> {
    if (allSendingsEnded()) {
      await resolveAllEnded(sending,);
      return 'done';
    }
    /**
     Who holds the claim, read from the claim file with one bounded question.
     */
    const claim = await claimTokenOf({
      deadlineMs: questionTimeoutMs,
      name,
      path: claimPath,
    },);
    if (state.settled)
      return 'done';
    if (claim.kind === 'token') {
      if (claim.token === sending.token) {
        resolveResult(code,);
        return 'done';
      }
      if (allSendingsEnded())
        await resolveAllEnded(sending,);
      return 'done';
    }
    if (claim.kind === 'absent') {
      if (allSendingsEnded())
        await resolveAllEnded(sending,);
      return 'done';
    }
    reportNoAnswerOnce();
    await changes.wait(startWaitMs,);
    return state.settled ? 'done' : 'again';
  }
  /**
   Interprets one sending's end: with more than one sending, its end counts
   only when the claim file names its token or when every sending has ended.

   @param sending - sending whose stream end is reported
   */
  async function interpretSendingExit(sending: BeamSending,): Promise<void> {
    if (state.settled)
      return;
    /**
     Exit status the sending reported.
     */
    const code = sending.code ?? 1;
    /**
     Claim file whose token decides which sending owns the command.
     */
    const claimPath = startClaimPath;
    if ((claimPath === undefined) || (sendings.length === 1)) {
      resolveResult(code,);
      return;
    }
    while (!state.settled) {
      /**
       What this claim look decided.
       */
      // oxlint-disable-next-line no-await-in-loop -- one claim answer or wait at a time decides whether to ask again
      const step = await interpretClaimStep({
        claimPath,
        code,
        sending,
      },);
      if (step === 'done')
        return;
    }
  }
  /**
   Spawns one sending of the phase and records it for the watch.

   @returns the sending just started
   */
  function spawnSending(): BeamSending {
    /**
     Zero-based index of this sending.
     */
    const sendingNumber = state.sendingCount;
    state.sendingCount += 1;
    /**
     Sending just started.
     */
    const sending = spawnBeamSending({
      executable,
      fail: failResult,
      fullName,
      leading,
      onExit: interpretSendingExit,
      sendingNumber,
      ...((signal === undefined) ? {} : { signal, }),
      ...((startClaimPath === undefined) ? {} : { startClaimPath, }),
      streams,
      wake: changes.wake,
      words,
    },);
    sendings.push(sending,);
    return sending;
  }
  /**
   One look at the sending: waits for output or the wait's bound, then asks the
   machine whether the start claim exists and answers what to do next.

   @param claimPath - guest file the phase claims exclusively

   @returns `done` when the watch finishes, or `again` for another look
   */
  async function watchStep(claimPath: string,): Promise<'again' | 'done'> {
    /**
     Whether a change or the wait's bound ended this look.
     */
    const wait = await changes.wait(startWaitMs,);
    if (state.settled || state.started)
      return 'done';
    if (streams.sawOutput) {
      state.started = true;
      return 'done';
    }
    if (wait === 'changed')
      return 'again';
    /**
     The machine's answer whether the start claim file exists.
     */
    const mark = await askBeamMachine({
      deadlineMs: questionTimeoutMs,
      name,
      words: [`test -e ${shellQuote(claimPath,)}`,],
    },);
    if (state.settled || state.started)
      return 'done';
    if (streams.sawOutput) {
      state.started = true;
      return 'done';
    }
    if ((mark.kind === 'answered') && (mark.result
      .exitCode
      === 0)) {
      state.started = true;
      return 'done';
    }
    if ((mark.kind === 'answered') && (mark.result
      .exitCode
      === 1)) {
      if (sendings.length >= PHASE_SENDING_LIMIT) {
        failResult(new Error(
          `the command did not start in the beam machine after ${String(PHASE_SENDING_LIMIT,)} sendings: `
            + `the machine answered that its start mark was absent after each ${wholeSecondsOf(startWaitMs,)} seconds without output or the mark`,
        ),);
        return 'done';
      }
      report.info(`the command did not start within ${wholeSecondsOf(startWaitMs,)} seconds, so it is sent again`,);
      spawnSending();
      return 'again';
    }
    reportNoAnswerOnce();
    return 'again';
  }
  /**
   Watches for output or the start claim, asks the machine when neither came,
   sends the phase again when the claim is absent, and keeps waiting when the
   question got no answer.

   @param claimPath - guest file the phase claims exclusively
   */
  async function watchStart(claimPath: string,): Promise<void> {
    while ((!state.settled) && (!state.started)) {
      if (!sendings.some(function stillRunning(sending: BeamSending,): boolean {
        return !sending.exited;
      },)) {
        return;
      }
      /**
       What this look at the sending decided.
       */
      // oxlint-disable-next-line no-await-in-loop -- one watch step at a time decides when to ask the machine next
      const step = await watchStep(claimPath,);
      if (step === 'done')
        return;
    }
  }
  /**
   Starts the first sending and the watch over it.
   */
  function start(): void {
    spawnSending();
    if (startClaimPath !== undefined) {
      /**
       Claim file this phase watches.
       */
      const claimPath = startClaimPath;
      void (async function watchPhase(): Promise<void> {
        try {
          await watchStart(claimPath,);
        }
        catch (error: unknown) {
          failResult(error,);
        }
      })();
    }
  }
  return {
    result: result.promise,
    start,
    streams,
  };
}

/**
 Reads the start wait bound from its environment variable, keeping the measured
 default on unset or unusable values.

 @returns the start wait bound in milliseconds

 @example
 ```ts
 const waitMs = commandStartWaitMs();
 ```
 */
export function commandStartWaitMs(): number {
  return millisecondsFromEnv({
    fallback: COMMAND_START_WAIT_MS,
    name: COMMAND_START_WAIT_ENV,
  },);
}

//endregion Watch

/**
 Streaming one guest command line on a Google Cloud machine so that a dropped
 connection neither kills the command nor loses its output.

 The command starts in the guest under `./run-commit-guest-runner.ts`; this
 module opens one connection attempt at a time, reads its framed records,
 commits each chunk's bytes and offsets only once the chunk reached the caller,
 and connects again from the last committed offsets when an attempt ends
 without the command's `END` record. Before a reconnect it looks the machine up;
 a machine that is gone ends the run with
 `RUN_COMMIT_MACHINE_GONE_EXIT_STATUS` and a sentence naming it. A connection
 that carries no record for a bounded time gives up with SSH's last words and
 `RUN_COMMIT_NO_RECORD_EXIT_STATUS` or `RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS`.

 @module
 */

import { randomUUID, } from 'node:crypto';

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { shellLineFromWords, } from '../../exec-shell.ts';
import {
  RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
  RUN_COMMIT_NO_RECORD_EXIT_STATUS,
  connectionLostSentence,
  noRecordSentence,
} from '../run-commit/connection-gave-up.ts';
import {
  RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
  runCommitMachineGoneSentence,
} from '../run-commit/machine-gone.ts';
import { GcloudNoAnswerError, } from './a-gcloud-call-that-got-no-answer.ts';
import {
  GcloudMachineNotFoundError,
  machineStatusSaysGone,
} from './find-machine.ts';
import { maskGcloudText, } from './masking.ts';
import { projectIdMaskingWriter, } from './project-id-masking-writer.ts';
import {
  runDetachedAttempt,
  type AttemptAnswer,
} from './run-commit-detached-connection.ts';
import {
  NOT_A_DETACHED_RECORD,
} from './run-commit-guest-runner.ts';
import { streamGiveUpMs, } from './run-commit-detached-settings.ts';
import {
  resolveGcloudTarget,
  type GcloudTarget,
} from './target.ts';

export {
  GCLOUD_STREAM_GIVE_UP_ENV,
  lastStderrLines,
  streamGiveUpMs,
  streamSshKeepAliveOptions,
} from './run-commit-detached-settings.ts';

//region Constants

/**
 Milliseconds between the first two connection attempts after one broke off;
 each later pause doubles up to {@link RECONNECT_MAX_DELAY_MS}.
 */
const RECONNECT_DELAY_MS = 250;

/**
 Longest pause between two connection attempts.
 */
const RECONNECT_MAX_DELAY_MS = 5_000;

/**
 Exit status of a run a signal interrupted, as shells report .
 */
const INTERRUPTED_EXIT_STATUS = 130;

/**
 What the bounded no-record check answered: end the stream with a status, or
 keep trying another connection.
 */
type GiveUpAnswer =
  | { readonly kind: 'keep-trying'; }
    | {
      readonly kind: 'gave-up';
      readonly status: number;
    };

//endregion Constants

//region Helpers

/**
 Whether one abort signal has fired, read through a call so TypeScript does not
 narrow it across an await.

 @param signal - signal to inspect, or absent

 @returns whether it is aborted

 @example
 ```ts
 wasAborted(undefined); // false
 ```
 */
function wasAborted(signal?: AbortSignal,): boolean {
  return signal?.aborted === true;
}

//endregion Helpers

//region Streaming

/**
 Streams one guest command line on a machine, starting it detached in the guest
 and reconnecting from the last committed offsets whenever the connection drops.

 @param name - machine name without mvm's prefix

 @param signal - abort signal ending the attempt when the caller is interrupted

 @param target - resolved machine and connection facts

 @param words - guest command words, already wrapped in the disk-weight scope

 @returns the guest command's exit status, or a status of this stream when the
 machine is gone or the connection gave up

 @example
 ```ts
 const code = await streamDetachedGcloudCommand({ name: 'dev-01', target, words: ['sh', '-c', 'true'] });
 ```
 */
export async function streamDetachedGcloudCommand({
  name,
  signal,
  target,
  words,
}: {
  readonly name: string;
  readonly signal?: AbortSignal;
  readonly target: GcloudTarget;
  readonly words: readonly string[];
},): Promise<number> {
  /**
   Run folder id shared by every attempt of this call.
   */
  const runId = randomUUID()
    .replaceAll(
    '-',
    '',
    );
  /**
   Line the guest command's shell reads.
   */
  const commandLine = shellLineFromWords({
    osFamily: 'linux',
    words,
  },);
  /**
   Offsets of the bytes the caller was already shown, committed only with whole records.
   */
  const offsets = {
    error: 0,
    output: 0,
  };
  /**
   Masker on the guest command's standard output.
   */
  const stdoutMasker = projectIdMaskingWriter(target.project
    .id,);
  /**
   Masker on the guest command's standard error.
   */
  const stderrMasker = projectIdMaskingWriter(target.project
    .id,);
  /**
   Full name the provider knows the machine by.
   */
  const fullName = `${VM_PREFIX}${name}`;
  /**
   Bounded time without a record before this call gives up.
   */
  const giveUpMs = streamGiveUpMs();
  /**
   When this streaming call started, against the exec bound.
   */
  const startedAt = Date.now();
  /**
   Mutable state across attempts.
   */
  const state: {
    attemptAnswered: boolean;
    lastStoodAt: number;
    lastSshWords: string;
    reconnectDelayMs: number;
    sawAnyRecord: boolean;
    answer?: AttemptAnswer;
  } = {
    attemptAnswered: false,
    lastStoodAt: startedAt,
    lastSshWords: '',
    reconnectDelayMs: RECONNECT_DELAY_MS,
    sawAnyRecord: false,
  };
  /**
   Whether the one break-off line and the one stood-again line were written.
   */
  const told = {
    brokeOff: false,
    stoodAgain: false,
  };
  /**
   Ends the stream when no connection carried a record for the bounded time,
   writing the give-up sentence and answering its status, or answers keep-trying.

   @returns status to end with, or keep-trying
   */
  function giveUpWithoutRecord(): GiveUpAnswer {
    /**
     Milliseconds since a connection the guest runner answered on last stood (or
     since this call started).
     */
    const withoutRecordMs = Date.now() - state.lastStoodAt;
    if (withoutRecordMs < giveUpMs)
      return { kind: 'keep-trying', };
    /**
     SSH's last words, masked for the project id.
     */
    const maskedWords = (state.lastSshWords === '')
      ? ''
      : maskGcloudText({
        project: target.project
          .id,
        text: state.lastSshWords,
      },);
    if (!state.sawAnyRecord) {
      process.stderr
        .write(`${noRecordSentence({
        fullName,
        giveUpMs,
        sshWords: maskedWords,
      })}\n`,);
      stdoutMasker.end(process.stdout,);
      stderrMasker.end(process.stderr,);
      return {
        kind: 'gave-up',
        status: RUN_COMMIT_NO_RECORD_EXIT_STATUS,
      };
    }
    process.stderr
      .write(`${connectionLostSentence({
      fullName,
      giveUpMs,
      sshWords: maskedWords,
    })}\n`,);
    stdoutMasker.end(process.stdout,);
    stderrMasker.end(process.stderr,);
    return {
      kind: 'gave-up',
      status: RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
    };
  }
  for (;;) {
    if (wasAborted(signal,))
      break;
    /**
     Target this attempt uses, resolved again after a broken connection so a
     machine that is gone is named as such.
     */
    let attemptTarget = target;
    if (state.answer !== undefined) {
      try {
        // oxlint-disable-next-line no-await-in-loop -- one reconnect at a time
        attemptTarget = await resolveGcloudTarget({ name, },);
      }
      catch (error: unknown) {
        if (wasAborted(signal,))
          break;
        // Only an answer that named the machine stopped or terminated, or answered without it, says the machine is gone.
        // A listing that never answered happened on this computer: it is said as such and the connection keeps trying.
        if (error instanceof GcloudMachineNotFoundError) {
          process.stderr
            .write(`${runCommitMachineGoneSentence({
            fullName,
            provider: 'gcloud',
          })}\n`,);
          stdoutMasker.end(process.stdout,);
          stderrMasker.end(process.stderr,);
          return RUN_COMMIT_MACHINE_GONE_EXIT_STATUS;
        }
        if (error instanceof GcloudNoAnswerError) {
          process.stderr
            .write(`mvm: ${error.message}; the connection to ${fullName} keeps trying\n`,);
          /**
           Status the bounded give-up ended with, when no record came for its time.
           */
          const gaveUp = giveUpWithoutRecord();
          if (gaveUp.kind === 'gave-up')
            return gaveUp.status;
          state.reconnectDelayMs = RECONNECT_DELAY_MS;
          // oxlint-disable-next-line no-await-in-loop -- pause before the next reconnect attempt
          await wait(RECONNECT_DELAY_MS,);
          continue;
        }
        throw error;
      }
    }
    if (machineStatusSaysGone(attemptTarget.machine,)) {
      process.stderr
        .write(`${runCommitMachineGoneSentence({
        fullName,
        provider: 'gcloud',
      })}\n`,);
      stdoutMasker.end(process.stdout,);
      stderrMasker.end(process.stderr,);
      return RUN_COMMIT_MACHINE_GONE_EXIT_STATUS;
    }
    state.attemptAnswered = false;
    // oxlint-disable-next-line no-await-in-loop -- one connection attempt at a time
    state.answer = await runDetachedAttempt({
      commandLine,
      name,
      offsets,
      onRecord(record,) {
        if (record === NOT_A_DETACHED_RECORD)
          return;
        state.lastStoodAt = Date.now();
        state.attemptAnswered = true;
        state.sawAnyRecord = true;
        state.reconnectDelayMs = RECONNECT_DELAY_MS;
        if (record.kind === 'ready') {
          if (told.brokeOff && (!told.stoodAgain)) {
            process.stderr
              .write(`mvm: connection to ${fullName} stands again\n`,);
            told.stoodAgain = true;
          }
          return;
        }
        if (record.kind === 'end')
          return;
        if (record.kind === 'output') {
          stdoutMasker.write(
            record.bytes,
            process.stdout,
          );
          offsets.output += record.bytes
            .length;
          return;
        }
        stderrMasker.write(
          record.bytes,
          process.stderr,
        );
        offsets.error += record.bytes
          .length;
      },
      runId,
      ...(signal === undefined ? {} : { signal, }),
      target: attemptTarget,
    },);
    if ((state.answer
      .sawEnd)
      || wasAborted(signal,)) {
      if (state.answer
        .stderrTail
        !== '')
        process.stderr
          .write(`${maskGcloudText({
            project: target.project
              .id,
            text: state.answer
              .stderrTail,
          })}\n`,);
      break;
    }
    if (state.answer
      .stderrTail
      !== '')
      state.lastSshWords = state.answer
        .stderrTail;
    // A connection whose runner answered stood until it broke off just now, however
    // long its command had said nothing: only the time without one counts.
    if (state.attemptAnswered)
      state.lastStoodAt = Date.now();
    /**
     Status the bounded give-up ended with, when no record came for its time.
     */
    const gaveUp = giveUpWithoutRecord();
    if (gaveUp.kind === 'gave-up')
      return gaveUp.status;
    if (!told.brokeOff) {
      process.stderr
        .write(`mvm: connection to ${fullName} broke off; reconnecting\n`,);
      told.brokeOff = true;
      told.stoodAgain = false;
    }
    // oxlint-disable-next-line no-await-in-loop -- deliberate growing pause before reconnecting
    await wait(state.reconnectDelayMs,);
    state.reconnectDelayMs = Math.min(
      state.reconnectDelayMs * 2,
      RECONNECT_MAX_DELAY_MS,
    );
  }
  stdoutMasker.end(process.stdout,);
  stderrMasker.end(process.stderr,);
  if (wasAborted(signal,))
    return INTERRUPTED_EXIT_STATUS;
  return ((state.answer !== undefined)
    && state.answer
      .sawEnd) ? state.answer
        .status : 1;
}

//endregion Streaming

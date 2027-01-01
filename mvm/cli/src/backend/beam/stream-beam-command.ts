/**
 Runs one streamed `beam vm exec` for a `run-commit` guest phase, tying the
 bounded machine question, one sending and its streams, and the start watch
 together.

 When Beam's client refuses an answer larger than its message ceiling, the
 command's status is read with one short exec from the file the shared command
 script leaves in the guest; without that file the refusal says what was lost
 and how to avoid it.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { beamCommand, } from './config.ts';
import {
  MACHINE_QUESTION_TIMEOUT_ENV,
  MACHINE_QUESTION_TIMEOUT_MS,
  NO_COMMAND_STATUS,
  streamedCommandStatusOnBeam,
} from './beam-machine-question.ts';
import {
  commandStartWaitMs,
  createBeamStartWatch,
} from './beam-command-start-watch.ts';
import { millisecondsFromEnv, } from './beam-command-timing.ts';
import { beamClientEndsWithGoneWords, } from './beam-client-end.ts';
import { resolveBeamMachineAfterClientGone, } from './machine-after-client-gone.ts';
import { fullBeamNameOf, } from '../run-commit/commit-source.ts';
import { isBeamOutputTooLarge, } from './beam-exec-answer.ts';
import type { RunCommitMachineGoneReason, } from '../run-commit/machine-gone.ts';

export { COMMAND_START_WAIT_ENV, } from './beam-command-start-watch.ts';
export { MACHINE_QUESTION_TIMEOUT_ENV, } from './beam-machine-question.ts';
export { STREAM_EXEC_TIMEOUT_ENV, } from './beam-command-sending.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 What a long-output run says when the machine left no status file to recover the
 command's exit status from.
 */
const BEAM_COMMAND_STATUS_LOST_MESSAGE =
  'the command at Beam printed output larger than Beam passes on, and the machine left no exit status file, so its exit status was lost; write its output to a file in the guest and bring that back with `--pull` of `mvm run-commit`';

//endregion Constants

//region Streaming exec

/**
 Runs one command line inside a running Beam machine, streaming both of its
 output streams unchanged as they arrive.

 For a guest phase with an exclusive start claim, an mvm that sees neither
 output nor the claim after a short bound asks the machine whether the claim
 exists, sends the phase once more when the answer is that it does not, and
 refuses with the reason when the last sending does not start either. A phase
 that started is left alone however long it is silent. A question without an
 answer is said once and the watch goes on waiting for the sending.

 When Beam's client refuses an answer larger than its message ceiling, the
 command's status is read with one short exec from the file the shared command
 script leaves in the guest; without that file the refusal says what was lost
 and how to avoid it.

 @param name - machine name without mvm's prefix

 @param startClaimPath - guest file the phase claims exclusively, omitted when the phase has no claim to watch

 @param signal - abort signal that stops the command when the run is interrupted

 @param words - guest command words

 @returns the guest command's exit code

 @throws Error when Beam refused the output and the guest left no exit status file, or when the phase did not start

 @throws {@link ExecutableNotFoundError} when the configured `beam` command cannot be started

 @example
 ```ts
 const exitCode = await streamBeamCommand({ name: 'dev-01', words: ['sh', '-c', 'true'] });
 ```
 */
export async function streamBeamCommand({
  name,
  onMachineGone,
  signal,
  startClaimPath,
  words,
}: {
  readonly name: string;
  readonly onMachineGone?: (reason: RunCommitMachineGoneReason,) => void;
  readonly signal?: AbortSignal;
  readonly startClaimPath?: string;
  readonly words: readonly string[];
},): Promise<number> {
  /**
   Logger scoped to this call.
   */
  const rl = tagged({
    tag: streamBeamCommand.name,
    l,
  },);
  /**
   Beam command executable and any leading arguments.
   */
  const [executable, ...leading] = beamCommand();
  if (executable === undefined)
    throw new Error('beamCommand answered no executable',);
  /**
   Full machine name Beam knows the machine by.
   */
  const fullName = fullBeamNameOf(name,);
  /**
   Bound of one short question to the machine.
   */
  const questionTimeoutMs = millisecondsFromEnv({
    fallback: MACHINE_QUESTION_TIMEOUT_MS,
    name: MACHINE_QUESTION_TIMEOUT_ENV,
  },);
  /**
   Watch over this phase's sendings and start claim.
   */
  const watch = createBeamStartWatch({
    executable,
    fullName,
    leading,
    name,
    questionTimeoutMs,
    report: rl,
    ...((signal === undefined) ? {} : { signal, }),
    ...((startClaimPath === undefined) ? {} : { startClaimPath, }),
    startWaitMs: commandStartWaitMs(),
    words,
  },);
  watch.start();
  /**
   Exit status the winning sending reported.
   */
  const exitCode = await watch.result;
  /**
   Streamed state of the winning sending.
   */
  const {
    sawCommandEndMarker,
    stderrAfterCommandEnd,
    stderrTail,
  } = watch.streams;
  /**
   The client's own lines after the guest command's end marker, or the whole
   stream tail when the guest script never printed its marker.
   */
  const clientText = sawCommandEndMarker ? stderrAfterCommandEnd : stderrTail;
  if ((signal?.aborted !== true) && beamClientEndsWithGoneWords(clientText,)) {
    /**
     What asking Beam once about the machine came to.
     */
    const resolution = await resolveBeamMachineAfterClientGone({ fullName, },);
    if (resolution.reason !== undefined)
      onMachineGone?.(resolution.reason,);
    process.stderr
      .write(`${resolution.sentence}\n`,);
    return resolution.code;
  }
  if ((signal?.aborted !== true) && isBeamOutputTooLarge(watch.streams
    .stderrTail,)) {
    /**
     Exit status the guest left in its status file, when it finished.
     */
    const status = await streamedCommandStatusOnBeam({
      name,
      questionTimeoutMs,
    },);
    if ((typeof status) === 'number')
      return status;
    if (status === NO_COMMAND_STATUS)
      throw new Error(BEAM_COMMAND_STATUS_LOST_MESSAGE,);
  }
  return exitCode;
}

//endregion Streaming exec

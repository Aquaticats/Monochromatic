/**
 One sending of a Beam guest phase: starts one `beam vm exec` child, forwards
 both streams unchanged while noting whether output arrived, keeps the standard
 error tail that recognises Beam's output-too-large refusal, and reports the
 sending's own stream end.

 @module
 */

import {
  type ChildProcess,
  spawn as startProcess,
} from 'node:child_process';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  ExecutableNotFoundError,
  isMissingExecutable,
} from '../../spawn-errors.ts';
import { commandPhaseWithClaimToken, } from '../run-commit/command-start-claim.ts';
import { millisecondsFromEnv, } from './beam-command-timing.ts';
import {
  BEAM_REMEDY,
} from './config.ts';

//region Constants

/**
 Longest one streaming `beam vm exec` may run before mvm stops it.
 */
export const STREAM_EXEC_TIMEOUT_MS = 3_600_000;

/**
 Environment variable overriding {@link STREAM_EXEC_TIMEOUT_MS} for tests that
 bound a hanging sending in their own case instead of waiting an hour.
 */
export const STREAM_EXEC_TIMEOUT_ENV: string = 'MVM_BEAM_STREAM_EXEC_TIMEOUT_MS';

/**
 Characters of streamed standard error kept to recognise Beam's refusal, which
 is about 120 bytes and arrives at the client's end; sixteen kibibytes holds it
 with room for the text around it.
 */
const STREAMED_STDERR_TAIL_CHARS = 16_384;

//endregion Constants

//region Shapes

/**
 One sending of the phase and what it has told the watch so far.
 */
export type BeamSending = {
  readonly child: ChildProcess;
  code?: number;
  exited: boolean;
  readonly token: string;
};

/**
 What every sending of one phase tells the watch about its streams.
 */
export type BeamStreams = {
  sawOutput: boolean;
  stderrTail: string;
};

/**
 Makes the empty stream record one phase starts with.

 @returns a fresh stream record

 @example
 ```ts
 const streams = createBeamStreams();
 ```
 */
export function createBeamStreams(): BeamStreams {
  return {
    sawOutput: false,
    stderrTail: '',
  };
}

//endregion Shapes

//region Helpers

/**
 Converts one error from starting the beam command to the error mvm throws.

 @param error - the spawn refusal

 @param executable - configured beam command executable

 @returns the error to throw
 */
function beamStartError({
  error,
  executable,
}: {
  readonly error: unknown;
  readonly executable: string;
},): Error {
  if (isMissingExecutable(error,)) {
    return new ExecutableNotFoundError({
      cause: error,
      executable,
      remedy: BEAM_REMEDY,
    },);
  }
  if (Error.isError(error,))
    return error;
  return new Error(`the beam command could not be started: ${caughtValueText(error,)}`,);
}

/**
 Words for one sending, with its claim token exported before the phase script.

 @param sendingNumber - zero-based index of this sending

 @param startClaimPath - guest file the phase claims exclusively, omitted when there is no claim

 @param words - phase words the port built

 @returns words whose script carries the sending's token
 */
function sendingWordsOf({
  sendingNumber,
  startClaimPath,
  words,
}: {
  readonly sendingNumber: number;
  readonly startClaimPath?: string;
  readonly words: readonly string[];
},): readonly string[] {
  if (startClaimPath === undefined)
    return words;
  /**
   First three words of a POSIX `sh -c <script>` invocation.
   */
  const [shell, option, script, ...rest] = words;
  if ((shell === undefined) || (option !== '-c')
    || (script === undefined))
    return words;
  if (!((shell === 'sh') || shell.endsWith('/sh',)))
    return words;
  return [
    shell,
    '-c',
    commandPhaseWithClaimToken({
      script,
      token: `sending-${String(sendingNumber,)}`,
    },),
    ...rest,
  ];
}

/**
 Forwards one stream to this process and notes whether any output arrived.

 @param keepTail - whether this stream is standard error whose tail is kept

 @param stream - child's readable stream

 @param streams - phase stream record to update

 @param target - process stream to write to

 @param wake - wakes the start watch on any output
 */
function forwardStream({
  keepTail,
  stream,
  streams,
  target,
  wake,
}: {
  readonly keepTail: boolean;
  readonly stream: ChildProcess['stdout'];
  readonly streams: BeamStreams;
  readonly target: NodeJS.WriteStream;
  readonly wake: () => void;
},): void {
  if (stream === null)
    return;
  stream.on(
    'data',
    function forwardChunk(chunk: Buffer,): void {
      if (chunk.length > 0) {
        streams.sawOutput = true;
        wake();
      }
      if (keepTail) {
        streams.stderrTail = (streams.stderrTail + chunk.toString('utf8',))
          .slice(-STREAMED_STDERR_TAIL_CHARS,);
      }
      target.write(chunk,);
    },
  );
}

//endregion Helpers

//region Sending

/**
 Spawns one sending of the phase, attaches its streams and end handlers, and
 answers its record.

 @param executable - beam command executable

 @param fail - reports a start refusal or an exit handler failure

 @param fullName - full machine name Beam knows the machine by

 @param leading - arguments before the executable's own words

 @param onExit - interprets this sending's stream end

 @param sendingNumber - zero-based index of this sending

 @param signal - abort signal that stops this sending

 @param startClaimPath - guest file the phase claims exclusively, omitted for no claim

 @param streams - phase stream record to update

 @param wake - wakes the start watch on any change

 @param words - phase words the port built

 @returns the sending just started

 @example
 ```ts
 const sending = spawnBeamSending({ executable: 'beam', fail: console.error, fullName: 'mvm-dev', leading: [], onExit: async function done() {}, sendingNumber: 0, streams, wake: function wake() {}, words: ['sh', '-c', 'true'] });
 ```
 */
export function spawnBeamSending({
  executable,
  fail,
  fullName,
  leading,
  onExit,
  sendingNumber,
  signal,
  startClaimPath,
  streams,
  wake,
  words,
}: {
  readonly executable: string;
  readonly fail: (error: unknown) => void;
  readonly fullName: string;
  readonly leading: readonly string[];
  readonly onExit: (sending: BeamSending) => Promise<void>;
  readonly sendingNumber: number;
  readonly signal?: AbortSignal;
  readonly startClaimPath?: string;
  readonly streams: BeamStreams;
  readonly wake: () => void;
  readonly words: readonly string[];
},): BeamSending {
  /**
   Token this sending writes into its claim file.
   */
  const token = `sending-${String(sendingNumber,)}`;
  /**
   Child process running the beam command.
   */
  const child = startProcess(
    executable,
    [
      ...leading,
      '--no-input',
      'vm',
      'exec',
      '--cwd',
      '/root',
      fullName,
      '--',
      ...sendingWordsOf({
        sendingNumber,
        ...((startClaimPath === undefined) ? {} : { startClaimPath, }),
        words,
      },),
    ],
    {
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   This sending's record.
   */
  const sending: BeamSending = {
    child,
    exited: false,
    token,
  };
  /**
   Bound of this sending before mvm stops it.
   */
  const streamTimeoutMs = millisecondsFromEnv({
    fallback: STREAM_EXEC_TIMEOUT_MS,
    name: STREAM_EXEC_TIMEOUT_ENV,
  },);
  /**
   Timer that kills a sending that outlives its bound.
   */
  const timeout = setTimeout(
    function stopStuckCommand(): void {
      child.kill('SIGKILL',);
    },
    streamTimeoutMs,
  );
  /**
   Handler that kills the child when this run is interrupted.
   */
  function onAbort(): void {
    child.kill('SIGKILL',);
  }
  signal?.addEventListener(
    'abort',
    onAbort,
    { once: true, },
  );
  if (signal?.aborted === true)
    onAbort();
  forwardStream({
    keepTail: false,
    stream: child.stdout,
    streams,
    target: process.stdout,
    wake,
  },);
  forwardStream({
    keepTail: true,
    stream: child.stderr,
    streams,
    target: process.stderr,
    wake,
  },);
  child.once(
    'error',
    function onStartError(error: unknown,): void {
      clearTimeout(timeout,);
      signal?.removeEventListener(
        'abort',
        onAbort,
      );
      sending.exited = true;
      fail(beamStartError({
        error,
        executable,
      },),);
    },
  );
  child.once(
    'close',
    function onClose(code: unknown,): void {
      clearTimeout(timeout,);
      signal?.removeEventListener(
        'abort',
        onAbort,
      );
      sending.exited = true;
      sending.code = ((typeof code) === 'number') ? code : 1;
      wake();
      void (async function reportExit(): Promise<void> {
        try {
          await onExit(sending,);
        }
        catch (error: unknown) {
          fail(error,);
        }
      })();
    },
  );
  return sending;
}

//endregion Sending

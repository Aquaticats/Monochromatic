/**
 Runs one command in a ready Windows machine through PowerShell Direct,
 streaming both streams as they arrive and answering them once its exit code
 is known.

 The command has no time limit. Only the wait for it to start is bounded, and
 a connection that breaks, a machine that is gone or a host that stops
 answering raises {@link WindowsMachineCommandLostError} saying its result is
 unknown. A command that never started after the transient Hyper-V socket
 failure is tried one more time; a command that started is never run twice.

 @module
 */

import { setTimeout as delay, } from 'node:timers/promises';

import type { ExecResult, } from '../../exec.ts';
import type { HostNoteReady, } from '../hosts/host-note-json.ts';
import { windowsMachineMarkerOf, } from './windows-machine-host.ts';
import {
  windowsMachineExecScript,
} from './windows-machine-guest-scripts.ts';
import {
  windowsMachineExecRetryDelayMs,
  windowsMachineExecStartTimeoutMs,
} from './windows-machine-exec-bounds.ts';
import { runWindowsExecAttempt, } from './windows-machine-exec-attempt.ts';
import { stopWindowsGuestProcess, } from './windows-machine-guest-stop.ts';
import { windowsGuestHostScript, } from './windows-machine-scripts.ts';

//region Constants

/**
 Exit status a shell reports for a command ended by `SIGINT`: 128 plus signal 2.
 */
const SIGINT_EXIT_STATUS = 130;

/**
 Message PowerShell Direct's host reports when the Hyper-V socket target
 process has ended before the session opened; the command has not started yet.
 */
const TRANSIENT_SESSION_FAILURE_TEXT = 'The Hyper-V socket target process has ended';

//endregion Constants

//region Errors

/**
 Raised when a command in a Windows machine was lost before it answered: the
 connection broke, the machine is gone, the host stopped answering or
 PowerShell Direct never opened the session. The command may still be running
 there, so its result is unknown.
 */
export class WindowsMachineCommandLostError extends Error {
  /**
   SSH alias of the host.
   */
  readonly alias: string;

  /**
   Machine name.
   */
  readonly machineName: string;

  /**
   Whether the guest script had started before the connection was lost.
   */
  readonly started: boolean;

  /**
   @param alias - SSH alias of the host

   @param machineName - machine name

   @param reason - what was observed, in plain words

   @param started - whether the guest script had started
   */
  constructor({
    alias,
    machineName,
    reason,
    started,
  }: {
    readonly alias: string;
    readonly machineName: string;
    readonly reason: string;
    readonly started: boolean;
  },) {
    super(`the command in Windows machine ${machineName} on host ${alias} was lost before it answered; the command may still be running in the machine, and its result is unknown: ${reason}`,);
    this.name = 'WindowsMachineCommandLostError';
    this.alias = alias;
    this.machineName = machineName;
    this.started = started;
  }
}

//endregion Errors

//region Standard input

/**
 Reads this process's whole standard input as bytes and answers it base64
 encoded, empty text when no input was given.

 @returns base64 text of standard input

 @example
 ```ts
 const input = await forwardedStandardInputBase64();
 ```
 */
async function forwardedStandardInputBase64(): Promise<string> {
  /**
   Pieces read from this process's standard input.
   */
  const pieces: Buffer[] = [];
  for await (const piece of process.stdin) {
    pieces.push(
      Buffer.isBuffer(piece,)
        ? piece
        : Buffer.from(
          String(piece,),
          'utf8',
        ),
    );
  }
  return Buffer.concat(pieces,)
    .toString('base64',);
}

//endregion Standard input

//region Commands

/**
 Everything one Windows exec needs to run its command and, on interrupt, end
 it in the guest.
 */
type WindowsExecRequest = {
  readonly alias: string;
  readonly credentialsPath: string;
  readonly forwarded: string;
  readonly machineId: string;
  readonly name: string;
  readonly note: HostNoteReady;
  readonly onStderr?: (chunk: Buffer,) => void;
  readonly onStdout?: (chunk: Buffer,) => void;
  readonly script: string;
  readonly signal?: AbortSignal;
};

/**
 Builds the result one attempt answers, with the command's own exit code or
 the interrupt status when the caller stopped it.

 @param exitCode - exit status to report

 @param attempt - what the attempt saw

 @param streamed - whether the attempt handed its streams to sinks as they arrived

 @returns command stdout, stderr and exit code

 @example
 ```ts
 windowsExecResultOfAttempt({ attempt, exitCode: 7, streamed: true });
 ```
 */
function windowsExecResultOfAttempt({
  attempt,
  exitCode,
  streamed,
}: {
  readonly attempt: Awaited<ReturnType<typeof runWindowsExecAttempt>>;
  readonly exitCode: number;
  readonly streamed: boolean;
},): ExecResult {
  return {
    exitCode,
    stderr: attempt.stderr
      .toString('utf8',),
    stderrBytes: attempt.stderr,
    stdout: attempt.stdout
      .toString('utf8',),
    stdoutBytes: attempt.stdout,
    streamed,
  };
}

/**
 Runs one attempt of a Windows exec and, when the session never handed the
 command over and the result says the Hyper-V socket target process ended, tries
 once more. A started command is never run twice; a bounded start wait and a
 lost connection raise {@link WindowsMachineCommandLostError}.

 @param request - what the exec runs and where its streams go

 @param retried - whether the one more try was already spent

 @returns command stdout, stderr and exit code

 @throws {@link WindowsMachineCommandLostError} when the command's result is unknown
 */
async function windowsExecWithOneRetry({
  request,
  retried,
}: {
  readonly request: WindowsExecRequest;
  readonly retried: boolean;
},): Promise<ExecResult> {
  /**
   Whether the attempt handed its streams to sinks as they arrived.
   */
  const streamed = (request.onStdout !== undefined) || (request.onStderr !== undefined);
  /**
   What this attempt saw.
   */
  const attempt = await runWindowsExecAttempt({
    alias: request.alias,
    folder: request.note
      .folder,
    ...(request.forwarded === '' ? {} : { input: request.forwarded, }),
    ...(request.onStderr === undefined ? {} : { onStderr: request.onStderr, }),
    ...(request.onStdout === undefined ? {} : { onStdout: request.onStdout, }),
    script: request.script,
    ...(request.signal === undefined ? {} : { signal: request.signal, }),
  },);
  if ((attempt.started) && (attempt.exitCode !== undefined))
    return windowsExecResultOfAttempt({
      attempt,
      exitCode: attempt.exitCode,
      streamed,
    },);
  if (attempt.startTimedOut) {
    throw new WindowsMachineCommandLostError({
      alias: request.alias,
      machineName: request.name,
      reason: `PowerShell Direct did not open the session and start the command within ${String(windowsMachineExecStartTimeoutMs(),)} ms${attempt.detail === '' ? '' : `: ${attempt.detail}`}`,
      started: false,
    },);
  }
  if (attempt.aborted) {
    if (attempt.pid !== undefined) {
      await stopWindowsGuestProcess({
        alias: request.alias,
        credentialsPath: request.credentialsPath,
        folder: request.note
          .folder,
        machineId: request.machineId,
        pid: attempt.pid,
      },);
    }
    return windowsExecResultOfAttempt({
      attempt,
      exitCode: SIGINT_EXIT_STATUS,
      streamed,
    },);
  }
  if ((!attempt.started)
    && (!retried)
    && attempt.detail
      .includes(TRANSIENT_SESSION_FAILURE_TEXT,)) {
    await delay(windowsMachineExecRetryDelayMs(),);
    return await windowsExecWithOneRetry({
      request,
      retried: true,
    },);
  }
  throw new WindowsMachineCommandLostError({
    alias: request.alias,
    machineName: request.name,
    reason: attempt.detail,
    started: attempt.started,
  },);
}

/**
 Runs one command in a ready Windows machine through PowerShell Direct,
 streaming both streams as they arrive and answering them once its exit code
 is known. A stream given a sink arrives there chunk by chunk and is not kept,
 so the result holds no copy of that stream. A command that never started
 after the transient Hyper-V socket failure is tried one more time; a command
 that started is never run twice.

 The command has no time limit. Only the wait for it to start is bounded, and
 a connection that breaks, a machine that is gone or a host that stops
 answering raises {@link WindowsMachineCommandLostError} saying its result is
 unknown.

 @param alias - SSH alias of the host

 @param name - machine name

 @param note - ready note of the machine

 @param onStderr - stderr chunk sink, when any; a stream it takes is not kept for the result

 @param onStdout - stdout chunk sink, when any; a stream it takes is not kept for the result

 @param signal - abort signal that ends the command in the machine

 @param standardInput - `end` gives an empty standard input, `forward` this process's own

 @param words - words the caller gave after `--`

 @returns command stdout, stderr and exit code

 @throws {@link WindowsMachineCommandLostError} when the command's result is unknown

 @example
 ```ts
 await windowsMachineExec({ alias: 'x13-win', name: 'win-1', note, words: ['Write-Output', 'hi'] });
 ```
 */
export async function windowsMachineExec({
  alias,
  name,
  note,
  onStderr,
  onStdout,
  signal,
  standardInput = 'end',
  words,
}: {
  readonly alias: string;
  readonly name: string;
  readonly note: HostNoteReady;
  readonly onStderr?: (chunk: Buffer,) => void;
  readonly onStdout?: (chunk: Buffer,) => void;
  readonly signal?: AbortSignal;
  readonly standardInput?: 'end' | 'forward';
  readonly words: readonly string[];
},): Promise<ExecResult> {
  if (signal?.aborted === true) {
    return {
      exitCode: SIGINT_EXIT_STATUS,
      stderr: '',
      stderrBytes: Buffer.alloc(0,),
      stdout: '',
      stdoutBytes: Buffer.alloc(0,),
      streamed: true,
    };
  }
  /**
   Marker of the Windows machine, holding its credentials path.
   */
  const marker = await windowsMachineMarkerOf({
    alias,
    folder: note.folder,
  },);
  /**
   Host script wrapping the guest script with the credentials file read on the
   host.
   */
  const script = windowsGuestHostScript({
    credentialsPath: marker.credentialsPath,
    innerScript: windowsMachineExecScript({
      machineId: note.machineId,
      words,
    },),
  },);
  return await windowsExecWithOneRetry({
    request: {
      alias,
      credentialsPath: marker.credentialsPath,
      forwarded: (standardInput === 'forward')
        ? await forwardedStandardInputBase64()
        : '',
      machineId: note.machineId,
      name,
      note,
      ...(onStderr === undefined ? {} : { onStderr, }),
      ...(onStdout === undefined ? {} : { onStdout, }),
      script,
      ...(signal === undefined ? {} : { signal, }),
    },
    retried: false,
  },);
}

//endregion Commands

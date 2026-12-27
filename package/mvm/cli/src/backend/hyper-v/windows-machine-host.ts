/**
 Commands and files in a ready Windows machine under Hyper-V through PowerShell
 Direct: the password stays on the Windows computer, both streams and the exit
 status come back apart with every byte, and pushes and pulls compare the
 content by its SHA-256 hash.

 @module
 */

import {
  createHash,
  randomUUID,
} from 'node:crypto';
import { readFile, } from 'node:fs/promises';
import { setTimeout as delay, } from 'node:timers/promises';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { ExecResult, } from '../../exec.ts';
import type { HostNoteReady, } from '../hosts/host-note-json.ts';
import { readHostText, } from '../hosts/host-files.ts';
import {
  NOT_WINDOWS_GUEST_FILE_FACTS,
  NOT_WINDOWS_MACHINE_MARKER,
  parseWindowsGuestFileFacts,
  parseWindowsMachineMarker,
  type WindowsMachineMarker,
} from './windows-machine-facts.ts';
import {
  windowsMachineChildPath,
  windowsMachineMarkerPath,
} from './windows-machine-paths.ts';
import { writeHostBinary, } from './create-local-files.ts';
import { windowsGuestHostScript, } from './windows-machine-scripts.ts';
import {
  cleanWindowsMachineHostFile,
  runWindowsMachineHostScript,
  runWindowsMachineHostScriptLines,
} from './windows-machine-host-script.ts';
import {
  windowsMachineExecScript,
  windowsMachineStopScript,
} from './windows-machine-guest-scripts.ts';
import {
  dataLinesText,
  windowsMachinePullScript,
  windowsMachinePushScript,
} from './windows-machine-transfer-scripts.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Environment variable naming the milliseconds a Windows exec waits for its
 command to start before reporting that its result is unknown.
 */
export const WINDOWS_MACHINE_EXEC_START_TIMEOUT_ENV = 'MVM_WINDOWS_EXEC_START_TIMEOUT_MS';

/**
 Environment variable naming the milliseconds between the first session-open
 failure and the one more try, when the command had not started.
 */
export const WINDOWS_MACHINE_EXEC_RETRY_DELAY_ENV = 'MVM_WINDOWS_EXEC_RETRY_DELAY_MS';

/**
 Longest this computer waits for a Windows exec's session to open and its
 command to start, unless the environment says otherwise.
 */
const DEFAULT_START_TIMEOUT_MS = 60_000;

/**
 Milliseconds between the first session-open failure and the one more try,
 unless the environment says otherwise.
 */
const DEFAULT_RETRY_DELAY_MS = 2_000;

/**
 Exit status a shell reports for a command ended by `SIGINT`: 128 plus signal 2.
 */
const SIGINT_EXIT_STATUS = 130;

/**
 Message PowerShell Direct's host reports when the Hyper-V socket target
 process has ended before the session opened; the command has not started yet.
 */
const TRANSIENT_SESSION_FAILURE_TEXT = 'The Hyper-V socket target process has ended';

/**
 Reads one positive whole number from an environment variable, or the default.

 @param variable - environment variable to read

 @param fallback - value used when the variable is unset or empty

 @returns the number
 */
function positiveNumber({
  fallback,
  variable,
}: {
  readonly fallback: number;
  readonly variable: string;
},): number {
  /**
   Value of the variable, empty text when unset.
   */
  const value = process.env[variable] ?? '';
  if (value === '')
    return fallback;
  /**
   The number the variable names.
   */
  const number = Number(value,);
  return ((Number.isInteger(number,)) && (number > 0)) ? number : fallback;
}

//endregion Constants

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
   @param alias - SSH alias of the host

   @param machineName - machine name

   @param reason - what was observed, in plain words
   */
  constructor({
    alias,
    machineName,
    reason,
  }: {
    readonly alias: string;
    readonly machineName: string;
    readonly reason: string;
  },) {
    super(`the command in Windows machine ${machineName} on host ${alias} was lost before it answered; the command may still be running in the machine, and its result is unknown: ${reason}`,);
    this.name = 'WindowsMachineCommandLostError';
    this.alias = alias;
    this.machineName = machineName;
  }
}

//region Marker

/**
 Reads the marker file of a Windows machine's attempt folder.

 @param alias - SSH alias of the host

 @param folder - attempt folder on the host

 @returns the marker's computer name and credentials path

 @throws Error when the marker is missing or damaged

 @example
 ```ts
 await windowsMachineMarkerOf({ alias: 'x13-win', folder: 'C:\\ProgramData\\mvm\\windows-win-1' });
 ```
 */
export async function windowsMachineMarkerOf({
  alias,
  folder,
}: {
  readonly alias: string;
  readonly folder: string;
},): Promise<WindowsMachineMarker> {
  /**
   Marker file text.
   */
  const text = await readHostText({
    alias,
    os: 'windows',
    path: windowsMachineMarkerPath(folder,),
  },);
  if (text.trim() === '') {
    throw new Error(`Windows machine folder ${folder} on host ${alias} holds no ${windowsMachineMarkerPath(folder,)} marker`,);
  }
  /**
   Parsed marker.
   */
  const marker = parseWindowsMachineMarker(text,);
  if (marker === NOT_WINDOWS_MACHINE_MARKER) {
    throw new Error(`the marker of Windows machine folder ${folder} on host ${alias} is damaged: ${text.trim()}`,);
  }
  return marker;
}

//endregion Marker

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
 What one attempt to run a Windows command through PowerShell Direct saw.
 */
type WindowsExecAttempt = {
  readonly stdout: Buffer;
  readonly stderr: Buffer;
  readonly started: boolean;
  readonly pid?: number;
  readonly exitCode?: number;
  readonly aborted: boolean;
  readonly startTimedOut: boolean;
  readonly status?: number;
  readonly detail: string;
};

/**
 Ends one guest process this computer's interrupt left running, logging a
 failure without hiding the interrupt's own answer.

 @param alias - SSH alias of the host

 @param folder - machine attempt folder on the host

 @param credentialsPath - base credentials file on the host

 @param machineId - Hyper-V identifier of the machine

 @param pid - guest process identifier that was started
 */
async function stopWindowsGuestProcess({
  alias,
  credentialsPath,
  folder,
  machineId,
  pid,
}: {
  readonly alias: string;
  readonly credentialsPath: string;
  readonly folder: string;
  readonly machineId: string;
  readonly pid: number;
},): Promise<void> {
  try {
    await runWindowsMachineHostScript({
      alias,
      deadlineMs: 30_000,
      folder,
      label: 'stop',
      script: windowsGuestHostScript({
        credentialsPath,
        innerScript: windowsMachineStopScript({
          machineId,
          pid,
        },),
      },),
    },);
  }
  catch (error: unknown) {
    tagged({
      tag: stopWindowsGuestProcess.name,
      l,
    },)
      .debug(`stopping guest process ${String(pid,)} in a Windows machine failed: ${caughtValueText(error,)}`,);
  }
}

/**
 Runs one attempt of the command through PowerShell Direct and answers what it
 saw: progress lines are handed to the sinks as they arrive, and the exit code
 marker says when the command finished.

 @param alias - SSH alias of the host

 @param folder - machine attempt folder on the host

 @param input - forwarded standard input, base64, when any

 @param onStderr - stderr chunk sink, when any

 @param onStdout - stdout chunk sink, when any

 @param script - host script running the command

 @param signal - abort signal that stops the wait and the command

 @returns what this attempt saw
 */
async function runWindowsExecAttempt({
  alias,
  folder,
  input,
  onStderr,
  onStdout,
  script,
  signal,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly input?: string;
  readonly onStderr?: (chunk: Buffer,) => void;
  readonly onStdout?: (chunk: Buffer,) => void;
  readonly script: string;
  readonly signal?: AbortSignal;
},): Promise<WindowsExecAttempt> {
  /**
   Standard output chunks received.
   */
  const stdoutPieces: Buffer[] = [];
  /**
   Signal that fires when the caller aborts before this attempt's wait begins.
   */
  const stop = new AbortController();
  /**
   Standard error chunks received.
   */
  const stderrPieces: Buffer[] = [];
  /**
   Lines that were neither progress markers nor streams, kept for a failure sentence.
   */
  const otherLines: string[] = [];
  /**
   Whether the command started and its guest process identifier.
   */
  const started: {
    pid?: number;
    flag: boolean;
  } = { flag: false, };
  /**
   Exit code the command reported, when it finished.
   */
  const exitCode: { value?: number; } = {};
  /**
   Whether the start bound ended the wait rather than the caller.
   */
  const startTimedOut = { flag: false, };
  /**
   Timer that bounds the wait for the command to start.
   */
  const startTimer = setTimeout(
    function stopUnstarted(): void {
      if (started.flag || (exitCode.value !== undefined))
        return;
      startTimedOut.flag = true;
      stop.abort();
    },
    positiveNumber({
      fallback: DEFAULT_START_TIMEOUT_MS,
      variable: WINDOWS_MACHINE_EXEC_START_TIMEOUT_ENV,
    },),
  );
  /**
   Passes the caller's abort onto this attempt's wait.
   */
  function onCallerAbort(): void {
    stop.abort();
  }
  signal?.addEventListener(
    'abort',
    onCallerAbort,
    { once: true, },
  );
  if (signal?.aborted === true)
    stop.abort();
  /**
   What the streaming host script answered.
   */
  let answer: Awaited<ReturnType<typeof runWindowsMachineHostScriptLines>>;
  try {
    answer = await runWindowsMachineHostScriptLines({
      alias,
      folder,
      ...(input === undefined ? {} : { input, }),
      label: 'exec',
      onStdoutLine(line: string,): void {
        if (line.startsWith('S ',)) {
          /**
           Guest process identifier the marker names.
           */
          const parsed = Number(line.slice(2,)
            .trim(),);
          if (Number.isInteger(parsed,)) {
            started.flag = true;
            started.pid = parsed;
            clearTimeout(startTimer,);
          }
          return;
        }
        if (line.startsWith('O ',)) {
          /**
           Decoded standard output chunk.
           */
          const chunk = Buffer.from(
            line.slice(2,)
              .trim(),
            'base64',
          );
          stdoutPieces.push(chunk,);
          onStdout?.(chunk,);
          return;
        }
        if (line.startsWith('E ',)) {
          /**
           Decoded standard error chunk.
           */
          const chunk = Buffer.from(
            line.slice(2,)
              .trim(),
            'base64',
          );
          stderrPieces.push(chunk,);
          onStderr?.(chunk,);
          return;
        }
        if (line.startsWith('X ',)) {
          /**
           Command exit code the marker names.
           */
          const parsed = Number(line.slice(2,)
            .trim(),);
          if (Number.isInteger(parsed,))
            exitCode.value = parsed;
          return;
        }
        if (line.trim() !== '')
          otherLines.push(line,);
      },
      script,
      signal: stop.signal,
    },);
  }
  finally {
    clearTimeout(startTimer,);
    signal?.removeEventListener(
      'abort',
      onCallerAbort,
    );
  }
  /**
   Detail text naming what was observed when no exit code arrived.
   */
  const detail = [
    answer.stderr
      .trim(),
    answer.messages
      .trim(),
    otherLines.join('\n',)
      .trim(),
  ]
    .filter(function present(piece,) {
      return piece !== '';
    },)
    .join(' ',);
  return {
    aborted: answer.aborted && (!startTimedOut.flag),
    ...(detail === '' ? { detail: `it ended with status ${String(answer.status ?? 'none',)}`, } : { detail, }),
    ...(exitCode.value === undefined ? {} : { exitCode: exitCode.value, }),
    ...(started.pid === undefined ? {} : { pid: started.pid, }),
    started: started.flag,
    startTimedOut: startTimedOut.flag,
    ...(answer.status === undefined ? {} : { status: answer.status, }),
    stderr: Buffer.concat(stderrPieces,),
    stdout: Buffer.concat(stdoutPieces,),
  };
}

/**
 Runs one command in a ready Windows machine through PowerShell Direct,
 streaming both streams as they arrive and answering them once its exit code
 is known. A command that never started after the transient Hyper-V socket
 failure is tried one more time; a command that started is never run twice.

 The command has no time limit. Only the wait for it to start is bounded, and
 a connection that breaks, a machine that is gone or a host that stops
 answering raises {@link WindowsMachineCommandLostError} saying its result is
 unknown.

 @param alias - SSH alias of the host

 @param name - machine name

 @param note - ready note of the machine

 @param onStderr - stderr chunk sink, when any

 @param onStdout - stdout chunk sink, when any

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
   Inner guest script running the command.
   */
  const inner = windowsMachineExecScript({
    machineId: note.machineId,
    words,
  },);
  /**
   Host script wrapping the guest script with the credentials file read on the
   host.
   */
  const script = windowsGuestHostScript({
    credentialsPath: marker.credentialsPath,
    innerScript: inner,
  },);
  /**
   Forwarded standard input, base64 when the call asked for it.
   */
  const forwarded = (standardInput === 'forward')
    ? await forwardedStandardInputBase64()
    : '';
  /**
   Whether one more try after the transient socket failure was spent.
   */
  const retried = { flag: false, };
  while (true) {
    /**
     What this attempt saw.
     */
    const attempt = await runWindowsExecAttempt({
      alias,
      folder: note.folder,
      ...(forwarded === '' ? {} : { input: forwarded, }),
      ...(onStderr === undefined ? {} : { onStderr, }),
      ...(onStdout === undefined ? {} : { onStdout, }),
      script,
      ...(signal === undefined ? {} : { signal, }),
    },);
    if ((attempt.started) && (attempt.exitCode !== undefined)) {
      return {
        exitCode: attempt.exitCode,
        stderr: attempt.stderr
          .toString('utf8',),
        stderrBytes: attempt.stderr,
        stdout: attempt.stdout
          .toString('utf8',),
        stdoutBytes: attempt.stdout,
        streamed: (onStdout !== undefined) || (onStderr !== undefined),
      };
    }
    if (attempt.startTimedOut) {
      throw new WindowsMachineCommandLostError({
        alias,
        machineName: name,
        reason: `PowerShell Direct did not open the session and start the command within ${String(positiveNumber({
          fallback: DEFAULT_START_TIMEOUT_MS,
          variable: WINDOWS_MACHINE_EXEC_START_TIMEOUT_ENV,
        },),)} ms${attempt.detail === '' ? '' : `: ${attempt.detail}`}`,
      },);
    }
    if (attempt.aborted) {
      if (attempt.pid !== undefined) {
        await stopWindowsGuestProcess({
          alias,
          credentialsPath: marker.credentialsPath,
          folder: note.folder,
          machineId: note.machineId,
          pid: attempt.pid,
        },);
      }
      return {
        exitCode: SIGINT_EXIT_STATUS,
        stderr: attempt.stderr
          .toString('utf8',),
        stderrBytes: attempt.stderr,
        stdout: attempt.stdout
          .toString('utf8',),
        stdoutBytes: attempt.stdout,
        streamed: (onStdout !== undefined) || (onStderr !== undefined),
      };
    }
    if ((!attempt.started)
      && (!retried.flag)
      && attempt.detail
        .includes(TRANSIENT_SESSION_FAILURE_TEXT,)) {
      retried.flag = true;
      await delay(positiveNumber({
        fallback: DEFAULT_RETRY_DELAY_MS,
        variable: WINDOWS_MACHINE_EXEC_RETRY_DELAY_ENV,
      },),);
      continue;
    }
    throw new WindowsMachineCommandLostError({
      alias,
      machineName: name,
      reason: attempt.detail,
    },);
  }
}

//endregion Commands

//region Files

/**
 Copies one local file into a ready Windows machine through PowerShell Direct
 and compares the guest file's SHA-256 hash with the local file's.

 @param alias - SSH alias of the host

 @param guestPath - destination path in the guest

 @param hostPath - local source path

 @param name - machine name

 @param note - ready note of the machine

 @returns guest path the file was written to

 @throws Error when the transfer fails or the hashes differ

 @example
 ```ts
 await windowsMachinePushFile({ alias: 'x13-win', guestPath: 'C:\\Temp\\a.bin', hostPath: './a.bin', name: 'win-1', note });
 ```
 */
export async function windowsMachinePushFile({
  alias,
  guestPath,
  hostPath,
  name,
  note,
}: {
  readonly alias: string;
  readonly guestPath: string;
  readonly hostPath: string;
  readonly name: string;
  readonly note: HostNoteReady;
},): Promise<string> {
  /**
   Marker of the Windows machine, holding its credentials path.
   */
  const marker = await windowsMachineMarkerOf({
    alias,
    folder: note.folder,
  },);
  /**
   Local file bytes.
   */
  const bytes = await readFile(hostPath,);
  /**
   Local file SHA-256 hash in lowercase hexadecimal.
   */
  const localHash = createHash('sha256',)
    .update(bytes,)
    .digest('hex',)
    .toLowerCase();
  /**
   Uploaded copy of the file in the machine's folder on the host.
   */
  const uploadedPath = windowsMachineChildPath({
    file: `mvm-machine-push-${randomUUID()}.bin`,
    folder: note.folder,
  },);
  await writeHostBinary({
    alias,
    bytes,
    path: uploadedPath,
  },);
  /**
   Cleanup removing the uploaded file when the push ends.
   */
  await using _uploadedCleanup = cleanWindowsMachineHostFile({
    alias,
    path: uploadedPath,
  },);
  /**
   What the host script answered.
   */
  const answer = await runWindowsMachineHostScript({
    alias,
    folder: note.folder,
    label: 'push',
    script: windowsGuestHostScript({
      credentialsPath: marker.credentialsPath,
      innerScript: windowsMachinePushScript({
        guestPath,
        hostPath: uploadedPath,
        machineId: note.machineId,
      },),
    },),
  },);
  /**
   Guest file hash and size the script printed.
   */
  const facts = parseWindowsGuestFileFacts(answer.stdout,);
  if ((answer.status !== 0) || (facts === NOT_WINDOWS_GUEST_FILE_FACTS)) {
    throw new Error(`copying ${hostPath} into Windows machine ${name} at ${guestPath} failed with status ${String(answer.status,)}: ${answer.stderr
      .trim()} ${answer.stdout
        .trim()}`,);
  }
  if (facts.sha256 !== localHash) {
    throw new Error(`copying ${hostPath} into Windows machine ${name} at ${guestPath} did not match: the local file's SHA-256 is ${localHash} and the guest file's is ${facts.sha256}`,);
  }
  return guestPath;
}

/**
 Pulls one file out of a ready Windows machine through PowerShell Direct and
 compares the pulled content's SHA-256 hash with the guest file's.

 @param alias - SSH alias of the host

 @param guestPath - source path in the guest

 @param name - machine name

 @param note - ready note of the machine

 @returns file bytes

 @throws Error when the transfer fails or the hashes differ

 @example
 ```ts
 await windowsMachinePullFile({ alias: 'x13-win', guestPath: 'C:\\Temp\\a.bin', name: 'win-1', note });
 ```
 */
export async function windowsMachinePullFile({
  alias,
  guestPath,
  name,
  note,
}: {
  readonly alias: string;
  readonly guestPath: string;
  readonly name: string;
  readonly note: HostNoteReady;
},): Promise<Buffer> {
  /**
   Marker of the Windows machine, holding its credentials path.
   */
  const marker = await windowsMachineMarkerOf({
    alias,
    folder: note.folder,
  },);
  /**
   Host file the guest file is copied into before reading it back.
   */
  const downloadedPath = windowsMachineChildPath({
    file: `mvm-machine-pull-${randomUUID()}.bin`,
    folder: note.folder,
  },);
  /**
   Cleanup removing the downloaded file when the pull ends.
   */
  await using _downloadedCleanup = cleanWindowsMachineHostFile({
    alias,
    path: downloadedPath,
  },);
  /**
   What the host script answered.
   */
  const answer = await runWindowsMachineHostScript({
    alias,
    folder: note.folder,
    label: 'pull',
    script: windowsGuestHostScript({
      credentialsPath: marker.credentialsPath,
      innerScript: windowsMachinePullScript({
        guestPath,
        hostPath: downloadedPath,
        machineId: note.machineId,
      },),
    },),
  },);
  if ((answer.status !== 0)
    || answer.stdout
      .includes('GUEST_MISSING',)) {
    throw new Error(`reading ${guestPath} from Windows machine ${name} failed with status ${String(answer.status,)}: ${answer.stderr
      .trim()} ${answer.stdout
        .trim()}`,);
  }
  /**
   Guest file hash and size the script printed.
   */
  const facts = parseWindowsGuestFileFacts(answer.stdout,);
  if (facts === NOT_WINDOWS_GUEST_FILE_FACTS) {
    throw new Error(`reading ${guestPath} from Windows machine ${name} printed no guest hash: ${answer.stderr
      .trim()} ${answer.stdout
        .trim()}`,);
  }
  /**
   Pulled bytes decoded from the DATA lines.
   */
  const bytes = Buffer.from(
    dataLinesText(answer.stdout,),
    'base64',
  );
  /**
   SHA-256 hash of the pulled bytes in lowercase hexadecimal.
   */
  const pulledHash = createHash('sha256',)
    .update(bytes,)
    .digest('hex',)
    .toLowerCase();
  if (pulledHash !== facts.sha256) {
    throw new Error(`reading ${guestPath} from Windows machine ${name} did not match: the guest file's SHA-256 is ${facts.sha256} and the pulled bytes' is ${pulledHash}`,);
  }
  if (bytes.length !== facts.size) {
    throw new Error(`reading ${guestPath} from Windows machine ${name} did not match: the guest file holds ${String(facts.size,)} bytes and the pulled bytes hold ${String(bytes.length,)}`,);
  }
  return bytes;
}

//endregion Files

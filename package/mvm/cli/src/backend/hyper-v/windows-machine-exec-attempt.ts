/**
 One attempt to run a command in a Windows machine through PowerShell Direct:
 reads the guest script's progress lines while the command runs, hands each
 stdout and stderr chunk to its sink as it arrives without keeping it, and
 answers what the attempt saw when the command ends or its wait is stopped.

 @module
 */

import { windowsMachineExecStartTimeoutMs, } from './windows-machine-exec-bounds.ts';
import { runWindowsMachineHostScriptLines, } from './windows-machine-host-script.ts';

//region Types

/**
 What one attempt to run a Windows command through PowerShell Direct saw.
 */
export type WindowsExecAttempt = {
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
 Progress one attempt collected from the guest script's output lines.
 */
export type WindowsExecProgress = {
  /**
   Lines that were neither progress markers nor streams, kept for a failure sentence.
   */
  readonly otherLines: string[];
  /**
   Standard output chunks kept for the result, empty when a sink took them.
   */
  readonly stdoutPieces: Buffer[];
  /**
   Standard error chunks kept for the result, empty when a sink took them.
   */
  readonly stderrPieces: Buffer[];
  /**
   Whether the command started and its guest process identifier.
   */
  readonly started: {
    pid?: number;
    flag: boolean;
  };
  /**
   Exit code the command reported, when it finished.
   */
  readonly exitCode: { value?: number; };
};

//endregion Types

//region Progress lines

/**
 Applies one progress line of the guest exec script to the attempt's state:
 `S <pid>` marks the start, `O <base64>` and `E <base64>` are stdout and
 stderr chunks, `X <exit>` is the exit code, and any other non-empty line is
 kept for a failure sentence.

 @param line - one completed line without its line ending

 @param onStderr - stderr chunk sink, when any; a chunk a sink takes is not kept for the result

 @param onStarted - called once when the start marker arrives

 @param onStdout - stdout chunk sink, when any; a chunk a sink takes is not kept for the result

 @param progress - state this line updates

 @example
 ```ts
 applyWindowsExecProgressLine({ line: 'S 4242', onStarted: () => {}, progress });
 ```
 */
function applyWindowsExecProgressLine({
  line,
  onStderr,
  onStarted,
  onStdout,
  progress,
}: {
  readonly line: string;
  readonly onStderr?: (chunk: Buffer,) => void;
  readonly onStarted: () => void;
  readonly onStdout?: (chunk: Buffer,) => void;
  readonly progress: WindowsExecProgress;
},): void {
  if (line.startsWith('S ',)) {
    /**
     Guest process identifier the marker names.
     */
    const parsed = Number(line.slice(2,)
      .trim(),);
    if (Number.isInteger(parsed,)) {
      progress.started
        .flag = true;
      progress.started
        .pid = parsed;
      onStarted();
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
    if (onStdout === undefined)
      progress.stdoutPieces
        .push(chunk,);
    else
      onStdout(chunk,);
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
    if (onStderr === undefined)
      progress.stderrPieces
        .push(chunk,);
    else
      onStderr(chunk,);
    return;
  }
  if (line.startsWith('X ',)) {
    /**
     Command exit code the marker names.
     */
    const parsed = Number(line.slice(2,)
      .trim(),);
    if (Number.isInteger(parsed,))
      progress.exitCode
        .value = parsed;
    return;
  }
  if (line.trim() !== '')
    progress.otherLines
      .push(line,);
}

//endregion Progress lines

//region One attempt

/**
 Runs one attempt of the command through PowerShell Direct and answers what it
 saw: progress lines are handed to the sinks as they arrive without being kept,
 and the exit code marker says when the command finished. A stream with no sink
 is kept for the result. Only the wait for the command to start is bounded; the
 command itself has no deadline.

 @param alias - SSH alias of the host

 @param folder - machine attempt folder on the host

 @param input - forwarded standard input, base64, when any

 @param onStderr - stderr chunk sink, when any; a stream it takes is not kept for the result

 @param onStdout - stdout chunk sink, when any; a stream it takes is not kept for the result

 @param script - host script running the command

 @param signal - abort signal that stops the wait and the command

 @returns what this attempt saw

 @example
 ```ts
 await runWindowsExecAttempt({ alias: 'x13-win', folder: 'C:\\b\\windows-w', script });
 ```
 */
export async function runWindowsExecAttempt({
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
   Progress lines and the state they update.
   */
  const progress: WindowsExecProgress = {
    exitCode: {},
    otherLines: [],
    started: { flag: false, },
    stderrPieces: [],
    stdoutPieces: [],
  };
  /**
   Stopping signal for this attempt's wait, from the caller's abort or the start bound.
   */
  const stop = new AbortController();
  /**
   Whether the start bound ended the wait rather than the caller.
   */
  const startTimedOut = { flag: false, };
  /**
   Timer that bounds the wait for the command to start.
   */
  const startTimer = setTimeout(
    function stopUnstarted(): void {
      /**
       Whether the command showed any sign of life before the bound.
       */
      const { flag: hasStarted, } = progress.started;
      if (hasStarted || (progress.exitCode
        .value
        !== undefined))
        return;
      startTimedOut.flag = true;
      stop.abort();
    },
    windowsMachineExecStartTimeoutMs(),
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
   Clears the start bound and the abort listener when this attempt ends.
   */
  using _attemptCleanup = {
    [Symbol.dispose](): void {
      clearTimeout(startTimer,);
      signal?.removeEventListener(
        'abort',
        onCallerAbort,
      );
    },
  };
  /**
   What the streaming host script answered.
   */
  const answer = await runWindowsMachineHostScriptLines({
    alias,
    folder,
    ...(input === undefined ? {} : { input, }),
    label: 'exec',
    onStdoutLine(line: string,): void {
      applyWindowsExecProgressLine({
        line,
        onStarted(): void {
          clearTimeout(startTimer,);
        },
        ...(onStderr === undefined ? {} : { onStderr, }),
        ...(onStdout === undefined ? {} : { onStdout, }),
        progress,
      },);
    },
    script,
    signal: stop.signal,
  },);
  /**
   Detail text naming what was observed when no exit code arrived.
   */
  const detail = [
    answer.stderr
      .trim(),
    answer.messages
      .trim(),
    progress.otherLines
      .join('\n',)
      .trim(),
  ]
    .filter(function present(piece,) {
      return piece !== '';
    },)
    .join(' ',);
  return {
    aborted: answer.aborted && (!startTimedOut.flag),
    ...(detail === '' ? { detail: `it ended with status ${String(answer.status ?? 'none',)}`, } : { detail, }),
    ...(progress.exitCode
      .value
      === undefined ? {} : { exitCode: progress.exitCode
        .value, }),
    ...(progress.started
      .pid
      === undefined ? {} : { pid: progress.started
        .pid, }),
    started: progress.started
      .flag,
    startTimedOut: startTimedOut.flag,
    ...(answer.status === undefined ? {} : { status: answer.status, }),
    stderr: Buffer.concat(progress.stderrPieces,),
    stdout: Buffer.concat(progress.stdoutPieces,),
  };
}

//endregion One attempt

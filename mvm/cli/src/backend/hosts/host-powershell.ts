/**
 Running one PowerShell script on a Windows host computer with its text on
 standard input, so the command line carries only the short reader.

 @module
 */

import {
  type HostCommandAnswer,
  runOnHost,
} from './ssh-command-run.ts';
import { runOnHostLines, } from './ssh-command-run-lines.ts';

//region Running host PowerShell

/**
 Short PowerShell the command line carries: it reads the real script as one line
 of base64 UTF-8 from standard input and runs it.

 It stops at the end of the line and waits for no end of the input: OpenSSH for
 Windows 10.4 sometimes hands over every byte and never says that the input
 ended, so a script read to the end waited for ever on 2026-12-31.

 The line put behind the script ends it as PowerShell ends a script handed over
 with `-EncodedCommand`: with 1 when its last command failed, with 0 when that
 went well, and an `exit` of the script's own comes first. Asked outside the
 script, `$?` says yes after a failed last command, and `$LASTEXITCODE` names
 a program that failed on purpose in the middle. Windows PowerShell 5.1 ended
 fourteen scripts the same both ways on 2026-12-31.
 */
const STDIN_SCRIPT_BOOTSTRAP = [
  '# mvm-stdin-script',
  '$mvmScript = [System.Text.Encoding]::UTF8.GetString([Convert]::FromBase64String([Console]::In.ReadLine()))',
  "& ([scriptblock]::Create($mvmScript + [char]10 + 'exit [int](-not $?)'))",
].join('\n',);

/**
 What starts one PowerShell script on a Windows host: the words of the command
 line and the text its standard input carries.

 @param script - PowerShell script text

 @param input - one line the caller hands to the script, which keeps the script on the command line

 @returns the words and the text for standard input

 @throws Error when the input holds more than one line, because a script reads one line of it

 @example
 ```ts
 hostPowerShellCall({ script: "Write-Output 'ok'" }).words;
 ```
 */
export function hostPowerShellCall({
  input,
  script,
}: {
  readonly input?: string;
  readonly script: string;
},): {
  readonly stdinText: string;
  readonly words: readonly string[]
} {
  /**
   Input without the line ending the caller may have put behind it.
   */
  const inputLine = (input?.endsWith('\n',) === true)
    ? input.slice(
      0,
      -1,
    )
    : input;
  if (inputLine?.includes('\n',) === true)
    throw new Error('a PowerShell script on a Windows host reads one line of standard input, and this input holds more',);
  /**
   Script the command line carries, as base64 UTF-16LE, so no remote shell parses its quotes.
   */
  const encoded = Buffer.from(
    input === undefined ? STDIN_SCRIPT_BOOTSTRAP : script,
    'utf16le',
  )
    .toString('base64',);
  /**
   Script for standard input, as base64 UTF-8.
   */
  const scriptText = Buffer.from(
    script,
    'utf8',
  )
    .toString('base64',);
  return {
    // The empty second line answers a script that asks for input it was not given.
    stdinText: (inputLine === undefined) ? `${scriptText}\n\n` : `${inputLine}\n`,
    words: [
      'powershell',
      '-NoProfile',
      '-NonInteractive',
      '-EncodedCommand',
      encoded,
    ],
  };
}

/**
 Runs one PowerShell script on the host with its output captured.

 @param alias - SSH alias of the host

 @param script - PowerShell script text

 @param deadlineMs - milliseconds the call may take, unbounded when absent

 @param input - text handed to the script's standard input, when any

 @param signal - abort signal that stops the ssh process

 @returns status and both streams

 @example
 ```ts
 await runHostPowerShell({ alias: 'a-host', script: "Write-Output 'ok'", deadlineMs: 15000 });
 ```
 */
export async function runHostPowerShell({
  alias,
  deadlineMs,
  input,
  script,
  signal,
}: {
  readonly alias: string;
  readonly deadlineMs?: number;
  readonly input?: string;
  readonly script: string;
  readonly signal?: AbortSignal;
},): Promise<HostCommandAnswer> {
  /**
   Words and standard input of the call.
   */
  const {
    stdinText,
    words,
  } = hostPowerShellCall({
    ...(input === undefined ? {} : { input, }),
    script,
  },);
  if (deadlineMs === undefined) {
    /**
     Lines the unbounded host call wrote on standard output.
     */
    const lines: string[] = [];
    /**
     What the unbounded host call answered.
     */
    const answer = await runOnHostLines({
      alias,
      input: stdinText,
      onStdoutLine(line: string,): void {
        lines.push(line,);
      },
      ...(signal === undefined ? {} : { signal, }),
      words,
    },);
    if (answer.status === undefined)
      throw new Error(`powershell on host ${alias} ended without a status`,);
    return {
      retried: answer.retried,
      status: answer.status,
      stderr: answer.stderr,
      stdout: lines.join('\n',),
    };
  }
  return await runOnHost({
    alias,
    deadlineMs,
    input: stdinText,
    ...(signal === undefined ? {} : { signal, }),
    words,
  },);
}

//endregion Running host PowerShell

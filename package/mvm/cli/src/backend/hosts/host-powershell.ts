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
 Short PowerShell the command line carries: it reads the real script as base64
 UTF-8 from standard input and runs it with the script's own exit status.
 */
const STDIN_SCRIPT_BOOTSTRAP = [
  '# mvm-stdin-script',
  '$mvmScript = [System.Text.Encoding]::UTF8.GetString([Convert]::FromBase64String([Console]::In.ReadToEnd()))',
  '& ([scriptblock]::Create($mvmScript))',
  'if ($null -ne $LASTEXITCODE) { exit $LASTEXITCODE }',
  'exit 0',
].join('\n',);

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
   Whether the script travels on standard input because the caller brings no input.
   */
  const usesStdinScript = input === undefined;
  /**
   Script as base64 UTF-16LE, so no remote shell parses its quotes.
   */
  const encoded = Buffer.from(
    usesStdinScript ? STDIN_SCRIPT_BOOTSTRAP : script,
    'utf16le',
  )
    .toString('base64',);
  /**
   Text standard input carries: base64 UTF-8 script or the caller's own input.
   */
  const stdinText = usesStdinScript
    ? Buffer.from(
      script,
      'utf8',
    )
      .toString('base64',)
    : input;
  /**
   Words that run PowerShell on the host.
   */
  const words = [
    'powershell',
    '-NoProfile',
    '-NonInteractive',
    '-EncodedCommand',
    encoded,
  ];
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
      ...(stdinText === undefined ? {} : { input: stdinText, }),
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
    ...(stdinText === undefined ? {} : { input: stdinText, }),
    ...(signal === undefined ? {} : { signal, }),
    words,
  },);
}

//endregion Running host PowerShell

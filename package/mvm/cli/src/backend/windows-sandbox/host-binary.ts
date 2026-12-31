/**
 Reading and writing one binary file on the Windows host through `mvm`'s own
 attempt folder, because the kept SSH connection carries text only.

 @module
 */

import {
  hostCommandFailureDetail,
  hostFileReadFailureDetail,
} from '../hosts/host-command-failure-detail.ts';
import {
  runOnHost,
  type HostCommandAnswer,
} from '../hosts/ssh-command-run.ts';
import { runOnHostLines, } from '../hosts/ssh-command-run-lines.ts';
import {
  powerShellSingleQuoted,
  SANDBOX_READ_BINARY_MARKER,
  SANDBOX_WRITE_BINARY_MARKER,
} from './power-shell.ts';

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

 @param deadlineMs - milliseconds the call may take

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
}: {
  readonly alias: string;
  readonly deadlineMs?: number;
  readonly input?: string;
  readonly script: string;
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
      words: [
        'powershell',
        '-NoProfile',
        '-NonInteractive',
        '-EncodedCommand',
        encoded,
      ],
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
    words: [
      'powershell',
      '-NoProfile',
      '-NonInteractive',
      '-EncodedCommand',
      encoded,
    ],
  },);
}

//endregion Running host PowerShell

//region Binary files

/**
 Writes bytes to one file on the host, making its folder first.

 @param alias - SSH alias of the host

 @param path - file path on the host

 @param bytes - content to write

 @example
 ```ts
 await writeHostBinary({ alias: 'a-host', bytes: Buffer.from('x'), path: String.raw`C:\ProgramData\mvm\a\file.bin` });
 ```
 */
export async function writeHostBinary({
  alias,
  bytes,
  path,
}: {
  readonly alias: string;
  readonly path: string;
  readonly bytes: Buffer;
},): Promise<void> {
  /**
   Folder holding the file.
   */
  const folder = path.slice(
    0,
    Math.max(
      path.lastIndexOf('\\',),
      path.lastIndexOf('/',),
    ),
  );
  /**
   Encoded payload line the script carries; the bytes travel on standard input
   because a Windows command line holds only 32,767 characters.
   */
  const payload = Buffer.from(JSON.stringify({ path, },),)
    .toString('base64',);
  /**
   Script writing the bytes.
   */
  const script = [
    `${SANDBOX_WRITE_BINARY_MARKER}${payload}`,
    `New-Item -ItemType Directory -Force -Path ${powerShellSingleQuoted(folder,)} | Out-Null`,
    `$mvmBytes = [Console]::In.ReadToEnd().Trim()`,
    `[System.IO.File]::WriteAllBytes(${powerShellSingleQuoted(path,)}, [Convert]::FromBase64String($mvmBytes))`,
  ]
    .join('\n',);
  /**
   What the write answered.
   */
  const answer = await runHostPowerShell({
    alias,
    deadlineMs: 15_000,
    input: bytes.toString('base64',),
    script,
  },);
  if (answer.status !== 0) {
    throw new Error(`writing ${path} on host ${alias} failed with status ${String(answer.status,)}${hostCommandFailureDetail(answer,)}`,);
  }
}

/**
 Reads one file's bytes from the host.

 @param alias - SSH alias of the host

 @param path - file path on the host

 @returns the bytes

 @example
 ```ts
 const bytes = await readHostBinary({ alias: 'a-host', path: String.raw`C:\ProgramData\mvm\a\file.bin` });
 ```
 */
export async function readHostBinary({
  alias,
  path,
}: {
  readonly alias: string;
  readonly path: string;
},): Promise<Buffer> {
  /**
   Request payload line the script carries.
   */
  const payload = Buffer.from(JSON.stringify({ path, },),)
    .toString('base64',);
  /**
   Script reading the bytes as base64.
   */
  const script = [
    `${SANDBOX_READ_BINARY_MARKER}${payload}`,
    `if (Test-Path -LiteralPath ${powerShellSingleQuoted(path,)}) { [Console]::Out.Write([Convert]::ToBase64String([System.IO.File]::ReadAllBytes(${powerShellSingleQuoted(path,)}))) }`,
  ]
    .join('\n',);
  /**
   What the read answered.
   */
  const answer = await runHostPowerShell({
    alias,
    deadlineMs: 15_000,
    script,
  },);
  if (answer.status !== 0) {
    throw new Error(`reading ${path} on host ${alias} failed with status ${String(answer.status,)}${hostFileReadFailureDetail(answer,)}`,);
  }
  /**
   Trimmed base64 the script printed.
   */
  const base64 = answer.stdout
    .trim();
  if (base64 === '') {
    throw new Error(`the file ${path} on host ${alias} stands not there`,);
  }
  return Buffer.from(
    base64,
    'base64',
  );
}

//endregion Binary files

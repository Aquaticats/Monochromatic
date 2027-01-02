/**
 Reading and writing one binary file on the Windows host through `mvm`'s own
 attempt folder, because the kept SSH connection carries text only.

 @module
 */

import {
  powerShellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import {
  hostCommandFailureDetail,
  hostFileReadFailureDetail,
} from '../hosts/host-command-failure-detail.ts';
import { runHostPowerShell, } from '../hosts/host-powershell.ts';
import {
  SANDBOX_READ_BINARY_MARKER,
  SANDBOX_WRITE_BINARY_MARKER,
} from './power-shell.ts';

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
    `New-Item -ItemType Directory -Force -Path ${powerShellQuote(folder,)} | Out-Null`,
    `$mvmBytes = [Console]::In.ReadLine()`,
    `[System.IO.File]::WriteAllBytes(${powerShellQuote(path,)}, [Convert]::FromBase64String($mvmBytes))`,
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
    `if (Test-Path -LiteralPath ${powerShellQuote(path,)}) { [Console]::Out.Write([Convert]::ToBase64String([System.IO.File]::ReadAllBytes(${powerShellQuote(path,)}))) }`,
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

/**
 Uploading and running one Windows machine host script as a `.ps1` file so a
 long script does not exceed the Windows command line.

 @module
 */

import { randomUUID, } from 'node:crypto';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { hostPath, } from './base-image-facts.ts';
import { makerIdentityFirstActScript, } from './maker-identity.ts';
import { writeHostBinary, } from './create-local-files.ts';
import { removeHostFile, } from '../hosts/host-files.ts';
import { runOnHost, } from '../hosts/ssh-command-run.ts';
import { runOnHostLines, } from '../hosts/ssh-command-run-lines.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Removes one uploaded host file when the surrounding `await using` scope ends,
 logging a failure without hiding the call's own answer.

 @param alias - SSH alias of the host

 @param path - file path on the host

 @returns an async disposable that removes the file

 @example
 ```ts
 await using cleanup = cleanWindowsMachineHostFile({ alias: 'win-host', path: 'C:\\b\\x.bin' });
 ```
 */
export function cleanWindowsMachineHostFile({
  alias,
  path,
}: {
  readonly alias: string;
  readonly path: string;
},): { readonly [Symbol.asyncDispose]: () => Promise<void>; } {
  return {
    async [Symbol.asyncDispose](): Promise<void> {
      try {
        await removeHostFile({
          alias,
          os: 'windows',
          path,
        },);
      }
      catch (error: unknown) {
        tagged({
          tag: cleanWindowsMachineHostFile.name,
          l,
        },)
          .debug(`removing host file ${path} on ${alias} failed: ${caughtValueText(error,)}`,);
      }
    },
  };
}

/**
 Uploads one PowerShell script into the machine's folder, runs it with
 `powershell -File` and an unquoted path with no deadline, hands each line of
 its standard output to a sink as it arrives, and removes the script
 afterwards.

 @param alias - SSH alias of the host

 @param folder - machine attempt folder on the host

 @param input - text handed to the script's standard input, when any

 @param label - short name of the work, used in the script's file name

 @param onStdoutLine - sink receiving each completed line without its line ending

 @param script - PowerShell script text

 @param signal - abort signal that stops the wait and the ssh process

 @returns status and what the call answered

 @example
 ```ts
 await runWindowsMachineHostScriptLines({
   alias: 'win-host',
   folder: 'C:\\ProgramData\\mvm\\windows-win-1',
   label: 'exec',
   onStdoutLine: () => {},
   script: "Write-Output 'ready'",
 });
 ```
 */
export async function runWindowsMachineHostScriptLines({
  alias,
  folder,
  input,
  label,
  onStdoutLine,
  script,
  signal,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly input?: string;
  readonly label: string;
  readonly onStdoutLine: (line: string,) => void;
  readonly script: string;
  readonly signal?: AbortSignal;
},): Promise<{
  readonly status?: number;
  readonly messages: string;
  readonly stderr: string;
  readonly aborted: boolean;
  readonly retried: boolean;
}> {
  /**
   Script file path inside the machine's folder.
   */
  const scriptPath = hostPath({
    parts: [`mvm-machine-${label}-${randomUUID()}.ps1`,],
    root: folder,
  },);
  await writeHostBinary({
    alias,
    bytes: new TextEncoder()
      .encode(
      [
        '$ProgressPreference = \'SilentlyContinue\'',
        makerIdentityFirstActScript({ folder, }),
        script,
      ]
        .join('\n',),
      ),
    path: scriptPath,
  },);
  /**
   Cleanup removing the uploaded script when the call ends.
   */
  await using _cleanup = cleanWindowsMachineHostFile({
    alias,
    path: scriptPath,
  },);
  return await runOnHostLines({
    alias,
    ...(input === undefined ? {} : { input, }),
    onStdoutLine,
    ...(signal === undefined ? {} : { signal, }),
    words: [
      'powershell',
      '-NoProfile',
      '-NonInteractive',
      '-ExecutionPolicy',
      'Bypass',
      '-File',
      scriptPath,
    ],
  },);
}

/**
 Uploads one PowerShell script into the machine's folder, runs it with
 `powershell -File` and an unquoted path, and removes the script afterwards.

 @param alias - SSH alias of the host

 @param deadlineMs - how long the call may take, when a bound is named

 @param folder - machine attempt folder on the host

 @param input - text handed to the script's standard input, when any

 @param label - short name of the work, used in the script's file name

 @param script - PowerShell script text

 @returns status and both streams

 @example
 ```ts
 const answer = await runWindowsMachineHostScript({
   alias: 'win-host',
   folder: 'C:\\ProgramData\\mvm\\windows-win-1',
   label: 'exec',
   script: "Write-Output 'ready'",
 });
 ```
 */
export async function runWindowsMachineHostScript({
  alias,
  deadlineMs,
  folder,
  input,
  label,
  script,
}: {
  readonly alias: string;
  readonly deadlineMs?: number;
  readonly folder: string;
  readonly input?: string;
  readonly label: string;
  readonly script: string;
},): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  /**
   Script file path inside the machine's folder.
   */
  const scriptPath = hostPath({
    parts: [`mvm-machine-${label}-${randomUUID()}.ps1`,],
    root: folder,
  },);
  await writeHostBinary({
    alias,
    bytes: new TextEncoder()
      .encode(
      [
        '$ProgressPreference = \'SilentlyContinue\'',
        makerIdentityFirstActScript({ folder, }),
        script,
      ]
        .join('\n',),
      ),
    path: scriptPath,
  },);
  /**
   Cleanup removing the uploaded script when the call ends.
   */
  await using _cleanup = cleanWindowsMachineHostFile({
    alias,
    path: scriptPath,
  },);
  return await runOnHost({
    alias,
    ...(deadlineMs === undefined ? {} : { deadlineMs, }),
    ...(input === undefined ? {} : { input, }),
    words: [
      'powershell',
      '-NoProfile',
      '-NonInteractive',
      '-ExecutionPolicy',
      'Bypass',
      '-File',
      scriptPath,
    ],
  },);
}

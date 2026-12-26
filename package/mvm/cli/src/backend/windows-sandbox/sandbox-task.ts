/**
 Running one sandbox task in the signed-in session of the Windows host and
 reading its streams and exit status back.

 The task is temporary: it is registered under an `mvm-sbx-` name, started,
 waited for, and unregistered in the same host call. Its script and output
 files stand inside the attempt folder, which the machine's lifetime owns.

 @module
 */

import {
  readHostBytes,
  readHostText,
  removeHostFile,
  writeHostText,
} from '../hosts/host-files.ts';
import { runHostPowerShell, } from './host-binary.ts';
import {
  hostPathJoin,
  powerShellSingleQuoted,
  SANDBOX_REQUEST_MARKER,
  sandboxTaskName,
} from './power-shell.ts';
import {
  sandboxTaskScript,
  type SandboxOperation,
  type TaskOutputPaths,
} from './sandbox-operation.ts';
import { shortRandomId, } from './short-random-id.ts';

//region Constants

/**
 Longest one sandbox task waits for its program, in milliseconds: winapp's
 connect timeout is 60 seconds, and a cold exec including Sandbox start took
 18.761 seconds (doc/planning/mvm-on-the-windows-computer-and-the-mac-evidence.md),
 so this bound leaves room for both and still ends.
 */
export const SANDBOX_TASK_WAIT_MS: number = 120_000;

/**
 Extra time the host call gets for registration and reading files back, in
 milliseconds.
 */
const TASK_CALL_EXTRA_MS = 30_000;

/**
 Longest the host call carrying the task wait may take, in milliseconds,
 including registration and reading files back.
 */
const TASK_CALL_DEADLINE_MS = SANDBOX_TASK_WAIT_MS + TASK_CALL_EXTRA_MS;

//endregion Constants

//region Task result

/**
 What one sandbox task answered.
 */
export type SandboxTaskResult = {
  readonly status?: number;
  readonly stderr: string;
  readonly stderrBytes: Buffer;
  readonly stdout: string;
  readonly stdoutBytes: Buffer;
  readonly timedOut: boolean;
};

//endregion Task result

//region Host script

/**
 PowerShell the SSH connection runs to register, start, wait for and unregister
 one task and say whether its status file appeared.

 @param taskName - temporary task name, carrying an `mvm-sbx-` prefix

 @param scriptPath - task script on the host

 @param statusPath - file the task writes its program's exit status into

 @param waitMilliseconds - longest the task may run

 @returns PowerShell statements

 @example
 ```ts
 registerAndWaitScript({
   scriptPath: String.raw`C:\ProgramData\mvm\sb-1\task.ps1`,
   statusPath: String.raw`C:\ProgramData\mvm\sb-1\status.txt`,
   taskName: 'mvm-sbx-attempt-1',
   waitMilliseconds: 120000,
 });
 ```
 */
export function registerAndWaitScript({
  scriptPath,
  statusPath,
  taskName,
  waitMilliseconds,
}: {
  readonly scriptPath: string;
  readonly statusPath: string;
  readonly taskName: string;
  readonly waitMilliseconds: number;
},): string {
  /**
   Quoted task name.
   */
  const name = powerShellSingleQuoted(taskName,);
  /**
   Quoted task script path.
   */
  const file = powerShellSingleQuoted(scriptPath,);
  /**
   Quoted status file path.
   */
  const status = powerShellSingleQuoted(statusPath,);
  return [
    '$ProgressPreference = \'SilentlyContinue\'',
    `$mvmAction = New-ScheduledTaskAction -Execute 'powershell.exe' -Argument ${powerShellSingleQuoted(`-NoProfile -NonInteractive -ExecutionPolicy Bypass -WindowStyle Hidden -File "${scriptPath}"`,)}`,
    '$mvmPrincipal = New-ScheduledTaskPrincipal -UserId $env:USERNAME -LogonType Interactive -RunLevel Limited',
    'try {',
    `  Register-ScheduledTask -TaskName ${name} -Action $mvmAction -Principal $mvmPrincipal -Force | Out-Null`,
    `  Start-ScheduledTask -TaskName ${name}`,
    `  $mvmDeadline = (Get-Date).AddMilliseconds(${String(waitMilliseconds,)})`,
    '  while ((Get-Date) -lt $mvmDeadline) {',
    `    if (Test-Path -LiteralPath ${status}) { break }`,
    `    $mvmTask = Get-ScheduledTask -TaskName ${name} -ErrorAction SilentlyContinue`,
    '    if ($null -eq $mvmTask) { break }',
    '    Start-Sleep -Milliseconds 100',
    '  }',
    '} finally {',
    `  Unregister-ScheduledTask -TaskName ${name} -Confirm:$false -ErrorAction SilentlyContinue | Out-Null`,
    `  Remove-Item -LiteralPath ${file} -Force -ErrorAction SilentlyContinue`,
    '}',
    `if (Test-Path -LiteralPath ${status}) { Write-Output 'TASK_DONE' } else { Write-Output 'TASK_TIMEOUT' }`,
  ]
    .join('\n',);
}

//endregion Host script

//region Running one task

/**
 Runs one sandbox operation as a temporary task in the signed-in session and
 reads its streams and status back.

 @param alias - SSH alias of the host

 @param folder - folder the task script and output files stand in

 @param operation - operation the task runs

 @param taskName - temporary task name, or a name derived from the attempt

 @param winapp - winapp executable path on the host

 @param waitMilliseconds - longest the task may run

 @returns status, both streams, and whether the wait timed out

 @example
 ```ts
 const result = await runSandboxTask({
   alias: 'a-host',
   folder: String.raw`C:\ProgramData\mvm\sb-1`,
   operation: { kind: 'list' },
   taskName: 'mvm-sbx-list',
   winapp: String.raw`C:\ProgramData\mvm\winapp\winapp.exe`,
 });
 ```
 */
export async function runSandboxTask({
  alias,
  folder,
  operation,
  taskName,
  waitMilliseconds = SANDBOX_TASK_WAIT_MS,
  winapp,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly operation: SandboxOperation;
  readonly taskName: string;
  readonly waitMilliseconds?: number;
  readonly winapp: string;
},): Promise<SandboxTaskResult> {
  /**
   Identifier of this call's files, which keeps two calls apart.
   */
  const callId = shortRandomId();
  /**
   Files this call writes inside the folder.
   */
  const paths: TaskOutputPaths = {
    statusPath: hostPathJoin({
      child: `status-${callId}.txt`,
      folder,
    },),
    stderrPath: hostPathJoin({
      child: `err-${callId}.txt`,
      folder,
    },),
    stdoutPath: hostPathJoin({
      child: `out-${callId}.txt`,
      folder,
    },),
  };
  /**
   Task script path.
   */
  const scriptPath = hostPathJoin({
    child: `task-${callId}.ps1`,
    folder,
  },);
  await writeHostText({
    alias,
    os: 'windows',
    path: scriptPath,
    text: sandboxTaskScript({
      operation,
      paths,
      winapp,
    },),
  },);
  /**
   Whether the task wrote its status file before the wait ended.
   */
  const state = { timedOut: true, };
  /**
   Removes this call's stream and status files when this scope ends, whether
   the task answered or failed.
   */
  await using outputCleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      await Promise.all([
        paths.statusPath,
        paths.stderrPath,
        paths.stdoutPath,
      ].map(async function removeOutput(path,) {
        await removeHostFile({
          alias,
          os: 'windows',
          path,
        },);
      },),);
    },
  };
  /**
   Payload the stand-in connection reads to model the task.
   */
  const payload = Buffer.from(JSON.stringify({
    folder,
    operation,
    paths,
    scriptPath,
    taskName,
    winapp,
  },),)
    .toString('base64',);
  /**
   What the host registration and wait answered.
   */
  const registered = await runHostPowerShell({
    alias,
    deadlineMs: TASK_CALL_DEADLINE_MS,
    script: [
      `${SANDBOX_REQUEST_MARKER}${payload}`,
      registerAndWaitScript({
        scriptPath,
        statusPath: paths.statusPath,
        taskName,
        waitMilliseconds,
      },),
    ]
      .join('\n',),
  },);
  if (registered.status !== 0) {
    throw new Error(`running the ${operation.kind} task on host ${alias} failed with status ${String(registered.status,)}: ${registered.stderr
      .trim()}`,);
  }
  state.timedOut = registered.stdout
    .includes('TASK_TIMEOUT',);
  /**
   Status file content.
   */
  const statusText = (await readHostText({
    alias,
    os: 'windows',
    path: paths.statusPath,
  },)).trim();
  /**
   Standard error bytes the task wrote.
   */
  const stderrBytes = await readHostBytes({
    alias,
    os: 'windows',
    path: paths.stderrPath,
  },);
  /**
   Standard output bytes the task wrote.
   */
  const stdoutBytes = await readHostBytes({
    alias,
    os: 'windows',
    path: paths.stdoutPath,
  },);
  return {
    ...(statusText === '' ? {} : { status: Number(statusText,), }),
    stderr: stderrBytes.toString('utf8',),
    stderrBytes,
    stdout: stdoutBytes.toString('utf8',),
    stdoutBytes,
    timedOut: state.timedOut,
  };
}

/**
 The temporary task name for one create attempt's start.

 @param attempt - attempt identifier of the note

 @returns task name

 @example
 ```ts
 sandboxStartTaskName('attempt-1'); // 'mvm-sbx-attempt-1'
 ```
 */
export function sandboxStartTaskName(attempt: string,): string {
  return sandboxTaskName(attempt,);
}

//endregion Running one task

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
  makerFilePath,
  powerShellSingleQuoted,
  SANDBOX_REQUEST_MARKER,
  SANDBOX_STOP_TASK_MARKER,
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
 Milliseconds between two looks for the process of a task without a time limit.

 Each look asks Windows for the scheduled task and the process, so the looks stay
 rare beside the status file, which the wait asks for ten times a second.
 */
const TASK_LOOK_INTERVAL_MS = 1_000;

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

 @param identityPath - file the task writes its process number and start time into

 @param scriptPath - task script on the host

 @param statusPath - file the task writes its program's exit status into

 @param waitMilliseconds - longest the task may run

 @returns PowerShell statements

 @example
 ```ts
 registerAndWaitScript({
   identityPath: String.raw`C:\ProgramData\mvm\sb-1\task-id.json`,
   scriptPath: String.raw`C:\ProgramData\mvm\sb-1\task.ps1`,
   statusPath: String.raw`C:\ProgramData\mvm\sb-1\status.txt`,
   taskName: 'mvm-sbx-attempt-1',
   waitMilliseconds: 120000,
 });
 ```
 */
export function registerAndWaitScript({
  identityPath,
  scriptPath,
  statusPath,
  taskName,
  waitMilliseconds,
}: {
  readonly identityPath: string;
  readonly scriptPath: string;
  readonly statusPath: string;
  readonly taskName: string;
  readonly waitMilliseconds?: number;
},): string {
  /**
   Quoted task name.
   */
  const name = powerShellSingleQuoted(taskName,);
  /**
   Quoted status file path.
   */
  const status = powerShellSingleQuoted(statusPath,);
  /**
   Quoted identity file path.
   */
  const identity = powerShellSingleQuoted(identityPath,);
  /**
   Wait loop lines: unbounded exec watches its process and start, bounded waits stop at the deadline.
   */
  const waitLines = waitMilliseconds === undefined
    ? [
      `  $mvmStartDeadline = (Get-Date).AddMilliseconds(${String(SANDBOX_TASK_WAIT_MS,)})`,
      '  $mvmNextCheck = Get-Date',
      '  while ($true) {',
      `    if (Test-Path -LiteralPath ${status}) { break }`,
      '    if ((Get-Date) -ge $mvmNextCheck) {',
      `      $mvmNextCheck = (Get-Date).AddMilliseconds(${String(TASK_LOOK_INTERVAL_MS,)})`,
      `      $mvmTask = Get-ScheduledTask -TaskName ${name} -ErrorAction SilentlyContinue`,
      '      if ($null -eq $mvmTask) { break }',
      '      # A file that stands but holds no process number yet is still being written.',
      '      $mvmTaskId = $null',
      `      if (Test-Path -LiteralPath ${identity}) { $mvmTaskId = Get-Content -LiteralPath ${identity} -Raw | ConvertFrom-Json }`,
      '      if ($null -ne $mvmTaskId.pid) {',
      '        $mvmProcess = Get-Process -Id $mvmTaskId.pid -ErrorAction SilentlyContinue',
      "        if ($null -eq $mvmProcess -or $mvmProcess.StartTime.ToUniversalTime().ToString('o') -ne $mvmTaskId.startTime) { break }",
      '      } elseif ((Get-Date) -ge $mvmStartDeadline) { break }',
      '    }',
      '    Start-Sleep -Milliseconds 100',
      '  }',
    ]
    : [
      `  $mvmDeadline = (Get-Date).AddMilliseconds(${String(waitMilliseconds,)})`,
      '  while ((Get-Date) -lt $mvmDeadline) {',
      `    if (Test-Path -LiteralPath ${status}) { break }`,
      `    $mvmTask = Get-ScheduledTask -TaskName ${name} -ErrorAction SilentlyContinue`,
      '    if ($null -eq $mvmTask) { break }',
      '    Start-Sleep -Milliseconds 100',
      '  }',
    ];
  return [
    '$ProgressPreference = \'SilentlyContinue\'',
    `$mvmAction = New-ScheduledTaskAction -Execute 'powershell.exe' -Argument ${powerShellSingleQuoted(`-NoProfile -NonInteractive -ExecutionPolicy Bypass -WindowStyle Hidden -File "${scriptPath}"`,)}`,
    '$mvmPrincipal = New-ScheduledTaskPrincipal -UserId $env:USERNAME -LogonType Interactive -RunLevel Limited',
    'try {',
    `  Register-ScheduledTask -TaskName ${name} -Action $mvmAction -Principal $mvmPrincipal -Force | Out-Null`,
    `  Start-ScheduledTask -TaskName ${name}`,
    ...waitLines,
    '} finally {',
    `  Unregister-ScheduledTask -TaskName ${name} -Confirm:$false -ErrorAction SilentlyContinue | Out-Null`,
    '}',
    `if (Test-Path -LiteralPath ${status}) { Write-Output 'TASK_DONE' } else { Write-Output 'TASK_TIMEOUT' }`,
  ]
    .join('\n',);
}

/**
 PowerShell that ends one task's own process and its children when the
 process is the one its identity file names.

 @param identityPath - file the task wrote its process number and start time into

 @returns PowerShell statements
 */
function stopTaskScript(identityPath: string,): string {
  /**
   Quoted identity file path.
   */
  const file = powerShellSingleQuoted(identityPath,);
  return [
    SANDBOX_STOP_TASK_MARKER,
    `$mvmTaskFile = ${file}`,
    `if (Test-Path -LiteralPath ${file}) {`,
    `  $mvmTask = Get-Content -LiteralPath ${file} -Raw | ConvertFrom-Json`,
    '  $mvmTaskProcess = Get-Process -Id $mvmTask.pid -ErrorAction SilentlyContinue',
    "  if ($null -ne $mvmTaskProcess -and $mvmTaskProcess.StartTime.ToUniversalTime().ToString('o') -eq $mvmTask.startTime) { & taskkill.exe /PID $mvmTask.pid /T /F 2>$null | Out-Null }",
    '}',
  ].join('\n',);
}

/**
 Stops one task and its children when its process still matches its identity.

 @param alias - SSH alias of the host

 @param identityPath - file the task wrote its process number and start time into
 */
async function stopTask({
  alias,
  identityPath,
}: {
  readonly alias: string;
  readonly identityPath: string;
},): Promise<void> {
  await Promise.allSettled([
    runHostPowerShell({
      alias,
      deadlineMs: TASK_CALL_EXTRA_MS,
      script: stopTaskScript(identityPath,),
    },),
  ],);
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
   Milliseconds this wait may last, or undefined for an exec command.
   */
  const boundedWait = operation.kind === 'exec' ? undefined : waitMilliseconds;
  /**
   Name of the machine the attempt folder belongs to.
   */
  const machine = folder.slice(
    Math.max(
      folder.lastIndexOf('/',),
      folder.lastIndexOf('\\',),
    ) + 1,
  );
  /**
   File the task writes its own process number and start time into.
   */
  const identityPath = operation.kind === 'start'
    ? makerFilePath(folder,)
    : hostPathJoin({
      child: `task-${callId}.json`,
      folder,
    },);
  /**
   Files this call writes inside the folder.
   */
  const paths: TaskOutputPaths = {
    identityPath,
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
   Files this call removes when its scope ends, keeping maker.json for a start
   so the cut-off clean-up can still find the maker.
   */
  const removedPaths = [
    paths.statusPath,
    paths.stderrPath,
    paths.stdoutPath,
    ...(operation.kind === 'start' ? [] : [paths.identityPath,]),
    scriptPath,
  ];
  /**
   Removes this call's stream and status files when this scope ends, whether
   the task answered or failed.
   */
  await using outputCleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      await Promise.allSettled(removedPaths.map(async function removeOutput(path,) {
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
  const registered = await (async function registerAndWait(): Promise<Awaited<ReturnType<typeof runHostPowerShell>>> {
    try {
      /**
       What the host registration and wait answered.
       */
      const answer = await runHostPowerShell({
        alias,
        ...(boundedWait === undefined ? {} : { deadlineMs: boundedWait + TASK_CALL_EXTRA_MS, }),
        script: [
          `${SANDBOX_REQUEST_MARKER}${payload}`,
          registerAndWaitScript({
            identityPath,
            scriptPath,
            statusPath: paths.statusPath,
            taskName,
            ...(boundedWait === undefined ? {} : { waitMilliseconds: boundedWait, }),
          },),
        ]
          .join('\n',),
      },);
      if (answer.status !== 0) {
        throw new Error(`running the ${operation.kind} task on host ${alias} failed with status ${String(answer.status,)}: ${answer.stderr
          .trim()}`,);
      }
      return answer;
    }
    catch (error: unknown) {
      if (operation.kind !== 'start') {
        await stopTask({
          alias,
          identityPath,
        },);
      }
      throw error;
    }
  })();
  /**
   Whether the host wait ended before the task wrote its status.
   */
  const timedOut = registered.stdout
    .includes('TASK_TIMEOUT',);
  /**
   Status file content.
   */
  const statusText = timedOut ? '' : (await readHostText({
    alias,
    os: 'windows',
    path: paths.statusPath,
  },)).trim();
  if (timedOut || (statusText === '')) {
    await stopTask({
      alias,
      identityPath,
    },);
    throw new Error(`the wait for the ${operation.kind} task of Windows Sandbox ${machine} on host ${alias} ended without an exit status (timed out, or the sandbox is gone)`,);
  }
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
    status: Number(statusText,),
    stderr: stderrBytes.toString('utf8',),
    stderrBytes,
    stdout: stdoutBytes.toString('utf8',),
    stdoutBytes,
    timedOut: false,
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

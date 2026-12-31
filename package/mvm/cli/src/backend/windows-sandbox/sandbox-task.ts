/**
 Running one sandbox task in the signed-in session of the Windows host and
 reading its streams and exit status back.

 The task is temporary: it is registered under an `mvm-sbx-` name, started,
 waited for, and unregistered in the same host call. Its script and output
 files stand inside the attempt folder, which the machine's lifetime owns.

 @module
 */

import {
  removeHostFile,
} from '../hosts/host-files.ts';
import { runHostPowerShell, } from './host-binary.ts';
import {
  hostPathJoin,
  makerFilePath,
  powerShellSingleQuoted,
  SANDBOX_REQUEST_MARKER,
  sandboxTaskName,
} from './power-shell.ts';
import {
  sandboxTaskScript,
  type SandboxOperation,
  type TaskOutputPaths,
} from './sandbox-operation.ts';
import {
  stopTask,
  TASK_CALL_EXTRA_MS,
} from './sandbox-task-stopping.ts';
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
 Milliseconds between two looks for the process of a task without a time limit.

 Each look asks Windows for the scheduled task and the process, so the looks stay
 rare beside the status file, which the wait asks for ten times a second.
 */
const TASK_LOOK_INTERVAL_MS = 1_000;

/**
 Prefix of the host answer line carrying a finished task's exit status.
 */
const TASK_STATUS_PREFIX = 'MVM_SBX_STATUS ';

/**
 Prefix of the host answer line carrying a finished task's standard output as base64.
 */
const TASK_STDOUT_PREFIX = 'MVM_SBX_STDOUT ';

/**
 Prefix of the host answer line carrying a finished task's standard error as base64.
 */
const TASK_STDERR_PREFIX = 'MVM_SBX_STDERR ';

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
};

//endregion Task result

//region Host script

/**
 PowerShell the SSH connection runs to register, start, wait for and unregister
 one task.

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
  ]
    .join('\n',);
}

/**
 PowerShell that prints one finished task's exit status and both streams as
 base64 answer lines and then removes its files, or prints `TASK_TIMEOUT` when
 no status appeared.

 @param keepsIdentity - whether the identity file stays, as it does for a start

 @param paths - files the task wrote

 @param scriptPath - task script the host wrote

 @returns PowerShell statements
 */
function taskAnswerScript({
  keepsIdentity,
  paths,
  scriptPath,
}: {
  readonly keepsIdentity: boolean;
  readonly paths: TaskOutputPaths;
  readonly scriptPath: string;
},): string {
  /**
   Quoted status file path.
   */
  const status = powerShellSingleQuoted(paths.statusPath,);
  /**
   Quoted standard output file path.
   */
  const stdout = powerShellSingleQuoted(paths.stdoutPath,);
  /**
   Quoted standard error file path.
   */
  const stderr = powerShellSingleQuoted(paths.stderrPath,);
  /**
   Quoted paths this script removes after printing the answer.
   */
  const removed = [
    paths.statusPath,
    paths.stderrPath,
    paths.stdoutPath,
    ...(keepsIdentity ? [] : [paths.identityPath,]),
    scriptPath,
  ].map(function quoted(path,) {
    return powerShellSingleQuoted(path,);
  },);
  return [
    `$mvmStatus = ''`,
    `if (Test-Path -LiteralPath ${status}) { $mvmStatus = ([System.IO.File]::ReadAllText(${status})).Trim() }`,
    `if ($mvmStatus -eq '') {`,
    `  [Console]::Out.WriteLine('TASK_TIMEOUT')`,
    `} else {`,
    `  $mvmOut = ''`,
    `  if (Test-Path -LiteralPath ${stdout}) { $mvmOut = [Convert]::ToBase64String([System.IO.File]::ReadAllBytes(${stdout})) }`,
    `  $mvmErr = ''`,
    `  if (Test-Path -LiteralPath ${stderr}) { $mvmErr = [Convert]::ToBase64String([System.IO.File]::ReadAllBytes(${stderr})) }`,
    `  [Console]::Out.WriteLine('${TASK_STATUS_PREFIX}' + $mvmStatus)`,
    `  [Console]::Out.WriteLine('${TASK_STDOUT_PREFIX}' + $mvmOut)`,
    `  [Console]::Out.WriteLine('${TASK_STDERR_PREFIX}' + $mvmErr)`,
    `  foreach ($mvmFile in @(${removed.join(', ',)})) {`,
    `    if (Test-Path -LiteralPath $mvmFile) { Remove-Item -LiteralPath $mvmFile -Force -ErrorAction SilentlyContinue }`,
    `  }`,
    `}`,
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

 @returns status and both streams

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
  /**
   Task script text, sent with the registration and wait so one host call does all of it.
   */
  const taskScript = sandboxTaskScript({
    operation,
    paths,
    winapp,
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
   Whether this call keeps its files because ending its programs failed, or
   because the host call already removed them.
   */
  const cleanupState = { hostRemovedFiles: false, keepTaskFiles: false, };
  /**
   Removes this call's stream and status files when this scope ends, whether
   the task answered or failed.
   */
  await using outputCleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      if (cleanupState.keepTaskFiles || cleanupState.hostRemovedFiles)
        return;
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
          `New-Item -ItemType Directory -Force -Path ${powerShellSingleQuoted(folder,)} | Out-Null`,
          `[System.IO.File]::WriteAllBytes(${powerShellSingleQuoted(scriptPath,)}, [Convert]::FromBase64String(${powerShellSingleQuoted(Buffer.from(taskScript, 'utf8',).toString('base64',),)}))`,
          registerAndWaitScript({
            identityPath,
            scriptPath,
            statusPath: paths.statusPath,
            taskName,
            ...(boundedWait === undefined ? {} : { waitMilliseconds: boundedWait, }),
          },),
          taskAnswerScript({
            keepsIdentity: operation.kind === 'start',
            paths,
            scriptPath,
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
        /**
         Whether stopping the failed task ended its programs.
         */
        const stopped = await stopTask({
          alias,
          identityPath,
        },);
        if (!stopped)
          cleanupState.keepTaskFiles = true;
      }
      throw error;
    }
  })();
  /**
   Answer lines the host printed, without carriage returns.
   */
  const answerLines = registered.stdout
    .split('\n',)
    .map(function withoutCarriageReturn(line,) {
      return line.endsWith('\r',) ? line.slice(0, -1,) : line;
    },);
  /**
   Status line the host printed, undefined when the wait ended without a status.
   */
  const statusLine = answerLines.find(function starts(entry,) {
    return entry.startsWith(TASK_STATUS_PREFIX,);
  },);
  if (statusLine === undefined) {
    /**
     Whether stopping the task ended its programs.
     */
    const stopped = await stopTask({
      alias,
      identityPath,
    },);
    if (!stopped)
      cleanupState.keepTaskFiles = true;
    throw new Error(`the wait for the ${operation.kind} task of Windows Sandbox ${machine} on host ${alias} ended without an exit status (timed out, or the sandbox is gone)`,);
  }
  /**
   Value of the answer line carrying one prefix.

   @param prefix - line prefix

   @returns the text after the prefix
   */
  function answerValue(prefix: string,): string {
    /**
     Line carrying the prefix.
     */
    const line = answerLines.find(function starts(entry,) {
      return entry.startsWith(prefix,);
    },);
    if (line === undefined)
      throw new Error(`the host answered no ${prefix.trim()} line for the ${operation.kind} task of Windows Sandbox ${machine} on host ${alias}`,);
    return line.slice(prefix.length,);
  }
  cleanupState.hostRemovedFiles = true;
  /**
   Standard error bytes the task wrote.
   */
  const stderrBytes = Buffer.from(
    answerValue(TASK_STDERR_PREFIX,),
    'base64',
  );
  /**
   Standard output bytes the task wrote.
   */
  const stdoutBytes = Buffer.from(
    answerValue(TASK_STDOUT_PREFIX,),
    'base64',
  );
  return {
    status: Number(statusLine.slice(TASK_STATUS_PREFIX.length,),),
    stderr: stderrBytes.toString('utf8',),
    stderrBytes,
    stdout: stdoutBytes.toString('utf8',),
    stdoutBytes,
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

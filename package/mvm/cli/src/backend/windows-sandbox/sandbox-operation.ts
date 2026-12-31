/**
 The operations one Windows Sandbox task runs in the signed-in session and the
 PowerShell script it runs: list, start, make the work area, exec, push, pull
 and stop.

 @module
 */

import {
  hostPathJoin,
  MAKER_FILE,
  powerShellSingleQuoted,
  SANDBOX_ID_FILE,
  SANDBOX_WORK_AREA,
} from './power-shell.ts';

//region Types

/**
 One operation asked of the sandbox task in the signed-in session.
 */
export type SandboxOperation =
  | { readonly kind: 'list'; }
    | {
      readonly kind: 'start';
      readonly folder: string;
      readonly sandboxId: string
    }
    | {
      readonly kind: 'make-work-area';
      readonly sandboxId: string
    }
    | {
      readonly kind: 'exec';
      readonly command: readonly string[];
      readonly sandboxId: string
    }
    | {
      readonly kind: 'push';
      readonly guestPath: string;
      readonly hostPath: string;
      readonly sandboxId: string
    }
    | {
      readonly kind: 'pull';
      readonly guestPath: string;
      readonly hostPath: string;
      readonly sandboxId: string
    }
    | {
      readonly kind: 'stop';
      readonly sandboxId: string
    };

/**
 Paths the task writes its streams and exit status into.
 */
export type TaskOutputPaths = {
  readonly stderrPath: string;
  readonly statusPath: string;
  readonly stdoutPath: string;
};

//endregion Types

//region Command lines

/**
 Text PowerShell passes as one program's argument list, quoting a word that
 holds whitespace or a quote.

 @param words - program arguments

 @returns one argument string

 @example
 ```ts
 argumentString(['a', 'b c']); // 'a "b c"'
 ```
 */
export function argumentString(words: readonly string[],): string {
  return words
    .map(function quote(word,) {
      if ((!word.includes(' ',)) && (!word.includes('"',))
        && (!word.includes('\t',)))
        return word;
      return `"${word.replaceAll(
        '"',
        String.raw`\"`,
      )}"`;
    },)
    .join(' ',);
}

/**
 The `cmd.exe` program token for `wsb`, which lives under the signed-in account's
 local app data and is found there by the task, not from the SSH PATH.

 @returns the cmd.exe token
 */
function wsbProgramToken(): string {
  return String.raw`"%LOCALAPPDATA%\Microsoft\WindowsApps\wsb.exe"`;
}

/**
 The `cmd.exe` program token for `winapp` at the path mvm keeps it at.

 @param winapp - winapp executable path on the host

 @returns the quoted cmd.exe token
 */
function winappProgramToken(winapp: string,): string {
  return `"${winapp}"`;
}

//endregion Command lines

//region Running one program minimized

/**
 PowerShell that runs one program through `cmd.exe` with both streams written to
 files and its exit status written to the status file, while minimizing every
 Windows Sandbox window that appears.

 @param programToken - program token for the inner cmd.exe command line

 @param programArguments - arguments of that program

 @param paths - files the streams and status go to

 @returns PowerShell statements

 @example
 ```ts
 runMinimizedScript({
   paths: { statusPath: 's', stderrPath: 'e', stdoutPath: 'o' },
   programArguments: ['list', '--raw'],
   programToken: '"%LOCALAPPDATA%\\Microsoft\\WindowsApps\\wsb.exe"',
 });
 ```
 */
function runMinimizedScript({
  paths,
  programArguments,
  programToken,
}: {
  readonly paths: TaskOutputPaths;
  readonly programArguments: readonly string[];
  readonly programToken: string;
},): string {
  /**
   Inner command line, with both streams redirected to files.
   */
  const inner = `${programToken} ${argumentString(programArguments,)} > "${paths.stdoutPath}" 2> "${paths.stderrPath}"`;
  return [
    'Add-Type -TypeDefinition \'using System; using System.Runtime.InteropServices; public class MvmSandboxWindow { [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int nCmdShow); }\' -ErrorAction SilentlyContinue',
    `$mvmProcess = Start-Process -FilePath 'cmd.exe' -ArgumentList ${powerShellSingleQuoted(`/d /s /c "${inner}"`,)} -PassThru -WindowStyle Hidden`,
    '$null = $mvmProcess.Handle',
    'while (-not $mvmProcess.HasExited) {',
    "  Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowTitle -like 'Windows Sandbox*' -and $_.MainWindowHandle -ne 0 } | ForEach-Object { [MvmSandboxWindow]::ShowWindow($_.MainWindowHandle, 6) | Out-Null }",
    '  Start-Sleep -Milliseconds 50',
    '}',
    '$mvmProcess.WaitForExit()',
    'if ($null -eq $mvmProcess.ExitCode) { throw \'Windows gave no exit code for the sandbox program\' }',
    `[System.IO.File]::WriteAllText(${powerShellSingleQuoted(paths.statusPath,)}, [string]$mvmProcess.ExitCode)`,
  ]
    .join('\n',);
}

//endregion Running one program minimized

//region Building the task script

/**
 PowerShell one sandbox operation runs in the signed-in session. A start writes
 the maker's process identity and the chosen sandbox identity into the attempt
 folder before starting the sandbox; every other operation runs `winapp` with
 `--expect-sandbox` naming that identity or stops it with `wsb`.

 @param operation - operation the task runs

 @param paths - files the streams and status go to

 @param winapp - winapp executable path on the host

 @returns the task script text

 @example
 ```ts
 sandboxTaskScript({
   operation: { kind: 'list' },
   paths: { statusPath: 's', stderrPath: 'e', stdoutPath: 'o' },
   winapp: String.raw`C:\ProgramData\mvm\winapp\winapp.exe`,
 });
 ```
 */
export function sandboxTaskScript({
  operation,
  paths,
  winapp,
}: {
  readonly operation: SandboxOperation;
  readonly paths: TaskOutputPaths;
  readonly winapp: string;
},): string {
  /**
   PowerShell statements for this operation.
   */
  const body = (function bodyOf(): string[] {
    if (operation.kind === 'start') {
      return [
        `New-Item -ItemType Directory -Force -Path ${powerShellSingleQuoted(operation.folder,)} | Out-Null`,
        `$mvmMaker = [ordered]@{ pid = $PID; startTime = (Get-Process -Id $PID).StartTime.ToUniversalTime().ToString('o') }`,
        `[System.IO.File]::WriteAllText(${powerShellSingleQuoted(hostPathJoin({
          child: MAKER_FILE,
          folder: operation.folder,
        },),)}, ($mvmMaker | ConvertTo-Json -Compress))`,
        `[System.IO.File]::WriteAllText(${powerShellSingleQuoted(hostPathJoin({
          child: SANDBOX_ID_FILE,
          folder: operation.folder,
        },),)}, ${powerShellSingleQuoted(operation.sandboxId,)})`,
        runMinimizedScript({
          paths,
          programArguments: [
            'start',
            '--id',
            operation.sandboxId,
            '--raw',
          ],
          programToken: wsbProgramToken(),
        },),
      ];
    }
    if (operation.kind === 'stop') {
      return [
        runMinimizedScript({
          paths,
          programArguments: [
            'stop',
            '--id',
            operation.sandboxId,
            '--raw',
          ],
          programToken: wsbProgramToken(),
        },),
      ];
    }
    if (operation.kind === 'list') {
      return [
        runMinimizedScript({
          paths,
          programArguments: [
            'list',
            '--raw',
          ],
          programToken: wsbProgramToken(),
        },),
      ];
    }
    /**
     Target options every winapp call carries, naming the sandbox identity.
     */
    const expect = [
      '--expect-sandbox',
      operation.sandboxId,
    ];
    if (operation.kind === 'make-work-area') {
      return [
        runMinimizedScript({
          paths,
          programArguments: [
            'target',
            ...expect,
            'exec',
            'sandbox',
            '--',
            'cmd.exe',
            '/c',
            'if',
            'not',
            'exist',
            SANDBOX_WORK_AREA,
            'mkdir',
            SANDBOX_WORK_AREA,
          ],
          programToken: winappProgramToken(winapp,),
        },),
      ];
    }
    if (operation.kind === 'exec') {
      /**
       Command words after the `--` separator.
       */
      const command = operation.command
        .length
        === 1
        ? [
          'cmd.exe',
          '/c',
          operation.command[0] ?? '',
        ]
        : [...operation.command,];
      return [
        runMinimizedScript({
          paths,
          programArguments: [
            'target',
            ...expect,
            'exec',
            'sandbox',
            '--cwd',
            SANDBOX_WORK_AREA,
            '--',
            ...command,
          ],
          programToken: winappProgramToken(winapp,),
        },),
      ];
    }
    if (operation.kind === 'push') {
      return [
        runMinimizedScript({
          paths,
          programArguments: [
            'target',
            ...expect,
            'push',
            'sandbox',
            operation.hostPath,
            operation.guestPath,
          ],
          programToken: winappProgramToken(winapp,),
        },),
      ];
    }
    return [
      runMinimizedScript({
        paths,
        programArguments: [
          'target',
          ...expect,
          'pull',
          'sandbox',
          operation.guestPath,
          operation.hostPath,
        ],
        programToken: winappProgramToken(winapp,),
      },),
    ];
  })();
  return [
    "$ProgressPreference = 'SilentlyContinue'",
    ...body,
  ]
    .join('\n',);
}

//endregion Building the task script

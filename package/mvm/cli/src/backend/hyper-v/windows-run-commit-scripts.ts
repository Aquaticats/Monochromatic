/**
 PowerShell setup and command scripts for one `run-commit` call on a Windows
 machine under Hyper-V: checkout of the pushed commit with its steps timed on
 standard error, and the caller's command line in that checkout with the Git
 environment and the checkout as working folder.

 @module
 */

import { powerShellSingleQuoted, } from './maker-identity.ts';
import { windowsMachineCommandBody, } from './windows-machine-scripts.ts';
import type { CommitSource, } from '../run-commit/commit-source.ts';

//region Constants

/**
 Folder inside a Windows machine a `run-commit` checkout lives in.
 */
export const WINDOWS_RUN_COMMIT_REPOSITORY_DIR: string = String.raw`C:\mvm-run-commit\repository`;

/**
 Empty global Git configuration file one run gives its checkout and command.
 */
export const WINDOWS_RUN_COMMIT_GIT_CONFIG_PATH: string = String.raw`C:\mvm-run-commit\gitconfig`;

/**
 Guest path the setup script is pushed to and runs from.
 */
export const WINDOWS_RUN_COMMIT_SETUP_PATH: string = String.raw`C:\s.ps1`;

/**
 Guest path the command script is pushed to and runs from.
 */
export const WINDOWS_RUN_COMMIT_COMMAND_PATH: string = String.raw`C:\c.ps1`;

//endregion Constants

//region Bytes

/**
 UTF-8 byte order mark Windows PowerShell 5.1 needs to read a script as UTF-8
 rather than the machine's ANSI code page.
 */
const WINDOWS_POWERSHELL_UTF8_BOM: readonly number[] = [
  0xef,
  0xbb,
  0xbf,
];

/**
 Bytes of one pushed PowerShell script, with the UTF-8 byte order mark Windows
 PowerShell 5.1 reads non-ASCII text by.

 @param script - PowerShell script text

 @returns its UTF-8 bytes preceded by the byte order mark

 @example
 ```ts
 windowsRunCommitScriptBytes('Write-Output "é"')[0]; // 0xef
 ```
 */
export function windowsRunCommitScriptBytes(script: string,): Buffer {
  return Buffer.concat([
    Buffer.from(WINDOWS_POWERSHELL_UTF8_BOM,),
    Buffer.from(
      script,
      'utf8',
    ),
  ],);
}

//endregion Bytes

//region Setup script

/**
 PowerShell setup script that checks out one pushed commit into the Windows
 checkout folder, printing one timed line per step on standard error, and exits
 125 when a step fails.

 @param source - commit hash and anonymous remote URL to fetch

 @returns PowerShell script text

 @example
 ```ts
 const script = windowsRunCommitSetupScript({ source: { commit: 'a'.repeat(40), remoteUrl: 'https://example.invalid/repo.git' } });
 ```
 */
export function windowsRunCommitSetupScript({
  source,
}: {
  readonly source: CommitSource;
},): string {
  /**
   Quoted checkout folder.
   */
  const directory = powerShellSingleQuoted(WINDOWS_RUN_COMMIT_REPOSITORY_DIR,);
  /**
   Quoted empty global Git configuration path.
   */
  const gitConfig = powerShellSingleQuoted(WINDOWS_RUN_COMMIT_GIT_CONFIG_PATH,);
  /**
   Quoted commit hash.
   */
  const commit = powerShellSingleQuoted(source.commit,);
  /**
   Quoted anonymous remote URL.
   */
  const url = powerShellSingleQuoted(source.remoteUrl,);
  return [
    '# mvm-windows-run-commit-setup',
    "$ErrorActionPreference='Stop'",
    `$d = ${directory}`,
    `$c = ${gitConfig}`,
    `$h = ${commit}`,
    `$u = ${url}`,
    'function Invoke-MvmNative {',
    ' param([string]$Name, [string]$FilePath, [string[]]$Arguments)',
    " $ErrorActionPreference = 'Continue'",
    ' $global:LASTEXITCODE = 0',
    ' & $FilePath @Arguments 2>&1 | % { [Console]::Error.WriteLine([string]$_) }',
    ' $x = $LASTEXITCODE',
    " $ErrorActionPreference = 'Stop'",
    ' if ($x -ne 0) { throw "mvm run-commit: step $Name failed with exit code $x" }',
    '}',
    'function Git {',
    ' param([string]$n, [string[]]$a)',
    ' $w = [Diagnostics.Stopwatch]::StartNew()',
    " Invoke-MvmNative -Name $n -FilePath 'git.exe' -Arguments ($ga + $a)",
    ' [Console]::Error.WriteLine(("mvm run-commit: step $n {0:N2}s" -f $w.Elapsed.TotalSeconds))',
    '}',
    'try {',
    ' $p = Split-Path -Parent $d',
    ' if (!(Test-Path $p)) { New-Item -ItemType Directory -Force $p | Out-Null }',
    ' if (Test-Path $d) { Remove-Item -LiteralPath $d -Recurse -Force }',
    ' New-Item -ItemType Directory -Force $d | Out-Null',
    " [IO.File]::WriteAllText($c, '')",
    " $env:GIT_ASKPASS = ''",
    ' $env:GIT_CONFIG_GLOBAL = $c',
    " $env:GIT_CONFIG_NOSYSTEM = '1'",
    " $env:GIT_TERMINAL_PROMPT = '0'",
    " $env:GIT_LFS_SKIP_SMUDGE = '1'",
    " $ga = @('-c', 'core.longpaths=true', '-c', 'core.symlinks=true', '-c', 'core.autocrlf=false', '-C', $d)",
    " Git 'init' @('init', '--quiet')",
    " Git 'remote' @('remote', 'add', 'origin', $u)",
    " Git 'fetch' @('fetch', '--quiet', '--depth=1', 'origin', $h)",
    " Git 'checkout' @('checkout', '--quiet', '--force', '--detach', $h)",
    " Git 'reset' @('reset', '--hard', '--quiet', $h)",
    " Git 'clean' @('clean', '--force', '-d', '--quiet')",
    ' $w = [Diagnostics.Stopwatch]::StartNew()',
    " $ErrorActionPreference = 'Continue'",
    ' $o = (& git.exe @ga rev-parse HEAD 2>$null | Out-String).Trim()',
    ' $x = $LASTEXITCODE',
    " $ErrorActionPreference = 'Stop'",
    ' if ($x -ne 0 -or $o -ne $h) { throw "mvm run-commit: HEAD is $o, not $h" }',
    ' [Console]::Error.WriteLine(("mvm run-commit: step verify {0:N2}s" -f $w.Elapsed.TotalSeconds))',
    '} catch {',
    ' [Console]::Error.WriteLine("mvm run-commit: setup failed: " + $_.Exception.Message)',
    ' exit 125',
    '}',
    'exit 0',
    '',
  ]
    .join('\n',);
}

//endregion Setup script

//region Command script

/**
 PowerShell command script that sets the Git environment, enters the checkout
 folder and runs the caller's command: one word as the whole PowerShell line,
 several words as a program with its literal arguments.

 @param words - command line words after `--`

 @returns PowerShell script text

 @example
 ```ts
 const script = windowsRunCommitCommand({ words: ['node', '--version'] });
 ```
 */
export function windowsRunCommitCommand({
  words,
}: {
  readonly words: readonly string[];
},): string {
  /**
   Quoted checkout folder.
   */
  const directory = powerShellSingleQuoted(WINDOWS_RUN_COMMIT_REPOSITORY_DIR,);
  /**
   Quoted empty global Git configuration path.
   */
  const gitConfig = powerShellSingleQuoted(WINDOWS_RUN_COMMIT_GIT_CONFIG_PATH,);
  return [
    '# mvm-windows-run-commit-command',
    `Set-Location -LiteralPath ${directory}`,
    `[Environment]::CurrentDirectory = ${directory}`,
    '$env:GIT_ASKPASS = \'\'',
    `$env:GIT_CONFIG_GLOBAL = ${gitConfig}`,
    '$env:GIT_CONFIG_NOSYSTEM = \'1\'',
    '$env:GIT_TERMINAL_PROMPT = \'0\'',
    '$env:GIT_LFS_SKIP_SMUDGE = \'1\'',
    windowsMachineCommandBody({ words, },),
  ]
    .join('\n',);
}

//endregion Command script

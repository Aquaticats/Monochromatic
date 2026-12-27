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

//endregion Constants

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
    '$ErrorActionPreference = \'Stop\'',
    '$ProgressPreference = \'SilentlyContinue\'',
    '$OutputEncoding = New-Object System.Text.UTF8Encoding($false)',
    '[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)',
    `$mvmDir = ${directory}`,
    `$mvmGitConfig = ${gitConfig}`,
    `$mvmCommit = ${commit}`,
    `$mvmUrl = ${url}`,
    'function Invoke-MvmNative {',
    '  param([string]$Name, [string]$FilePath, [string[]]$Arguments)',
    '  $mvmOldPreference = $ErrorActionPreference',
    '  $ErrorActionPreference = \'Continue\'',
    '  $global:LASTEXITCODE = 0',
    '  & $FilePath @Arguments 2>&1 | ForEach-Object { [Console]::Error.WriteLine([string]$_) }',
    '  $mvmCode = $LASTEXITCODE',
    '  $ErrorActionPreference = $mvmOldPreference',
    '  if (($null -eq $mvmCode) -or ($mvmCode -ne 0)) { throw ("mvm run-commit: step " + $Name + " failed with exit code " + $mvmCode) }',
    '}',
    'function Invoke-MvmGitStep {',
    '  param([string]$Name, [string[]]$Arguments)',
    '  $mvmWatch = [Diagnostics.Stopwatch]::StartNew()',
    '  Invoke-MvmNative -Name $Name -FilePath \'git.exe\' -Arguments $Arguments',
    '  $mvmSeconds = [math]::Round($mvmWatch.Elapsed.TotalSeconds, 2)',
    '  [Console]::Error.WriteLine(("mvm run-commit: step " + $Name + " {0:N2}s" -f $mvmSeconds))',
    '}',
    'try {',
    '  $mvmParent = Split-Path -Parent $mvmDir',
    '  if (-not (Test-Path -LiteralPath $mvmParent)) { New-Item -ItemType Directory -Force -Path $mvmParent | Out-Null }',
    '  if (Test-Path -LiteralPath $mvmDir) { Invoke-MvmNative -Name \'remove\' -FilePath \'cmd.exe\' -Arguments @(\'/c\', \'rmdir\', \'/s\', \'/q\', $mvmDir) }',
    '  New-Item -ItemType Directory -Force -Path $mvmDir | Out-Null',
    '  [System.IO.File]::WriteAllText($mvmGitConfig, \'\')',
    '  $env:GIT_ASKPASS = \'\'',
    '  $env:GIT_CONFIG_GLOBAL = $mvmGitConfig',
    '  $env:GIT_CONFIG_NOSYSTEM = \'1\'',
    '  $env:GIT_TERMINAL_PROMPT = \'0\'',
    '  $env:GIT_LFS_SKIP_SMUDGE = \'1\'',
    '  Invoke-MvmGitStep -Name \'init\' -Arguments @(\'-c\', \'core.longpaths=true\', \'-c\', \'core.symlinks=true\', \'-c\', \'core.autocrlf=false\', \'-C\', $mvmDir, \'init\', \'--quiet\')',
    '  Invoke-MvmGitStep -Name \'remote\' -Arguments @(\'-c\', \'core.longpaths=true\', \'-c\', \'core.symlinks=true\', \'-c\', \'core.autocrlf=false\', \'-C\', $mvmDir, \'remote\', \'add\', \'origin\', $mvmUrl)',
    '  Invoke-MvmGitStep -Name \'fetch\' -Arguments @(\'-c\', \'core.longpaths=true\', \'-c\', \'core.symlinks=true\', \'-c\', \'core.autocrlf=false\', \'-C\', $mvmDir, \'fetch\', \'--quiet\', \'--depth=1\', \'origin\', $mvmCommit)',
    '  Invoke-MvmGitStep -Name \'checkout\' -Arguments @(\'-c\', \'core.longpaths=true\', \'-c\', \'core.symlinks=true\', \'-c\', \'core.autocrlf=false\', \'-C\', $mvmDir, \'checkout\', \'--quiet\', \'--force\', \'--detach\', $mvmCommit)',
    '  Invoke-MvmGitStep -Name \'reset\' -Arguments @(\'-c\', \'core.longpaths=true\', \'-c\', \'core.symlinks=true\', \'-c\', \'core.autocrlf=false\', \'-C\', $mvmDir, \'reset\', \'--hard\', \'--quiet\', $mvmCommit)',
    '  Invoke-MvmGitStep -Name \'clean\' -Arguments @(\'-c\', \'core.longpaths=true\', \'-c\', \'core.symlinks=true\', \'-c\', \'core.autocrlf=false\', \'-C\', $mvmDir, \'clean\', \'--force\', \'-d\', \'--quiet\')',
    '  $mvmWatch = [Diagnostics.Stopwatch]::StartNew()',
    '  $mvmOldPreference = $ErrorActionPreference',
    '  $ErrorActionPreference = \'Continue\'',
    '  $mvmHead = & git.exe -c core.longpaths=true -c core.symlinks=true -c core.autocrlf=false -C $mvmDir rev-parse HEAD 2>$null',
    '  $mvmHeadCode = $LASTEXITCODE',
    '  $ErrorActionPreference = $mvmOldPreference',
    '  if ($mvmHeadCode -ne 0) { throw "mvm run-commit: step verify failed with exit code $mvmHeadCode" }',
    '  $mvmHeadText = ([string]($mvmHead | Out-String)).Trim()',
    '  if ($mvmHeadText -ne $mvmCommit) { throw ("mvm run-commit: HEAD is " + $mvmHeadText + ", not " + $mvmCommit) }',
    '  $mvmSeconds = [math]::Round($mvmWatch.Elapsed.TotalSeconds, 2)',
    '  [Console]::Error.WriteLine(("mvm run-commit: step verify {0:N2}s" -f $mvmSeconds))',
    '} catch {',
    '  [Console]::Error.WriteLine("mvm run-commit: setup failed: " + $_.Exception.Message)',
    '  exit 125',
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

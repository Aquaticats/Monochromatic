/**
 PowerShell setup and command scripts for one `run-commit` call on a Windows
 machine under Hyper-V: checkout of the pushed commit with its steps timed on
 standard error, and the caller's command line in that checkout with the Git
 environment and the checkout as working folder.

 @module
 */

import {
  WINDOWS_DEV_TOOLS_REPOSITORY_STORE_PATH,
  WINDOWS_DEV_TOOLS_REPOSITORY_URL_PATH,
} from '../../windows-guest-paths.ts';
import { powerShellSingleQuoted, } from './maker-identity.ts';
import { windowsMachineCommandBody, } from './windows-machine-scripts.ts';
import { RUN_COMMIT_FETCH_BOUNDS, } from '../run-commit/commit-fetch-retry.ts';
import type { CommitSource, } from '../run-commit/commit-source.ts';

export {
  WINDOWS_RUN_COMMIT_COMMAND_PATH,
  WINDOWS_RUN_COMMIT_SETUP_PATH,
} from '../../windows-guest-paths.ts';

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
 What that configuration holds, as the inside of a double-quoted PowerShell string: the setup and the command both read it,
 and both leave the machine's own configuration out, where the dev tools allow long names. Without it `git status` of the
 command could not read the files whose whole path is longer than Windows allows by default.
 */
export const WINDOWS_RUN_COMMIT_GIT_CONFIG_TEXT = '[core]`n`tlongpaths = true`n`tsymlinks = true`n`tautocrlf = false`n';

//endregion Constants

//region Bytes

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
    Buffer.from(
      '\uFEFF',
      'utf8',
    ),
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
   Quoted path of the global Git configuration this script writes.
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
  /**
   Quoted bare repository path the base stores objects in.
   */
  const store = powerShellSingleQuoted(WINDOWS_DEV_TOOLS_REPOSITORY_STORE_PATH,);
  /**
   Quoted path of the base file naming the remote address of its stored objects.
   */
  const storeUrl = powerShellSingleQuoted(WINDOWS_DEV_TOOLS_REPOSITORY_URL_PATH,);
  return [
    '# mvm-windows-run-commit-setup',
    "$ErrorActionPreference='Stop'",
    `$d = ${directory}`,
    `$c = ${gitConfig}`,
    `$h = ${commit}`,
    `$u = ${url}`,
    `$store = ${store}`,
    `$storeUrl = ${storeUrl}`,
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
    'function Clear-MvmStore {',
    ' param([string]$Dir)',
    String.raw` foreach ($f in (Join-Path $Dir '.git\objects\info\alternates'), (Join-Path $Dir '.git\shallow'), (Join-Path $Dir '.git\refs\mvm-store')) {`,
    '  if (Test-Path -LiteralPath $f) { Remove-Item -LiteralPath $f -Force -ErrorAction SilentlyContinue }',
    ' }',
    '}',
    'try {',
    ' $p = Split-Path -Parent $d',
    ' if (!(Test-Path $p)) { New-Item -ItemType Directory -Force $p | Out-Null }',
    ' if (Test-Path $d) { Remove-Item -LiteralPath $d -Recurse -Force }',
    ' New-Item -ItemType Directory -Force $d | Out-Null',
    ` [IO.File]::WriteAllText($c, "${WINDOWS_RUN_COMMIT_GIT_CONFIG_TEXT}")`,
    " $env:GIT_ASKPASS = ''",
    ' $env:GIT_CONFIG_GLOBAL = $c',
    " $env:GIT_CONFIG_NOSYSTEM = '1'",
    " $env:GIT_TERMINAL_PROMPT = '0'",
    " $env:GIT_LFS_SKIP_SMUDGE = '1'",
    ` $env:GIT_HTTP_LOW_SPEED_LIMIT = '${String(RUN_COMMIT_FETCH_BOUNDS.localLowSpeedLimitBytesPerSecond,)}'`,
    ` $env:GIT_HTTP_LOW_SPEED_TIME = '${String(RUN_COMMIT_FETCH_BOUNDS.lowSpeedTimeSeconds,)}'`,
    " $ga = @('-C', $d)",
    " Git 'init' @('init', '--quiet')",
    " Git 'remote' @('remote', 'add', 'origin', $u)",
    ' try {',
    "  if ((Test-Path -LiteralPath $storeUrl) -and ((Get-Content -LiteralPath $storeUrl -Raw).Trim() -eq $u)) {",
    "   $old = (Get-Content -LiteralPath (Join-Path $store 'shallow') -TotalCount 1).Trim()",
    String.raw`   $alternates = Join-Path $d '.git\objects\info\alternates'`,
    '   New-Item -ItemType Directory -Force -Path (Split-Path -Parent $alternates) | Out-Null',
    "   [IO.File]::WriteAllText($alternates, (Join-Path $store 'objects') + \"`n\")",
    String.raw`   Copy-Item -LiteralPath (Join-Path $store 'shallow') -Destination (Join-Path $d '.git\shallow') -Force`,
    "   Git 'store' @('update-ref', 'refs/mvm-store', $old)",
    '  }',
    ' } catch {',
    '  Clear-MvmStore $d',
    ' }',
    ` for ($fetchAttempt = 1; $fetchAttempt -le ${String(RUN_COMMIT_FETCH_BOUNDS.attempts,)}; $fetchAttempt++) {`,
    String.raw`  $shallowLock = Join-Path $d '.git\shallow.lock'`,
    "  if (Test-Path -LiteralPath $shallowLock) { Remove-Item -LiteralPath $shallowLock -Force }",
    "  try {",
    `   Git ('fetch attempt ' + $fetchAttempt + ' of ${String(RUN_COMMIT_FETCH_BOUNDS.attempts,)}') @('fetch', '--quiet', '--depth=1', 'origin', $h)`,
    "   break",
    "  } catch {",
    "   $fetchFailure = $_.Exception.Message",
    `   if ($fetchAttempt -lt ${String(RUN_COMMIT_FETCH_BOUNDS.attempts,)}) {`,
    '    Clear-MvmStore $d',
    `    [Console]::Error.WriteLine('mvm run-commit: fetch attempt ' + $fetchAttempt + ' of ${String(RUN_COMMIT_FETCH_BOUNDS.attempts,)} failed: ' + $fetchFailure + '; trying again')`,
    "   } else {",
    `    [Console]::Error.WriteLine('mvm run-commit: fetch attempt ' + $fetchAttempt + ' of ${String(RUN_COMMIT_FETCH_BOUNDS.attempts,)} failed: ' + $fetchFailure + '; giving up')`,
    "    throw",
    "   }",
    "  }",
    " }",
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
   Quoted path of the global Git configuration the setup wrote.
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

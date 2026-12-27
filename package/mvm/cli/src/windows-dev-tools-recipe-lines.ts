/**
 The PowerShell lines that install the repository's dev tools into a Windows
 guest and write the marker naming the digest and every release.

 Every archive download checks the recorded sha256 before it is extracted, the
 machine Path gets each tool folder, Windows and Git get long paths, and the
 script exits early when the marker already names the digest, so a second run
 changes nothing.

 @module
 */

import type { WindowsDevToolsPins, } from './windows-dev-tools-pins.ts';
import {
  doneStepLineOf,
  psQuoted,
  startStepLineOf,
  throwIfFailedLineOf,
  TOOL_FOLDER,
  toolFolderOf,
  verifiedDownloadLinesOf,
  WINDOWS_DEV_TOOLS_DIGEST_PLACEHOLDER,
  zipToolLinesOf,
} from './windows-dev-tools-recipe-helpers.ts';
import { preludeLinesOf, } from './windows-dev-tools-recipe-prelude-lines.ts';

export { WINDOWS_DEV_TOOLS_DIGEST_PLACEHOLDER, } from './windows-dev-tools-recipe-helpers.ts';

//region Script sections

/**
 Lines installing the Microsoft Visual C++ runtime `cargo-nextest` and other
 prebuilt tools need.

 @param pins - recipe pins

 @returns PowerShell lines
 */
function vcRuntimeLinesOf(pins: WindowsDevToolsPins,): readonly string[] {
  return [
    startStepLineOf('vc-redist',),
    `Write-Output ${psQuoted(`mvm dev tools: installing vc-redist ${pins.vcRedist
      .release}`,)}`,
    ...verifiedDownloadLinesOf({
      archiveName: 'vc_redist.x64.exe',
      release: pins.vcRedist,
    },),
    String.raw`$vcInstall = Start-Process -FilePath $archive -ArgumentList '/install', '/quiet', '/norestart' -Wait -PassThru`,
    'if (($vcInstall.ExitCode -ne 0) -and ($vcInstall.ExitCode -ne 3010)) { throw "mvm dev tools: vc_redist exited with status $($vcInstall.ExitCode)" }',
    doneStepLineOf('vc-redist',),
  ];
}

/**
 Lines installing Node, pnpm and `cargo-nextest`.

 @param pins - recipe pins

 @returns PowerShell lines
 */
function nodeToolLinesOf(pins: WindowsDevToolsPins,): readonly string[] {
  return [
    ...zipToolLinesOf({
      executablePath: 'node.exe',
      pathRelative: '',
      release: pins.node,
      stripComponents: 1,
      tool: TOOL_FOLDER.node,
      variable: 'node',
    },),
    ...zipToolLinesOf({
      executablePath: 'pnpm.exe',
      pathRelative: '',
      release: pins.pnpm,
      stripComponents: 0,
      tool: TOOL_FOLDER.pnpm,
      variable: 'pnpm',
    },),
    ...zipToolLinesOf({
      executablePath: 'cargo-nextest.exe',
      pathRelative: '',
      release: pins.nextest,
      stripComponents: 0,
      tool: TOOL_FOLDER.nextest,
      variable: 'nextest',
    },),
  ];
}

/**
 Lines installing PowerShell 7 and WinLibs MinGW-w64.

 @param pins - recipe pins

 @returns PowerShell lines
 */
function powershellAndMinGwLinesOf(pins: WindowsDevToolsPins,): readonly string[] {
  return [
    ...zipToolLinesOf({
      executablePath: 'pwsh.exe',
      pathRelative: '',
      release: pins.powershell,
      stripComponents: 0,
      tool: TOOL_FOLDER.powershell,
      variable: 'powershell',
    },),
    ...zipToolLinesOf({
      executablePath: String.raw`mingw64\bin\gcc.exe`,
      pathRelative: String.raw`mingw64\bin`,
      release: pins.mingw,
      stripComponents: 0,
      tool: TOOL_FOLDER.mingw,
      variable: 'mingw',
    },),
    String.raw`& (Join-Path $mingwDir 'mingw64\bin\ld.exe') --version`,
    throwIfFailedLineOf('mvm dev tools: GNU ld did not run after installing MinGW-w64',),
  ];
}

/**
 Lines installing Git for Windows, its Bash, and Git's long-path setting.

 @param pins - recipe pins

 @returns PowerShell lines
 */
function gitLinesOf(pins: WindowsDevToolsPins,): readonly string[] {
  /**
   Git release word.
   */
  const gitRelease = pins.git
    .release;
  /**
   File name of PortableGit's self-extracting archive.
   */
  const archiveName = new URL(pins.git
    .url,).pathname
    .split('/',)
    .at(-1,)
    ?? 'PortableGit.7z.exe';
  /**
   Folder PortableGit unpacks into.
   */
  const gitDir = toolFolderOf({
    release: gitRelease,
    tool: TOOL_FOLDER.git,
  },);
  return [
    startStepLineOf('git',),
    `Write-Output ${psQuoted(`mvm dev tools: installing git ${gitRelease}`,)}`,
    ...verifiedDownloadLinesOf({
      archiveName,
      release: pins.git,
    },),
    `$gitDir = ${psQuoted(gitDir,)}`,
    'if (Test-Path -LiteralPath $gitDir) { Remove-Item -LiteralPath $gitDir -Recurse -Force }',
    'New-Item -ItemType Directory -Force -Path $gitDir | Out-Null',
    String.raw`$extract = Start-Process -FilePath $archive -ArgumentList ("-o" + $gitDir), '-y' -Wait -PassThru`,
    'if ($extract.ExitCode -ne 0) { throw "mvm dev tools: PortableGit exited with status $($extract.ExitCode)" }',
    String.raw`Use-ToolPath (Join-Path $gitDir 'cmd')`,
    String.raw`Use-ToolPath (Join-Path $gitDir 'bin')`,
    String.raw`Use-ToolPath (Join-Path $gitDir 'usr\bin')`,
    String.raw`Use-ToolPath (Join-Path $gitDir 'mingw64\bin')`,
    String.raw`& (Join-Path $gitDir 'cmd\git.exe') --version`,
    throwIfFailedLineOf('mvm dev tools: git did not run after install',),
    String.raw`& (Join-Path $gitDir 'cmd\git.exe') config --system core.longpaths true`,
    throwIfFailedLineOf('mvm dev tools: could not set Git core.longpaths',),
    String.raw`& (Join-Path $gitDir 'cmd\git.exe') config --system core.symlinks true`,
    throwIfFailedLineOf('mvm dev tools: could not set Git core.symlinks',),
    String.raw`& (Join-Path $gitDir 'cmd\git.exe') config --system core.autocrlf false`,
    throwIfFailedLineOf('mvm dev tools: could not set Git core.autocrlf',),
    String.raw`& (Join-Path $gitDir 'bin\bash.exe') --version`,
    throwIfFailedLineOf('mvm dev tools: Git Bash did not run after install',),
    doneStepLineOf('git',),
  ];
}

/**
 Lines installing rustup, the pinned Rust release with its components, and the
 GNU target.

 @param pins - recipe pins

 @returns PowerShell lines
 */
function rustLinesOf(pins: WindowsDevToolsPins,): readonly string[] {
  /**
   Rust release word.
   */
  const rustRelease = pins.rust
    .release;
  /**
   Toolchain name rustup resolves for a GNU-host Windows guest.
   */
  const toolchain = `${rustRelease}-x86_64-pc-windows-gnu`;
  return [
    startStepLineOf('rust',),
    `Write-Output ${psQuoted(`mvm dev tools: installing rust ${rustRelease}`,)}`,
    ...verifiedDownloadLinesOf({
      archiveName: 'rustup-init.exe',
      release: pins.rustup,
    },),
    '$rustupHome = Join-Path $Root \'rustup\'',
    '$cargoHome = Join-Path $Root \'rustup-cargo\'',
    'New-Item -ItemType Directory -Force -Path $rustupHome, $cargoHome | Out-Null',
    '$env:RUSTUP_HOME = $rustupHome',
    '$env:CARGO_HOME = $cargoHome',
    `& $archive -y --no-modify-path --profile minimal --default-host 'x86_64-pc-windows-gnu' --default-toolchain ${psQuoted(rustRelease,)}`,
    throwIfFailedLineOf('mvm dev tools: rustup-init failed',),
    String.raw`$rustup = Join-Path $cargoHome 'bin\rustup.exe'`,
    `& $rustup component add ${pins.rust
      .components
      .join(' ',)} --toolchain ${psQuoted(toolchain,)}`,
    throwIfFailedLineOf('mvm dev tools: rustup component add failed',),
    `& $rustup target add x86_64-pc-windows-gnu --toolchain ${psQuoted(toolchain,)}`,
    throwIfFailedLineOf('mvm dev tools: rustup target add failed',),
    `& $rustup default ${psQuoted(toolchain,)} | Out-Null`,
    throwIfFailedLineOf('mvm dev tools: rustup default failed',),
    String.raw`Use-ToolPath (Join-Path $cargoHome 'bin')`,
    String.raw`[Environment]::SetEnvironmentVariable('RUSTUP_HOME', $rustupHome, 'Machine')`,
    '& rustc --version',
    throwIfFailedLineOf('mvm dev tools: rustc did not run after install',),
    '& cargo --version',
    throwIfFailedLineOf('mvm dev tools: cargo did not run after install',),
    doneStepLineOf('rust',),
  ];
}

/**
 Lines of one marker entry, indented inside the PowerShell array literal.

 @param key - marker key

 @param value - release word or setting

 @returns one PowerShell line
 */
function markerEntryLineOf({
  key,
  value,
}: {
  readonly key: string;
  readonly value: string;
},): string {
  return `  ${psQuoted(`${key}=${value}`,)}`;
}

/**
 Lines writing the marker naming the digest and every release, then removing the
 download workspace and the pushed script.

 @param pins - recipe pins

 @returns PowerShell lines
 */
function markerLinesOf(pins: WindowsDevToolsPins,): readonly string[] {
  return [
    '$markerLines = @(',
    markerEntryLineOf({
      key: 'digest',
      value: WINDOWS_DEV_TOOLS_DIGEST_PLACEHOLDER,
    },),
    markerEntryLineOf({
      key: 'rust',
      value: pins.rust
        .release,
    },),
    markerEntryLineOf({
      key: 'rust-components',
      value: pins.rust
        .components
        .join(' ',),
    },),
    markerEntryLineOf({
      key: 'rustup',
      value: pins.rustup
        .release,
    },),
    markerEntryLineOf({
      key: 'cargo-nextest',
      value: pins.nextest
        .release,
    },),
    markerEntryLineOf({
      key: 'node',
      value: pins.node
        .release,
    },),
    markerEntryLineOf({
      key: 'pnpm',
      value: pins.pnpm
        .release,
    },),
    markerEntryLineOf({
      key: 'git',
      value: pins.git
        .release,
    },),
    markerEntryLineOf({
      key: 'powershell',
      value: pins.powershell
        .release,
    },),
    markerEntryLineOf({
      key: 'mingw-w64',
      value: pins.mingw
        .release,
    },),
    markerEntryLineOf({
      key: 'vc-redist',
      value: pins.vcRedist
        .release,
    },),
    markerEntryLineOf({
      key: 'msvc',
      value: 'none',
    },),
    ')',
    'Set-Content -LiteralPath $Marker -Value $markerLines -Encoding ASCII',
    'Remove-Item -LiteralPath $Workspace -Recurse -Force',
    'Remove-Item -LiteralPath $PSCommandPath -Force -ErrorAction SilentlyContinue',
    'Write-Output ("mvm dev tools: total {0:n1}s" -f ((Get-Date) - $script:BakeStart).TotalSeconds)',
    'Write-Output "mvm dev tools: installed digest $Digest"',
  ];
}

//endregion Script sections

//region Script

/**
 Builds the Windows dev-tools install script with the digest still a placeholder.

 @param pins - releases, components and archives the script installs

 @returns one PowerShell script that exits nonzero when a step fails

 @example
 ```ts
 const template = windowsDevToolsScriptTemplateOf(pins);
 ```
 */
export function windowsDevToolsScriptTemplateOf(pins: WindowsDevToolsPins,): string {
  return [
    ...preludeLinesOf(),
    ...vcRuntimeLinesOf(pins,),
    ...nodeToolLinesOf(pins,),
    ...powershellAndMinGwLinesOf(pins,),
    ...gitLinesOf(pins,),
    ...rustLinesOf(pins,),
    ...markerLinesOf(pins,),
    '',
  ].join('\n',);
}

//endregion Script

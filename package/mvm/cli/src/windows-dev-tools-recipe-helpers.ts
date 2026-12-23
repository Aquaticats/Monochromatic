/**
 Shared PowerShell quoting, download and zip-extraction lines of the Windows
 dev-tools install script.

 @module
 */

import {
  WINDOWS_DEV_TOOLS_ROOT,
  type WindowsDevToolsRelease,
} from './windows-dev-tools-pins.ts';

//region Constants

/**
 Placeholder the recipe builder replaces with the recipe digest.
 */
export const WINDOWS_DEV_TOOLS_DIGEST_PLACEHOLDER: string = '__MVM_DEV_TOOLS_DIGEST__';

/**
 Folder names under the tools root, one per tool.
 */
export const TOOL_FOLDER = {
  git: 'git',
  mingw: 'mingw64',
  nextest: 'cargo-nextest',
  node: 'node',
  pnpm: 'pnpm',
  powershell: 'pwsh',
} as const;

//endregion Constants

//region Helpers

/**
 One text as a PowerShell single-quoted literal.

 @param word - literal text

 @returns the text between single quotes, with embedded quotes doubled

 @example
 ```ts
 psQuoted("it's"); // "'it''s'"
 ```
 */
export function psQuoted(word: string,): string {
  return `'${word.replaceAll(
    "'",
    "''",
  )}'`;
}

/**
 A PowerShell line that throws when the last native command failed.

 @param message - text of the thrown error

 @returns PowerShell line

 @example
 ```ts
 throwIfFailedLineOf('node did not run');
 ```
 */
export function throwIfFailedLineOf(message: string,): string {
  return `if ($LASTEXITCODE -ne 0) { throw ${psQuoted(message,)} }`;
}

/**
 A PowerShell line that starts timing one install step.

 @param name - step name

 @returns PowerShell line

 @example
 ```ts
 startStepLineOf('node');
 ```
 */
export function startStepLineOf(name: string,): string {
  return `$script:StepStart = Get-Date; Write-Output ${psQuoted(`mvm dev tools: step start ${name}`,)}`;
}

/**
 A PowerShell line that prints how long one install step took.

 @param name - step name

 @returns PowerShell line

 @example
 ```ts
 doneStepLineOf('node');
 ```
 */
export function doneStepLineOf(name: string,): string {
  return `Write-Output (${psQuoted(`mvm dev tools: step done ${name} `,)} + [math]::Round(((Get-Date) - $script:StepStart).TotalSeconds, 1) + 's')`;
}

/**
 The folder a release unpacks into under the tools root.

 @param tool - folder name under the tools root

 @param release - release word

 @returns absolute Windows folder path

 @example
 ```ts
 toolFolderOf({ release: '26.15.1', tool: 'node' }); // 'C:\\mvm-dev-tools\\node\\26.15.1'
 ```
 */
export function toolFolderOf({
  release,
  tool,
}: {
  readonly release: string;
  readonly tool: string;
},): string {
  return `${WINDOWS_DEV_TOOLS_ROOT}\\${tool}\\${release}`;
}

/**
 Lines downloading one archive after checking its recorded digest.

 @param archiveName - file name inside the guest's downloads folder

 @param release - URL and sha256 of the archive

 @returns PowerShell lines

 @example
 ```ts
 verifiedDownloadLinesOf({ archiveName: 'node.zip', release: pins.node });
 ```
 */
export function verifiedDownloadLinesOf({
  archiveName,
  release,
}: {
  readonly archiveName: string;
  readonly release: WindowsDevToolsRelease;
},): readonly string[] {
  return [
    `$archive = Join-Path $Downloads ${psQuoted(archiveName,)}`,
    `Get-VerifiedDownload -Url ${psQuoted(release.url,)} -Destination $archive -Sha256 ${psQuoted(release.sha256,)}`,
  ];
}

/**
 Lines installing one zip tool, calling its executable to prove it runs, and
 adding its executable folder to the machine Path.

 @param executablePath - executable path relative to the tool folder

 @param pathRelative - folder relative to the tool folder added to the machine Path

 @param release - release of the tool

 @param stripComponents - leading archive folders to strip

 @param tool - folder name under the tools root

 @param variable - PowerShell variable word holding the tool folder

 @returns PowerShell lines

 @example
 ```ts
 zipToolLinesOf({ executablePath: 'node.exe', pathRelative: '', release: pins.node, stripComponents: 1, tool: TOOL_FOLDER.node, variable: 'node' });
 ```
 */
export function zipToolLinesOf({
  executablePath,
  pathRelative,
  release,
  stripComponents,
  tool,
  variable,
}: {
  readonly executablePath: string;
  readonly pathRelative: string;
  readonly release: WindowsDevToolsRelease;
  readonly stripComponents: number;
  readonly tool: string;
  readonly variable: string;
},): readonly string[] {
  /**
   File name of the downloaded archive.
   */
  const archiveName = new URL(release.url,).pathname
    .split('/',)
    .at(-1,)
    ?? `${tool}.zip`;
  /**
   PowerShell variable holding the tool's folder.
   */
  const folderVariable = `$${variable}Dir`;
  /**
   PowerShell expression naming the folder added to the machine Path.
   */
  const toolPathExpression = pathRelative === ''
    ? folderVariable
    : `(Join-Path ${folderVariable} ${psQuoted(pathRelative,)})`;
  return [
    startStepLineOf(tool,),
    `Write-Output ${psQuoted(`mvm dev tools: installing ${tool} ${release.release}`,)}`,
    ...verifiedDownloadLinesOf({
      archiveName,
      release,
    },),
    `${folderVariable} = ${psQuoted(toolFolderOf({
      release: release.release,
      tool,
    },),)}`,
    `Expand-ArchiveTo -Archive $archive -Destination ${folderVariable} -StripComponents ${String(stripComponents,)}`,
    `& (Join-Path ${folderVariable} ${psQuoted(executablePath,)}) --version`,
    `if ($LASTEXITCODE -ne 0) { throw ${psQuoted(`mvm dev tools: ${executablePath} did not run after installing ${release.release}`,)} }`,
    `Use-ToolPath ${toolPathExpression}`,
    doneStepLineOf(tool,),
  ];
}

//endregion Helpers

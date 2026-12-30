/**
 Shared PowerShell quoting, download and zip-extraction lines of the Windows
 dev-tools install script.

 @module
 */

import {
  WINDOWS_DEV_TOOLS_ROOT,
  type WindowsDevToolsChecksumFileRelease,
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
 Lines downloading one archive and checking it against a digest taken from a
 published answer.

 @param archiveName - file name of the archive inside the guest's downloads folder

 @param checksumFileName - file name the published answer is saved under

 @param digestLine - PowerShell line assigning `$publishedSha256` from the answer

 @param release - URL, answer URL and version of the release

 @returns PowerShell lines
 */
function publishedDownloadLinesOf({
  archiveName,
  checksumFileName,
  digestLine,
  release,
}: {
  readonly archiveName: string;
  readonly checksumFileName: string;
  readonly digestLine: string;
  readonly release: WindowsDevToolsChecksumFileRelease;
},): readonly string[] {
  return [
    `$checksumFile = Join-Path $Downloads ${psQuoted(checksumFileName,)}`,
    `Invoke-MvmNative -Name 'download' -FilePath 'curl.exe' -Arguments @('--fail', '--silent', '--show-error', '--location', '--retry', '5', '--retry-all-errors', '--output', $checksumFile, ${psQuoted(release.checksumUrl,)})`,
    digestLine,
    `$archive = Join-Path $Downloads ${psQuoted(archiveName,)}`,
    `Get-VerifiedDownload -Url ${psQuoted(release.url,)} -Destination $archive -Sha256 $publishedSha256`,
  ];
}

/**
 Lines downloading one archive and checking it against the digest recorded for
 its archive name in the checksum file the release publishes beside it.

 @param archiveName - file name of the archive inside the guest's downloads folder

 @param checksumFileName - file name of the release's checksum file

 @param release - URL, checksum URL and version of the release

 @returns PowerShell lines

 @example
 ```ts
 publishedChecksumDownloadLinesOf({ archiveName: 'cargo-nextest.zip', checksumFileName: 'cargo-nextest.sha256', release: pins.nextest });
 ```
 */
export function publishedChecksumDownloadLinesOf({
  archiveName,
  checksumFileName,
  release,
}: {
  readonly archiveName: string;
  readonly checksumFileName: string;
  readonly release: WindowsDevToolsChecksumFileRelease;
},): readonly string[] {
  return publishedDownloadLinesOf({
    archiveName,
    checksumFileName,
    digestLine: `$publishedSha256 = Get-PublishedDigest -Text (Get-Content -LiteralPath $checksumFile -Raw) -Archive ${psQuoted(archiveName,)}`,
    release,
  },);
}

/**
 Lines downloading one archive and checking it against the SHA-256 digest of the
 asset named after it in GitHub's release answer.

 @param archiveName - file name of the archive inside the guest's downloads folder

 @param checksumFileName - file name the GitHub release answer is saved under

 @param release - URL, answer URL and version of the release

 @param tool - tool name the refusal names

 @returns PowerShell lines

 @example
 ```ts
 publishedGitHubAssetDigestDownloadLinesOf({ archiveName: 'pnpm-win32-x64.zip', checksumFileName: 'v12.31.0', release: pins.pnpm, tool: TOOL_FOLDER.pnpm });
 ```
 */
export function publishedGitHubAssetDigestDownloadLinesOf({
  archiveName,
  checksumFileName,
  release,
  tool,
}: {
  readonly archiveName: string;
  readonly checksumFileName: string;
  readonly release: WindowsDevToolsChecksumFileRelease;
  readonly tool: string;
},): readonly string[] {
  return publishedDownloadLinesOf({
    archiveName,
    checksumFileName,
    digestLine: `$publishedSha256 = Get-GitHubAssetDigest -Text (Get-Content -LiteralPath $checksumFile -Raw) -Archive ${psQuoted(archiveName,)} -Tool ${psQuoted(tool,)} -Release ${psQuoted(release.release,)}`,
    release,
  },);
}

/**
 Lines putting one extracted zip tool's folder on the machine Path and proving
 the program runs.

 @param executablePath - executable path relative to the tool folder

 @param pathRelative - folder relative to the tool folder added to the machine Path

 @param release - release word of the tool

 @param stripComponents - leading archive folders to strip

 @param tool - folder name under the tools root

 @param variable - PowerShell variable word holding the tool folder

 @returns PowerShell lines

 @example
 ```ts
 zipToolFolderLinesOf({ executablePath: 'node.exe', pathRelative: '', release: '26.15.1', stripComponents: 1, tool: TOOL_FOLDER.node, variable: 'node' });
 ```
 */
function zipToolFolderLinesOf({
  executablePath,
  pathRelative,
  release,
  stripComponents,
  tool,
  variable,
}: {
  readonly executablePath: string;
  readonly pathRelative: string;
  readonly release: string;
  readonly stripComponents: number;
  readonly tool: string;
  readonly variable: string;
},): readonly string[] {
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
    `${folderVariable} = ${psQuoted(toolFolderOf({
      release,
      tool,
    },),)}`,
    `Expand-ArchiveTo -Archive $archive -Destination ${folderVariable} -StripComponents ${String(stripComponents,)}`,
    `Invoke-MvmNative -Name ${psQuoted(tool,)} -FilePath (Join-Path ${folderVariable} ${psQuoted(executablePath,)}) -Arguments @('--version')`,
    `Use-ToolPath ${toolPathExpression}`,
    doneStepLineOf(tool,),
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
  return [
    startStepLineOf(tool,),
    `Write-Output ${psQuoted(`mvm dev tools: installing ${tool} ${release.release}`,)}`,
    ...verifiedDownloadLinesOf({
      archiveName,
      release,
    },),
    ...zipToolFolderLinesOf({
      executablePath,
      pathRelative,
      release: release.release,
      stripComponents,
      tool,
      variable,
    },),
  ];
}

/**
 Lines installing one zip tool whose archive is checked against a published
 answer, calling its executable to prove it runs, and adding its executable
 folder to the machine Path.

 @param downloadLinesOf - lines that download the archive and check it

 @param executablePath - executable path relative to the tool folder

 @param pathRelative - folder relative to the tool folder added to the machine Path

 @param release - release, archive address and answer address

 @param stripComponents - leading archive folders to strip

 @param tool - folder name under the tools root

 @param variable - PowerShell variable word holding the tool folder

 @returns PowerShell lines
 */
function zipToolWithPublishedLinesOf({
  downloadLinesOf,
  executablePath,
  pathRelative,
  release,
  stripComponents,
  tool,
  variable,
}: {
  readonly downloadLinesOf: (names: {
    readonly archiveName: string;
    readonly checksumFileName: string;
  },) => readonly string[];
  readonly executablePath: string;
  readonly pathRelative: string;
  readonly release: WindowsDevToolsChecksumFileRelease;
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
   File name the release's published answer is saved under.
   */
  const checksumFileName = new URL(release.checksumUrl,).pathname
    .split('/',)
    .at(-1,)
    ?? `${archiveName}.sha256`;
  return [
    startStepLineOf(tool,),
    `Write-Output ${psQuoted(`mvm dev tools: installing ${tool} ${release.release}`,)}`,
    ...downloadLinesOf({
      archiveName,
      checksumFileName,
    },),
    ...zipToolFolderLinesOf({
      executablePath,
      pathRelative,
      release: release.release,
      stripComponents,
      tool,
      variable,
    },),
  ];
}

/**
 Lines installing one zip tool whose archive is checked against the checksum
 file the release publishes beside it, calling its executable to prove it runs,
 and adding its executable folder to the machine Path.

 @param executablePath - executable path relative to the tool folder

 @param pathRelative - folder relative to the tool folder added to the machine Path

 @param release - release, archive address and checksum-file address

 @param stripComponents - leading archive folders to strip

 @param tool - folder name under the tools root

 @param variable - PowerShell variable word holding the tool folder

 @returns PowerShell lines

 @example
 ```ts
 zipToolWithPublishedChecksumLinesOf({ executablePath: 'cargo-nextest.exe', pathRelative: '', release: pins.nextest, stripComponents: 0, tool: TOOL_FOLDER.nextest, variable: 'nextest' });
 ```
 */
export function zipToolWithPublishedChecksumLinesOf({
  executablePath,
  pathRelative,
  release,
  stripComponents,
  tool,
  variable,
}: {
  readonly executablePath: string;
  readonly pathRelative: string;
  readonly release: WindowsDevToolsChecksumFileRelease;
  readonly stripComponents: number;
  readonly tool: string;
  readonly variable: string;
},): readonly string[] {
  return zipToolWithPublishedLinesOf({
    downloadLinesOf: function checksumFileLinesOf({
      archiveName,
      checksumFileName,
    },) {
      return publishedChecksumDownloadLinesOf({
        archiveName,
        checksumFileName,
        release,
      },);
    },
    executablePath,
    pathRelative,
    release,
    stripComponents,
    tool,
    variable,
  },);
}

/**
 Lines installing one zip tool whose archive is checked against the SHA-256
 digest of the asset named after it in GitHub's release answer, calling its
 executable to prove it runs, and adding its executable folder to the machine
 Path.

 @param executablePath - executable path relative to the tool folder

 @param pathRelative - folder relative to the tool folder added to the machine Path

 @param release - release, archive address and release-answer address

 @param stripComponents - leading archive folders to strip

 @param tool - folder name under the tools root

 @param variable - PowerShell variable word holding the tool folder

 @returns PowerShell lines

 @example
 ```ts
 zipToolWithPublishedGitHubAssetDigestLinesOf({ executablePath: 'pnpm.exe', pathRelative: '', release: pins.pnpm, stripComponents: 0, tool: TOOL_FOLDER.pnpm, variable: 'pnpm' });
 ```
 */
export function zipToolWithPublishedGitHubAssetDigestLinesOf({
  executablePath,
  pathRelative,
  release,
  stripComponents,
  tool,
  variable,
}: {
  readonly executablePath: string;
  readonly pathRelative: string;
  readonly release: WindowsDevToolsChecksumFileRelease;
  readonly stripComponents: number;
  readonly tool: string;
  readonly variable: string;
},): readonly string[] {
  return zipToolWithPublishedLinesOf({
    downloadLinesOf: function githubAssetDigestLinesOf({
      archiveName,
      checksumFileName,
    },) {
      return publishedGitHubAssetDigestDownloadLinesOf({
        archiveName,
        checksumFileName,
        release,
        tool,
      },);
    },
    executablePath,
    pathRelative,
    release,
    stripComponents,
    tool,
    variable,
  },);
}

//endregion Helpers

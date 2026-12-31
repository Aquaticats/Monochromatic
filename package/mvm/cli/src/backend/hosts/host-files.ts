/**
 Reading and writing files in `mvm`'s own folder on a host computer.

 Only `mvm`'s folder is touched. Nothing outside it is listed, read, removed or
 overwritten.

 @module
 */

import { randomUUID, } from 'node:crypto';

import type { HostOs, } from './config.ts';
import {
  hostCommandFailureDetail,
  hostFileReadFailureDetail,
} from './host-command-failure-detail.ts';
import { runHostPowerShell, } from './host-powershell.ts';
import {
  type HostCommandAnswer,
  runOnHost,
} from './ssh-command-run.ts';
import { hostCommandTimeoutMs, } from './ssh-command.ts';

//region Paths

/**
 Environment variable moving `mvm`'s folder on a host, for tests and throwaway
 hosts.
 */
export const HOST_ROOT_FOLDER_ENV = 'MVM_HOST_ROOT_FOLDER';

/**
 Default root folder of `mvm`'s own files on a host.

 @param os - host operating system

 @returns the folder path as the host's shell reads it

 @example
 ```ts
 defaultRootFolder('macos'); // '/Volumes/MacData/mvm'
 ```
 */
function defaultRootFolder(os: HostOs,): string {
  return (os === 'macos') ? '/Volumes/MacData/mvm' : String.raw`C:\ProgramData\mvm`;
}

/**
 Root folder of `mvm`'s own files on a host, or the override tests name.

 @param os - host operating system

 @returns the folder path as the host's shell reads it

 @example
 ```ts
 hostRootFolder('macos'); // '/Volumes/MacData/mvm'
 ```
 */
export function hostRootFolder(os: HostOs,): string {
  /**
   Override the environment names, empty text when unset.
   */
  const override = (process.env[HOST_ROOT_FOLDER_ENV] ?? '').trim();
  return (override === '') ? defaultRootFolder(os,) : override;
}

/**
 Joins a child path onto a host folder with the separator that folder already
 uses, so a throwaway host root with forward slashes and a Windows root with
 backslashes both name a path the host's shell and its tests read the same.

 @param child - child name

 @param folder - parent folder

 @returns joined path

 @example
 ```ts
 hostFolderChildPath({ child: 'notes', folder: String.raw`C:\ProgramData\mvm` });
 ```
 */
export function hostFolderChildPath({
  child,
  folder,
}: {
  readonly child: string;
  readonly folder: string;
},): string {
  /**
   Whether the folder is spelled with forward slashes only, as tests spell a
   throwaway host root.
   */
  const usesForwardSlashes = folder.includes('/',) && (!folder.includes('\\',));
  return usesForwardSlashes ? `${folder}/${child}` : `${folder}\\${child}`;
}

/**
 Path of the old single notes file inside the host's root folder, read once
 when it stands and moved into the notes folder.

 @param os - host operating system

 @returns the old notes file path

 @example
 ```ts
 hostNotesPath('macos'); // '/Volumes/MacData/mvm/notes.json'
 ```
 */
export function hostNotesPath(os: HostOs,): string {
  /**
   Root folder of the host.
   */
  const root = hostRootFolder(os,);
  return hostFolderChildPath({
    child: 'notes.json',
    folder: root,
  },);
}

/**
 Path of the hold file inside the host's root folder.

 @param os - host operating system

 @returns the hold file path

 @example
 ```ts
 hostHoldPath('macos'); // '/Volumes/MacData/mvm/hold.json'
 ```
 */
export function hostHoldPath(os: HostOs,): string {
  /**
   Root folder of the host.
   */
  const root = hostRootFolder(os,);
  return (os === 'macos') ? `${root}/hold.json` : `${root}\\hold.json`;
}

/**
 Path of a temporary file written before it is moved into place.

 @param os - host operating system

 @returns the temporary path

 @example
 ```ts
 hostTempFilePath('macos');
 ```
 */
export function hostTempFilePath(os: HostOs,): string {
  /**
   Root folder of the host.
   */
  const root = hostRootFolder(os,);
  return (os === 'macos')
    ? `${root}/hold-${randomUUID()}.tmp`
    : `${root}\\hold-${randomUUID()}.tmp`;
}

//endregion Paths

//region Shell quoting

/**
 Quotes text as one single-quoted POSIX shell word.

 @param text - text to quote

 @returns the quoted word

 @example
 ```ts
 posixQuote('a b'); // "'a b'"
 ```
 */
export function posixQuote(text: string,): string {
  return `'${text.replaceAll(
    "'",
    String.raw`'\''`,
  )}'`;
}

/**
 Quotes text as one PowerShell single-quoted string.

 @param text - text to quote

 @returns the quoted string

 @example
 ```ts
 powerShellQuote('a b'); // "'a b'"
 ```
 */
export function powerShellQuote(text: string,): string {
  return `'${text.replaceAll(
    "'",
    "''",
  )}'`;
}

/**
 Folder part of a path, for making a directory before a write.

 @param path - file path

 @returns its folder

 @example
 ```ts
 folderOf('/a/b/c'); // '/a/b'
 ```
 */
export function folderOf(path: string,): string {
  return path.slice(
    0,
    Math.max(
      path.lastIndexOf('/',),
      path.lastIndexOf('\\',),
    ),
  );
}

/**
 Builds words that run one script on the host.

 @param os - host operating system

 @param macScript - script for `sh -c`

 @param windowsScript - script for PowerShell

 @returns command words

 @example
 ```ts
 const words = scriptWords({ os: 'macos', macScript: 'true', windowsScript: 'exit 0' });
 ```
 */
export function scriptWords({
  macScript,
  os,
  windowsScript,
}: {
  readonly macScript: string;
  readonly os: HostOs;
  readonly windowsScript: string;
},): readonly string[] {
  if (os === 'macos') {
    return [
      'sh',
      '-c',
      posixQuote(macScript,),
    ];
  }
  /**
   Script encoded for PowerShell, so no remote shell parses its quotes.
   */
  const encoded = Buffer.from(
    windowsScript,
    'utf16le',
  )
    .toString('base64',);
  return [
    'powershell',
    '-NoProfile',
    '-NonInteractive',
    '-EncodedCommand',
    encoded,
  ];
}

//endregion Shell quoting

//region Files

/**
 Runs one script about a file on the host. A Windows host gets it over standard
 input: its command line holds 8,191 characters, and a script that carries a
 file's content is soon longer.

 @param alias - SSH alias of the host

 @param macScript - script for `sh -c`

 @param os - host operating system

 @param windowsScript - script for PowerShell

 @returns status and both streams

 @example
 ```ts
 await runFileScript({ alias: 'a-host', macScript: 'true', os: 'windows', windowsScript: 'exit 0' });
 ```
 */
async function runFileScript({
  alias,
  macScript,
  os,
  windowsScript,
}: {
  readonly alias: string;
  readonly macScript: string;
  readonly os: HostOs;
  readonly windowsScript: string;
},): Promise<HostCommandAnswer> {
  if (os === 'windows') {
    return await runHostPowerShell({
      alias,
      deadlineMs: hostCommandTimeoutMs(),
      script: windowsScript,
    },);
  }
  return await runOnHost({
    alias,
    words: scriptWords({
      macScript,
      os,
      windowsScript,
    },),
  },);
}

/**
 Reads a file's bytes on the host, or answers no bytes when it stands not
 there. The host sends base64, so no host text encoding touches the file.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param path - file path

 @returns file bytes, or an empty buffer when absent

 @example
 ```ts
 const bytes = await readHostBytes({ alias: 'a-host', os: 'macos', path: '/a/notes.json' });
 ```
 */
export async function readHostBytes({
  alias,
  os,
  path,
}: {
  readonly alias: string;
  readonly os: HostOs;
  readonly path: string;
},): Promise<Buffer> {
  /**
   What the read answered.
   */
  const answer = await runFileScript({
    alias,
    macScript: `if [ -f ${posixQuote(path,)} ]; then base64 < ${posixQuote(path,)} | tr -d '\\n\\r'; fi`,
    os,
    windowsScript: `if (Test-Path -LiteralPath ${powerShellQuote(path,)}) { [Console]::Out.Write([Convert]::ToBase64String([IO.File]::ReadAllBytes(${powerShellQuote(path,)}))) }`,
  },);
  if (answer.status !== 0) {
    throw new Error(`reading ${path} on host ${alias} failed with status ${String(answer.status,)}${hostFileReadFailureDetail(answer,)}`,);
  }
  return Buffer.from(
    answer.stdout,
    'base64',
  );
}

/**
 Reads a text file on the host as UTF-8 from its bytes, or answers empty text
 when it stands not there.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param path - file path

 @returns file content as UTF-8 text, or empty text when absent

 @example
 ```ts
 const text = await readHostText({ alias: 'a-host', os: 'macos', path: '/a/notes.json' });
 ```
 */
export async function readHostText({
  alias,
  os,
  path,
}: {
  readonly alias: string;
  readonly os: HostOs;
  readonly path: string;
},): Promise<string> {
  return (await readHostBytes({
    alias,
    os,
    path,
  },)).toString('utf8',);
}

/**
 Writes a text file on the host, making its folder first.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param path - file path

 @param text - content to write

 @example
 ```ts
 await writeHostText({ alias: 'a-host', os: 'macos', path: '/a/x', text: '{}' });
 ```
 */
export async function writeHostText({
  alias,
  os,
  path,
  text,
}: {
  readonly alias: string;
  readonly os: HostOs;
  readonly path: string;
  readonly text: string;
},): Promise<void> {
  /**
   Content as base64, so no quoting of the text is needed on either host.
   */
  const encoded = Buffer.from(
    text,
    'utf8',
  )
    .toString('base64',);
  /**
   Folder holding the file.
   */
  const folder = folderOf(path,);
  /**
   What the write answered.
   */
  const answer = await runFileScript({
    alias,
    macScript: `mkdir -p ${posixQuote(folder,)} && printf %s ${posixQuote(encoded,)} | base64 -d > ${posixQuote(path,)}`,
    os,
    windowsScript: `New-Item -ItemType Directory -Force -Path ${powerShellQuote(folder,)} | Out-Null; [System.IO.File]::WriteAllBytes(${powerShellQuote(path,)}, [Convert]::FromBase64String(${powerShellQuote(encoded,)}))`,
  },);
  if (answer.status !== 0) {
    throw new Error(`writing ${path} on host ${alias} failed with status ${String(answer.status,)}${hostCommandFailureDetail(answer,)}`,);
  }
}

/**
 Creates a text file on the host only when it does not stand there yet.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param path - file path

 @param text - content to write

 @returns whether this call created the file

 @example
 ```ts
 const created = await createHostFileExclusively({ alias: 'a-host', os: 'macos', path: '/a/hold.json', text: '{}' });
 ```
 */
export async function createHostFileExclusively({
  alias,
  os,
  path,
  text,
}: {
  readonly alias: string;
  readonly os: HostOs;
  readonly path: string;
  readonly text: string;
},): Promise<boolean> {
  /**
   Content as base64.
   */
  const encoded = Buffer.from(
    text,
    'utf8',
  )
    .toString('base64',);
  /**
   Folder holding the file.
   */
  const folder = folderOf(path,);
  /**
   Temporary file written before the no-replace move.
   */
  const temp = hostTempFilePath(os,);
  /**
   What the exclusive create answered.
   */
  const answer = await runFileScript({
    alias,
    macScript: `mkdir -p ${posixQuote(folder,)} && printf %s ${posixQuote(encoded,)} | base64 -d > ${posixQuote(temp,)} && if ln -- ${posixQuote(temp,)} ${posixQuote(path,)} 2>/dev/null; then printf CREATED; else printf EXISTS; fi; rm -f -- ${posixQuote(temp,)}`,
    os,
    windowsScript: `New-Item -ItemType Directory -Force -Path ${powerShellQuote(folder,)} | Out-Null; [System.IO.File]::WriteAllBytes(${powerShellQuote(temp,)}, [Convert]::FromBase64String(${powerShellQuote(encoded,)})); try { [IO.File]::Move(${powerShellQuote(temp,)}, ${powerShellQuote(path,)}); Write-Output 'CREATED' } catch { Write-Output 'EXISTS' }; if (Test-Path -LiteralPath ${powerShellQuote(temp,)}) { Remove-Item -LiteralPath ${powerShellQuote(temp,)} -Force }`,
  },);
  if (answer.status !== 0) {
    throw new Error(`creating ${path} on host ${alias} failed with status ${String(answer.status,)}${hostCommandFailureDetail(answer,)}`,);
  }
  return answer.stdout
    .trim()
    === 'CREATED';
}

/**
 Removes a text file on the host only when its content is exactly the expected
 text.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param path - file path

 @param text - expected exact content

 @returns whether this call removed the file

 @example
 ```ts
 const removed = await removeHostFileIfMatches({ alias: 'a-host', os: 'macos', path: '/a/hold.json', text: '{}' });
 ```
 */
export async function removeHostFileIfMatches({
  alias,
  os,
  path,
  text,
}: {
  readonly alias: string;
  readonly os: HostOs;
  readonly path: string;
  readonly text: string;
},): Promise<boolean> {
  /**
   Expected content as base64.
   */
  const encoded = Buffer.from(
    text,
    'utf8',
  )
    .toString('base64',);
  /**
   What the conditional removal answered.
   */
  const answer = await runFileScript({
    alias,
    macScript: `if [ -f ${posixQuote(path,)} ] && [ "$(cat -- ${posixQuote(path,)})" = "$(printf %s ${posixQuote(encoded,)} | base64 -d)" ]; then rm -f -- ${posixQuote(path,)}; printf REMOVED; else printf KEPT; fi`,
    os,
    windowsScript: `$expected = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String(${powerShellQuote(encoded,)})); if ((Test-Path -LiteralPath ${powerShellQuote(path,)}) -and ([IO.File]::ReadAllText(${powerShellQuote(path,)}) -eq $expected)) { Remove-Item -LiteralPath ${powerShellQuote(path,)} -Force; Write-Output 'REMOVED' } else { Write-Output 'KEPT' }`,
  },);
  if (answer.status !== 0) {
    throw new Error(`removing ${path} on host ${alias} failed with status ${String(answer.status,)}${hostCommandFailureDetail(answer,)}`,);
  }
  return answer.stdout
    .trim()
    === 'REMOVED';
}

/**
 Removes a file on the host, doing nothing when it stands not there.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param path - file path

 @example
 ```ts
 await removeHostFile({ alias: 'a-host', os: 'macos', path: '/a/x' });
 ```
 */
export async function removeHostFile({
  alias,
  os,
  path,
}: {
  readonly alias: string;
  readonly os: HostOs;
  readonly path: string;
},): Promise<void> {
  /**
   What the removal answered.
   */
  const answer = await runFileScript({
    alias,
    macScript: `rm -f -- ${posixQuote(path,)}`,
    os,
    windowsScript: `if (Test-Path -LiteralPath ${powerShellQuote(path,)}) { Remove-Item -LiteralPath ${powerShellQuote(path,)} -Force }`,
  },);
  if (answer.status !== 0) {
    throw new Error(`removing ${path} on host ${alias} failed with status ${String(answer.status,)}${hostCommandFailureDetail(answer,)}`,);
  }
}

/**
 Lists the entries of a folder on the host, or answers none when it stands not
 there.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param path - folder path

 @returns entry names

 @example
 ```ts
 const entries = await listHostFolder({ alias: 'a-host', os: 'macos', path: '/a/mvm' });
 ```
 */
export async function listHostFolder({
  alias,
  os,
  path,
}: {
  readonly alias: string;
  readonly os: HostOs;
  readonly path: string;
},): Promise<readonly string[]> {
  /**
   What the listing answered.
   */
  const answer = await runFileScript({
    alias,
    macScript: `if [ -d ${posixQuote(path,)} ]; then ls -1A -- ${posixQuote(path,)}; fi`,
    os,
    windowsScript: `if (Test-Path -LiteralPath ${powerShellQuote(path,)}) { Get-ChildItem -LiteralPath ${powerShellQuote(path,)} -Name }`,
  },);
  if (answer.status !== 0) {
    throw new Error(`listing ${path} on host ${alias} failed with status ${String(answer.status,)}${hostCommandFailureDetail(answer,)}`,);
  }
  return answer.stdout
    .split('\n',)
    .map(function trimmed(line,) {
      return line.trim();
    },)
    .filter(function nonEmpty(line,) {
      return line !== '';
    },);
}

//endregion Files

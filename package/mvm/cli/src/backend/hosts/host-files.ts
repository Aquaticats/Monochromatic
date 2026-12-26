/**
 Reading and writing files in `mvm`'s own folder on a host computer.

 Only `mvm`'s folder is touched. Nothing outside it is listed, read, removed or
 overwritten.

 @module
 */

import { randomUUID, } from 'node:crypto';

import type { HostOs, } from './config.ts';
import { runOnHost, } from './ssh-command-run.ts';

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
  return (os === 'macos') ? `${root}/notes.json` : `${root}\\notes.json`;
}

/**
 Folder holding one file per machine attempt inside the host's root folder.

 @param os - host operating system

 @returns the notes folder path

 @example
 ```ts
 hostNotesFolderPath('macos'); // '/Volumes/MacData/mvm/notes'
 ```
 */
export function hostNotesFolderPath(os: HostOs,): string {
  /**
   Root folder of the host.
   */
  const root = hostRootFolder(os,);
  return (os === 'macos') ? `${root}/notes` : `${root}\\notes`;
}

/**
 Path of one attempt's note file inside the host's notes folder.

 @param os - host operating system

 @param attempt - identifier of the create attempt

 @returns the note file path

 @example
 ```ts
 hostNotePath({ attempt: 'a-1', os: 'macos' }); // '/Volumes/MacData/mvm/notes/a-1.json'
 ```
 */
export function hostNotePath({
  attempt,
  os,
}: {
  readonly attempt: string;
  readonly os: HostOs;
},): string {
  /**
   Notes folder on the host.
   */
  const folder = hostNotesFolderPath(os,);
  return (os === 'macos') ? `${folder}/${attempt}.json` : `${folder}\\${attempt}.json`;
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
function posixQuote(text: string,): string {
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
function powerShellQuote(text: string,): string {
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
function folderOf(path: string,): string {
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
function scriptWords({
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
 Reads a text file on the host, or answers empty text when it stands not there.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param path - file path

 @returns file content, or empty text when absent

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
  /**
   What the read answered.
   */
  const answer = await runOnHost({
    alias,
    words: scriptWords({
      macScript: `if [ -f ${posixQuote(path,)} ]; then cat -- ${posixQuote(path,)}; fi`,
      os,
      windowsScript: `if (Test-Path -LiteralPath ${powerShellQuote(path,)}) { [Console]::Out.Write((Get-Content -LiteralPath ${powerShellQuote(path,)} -Raw)) }`,
    },),
  },);
  if (answer.status !== 0) {
    throw new Error(`reading ${path} on host ${alias} failed with status ${String(answer.status,)}`,);
  }
  return answer.stdout;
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
  const answer = await runOnHost({
    alias,
    words: scriptWords({
      macScript: `mkdir -p ${posixQuote(folder,)} && printf %s ${posixQuote(encoded,)} | base64 -d > ${posixQuote(path,)}`,
      os,
      windowsScript: `New-Item -ItemType Directory -Force -Path ${powerShellQuote(folder,)} | Out-Null; [System.IO.File]::WriteAllBytes(${powerShellQuote(path,)}, [Convert]::FromBase64String(${powerShellQuote(encoded,)}))`,
    },),
  },);
  if (answer.status !== 0) {
    throw new Error(`writing ${path} on host ${alias} failed with status ${String(answer.status,)}`,);
  }
}

/**
 Writes a text file whole on the host: the text goes into a temporary file
 beside the target and a rename puts it in place, so no reader sees it half
 written.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param path - file path

 @param text - content to write

 @example
 ```ts
 await writeHostFileWhole({ alias: 'a-host', os: 'macos', path: '/a/x', text: '{}' });
 ```
 */
export async function writeHostFileWhole({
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
   Folder holding the target and its temporary file beside it.
   */
  const folder = folderOf(path,);
  /**
   Temporary file of this write, beside the target so the rename stays in one
   folder and one filesystem.
   */
  const temp = (os === 'macos')
    ? `${folder}/note-${randomUUID()}.tmp`
    : `${folder}\\note-${randomUUID()}.tmp`;
  /**
   What the write answered.
   */
  const answer = await runOnHost({
    alias,
    words: scriptWords({
      macScript: `mkdir -p ${posixQuote(folder,)} && printf %s ${posixQuote(encoded,)} | base64 -d > ${posixQuote(temp,)} && mv -f -- ${posixQuote(temp,)} ${posixQuote(path,)}`,
      os,
      windowsScript: `New-Item -ItemType Directory -Force -Path ${powerShellQuote(folder,)} | Out-Null; [System.IO.File]::WriteAllBytes(${powerShellQuote(temp,)}, [Convert]::FromBase64String(${powerShellQuote(encoded,)})); try { [IO.File]::Move(${powerShellQuote(temp,)}, ${powerShellQuote(path,)}, $true) } catch { Remove-Item -LiteralPath ${powerShellQuote(temp,)} -Force -ErrorAction SilentlyContinue; throw }`,
    },),
  },);
  if (answer.status !== 0) {
    throw new Error(`writing ${path} on host ${alias} failed with status ${String(answer.status,)}`,);
  }
}

/**
 Reads every JSON file in the notes folder and the old single notes file, when
 it stands, in one command on the host.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param folder - notes folder path

 @param legacyPath - old single notes file path

 @returns files in the folder, and the old file's text when it stands

 @example
 ```ts
 const { files, legacy } = await readHostNoteFiles({ alias: 'a-host', folder: '/a/notes', legacyPath: '/a/notes.json', os: 'macos' });
 ```
 */
export async function readHostNoteFiles({
  alias,
  folder,
  legacyPath,
  os,
}: {
  readonly alias: string;
  readonly os: HostOs;
  readonly folder: string;
  readonly legacyPath: string;
},): Promise<{
  readonly files: readonly {
    readonly name: string;
    readonly text: string;
  }[];
  readonly legacy?: string;
}> {
  /**
   Quoted notes folder path for the host's shell.
   */
  const folderQ = posixQuote(folder,);
  /**
   Quoted old notes file path for the host's shell.
   */
  const legacyQ = posixQuote(legacyPath,);
  /**
   What the read answered.
   */
  const answer = await runOnHost({
    alias,
    words: scriptWords({
      macScript: `if [ -d ${folderQ} ]; then for f in ${folderQ}/*.json; do [ -f "$f" ] || continue; printf 'F\\t%s\\t' "\${f##*/}"; base64 < "$f" | tr -d '\\n\\r'; printf '\\n'; done; fi; if [ -f ${legacyQ} ]; then printf 'L\\t'; base64 < ${legacyQ} | tr -d '\\n\\r'; printf '\\n'; fi`,
      os,
      windowsScript: `if (Test-Path -LiteralPath ${powerShellQuote(folder,)} -PathType Container) { Get-ChildItem -LiteralPath ${powerShellQuote(folder,)} -File -Filter '*.json' | ForEach-Object { [Console]::Out.WriteLine('F' + [char]9 + $_.Name + [char]9 + [Convert]::ToBase64String([IO.File]::ReadAllBytes($_.FullName))) } }; if (Test-Path -LiteralPath ${powerShellQuote(legacyPath,)} -PathType Leaf) { [Console]::Out.WriteLine('L' + [char]9 + [Convert]::ToBase64String([IO.File]::ReadAllBytes(${powerShellQuote(legacyPath,)}))) }`,
    },),
  },);
  if (answer.status !== 0) {
    throw new Error(`reading the notes on host ${alias} failed with status ${String(answer.status,)}`,);
  }
  /**
   Files read from the notes folder.
   */
  const files: {
    readonly name: string;
    readonly text: string;
  }[] = [];
  /**
   Text of the old single notes file, absent when it stands not there.
   */
  let legacy: string | undefined;
  for (const rawLine of answer.stdout.split('\n',)) {
    /**
     Line without a trailing carriage return.
     */
    const line = rawLine.endsWith('\r',) ? rawLine.slice(
      0,
      -1,
    ) : rawLine;
    if (line === '')
      continue;
    /**
     Tab-separated fields of this line.
     */
    const parts = line.split('\t',);
    if ((parts[0] === 'F') && (parts.length >= 3)) {
      files.push({
        name: parts[1] ?? '',
        text: Buffer.from(
          parts.slice(2,)
            .join('\t',),
          'base64',
        )
          .toString('utf8',),
      },);
      continue;
    }
    if ((parts[0] === 'L') && (parts.length >= 2)) {
      legacy = Buffer.from(
        parts.slice(1,)
          .join('\t',),
        'base64',
      )
        .toString('utf8',);
      continue;
    }
    throw new Error(`reading the notes on host ${alias} answered a line this reader does not understand`,);
  }
  return {
    files,
    ...(legacy === undefined ? {} : { legacy, }),
  };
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
  const answer = await runOnHost({
    alias,
    words: scriptWords({
      macScript: `mkdir -p ${posixQuote(folder,)} && printf %s ${posixQuote(encoded,)} | base64 -d > ${posixQuote(temp,)} && if ln -- ${posixQuote(temp,)} ${posixQuote(path,)} 2>/dev/null; then printf CREATED; else printf EXISTS; fi; rm -f -- ${posixQuote(temp,)}`,
      os,
      windowsScript: `New-Item -ItemType Directory -Force -Path ${powerShellQuote(folder,)} | Out-Null; [System.IO.File]::WriteAllBytes(${powerShellQuote(temp,)}, [Convert]::FromBase64String(${powerShellQuote(encoded,)})); try { [IO.File]::Move(${powerShellQuote(temp,)}, ${powerShellQuote(path,)}, $false); Write-Output 'CREATED' } catch { Write-Output 'EXISTS' }; Remove-Item -LiteralPath ${powerShellQuote(temp,)} -Force -ErrorAction SilentlyContinue`,
    },),
  },);
  if (answer.status !== 0) {
    throw new Error(`creating ${path} on host ${alias} failed with status ${String(answer.status,)}`,);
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
  const answer = await runOnHost({
    alias,
    words: scriptWords({
      macScript: `if [ -f ${posixQuote(path,)} ] && [ "$(cat -- ${posixQuote(path,)})" = "$(printf %s ${posixQuote(encoded,)} | base64 -d)" ]; then rm -f -- ${posixQuote(path,)}; printf REMOVED; else printf KEPT; fi`,
      os,
      windowsScript: `$expected = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String(${powerShellQuote(encoded,)})); if ((Test-Path -LiteralPath ${powerShellQuote(path,)}) -and ([IO.File]::ReadAllText(${powerShellQuote(path,)}) -eq $expected)) { Remove-Item -LiteralPath ${powerShellQuote(path,)} -Force; Write-Output 'REMOVED' } else { Write-Output 'KEPT' }`,
    },),
  },);
  if (answer.status !== 0) {
    throw new Error(`removing ${path} on host ${alias} failed with status ${String(answer.status,)}`,);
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
  const answer = await runOnHost({
    alias,
    words: scriptWords({
      macScript: `rm -f -- ${posixQuote(path,)}`,
      os,
      windowsScript: `Remove-Item -LiteralPath ${powerShellQuote(path,)} -Force -ErrorAction SilentlyContinue`,
    },),
  },);
  if (answer.status !== 0) {
    throw new Error(`removing ${path} on host ${alias} failed with status ${String(answer.status,)}`,);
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
  const answer = await runOnHost({
    alias,
    words: scriptWords({
      macScript: `if [ -d ${posixQuote(path,)} ]; then ls -1A -- ${posixQuote(path,)}; fi`,
      os,
      windowsScript: `if (Test-Path -LiteralPath ${powerShellQuote(path,)}) { Get-ChildItem -LiteralPath ${powerShellQuote(path,)} -Name }`,
    },),
  },);
  if (answer.status !== 0) {
    throw new Error(`listing ${path} on host ${alias} failed with status ${String(answer.status,)}`,);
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

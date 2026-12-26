/* oxlint-disable stylistic/indentation, stylistic/chain-per-line, stylistic/array-element-per-line, tsdoc/require-example, no-restricted-syntax/no-function-root-let, no-restricted-syntax/no-regex, no-magic-numbers -- the host folder helpers parse one fixed vm_stat format */
/**
 Reading and writing `mvm`'s own folder on a host computer, and reading the
 memory a machine could have there.

 Only `mvm`'s folder is touched. Nothing outside it is listed, read or removed.

 @module
 */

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
 */
function defaultHostRootFolder(os: HostOs,): string {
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
  return (override === '') ? defaultHostRootFolder(os,) : override;
}

/**
 Path of the notes file inside the host's root folder.

 @param os - host operating system

 @returns the notes file path
 */
export function hostNotesPath(os: HostOs,): string {
  return (os === 'macos') ? `${hostRootFolder(os,)}/notes.json` : `${hostRootFolder(os,)}\\notes.json`;
}

/**
 Path of the hold file inside the host's root folder.

 @param os - host operating system

 @returns the hold file path
 */
export function hostHoldPath(os: HostOs,): string {
  return (os === 'macos') ? `${hostRootFolder(os,)}/hold.json` : `${hostRootFolder(os,)}\\hold.json`;
}

//endregion Paths

//region Shell quoting

/**
 Quotes text as one single-quoted POSIX shell word.

 @param text - text to quote

 @returns the quoted word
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
 */
function powerShellQuote(text: string,): string {
  return `'${text.replaceAll(
    "'",
    "''",
  )}'`;
}

/**
 Builds words that run one script on the host.

 @param os - host operating system

 @param macScript - script for `sh -c`

 @param windowsScript - script for PowerShell

 @returns command words
 */
function scriptWords({
  os,
  macScript,
  windowsScript,
}: {
  readonly os: HostOs;
  readonly macScript: string;
  readonly windowsScript: string;
},): readonly string[] {
  if (os === 'macos')
    return [
    'sh',
    '-c',
    posixQuote(macScript,),
  ];
  /**
   Script encoded for PowerShell, so no remote shell parses its quotes.
   */
  const encoded = Buffer.from(
    windowsScript,
    'utf16le',
  ).toString('base64',);
  return ['powershell', '-NoProfile', '-NonInteractive', '-EncodedCommand', encoded,];
}

//endregion Shell quoting

//region Files

/**
 Reads a text file on the host, or answers empty text when it stands not there.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param path - file path

 @returns file content, or empty text when absent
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
    throw new Error(`reading ${path} on host ${alias} failed with status ${String(answer.status,)}: ${answer.stderr
      .trim()}`,);
  }
  return answer.stdout;
}

/**
 Writes a text file on the host, making its folder first.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param path - file path

 @param text - content to write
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
  const folder = path.slice(
    0,
    Math.max(
      path.lastIndexOf('/',),
      path.lastIndexOf('\\',),
    ),
  );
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
    throw new Error(`writing ${path} on host ${alias} failed with status ${String(answer.status,)}: ${answer.stderr
      .trim()}`,);
  }
}

/**
 Removes a file on the host, doing nothing when it stands not there.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param path - file path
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
    throw new Error(`removing ${path} on host ${alias} failed with status ${String(answer.status,)}: ${answer.stderr
      .trim()}`,);
  }
}

/**
 Lists the entries of a folder on the host, or answers none when it stands not
 there.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param path - folder path

 @returns entry names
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
    throw new Error(`listing ${path} on host ${alias} failed with status ${String(answer.status,)}: ${answer.stderr
      .trim()}`,);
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

//region Memory

/**
 What a host says about the memory programs could have: free, plus what the
 system would give back.

 @param alias - SSH alias of the host

 @param os - host operating system

 @returns bytes programs could have
 */
export async function hostAvailableMemoryBytes({
  alias,
  os,
}: {
  readonly alias: string;
  readonly os: HostOs;
},): Promise<number> {
  /**
   What the memory read answered.
   */
  const answer = await runOnHost({
    alias,
    words: scriptWords({
      macScript: 'vm_stat',
      os,
      windowsScript: '$o = Get-CimInstance Win32_OperatingSystem; Write-Output ("{0} {1}" -f $o.FreePhysicalMemory, $o.TotalVisibleMemorySize)',
    },),
  },);
  if (answer.status !== 0) {
    throw new Error(`reading the memory of host ${alias} failed with status ${String(answer.status,)}: ${answer.stderr
      .trim()}`,);
  }
  return (os === 'macos')
    ? parseMacVmStat(answer.stdout,)
    : parseWindowsMemory(answer.stdout,);
}

/**
 Parses `vm_stat` output into available bytes: free, inactive and speculative
 pages at the page size the output names.

 @param text - `vm_stat` output

 @returns bytes

 @throws Error when the output lacks a page count
 */
export function parseMacVmStat(text: string,): number {
  /**
   Page size in bytes, 4096 when the output names none.
   */
  let pageSize = 4_096;
  /**
   Counts named by the output.
   */
  const counts = new Map<string, number>();
  for (const line of text.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    /**
     Match of the page-size line.
     */
    const sizeMatch = /page size of (?<bytes>\d+) bytes/iu.exec(trimmed);
    if (sizeMatch?.[1] !== undefined) {
      pageSize = Number(sizeMatch[1],);
      continue;
    }
    /**
     Colon separating a counter's name and value.
     */
    const colon = trimmed.indexOf(':',);
    if (colon === (-1))
      continue;
    /**
     Counter name.
     */
    const name = trimmed.slice(
      0,
      colon,
    );
    /**
     Counted pages, or nothing when the value is not a number.
     */
    const count = Number(trimmed.slice(colon + 1,)
      .replace(
      '.',
      '',
      )
      .trim(),);
    if (Number.isFinite(count,))
      counts.set(
        name,
        count,
      );
  }
  /**
   Counters added for available memory.
   */
  const availableNames = [
    'Pages free',
    'Pages inactive',
    'Pages speculative',
  ];
  /**
   Available pages summed.
   */
  let pages = 0;
  /**
   Whether any counter was found.
   */
  let found = false;
  for (const name of availableNames) {
    /**
     Count of this counter.
     */
    const count = counts.get(name,);
    if (count !== undefined) {
      found = true;
      pages += count;
    }
  }
  if (!found) {
    throw new Error('the host\'s vm_stat output named no free, inactive or speculative page count',);
  }
  return pages * pageSize;
}

/**
 Formats bytes for a message: gibibytes with one decimal place.

 @param bytes - byte count

 @returns text such as `12.3 GiB`
 */
export function describeGiB(bytes: number,): string {
  /**
   Bytes in one gibibyte.
   */
  const bytesPerGiB = 1_073_741_824;
  return `${(bytes / bytesPerGiB).toFixed(1,)} GiB`;
}

/**
 Parses Windows memory output: `FreePhysicalMemory` and `TotalVisibleMemorySize`
 in kibibytes, space separated.

 @param text - output of the memory command

 @returns available bytes

 @throws Error when the output names no free memory
 */
export function parseWindowsMemory(text: string,): number {
  /**
   Whitespace-separated numbers.
   */
  const parts = text.trim()
    .split(/\s+/u,)
    .filter(function nonEmpty(part,) {
      return part !== '';
    },);
  /**
   Free physical memory in kibibytes.
   */
  const freeKiB = Number(parts[0],);
  if (!Number.isFinite(freeKiB,)) {
    throw new Error('the host\'s memory output named no free physical memory',);
  }
  return freeKiB * 1_024;
}

//endregion Memory

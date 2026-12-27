/**
 What a host says about the memory programs could have: free, plus what the
 system would give back.

 @module
 */

import type { HostOs, } from './config.ts';
import { hostCommandFailureDetail, } from './host-command-failure-detail.ts';
import { runOnHost, } from './ssh-command-run.ts';

//region Constants

/**
 Bytes in one gibibyte.
 */
const BYTES_PER_GIB = 1_073_741_824;

/**
 Bytes in one kibibyte.
 */
const BYTES_PER_KIB = 1_024;

/**
 Page size in bytes macOS uses when its output names none.
 */
const DEFAULT_MAC_PAGE_SIZE = 4_096;

/**
 Counters of `vm_stat` added for memory programs could have.
 */
const MAC_AVAILABLE_COUNTERS: ReadonlySet<string> = new Set([
  'Pages free',
  'Pages inactive',
  'Pages speculative',
]);

//endregion Constants

//region Reading

/**
 What a host says about the memory programs could have: free, plus what the
 system would give back.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param signal - abort signal that stops the ssh call

 @returns bytes programs could have

 @example
 ```ts
 const bytes = await hostAvailableMemoryBytes({ alias: 'a-host', os: 'macos' });
 ```
 */
export async function hostAvailableMemoryBytes({
  alias,
  os,
  signal,
}: {
  readonly alias: string;
  readonly os: HostOs;
  readonly signal?: AbortSignal;
},): Promise<number> {
  /**
   Windows script asking for free and total memory, encoded so the remote shell
   keeps its quotes.
   */
  const windowsScript = Buffer.from(
    '$o = Get-CimInstance Win32_OperatingSystem; Write-Output ("{0} {1}" -f $o.FreePhysicalMemory, $o.TotalVisibleMemorySize)',
    'utf16le',
  )
    .toString('base64',);
  /**
   Command words that ask the host for its memory.
   */
  const words = (os === 'macos')
    ? [
      'sh',
      '-c',
      'vm_stat',
    ]
    : [
      'powershell',
      '-NoProfile',
      '-NonInteractive',
      '-EncodedCommand',
      windowsScript,
    ];
  /**
   What the memory read answered.
   */
  const answer = await runOnHost({
    alias,
    ...(signal === undefined ? {} : { signal, }),
    words,
  },);
  if (answer.status !== 0) {
    throw new Error(`reading the memory of host ${alias} failed with status ${String(answer.status,)}${hostCommandFailureDetail(answer,)}`,);
  }
  return (os === 'macos')
    ? parseMacVmStat(answer.stdout,)
    : parseWindowsMemory(answer.stdout,);
}

//endregion Reading

//region Parsing

/**
 Finds the first number after a marker in text.

 @param text - text to scan

 @param marker - marker before the number

 @returns the number, or zero when absent

 @example
 ```ts
 numberAfter('Page size of 4096 bytes', 'page size of '); // 4096
 ```
 */
function numberAfter({
  marker,
  text,
}: {
  readonly marker: string;
  readonly text: string;
},): number {
  /**
   Position of the marker.
   */
  const at = text.indexOf(marker,);
  if (at === (-1))
    return 0;
  /**
   Position where the digits begin.
   */
  const start = at + marker.length;
  /**
   Position where the digits end.
   */
  const end = (function digitsEnd(): number {
    /**
     Cursor over the digits.
     */
    let cursor = start;
    while ((cursor < text.length) && (text.charAt(cursor,) >= '0')
      && (text.charAt(cursor,) <= '9'))
      cursor += 1;
    return cursor;
  })();
  if (end === start)
    return 0;
  return Number(text.slice(
    start,
    end,
  ),);
}

/**
 Splits text on spaces, tabs and newlines, dropping empty pieces.

 @param text - text to split

 @returns non-empty pieces

 @example
 ```ts
 splitWhitespace('a  b'); // ['a', 'b']
 ```
 */
export function splitWhitespace(text: string,): readonly string[] {
  /**
   Pieces collected so far.
   */
  const pieces: string[] = [];
  /**
   Start of the current piece, absent as negative one.
   */
  const state = { start: (-1), };
  for (let index = 0; index <= text.length; index += 1) {
    /**
     Current character, or space at the end.
     */
    const character = (index < text.length) ? text.charAt(index,) : ' ';
    /**
     Whether this character separates pieces.
     */
    const separator = (character === ' ') || (character === '\t')
      || (character === '\n')
      || (character === '\r');
    if (separator) {
      if (state.start !== (-1)) {
        pieces.push(text.slice(
          state.start,
          index,
        ),);
        state.start = (-1);
      }
    }
    else if (state.start === (-1)) {
      state.start = index;
    }
  }
  return pieces;
}

/**
 Parses `vm_stat` output into available bytes: free, inactive and speculative
 pages at the page size the output names.

 @param text - `vm_stat` output

 @returns bytes

 @throws Error when the output lacks a page count

 @example
 ```ts
 parseMacVmStat('Page size of 4096 bytes\nPages free: 10.\nPages inactive: 10.\n'); // 81920
 ```
 */
export function parseMacVmStat(text: string,): number {
  /**
   Page size in bytes, lowered to the page size of the header line when one names it.
   */
  const headerSize = numberAfter({
    marker: 'page size of ',
    text: text.toLowerCase(),
  });
  /**
   Page size used for the result.
   */
  const pageSize = (headerSize === 0) ? DEFAULT_MAC_PAGE_SIZE : headerSize;
  /**
   Counts read for available memory, by counter name.
   */
  const counts = new Map<string, number>();
  for (const line of text.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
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
    if (!MAC_AVAILABLE_COUNTERS.has(name,))
      continue;
    /**
     Digits of the value, commas dropped.
     */
    const digits = trimmed.slice(colon + 1,)
      .replaceAll(
      ',',
      '',
      )
      .trim()
      .replace(
      '.',
      '',
      );
    /**
     Counted pages, or zero when the value is not a number.
     */
    const count = Number(digits,);
    if (Number.isFinite(count,))
      counts.set(
        name,
        count,
      );
  }
  if (counts.size === 0) {
    throw new Error('the host\'s vm_stat output named no free, inactive or speculative page count',);
  }
  /**
   Available pages summed.
   */
  const pages = [...counts.values(),].reduce(
    function sum(
      total,
      count,
    ) {
      return total + count;
    },
    0,
  );
  return pages * pageSize;
}

/**
 Parses Windows memory output: `FreePhysicalMemory` and `TotalVisibleMemorySize`
 in kibibytes, space separated.

 @param text - output of the memory command

 @returns available bytes

 @throws Error when the output names no free memory

 @example
 ```ts
 parseWindowsMemory('1024 4096'); // 1048576
 ```
 */
export function parseWindowsMemory(text: string,): number {
  /**
   Whitespace-separated numbers.
   */
  const parts = splitWhitespace(text,);
  /**
   Free physical memory in kibibytes.
   */
  const freeKiB = Number(parts[0],);
  if (!Number.isFinite(freeKiB,)) {
    throw new Error('the host\'s memory output named no free physical memory',);
  }
  return freeKiB * BYTES_PER_KIB;
}

/**
 Formats bytes for a message: gibibytes with one decimal place.

 @param bytes - byte count

 @returns text such as `12.3 GiB`

 @example
 ```ts
 describeGiB(1073741824); // '1.0 GiB'
 ```
 */
export function describeGiB(bytes: number,): string {
  return `${(bytes / BYTES_PER_GIB).toFixed(1,)} GiB`;
}

//endregion Parsing

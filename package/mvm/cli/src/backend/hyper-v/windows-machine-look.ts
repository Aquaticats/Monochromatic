/**
 Reading what one PowerShell Direct look of a Windows Hyper-V machine
 answered: its kind, its numbers, and its stall, picture and disc lines.

 @module
 */

//region Parsing a look

/**
 What one PowerShell Direct look's output says.

 @example
 ```ts
 parseWindowsDirectLook('DIRECT_READY MVM-WIN-BASE\n');
 // { computer: 'MVM-WIN-BASE', kind: 'ready' }
 ```
 */
export type WindowsDirectLook =
  | {
    readonly kind: 'ready';
    readonly computer: string
  }
    | { readonly kind: 'gone'; }
    | {
      readonly kind: 'waiting';
      readonly diskBytes: number
    }
    | { readonly kind: 'quiet'; };

/**
 What the look's stall lines say, when any.

 @example
 ```ts
 parseWindowsStallLines('STALL_WAITING 95 1234\nPICTURE C:\\a.png\n');
 // { picturePath: 'C:\\a.png', stallSeconds: 95, diskBytes: 1234 }
 ```
 */
export type WindowsStallLines = {
  readonly stallSeconds?: number;
  readonly stallDiskBytes?: number;
  readonly picturePath?: string;
  readonly pictureFailed?: string;
  readonly discsReleased?: string;
  readonly discsFailed?: boolean;
};

/**
 Reads what one PowerShell Direct look answered.

 @param stdout - look script output

 @returns the look's kind and its numbers

 @example
 ```ts
 parseWindowsDirectLook('DIRECT_WAITING 4096\n');
 // { diskBytes: 4096, kind: 'waiting' }
 ```
 */
export function parseWindowsDirectLook(stdout: string,): WindowsDirectLook {
  /**
   Number after a marker, or the fallback when it is missing or not whole.

   @param marker - marker text before the number

   @returns parsed number, or -1

   @example
   ```ts
   // internal helper
   ```
   */
  function numberAfterMark(marker: string,): number {
    for (const line of stdout.split('\n',)) {
      /**
       Trimmed line.
       */
      const trimmed = line.trim();
      if (!trimmed.startsWith(marker,))
        continue;
      /**
       Parsed number after the marker.
       */
      const parsed = Number(trimmed.slice(marker.length,)
        .trim(),);
      if (Number.isFinite(parsed,) && (parsed >= 0))
        return parsed;
    }
    return -1;
  }
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (trimmed.startsWith('DIRECT_READY ',))
      return {
        computer: trimmed.slice('DIRECT_READY '.length,)
          .trim(),
        kind: 'ready',
      };
    if (trimmed === 'VM_GONE')
      return { kind: 'gone', };
    if (trimmed.startsWith('DIRECT_WAITING ',)) {
      return {
        diskBytes: numberAfterMark('DIRECT_WAITING ',),
        kind: 'waiting',
      };
    }
  }
  return { kind: 'quiet', };
}

/**
 Reads the stall, picture and disc lines of one PowerShell Direct look.

 @param stdout - look script output

 @returns what the stall lines say

 @example
 ```ts
 parseWindowsStallLines('DISCS_RELEASED 4096 discs-empty-disk-first\n');
 // { discsReleased: 'discs-empty-disk-first' }
 ```
 */
export function parseWindowsStallLines(stdout: string,): WindowsStallLines {
  /**
   Answers found so far.
   */
  const found: {
    stallSeconds?: number;
    stallDiskBytes?: number;
    picturePath?: string;
    pictureFailed?: string;
    discsReleased?: string;
    discsFailed?: boolean;
  } = {};
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (trimmed.startsWith('STALL_WAITING ',)) {
      /**
       Seconds waited and disk bytes at the stall.
       */
      const parts = trimmed.slice('STALL_WAITING '.length,)
        .trim()
        .split(' ',);
      /**
       Seconds waited before the picture.
       */
      const seconds = Number(parts[0] ?? '',);
      if (Number.isFinite(seconds,) && (seconds >= 0))
        found.stallSeconds = seconds;
      /**
       Disk bytes at the stall.
       */
      const bytes = Number(parts[1] ?? '',);
      if (Number.isFinite(bytes,) && (bytes >= 0))
        found.stallDiskBytes = bytes;
      continue;
    }
    if (trimmed.startsWith('PICTURE ')) {
      found.picturePath = trimmed.slice('PICTURE '.length,)
        .trim();
      continue;
    }
    if (trimmed.startsWith('PICTURE_FAILED ')) {
      found.pictureFailed = trimmed.slice('PICTURE_FAILED '.length,)
        .trim();
      continue;
    }
    if (trimmed.startsWith('DISCS_RELEASED ',)) {
      found.discsReleased = trimmed.split(' ',)
        .at(-1,)
        ?? '';
      continue;
    }
    if (trimmed.startsWith('DISCS_FAILED ',)) {
      found.discsFailed = true;
    }
  }
  return found;
}

//endregion Parsing a look

/**
 What one PowerShell Direct look of the Windows base install answered, and the
 thumbnail picture the host saves when the install stalls: parsed here and
 copied into mvm's local data folder for the person.

 @module
 */

import { mkdir, writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { runHostPowerShell, } from './operations.ts';
import { powerShellSingleQuoted, } from './maker-identity.ts';
import { hyperVDataDir, } from './local-paths.ts';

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
  | { readonly kind: 'ready'; readonly computer: string; }
  | { readonly kind: 'gone'; }
  | { readonly kind: 'waiting'; readonly diskBytes: number; }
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
   Number after a marker, or minus one when it is missing or not whole.

   @param marker - text the line starts with

   @returns the parsed number

   @example
   ```ts
   numberAfterMark('DIRECT_WAITING ');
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
    if (trimmed.startsWith('PICTURE ',)) {
      found.picturePath = trimmed.slice('PICTURE '.length,)
        .trim();
      continue;
    }
    if (trimmed.startsWith('PICTURE_FAILED ',)) {
      found.pictureFailed = trimmed.slice('PICTURE_FAILED '.length,)
        .trim();
      continue;
    }
    if (trimmed.startsWith('DISCS_RELEASED ',)) {
      /**
       Last word of the line: the boot order the host reached.
       */
      const order = trimmed.split(' ',)
        .at(-1,);
      if (order !== undefined)
        found.discsReleased = order;
      continue;
    }
    if (trimmed.startsWith('DISCS_FAILED ',)) {
      found.discsFailed = true;
    }
  }
  return found;
}

//endregion Parsing a look

//region Keeping a stall picture

/**
 Pulls a file from the host as bytes through standard output, for a picture
 small enough not to go through an argument.

 @param alias - SSH alias of the host

 @param path - file path on the host

 @returns file bytes

 @example
 ```ts
 const png = await readHostFileBytes({ alias: 'win-host', path: 'C:\\a\\stall.png' });
 ```
 */
export async function readHostFileBytes({
  alias,
  path,
}: {
  readonly alias: string;
  readonly path: string;
},): Promise<Buffer> {
  /**
   What reading the file answered.
   */
  const answer = await runHostPowerShell({
    alias,
    script: `# mvm-host-read-binary\n[Console]::Out.Write([Convert]::ToBase64String([System.IO.File]::ReadAllBytes(${powerShellSingleQuoted(path,)})))`,
  },);
  if (answer.status !== 0)
    throw new Error(`reading ${path} on host ${alias} failed with status ${String(answer.status,)}: ${answer.stderr
      .trim()}`,);
  /**
   Base64 text without surrounding whitespace.
   */
  const base64 = answer.stdout.replaceAll(
    '\r',
    '',
  )
    .replaceAll(
      '\n',
      '',
    )
    .trim();
  return Buffer.from(
    base64,
    'base64',
  );
}

/**
 Keeps the stall picture the host saved in mvm's local data folder and answers
 its path.

 @param alias - SSH alias of the host

 @param hostPath - picture path on the host

 @param moment - moment the stall was seen, for the file name

 @returns local path of the kept picture

 @example
 ```ts
 const local = await keepStallPicture({ alias: 'win-host', hostPath: 'C:\\a.png', moment: Date.now() });
 ```
 */
export async function keepStallPicture({
  alias,
  hostPath,
  moment,
}: {
  readonly alias: string;
  readonly hostPath: string;
  readonly moment: number;
},): Promise<string> {
  /**
   Picture bytes.
   */
  const bytes = await readHostFileBytes({
    alias,
    path: hostPath,
  },);
  /**
   Local folder for kept stall pictures.
   */
  const folder = join(
    hyperVDataDir(),
    'stall-pictures',
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   Local path the picture is kept at.
   */
  const localPath = join(
    folder,
    `windows-base-stall-${new Date(moment,)
      .toISOString()
      .replaceAll(
        ':',
        '',
      )}.png`,
  );
  await writeFile(
    localPath,
    bytes,
  );
  return localPath;
}

//endregion Keeping a stall picture


/**
 Reads the identifier an install script printed.

 @param stdout - script output

 @returns identifier

 @throws Error when the output names no identifier

 @example
 ```ts
 parseWindowsInstallMachineId('MACHINE_ID 7c6e0f8a-8a52-4c40-9a0e-9d0e2f29b123\n');
 ```
 */
export function parseWindowsInstallMachineId(stdout: string,): string {
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (!trimmed.startsWith('MACHINE_ID ',))
      continue;
    /**
     Identifier after the marker.
     */
    const id = trimmed.slice('MACHINE_ID '.length,)
      .trim();
    if (id !== '')
      return id;
  }
  throw new Error(`installing the Windows base printed no machine identifier: ${stdout.trim()}`,);
}

/**
 Reads the byte count the finish script printed.

 @param stdout - finish script output

 @returns byte count

 @throws Error when the output names no byte count

 @example
 ```ts
 parseWindowsBaseReadySize('BASE_READY 4096\n'); // 4096
 ```
 */
export function parseWindowsBaseReadySize(stdout: string,): number {
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (!trimmed.startsWith('BASE_READY ',))
      continue;
    /**
     Count after the marker.
     */
    const size = Number(trimmed.slice('BASE_READY '.length,)
      .trim(),);
    if (Number.isInteger(size,) && (size > 0))
      return size;
  }
  throw new Error(`finishing the Windows base printed no byte count: ${stdout.trim()}`,);
}

//region Install constants

/**
 Millisecond bound of one PowerShell Direct look.
 */
export const DIRECT_LOOK_MILLISECONDS: number = 240_000;

/**
 How long a base install may take, start to PowerShell Direct answer, in
 milliseconds. The evidence page's install answered after 9 minutes 39
 seconds on a slow trial machine and after about 2 and a half minutes on the
 real one; the bound leaves room for a slower disk.
 */
export const WINDOWS_BASE_INSTALL_BOUND_MILLISECONDS: number = 1_800_000;

/**
 Seconds the boot key may be pressed for at most, twice a second, and only
 while the install disk has not grown past 64 MiB. Measured on 2026-12-26 on
 the real computer: the UEFI disc boot prompt can appear after 10 s, while a
 20 s loop of Enters pressed Windows Setup's Cancel button once the prompt had
 passed and left the machine at the "Are you sure you want to quit?" dialog
 with its disk at 10% complete. Stopping at the first disk write keeps Enters
 off Setup's progress screen.
 */
export const WINDOWS_BOOT_KEY_SECONDS: number = 60;

/**
 Disk bytes past which the maker empties both disc drives and boots the hard
 disk first, so Setup's first reboot cannot wait at a disc. Measured on
 2026-12-26: Setup's first reboot stalled at the evaluation ISO's
 `Press any key` prompt, with the install disk at about 9.4 GB; the maker
 changes the boot order at 1 GiB, long after WinPE booted from the disc and
 before that reboot. Zero leaves the discs and boot order alone.
 */
export const WINDOWS_DISC_RELEASE_BYTES = 1_073_741_824;

/**
 Memory of the base installation machine, in gibibytes, the size the trial's
 Windows machine had.
 */
export const WINDOWS_INSTALL_MEMORY_GIB: number = 4;

/**
 Processors of the base installation machine, the count the trial's Windows
 machine had.
 */
export const WINDOWS_INSTALL_VCPUS: number = 4;

/**
 Seconds without the install disk growing and without a PowerShell Direct
 answer before the maker takes a thumbnail picture of the machine and says
 what it waits for. A stretch this long inside Windows Setup is a stall; the
 evidence page's install answered PowerShell Direct 2 min 36 s after the
 machine started and its disk then grew every few seconds.
 */
export const WINDOWS_STALL_SECONDS = 90;

//endregion Install constants

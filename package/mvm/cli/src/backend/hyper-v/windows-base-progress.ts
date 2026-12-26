/**
 What one PowerShell Direct look of the Windows base install answered, and the
 thumbnail picture the host saves when the install stalls: parsed here and
 copied into mvm's local data folder for the person.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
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
/**
 Look that PowerShell Direct answered with a computer name.
 */
type WindowsReadyLook = {
  readonly kind: 'ready';
  readonly computer: string;
};

/**
 Look that found the machine gone.
 */
type WindowsGoneLook = {
  readonly kind: 'gone';
};

/**
 Look whose wait ended without an answer.
 */
type WindowsWaitingLook = {
  readonly kind: 'waiting';
  readonly seconds: number;
};

/**
 Look that printed none of the markers.
 */
type WindowsQuietLook = {
  readonly kind: 'quiet';
};

export type WindowsDirectLook =
  | WindowsReadyLook
  | WindowsGoneLook
  | WindowsWaitingLook
  | WindowsQuietLook;

/**
 What the look's stall lines say, when any.

 @example
 ```ts
 parseWindowsStallLines('STALL_WAITING 95\nPICTURE C:\\a.png\n');
 // { picturePath: 'C:\\a.png', stallSeconds: 95 }
 ```
 */
export type WindowsStallLines = {
  readonly stallSeconds?: number;
  readonly picturePath?: string;
  readonly pictureFailed?: string;
};

/**
 Reads what one PowerShell Direct look answered.

 @param stdout - look script output

 @returns the look's kind and its numbers

 @example
 ```ts
 parseWindowsDirectLook('DIRECT_WAITING 4\n');
 // { kind: 'waiting', seconds: 4 }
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
        kind: 'waiting',
        seconds: numberAfterMark('DIRECT_WAITING ',),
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
 parseWindowsStallLines('STALL_WAITING 95\n');
 // { stallSeconds: 95 }
 ```
 */
export function parseWindowsStallLines(stdout: string,): WindowsStallLines {
  /**
   Answers found so far.
   */
  const found: {
    stallSeconds?: number;
    picturePath?: string;
    pictureFailed?: string;
  } = {};
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (trimmed.startsWith('STALL_WAITING ',)) {
      /**
       Seconds waited before the picture.
       */
      const seconds = Number(trimmed.slice('STALL_WAITING '.length,)
        .trim(),);
      if (Number.isFinite(seconds,) && (seconds >= 0))
        found.stallSeconds = seconds;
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
  const base64 = answer.stdout
    .replaceAll(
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
 Memory of the machine that runs the base's first start, in gibibytes, the
 size the trial's Windows machine had.
 */
export const WINDOWS_INSTALL_MEMORY_GIB: number = 4;

/**
 Processors of the machine that runs the base's first start, the count the
 trial's Windows machine had.
 */
export const WINDOWS_INSTALL_VCPUS: number = 4;

/**
 Seconds without a PowerShell Direct answer before the maker takes a thumbnail
 picture of the machine and says what it waits for. First start writes for a
 while before the guest answers; a stretch this long without an answer is a
 stall.
 */
export const WINDOWS_STALL_SECONDS = 90;

//endregion Install constants

//region Build report

/**
 What the offline build script reported: free space before it started and the
 seconds each step took.

 @example
 ```ts
 parseWindowsBuildReport('MVM_FREE_GB 3000.5\nMVM_STEP mount-iso 2.5\n');
 ```
 */
/**
 One timed step of the offline build script.

 @example
 ```ts
 const step = { name: 'apply-image', seconds: 185.4 };
 ```
 */
export type WindowsBuildStep = {
  readonly name: string;
  readonly seconds: number;
};

/**
 What the offline build script reported: free space before it started and the
 seconds each step took.

 @example
 ```ts
 parseWindowsBuildReport('MVM_FREE_GB 3000.5\nMVM_STEP mount-iso 2.5\n');
 ```
 */
export type WindowsBuildReport = {
  readonly freeGib?: number;
  readonly steps: readonly WindowsBuildStep[];
};

/**
 Reads the free-space line and the step timing lines of the build script's
 output.

 @param stdout - build script output

 @returns free space in gibibytes when printed and each timed step

 @example
 ```ts
 parseWindowsBuildReport('MVM_STEP apply-image 185.4\n');
 // { steps: [{ name: 'apply-image', seconds: 185.4 }] }
 ```
 */
export function parseWindowsBuildReport(stdout: string,): WindowsBuildReport {
  /**
   Steps found so far.
   */
  const steps: WindowsBuildStep[] = [];
  /**
   Free space text on C: the script printed, empty when it printed none.
   */
  const freeGibText = (function freeSpace(): string {
    for (const line of stdout.split('\n',)) {
      /**
       Trimmed line.
       */
      const trimmed = line.trim();
      if (!trimmed.startsWith('MVM_FREE_GB '))
        continue;
      /**
       Gibibytes free text the script printed.
       */
      const text = trimmed.slice('MVM_FREE_GB '.length,)
        .trim();
      if (Number.isFinite(Number(text,),))
        return text;
    }
    return '';
  })();
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (!trimmed.startsWith('MVM_STEP ',))
      continue;
    /**
     Name and seconds after the marker.
     */
    const parts = trimmed.slice('MVM_STEP '.length,)
      .trim()
      .split(' ',);
    /**
     Step name.
     */
    const name = parts[0] ?? '';
    /**
     Seconds the step took.
     */
    const seconds = Number(parts[1] ?? '',);
    if ((name !== '') && Number.isFinite(seconds,))
      steps.push({
        name,
        seconds,
      },);
  }
  return {
    ...(freeGibText === '' ? {} : { freeGib: Number(freeGibText,), }),
    steps,
  };
}

//endregion Build report

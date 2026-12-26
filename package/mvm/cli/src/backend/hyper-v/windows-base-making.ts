/**
 Making one Windows base on a Hyper-V host: keeps Microsoft's evaluation ISO
 on the host, installs Windows without a person into a temporary machine from
 that ISO and an answer ISO, watches the install disk and PowerShell Direct,
 takes and keeps a thumbnail picture when neither moves, shuts the guest down,
 finishes the base disk, hashes it, sets it read-only, writes its record and
 stores the base password.

 @module
 */

import { mkdir, writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  removeHostFile,
  writeHostText,
} from '../hosts/host-files.ts';
import { IMAGES, } from '../../registry.ts';
import {
  baseFileNameAtWindows,
  HYPERV_WINDOWS_INSTALL_MACHINE_NAME,
  makeWindowsBasePassword,
  windowsCredentialsPathOf,
  windowsIsoPathOf,
} from './windows-base-facts.ts';
import {
  hostPath,
  makingPathOf,
  recordPathOf,
  type HyperVBaseMaking,
  type HyperVBaseRecord,
} from './base-image-facts.ts';
import {
  hashBaseOnHost,
  markReadOnlyOnHost,
} from './base-image-host.ts';
import { runHostPowerShell, } from './operations.ts';
import { powerShellSingleQuoted, } from './maker-identity.ts';
import { runOnHost, } from '../hosts/ssh-command-run.ts';
import {
  downloadWindowsIsoScript,
  finishWindowsBaseScript,
  installWindowsBaseScript,
  parseWindowsBaseReadySize,
  parseWindowsInstallMachineId,
  pressWindowsBootKeyScript,
  shutdownWindowsGuestScript,
  storeWindowsBaseCredentialsScript,
  waitWindowsDirectScript,
} from './windows-base-scripts.ts';
import { hyperVDataDir, } from './local-paths.ts';

//region Constants

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Computer name the base's guest carries.
 */
export const WINDOWS_BASE_COMPUTER_NAME: string = 'mvm-win-base';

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
 How long PowerShell Direct may take, up to a fresh boot, before a create
 refuses. The trial's clone answered after 33.1 seconds.
 */
export const HYPERV_WINDOWS_DIRECT_MILLISECONDS: number = 180_000;

/**
 Memory of the base installation machine, in gibibytes, the size the trial's
 Windows machine had.
 */
const WINDOWS_INSTALL_MEMORY_GIB = 4;

/**
 Processors of the base installation machine, the count the trial's Windows
 machine had.
 */
const WINDOWS_INSTALL_VCPUS = 4;

/**
 Seconds the boot key is pressed for at most, once per second, and only while
 the install disk has not grown. Measured on 2026-12-26: a 20 s loop of
 Enters pressed Windows Setup's Cancel button after the disc boot prompt had
 passed and left the machine at the "Are you sure you want to quit?" dialog
 with its disk at 10% complete.
 */
const WINDOWS_BOOT_KEY_SECONDS = 10;

/**
 Seconds the guest may take to shut down cleanly.
 */
const WINDOWS_GUEST_SHUTDOWN_SECONDS = 180;

/**
 Seconds without the install disk growing and without a PowerShell Direct
 answer before the maker takes a thumbnail picture of the machine and says
 what it waits for. A stretch this long inside Windows Setup is a stall; the
 evidence page's install answered PowerShell Direct 2 min 36 s after the
 machine started and its disk then grew every few seconds.
 */
export const WINDOWS_STALL_SECONDS = 90;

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
 Milliseconds in one second.
 */
const MS_PER_SECOND = 1_000;

//endregion Constants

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
   Number after a marker, or the fallback when it is missing or not whole.
   */
  const numberAfterMark = function numberAfterMark(marker: string,): number {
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
  };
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

//region Making the base

/**
 Makes one Windows base on the host under the hold.

 @param alias - SSH alias of the host

 @param folder - base folder on the host

 @param now - moment the base is made

 @param onLine - one-line progress sink

 @returns the base path on the host

 @example
 ```ts
 const basePath = await makeWindowsBase({
   alias: 'win-host',
   folder: 'C:\\ProgramData\\mvm\\base',
   now: Date.now(),
   onLine: function say(line) { console.log(line); },
 });
 ```
 */
export async function makeWindowsBase({
  alias,
  folder,
  now,
  onLine,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly now: number;
  readonly onLine: (line: string,) => void;
},): Promise<string> {
  /**
   Moment the making began.
   */
  const startedAt = Date.now();
  /**
   File name of this base.
   */
  const fileName = baseFileNameAtWindows(new Date(now,),);
  /**
   Final base path on the host.
   */
  const finalPath = hostPath({
    parts: [fileName,],
    root: folder,
  },);
  /**
   Record path on the host.
   */
  const recordPath = recordPathOf(finalPath,);
  /**
   Making record path.
   */
  const makingPath = makingPathOf(folder,);
  /**
   Registry entry of the Windows evaluation image.
   */
  const spec = IMAGES.windows;
  if ((spec === undefined) || (spec.osFamily !== 'windows'))
    throw new Error('the image registry has no Windows evaluation image entry',);
  if (spec.integrity.algorithm !== 'sha256')
    throw new Error(`the Windows evaluation image uses a digest mvm cannot check: ${spec.integrity.algorithm}`,);
  onLine(`making the Windows Hyper-V base ${fileName} on host ${alias}`,);
  /**
   Making record written before any download or install.
   */
  const making: HyperVBaseMaking = {
    fileName,
    startedAt: new Date(startedAt,)
      .toISOString(),
  };
  await writeHostText({
    alias,
    os: 'windows',
    path: makingPath,
    text: JSON.stringify(making,),
  },);
  /**
   Path of the kept evaluation ISO on the host.
   */
  const isoPath = windowsIsoPathOf(folder,);
  /**
   What keeping the ISO answered.
   */
  const isoAnswer = await runHostPowerShell({
    alias,
    deadlineMs: 3_600_000,
    script: downloadWindowsIsoScript({
      isoPath,
      sha256: spec.integrity.hex,
      url: spec.url,
    },),
  },);
  if ((isoAnswer.status !== 0)
    || (!((isoAnswer.stdout.includes('ISO_PRESENT',)) || (isoAnswer.stdout.includes('ISO_DOWNLOADED',))))) {
    throw new Error(`keeping the evaluation ISO on host ${alias} failed: ${isoAnswer.stderr
      .trim()} ${isoAnswer.stdout
      .trim()}`,);
  }
  /**
   Password made for this base, never logged or placed on a command line.
   */
  const password = makeWindowsBasePassword();
  /**
   Path of the answer ISO on the host.
   */
  const answerIsoPath = hostPath({
    parts: [`mvm-windows-answer-${String(now,)}.iso`,],
    root: folder,
  },);
  /**
   Answer ISO bytes carrying the answer file with the base's password.
   */
  const answerIso = (await import('./windows-base-answer.ts',)).windowsBaseAnswerIso({
    hostname: WINDOWS_BASE_COMPUTER_NAME,
    password,
  },);
  /**
   Uploads the answer ISO beside the base folder, through scp and not an
   argument.
   */
  await (await import('./create-local-files.ts',)).writeHostBinary({
    alias,
    bytes: answerIso,
    path: answerIsoPath,
  },);
  /**
   Folder of the temporary installation machine.
   */
  const installFolder = hostPath({
    parts: ['mvm-windows-install',],
    root: folder,
  },);
  /**
   Path of the installation disk inside that folder.
   */
  const diskPath = hostPath({
    parts: ['disk.vhdx',],
    root: installFolder,
  },);
  /**
   What the install script answered.
   */
  const installed = await runHostPowerShell({
    alias,
    deadlineMs: 120_000,
    script: installWindowsBaseScript({
      answerIsoPath,
      diskPath,
      folder: installFolder,
      isoPath,
      machineName: HYPERV_WINDOWS_INSTALL_MACHINE_NAME,
      memoryGiB: WINDOWS_INSTALL_MEMORY_GIB,
      vcpus: WINDOWS_INSTALL_VCPUS,
    },),
  },);
  if (installed.status !== 0) {
    throw new Error(`starting the Windows base install on host ${alias} failed with status ${String(installed.status,)}: ${installed.stderr
      .trim()}`,);
  }
  /**
   Hyper-V identifier of the temporary install machine.
   */
  const machineId = parseWindowsInstallMachineId(installed.stdout,);
  onLine(`installing Windows on host ${alias} in machine ${machineId}`,);
  await runHostPowerShell({
    alias,
    deadlineMs: 60_000,
    script: pressWindowsBootKeyScript({
      diskPath,
      machineId,
      seconds: WINDOWS_BOOT_KEY_SECONDS,
    },),
  },);
  /**
   Path of the stall picture on the host.
   */
  const stallPicturePath = hostPath({
    parts: [`mvm-windows-stall-${String(now,)}.png`,],
    root: folder,
  },);
  /**
   Path of the wait script on the host, run as a file because its encoded
   text is longer than the Windows command line accepts.
   */
  const waitScriptPath = hostPath({
    parts: [`mvm-windows-wait-${String(now,)}.ps1`,],
    root: folder,
  },);
  await (await import('./create-local-files.ts',)).writeHostBinary({
    alias,
    bytes: new TextEncoder()
      .encode(
        waitWindowsDirectScript({
          diskPath,
          machineId,
          picturePath: stallPicturePath,
          releaseAfterBytes: WINDOWS_DISC_RELEASE_BYTES,
          stallSeconds: WINDOWS_STALL_SECONDS,
          waitSeconds: DIRECT_LOOK_MILLISECONDS / MS_PER_SECOND,
        },),
      ),
    path: waitScriptPath,
  },);
  /**
   Moment the stall was reported last, so one stall is named once.
   */
  let stallReported = false;
  /**
   Computer name PowerShell Direct answered with.
   */
  const readyName = (await (async function waitForAnswer(): Promise<string> {
    while (Date.now() - startedAt < WINDOWS_BASE_INSTALL_BOUND_MILLISECONDS) {
      /**
       What one PowerShell Direct look answered.
       */
      const look = await runOnHost({
        alias,
        deadlineMs: DIRECT_LOOK_MILLISECONDS + 60_000,
        input: `${password}\n`,
        words: [
          'powershell',
          '-NoProfile',
          '-NonInteractive',
          '-ExecutionPolicy',
          'Bypass',
          '-File',
          powerShellSingleQuoted(waitScriptPath,),
        ],
      },);
      /**
       The look's kind.
       */
      const parsed = parseWindowsDirectLook(look.stdout,);
      /**
       What the stall, picture and disc lines said.
       */
      const lines = parseWindowsStallLines(look.stdout,);
      if (lines.discsReleased !== undefined)
        onLine(`emptied the discs and set the boot order to ${lines.discsReleased} on host ${alias} once the install disk passed ${String(WINDOWS_DISC_RELEASE_BYTES,)} bytes`,);
      if (lines.discsFailed === true)
        onLine(`could not empty the discs or change the boot order on host ${alias}: the install disk passed ${String(WINDOWS_DISC_RELEASE_BYTES,)} bytes`,);
      if (look.stdout.includes('RESTARTED ',))
        onLine(`restarted the install machine on host ${alias} from its disk after emptying the discs`,);
      if ((lines.stallSeconds !== undefined) && (!stallReported)) {
        stallReported = true;
        /**
         Kept copy of the stall picture, empty when it could not be brought over.
         */
        let keptPicture = '';
        if (lines.picturePath !== undefined) {
          try {
            keptPicture = await keepStallPicture({
              alias,
              hostPath: lines.picturePath,
              moment: Date.now(),
            },);
          }
          catch (error: unknown) {
            keptPicture = `could not be brought over: ${caughtValueText(error,)}`;
          }
        }
        onLine(`waiting on host ${alias}: the install disk (${String(lines.stallDiskBytes ?? -1,)} bytes) has not grown and PowerShell Direct has not answered for ${String(lines.stallSeconds,)} s`
          + (keptPicture === '' ? '' : `; thumbnail of the machine saved at ${keptPicture}`)
          + (lines.pictureFailed === undefined ? '' : `; thumbnail failed: ${lines.pictureFailed}`),);
      }
      if (parsed.kind === 'gone')
        throw new Error(`the Windows base install machine ${machineId} on host ${alias} vanished before PowerShell Direct answered`,);
      if (parsed.kind === 'ready')
        return parsed.computer;
      if ((look.status !== 0) && (look.stdout.trim() === '')) {
        tagged({
          tag: makeWindowsBase.name,
          l,
        },)
          .warn(`one PowerShell Direct look on host ${alias} failed with status ${String(look.status,)}: ${look.stderr
            .trim()}`,);
      }
    }
    throw new Error(`Windows Setup on host ${alias} did not answer PowerShell Direct within ${String(WINDOWS_BASE_INSTALL_BOUND_MILLISECONDS / MS_PER_SECOND,)} s`,);
  })());
  onLine(`Windows Setup on host ${alias} answers PowerShell Direct: ${readyName}`,);
  /**
   What the guest shutdown answered.
   */
  const shutdown = await runHostPowerShell({
    alias,
    deadlineMs: 240_000,
    input: `${password}\n`,
    script: shutdownWindowsGuestScript({
      machineId,
      waitSeconds: WINDOWS_GUEST_SHUTDOWN_SECONDS,
    },),
  },);
  if ((shutdown.status !== 0)
    || (!shutdown.stdout.includes('GUEST_OFF',))) {
    onLine(`the installed guest on host ${alias} did not shut down cleanly within ${String(WINDOWS_GUEST_SHUTDOWN_SECONDS,)} s; the finish step turns the machine off`,);
  }
  /**
   What finishing the base disk answered.
   */
  const finished = await runHostPowerShell({
    alias,
    deadlineMs: 300_000,
    script: finishWindowsBaseScript({
      answerIsoPath,
      diskPath,
      finalPath,
      folder: installFolder,
      waitScriptPath,
    },),
  },);
  if (finished.status !== 0) {
    throw new Error(`finishing the Windows base on host ${alias} failed with status ${String(finished.status,)}: ${finished.stderr
      .trim()}`,);
  }
  /**
   Length of the finished base disk on the host.
   */
  const size = parseWindowsBaseReadySize(finished.stdout,);
  /**
   What storing the base's credentials answered.
   */
  const stored = await runHostPowerShell({
    alias,
    deadlineMs: 120_000,
    input: `${password}\n`,
    script: storeWindowsBaseCredentialsScript({
      path: windowsCredentialsPathOf(folder,),
    },),
  },);
  if ((stored.status !== 0)
    || (!stored.stdout.includes('CREDENTIALS_STORED',))) {
    throw new Error(`keeping the Windows base password on host ${alias} failed: ${stored.stderr
      .trim()}`,);
  }
  await markReadOnlyOnHost({
    alias,
    deadlineMs: 120_000,
    file: finalPath,
  },);
  /**
   Checksum of the finished base disk on the host.
   */
  const hostSha = await hashBaseOnHost({
    alias,
    deadlineMs: 1_800_000,
    file: finalPath,
  },);
  /**
   Record of the finished base.
   */
  const record: HyperVBaseRecord = {
    fileName,
    madeAt: new Date(now,)
      .toISOString(),
    sha256: hostSha,
    size,
  };
  await writeHostText({
    alias,
    os: 'windows',
    path: recordPath,
    text: JSON.stringify(record,),
  },);
  await removeHostFile({
    alias,
    os: 'windows',
    path: makingPath,
  },);
  /**
   Seconds the making took, to one decimal place.
   */
  const seconds = ((Date.now() - startedAt) / MS_PER_SECOND)
    .toFixed(
    1,
    );
  onLine(`made the Windows Hyper-V base ${fileName} on host ${alias} in ${seconds} s`,);
  return finalPath;
}

//endregion Making the base

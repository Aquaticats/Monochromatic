/**
 The one read-only Windows base disk Windows machines under Hyper-V on a host
 stand on: Windows Server 2025 Standard Evaluation, installed without a person
 and without a click from Microsoft's evaluation ISO, which is kept on the host
 as the base's source.

 A caller makes a base while holding the host and lets others wait in one
 line; a base older than 30 days is renewed and a base whose 180-day
 evaluation clock has run out is refused. The password made for each base is
 kept in the base folder, readable by the account that runs mvm alone, and
 travels to the host on standard input only.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  hostOsFor,
  type HostEntry,
} from '../hosts/config.ts';
import {
  hostRootFolder,
  removeHostFile,
  writeHostText,
} from '../hosts/host-files.ts';
import {
  acquireHostHold,
  releaseHostHold,
} from '../hosts/host-hold.ts';
import { IMAGES, } from '../../registry.ts';
import {
  baseFileNameAtWindows,
  HYPERV_WINDOWS_BASE_FILE_PREFIX,
  HYPERV_WINDOWS_INSTALL_MACHINE_NAME,
  makeWindowsBasePassword,
  windowsBaseNeedsRenewal,
  windowsBaseRanOut,
  windowsCredentialsPathOf,
  windowsIsoPathOf,
} from './windows-base-facts.ts';
import {
  baseFolderOf,
  hostPath,
  makingPathOf,
  recordPathOf,
  type FoundBase,
  type HyperVBaseMaking,
  type HyperVBaseRecord,
} from './base-image-facts.ts';
import {
  isWholeBase,
  listBaseCandidates,
  markReadOnlyOnHost,
  hashBaseOnHost,
} from './base-image-host.ts';
import { clearHalfMade, removeOldBases, } from './base-image-making.ts';
import { runHostPowerShell, } from './operations.ts';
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
const DIRECT_LOOK_MILLISECONDS = 240_000;

/**
 How long a base install may take, start to PowerShell Direct answer, in
 milliseconds. The evidence page's install answered after 9 minutes 39
 seconds; the bound leaves room for a slower disk.
 */
const WINDOWS_BASE_INSTALL_BOUND_MILLISECONDS = 1_800_000;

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
 Seconds the boot key is pressed for, the trial's own span.
 */
const WINDOWS_BOOT_KEY_SECONDS = 20;

/**
 Seconds the guest may take to shut down cleanly.
 */
const WINDOWS_GUEST_SHUTDOWN_SECONDS = 180;

/**
 Longest wait of one immediate look at the host's hold before the caller tells
 that it waits.
 */
const HOLD_LOOK_WAIT_MS = 1;

/**
 Milliseconds in one second.
 */
const MS_PER_SECOND = 1_000;

//endregion Constants

//region Helpers

/**
 Ignores progress lines when no sink was given.
 */
function ignoreProgressLine(): void {
  // Nothing to report when no progress sink was given.
}

/**
 Whole Windows bases sorted newest record first.

 @param bases - bases found on the host

 @returns whole bases, newest first
 */
function newestWholeFirst(bases: readonly FoundBase[],): readonly FoundBase[] {
  return bases
    .filter(function wholeOnly(candidate,) {
      return isWholeBase(candidate,);
    },)
    .toSorted(function newestFirst(
      left,
      right,
    ) {
      /**
       Moment the left base was made.
       */
      const leftAt = Date.parse(
        left.record
          ?.madeAt
          ?? '',
      );
      /**
       Moment the right base was made.
       */
      const rightAt = Date.parse(
        right.record
          ?.madeAt
          ?? '',
      );
      return rightAt - leftAt;
    },);
}

/**
 Lists the Windows base candidates in the base folder, ignoring Linux bases.

 @param alias - SSH alias of the host

 @param folder - base folder on the host

 @returns Windows base candidates

 @example
 ```ts
 const bases = await listWindowsBaseCandidates({ alias: 'x13-win', folder: 'C:\\ProgramData\\mvm\\base' });
 ```
 */
export async function listWindowsBaseCandidates({
  alias,
  folder,
}: {
  readonly alias: string;
  readonly folder: string;
},): Promise<readonly FoundBase[]> {
  return await listBaseCandidates({
    alias,
    filePrefix: HYPERV_WINDOWS_BASE_FILE_PREFIX,
    folder,
  },);
}

/**
 Tries to take the host's hold with one immediate look, answering whether it
 was free.

 @param alias - SSH alias of the host

 @returns whether the hold was taken at once
 */
async function holdAtOnce({ alias, }: { readonly alias: string; },): Promise<boolean> {
  try {
    await acquireHostHold({
      alias,
      os: 'windows',
      waitMs: HOLD_LOOK_WAIT_MS,
    },);
    return true;
  }
  catch (error: unknown) {
    tagged({
      tag: holdAtOnce.name,
      l,
    },)
      .debug(`the host hold was not free at once: ${caughtValueText(error,)}`,);
    return false;
  }
}

/**
 Holds the host for one maker's whole work, releasing it when the work ends,
 and tells in one line when the caller has to wait.

 @param alias - SSH alias of the host

 @param onLine - one-line progress sink

 @param work - work that runs under the hold

 @returns what the work answered
 */
async function whileHoldingHost<T>({
  alias,
  onLine,
  work,
}: {
  readonly alias: string;
  readonly onLine: (line: string,) => void;
  readonly work: () => Promise<T>;
},): Promise<T> {
  if (!await holdAtOnce({ alias, },)) {
    onLine(`waiting for the Windows Hyper-V base on host ${alias}: another maker holds the host`,);
    await acquireHostHold({
      alias,
      os: 'windows',
    },);
  }
  /**
   Releases the hold when this scope ends.
   */
  await using released = {
    async [Symbol.asyncDispose](): Promise<void> {
      await releaseHostHold({
        alias,
        os: 'windows',
      },);
    },
  };
  return await work();
}

/**
 Checks a whole base against the evaluation clock and answers whether it may
 be used as it stands.

 @param now - moment judged at

 @param record - base's record

 @param alias - SSH alias, for the refusal sentence

 @throws Error when the base's 180-day evaluation clock has run out
 */
function refuseRanOutBase({
  alias,
  now,
  record,
}: {
  readonly alias: string;
  readonly now: number;
  readonly record: HyperVBaseRecord;
},): void {
  /**
   Refusal sentence, empty when the base is still good.
   */
  const ranOut = windowsBaseRanOut({
    madeAt: Date.parse(record.madeAt,),
    now,
  },);
  if (ranOut !== '')
    throw new Error(`${ranOut} (host ${alias})`,);
}

//endregion Helpers

//region Making one Windows base

/**
 Makes one Windows base on the host under the hold: writes the making record,
 keeps the evaluation ISO on the host, installs Windows into a temporary
 machine from that ISO and an answer ISO, waits for PowerShell Direct, shuts
 the guest down, finishes the base disk, hashes it, sets it read-only, writes
 its record and stores the base password.

 @param alias - SSH alias of the host

 @param folder - base folder on the host

 @param now - moment the base is made

 @param onLine - one-line progress sink

 @returns the base path on the host

 @example
 ```ts
 const basePath = await makeWindowsBase({
   alias: 'x13-win',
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
      machineId,
      seconds: WINDOWS_BOOT_KEY_SECONDS,
    },),
  },);
  /**
   Moment PowerShell Direct answered, or undefined while it has not.
   */
  let readyName: string | undefined;
  while (Date.now() - startedAt < WINDOWS_BASE_INSTALL_BOUND_MILLISECONDS) {
    /**
     What one PowerShell Direct look answered.
     */
    const look = await runHostPowerShell({
      alias,
      deadlineMs: DIRECT_LOOK_MILLISECONDS + 60_000,
      input: `${password}\n`,
      script: waitWindowsDirectScript({
        machineId,
        waitSeconds: DIRECT_LOOK_MILLISECONDS / MS_PER_SECOND,
      },),
    },);
    if (look.stdout.includes('VM_GONE',)) {
      throw new Error(`the Windows base install machine ${machineId} on host ${alias} vanished before PowerShell Direct answered`,);
    }
    if (look.stdout.includes('DIRECT_READY',)) {
      readyName = look.stdout
        .split('\n',)
        .find(function readyLine(line,) {
          return line.includes('DIRECT_READY',);
        },)
        ?.trim();
      break;
    }
    if ((look.status !== 0) && (look.stdout.trim() === '')) {
      tagged({
        tag: makeWindowsBase.name,
        l,
      },)
        .warn(`one PowerShell Direct look on host ${alias} failed with status ${String(look.status,)}: ${look.stderr
          .trim()}`,);
    }
  }
  if (readyName === undefined) {
    throw new Error(`Windows Setup on host ${alias} did not answer PowerShell Direct within ${String(WINDOWS_BASE_INSTALL_BOUND_MILLISECONDS / MS_PER_SECOND,)} s`,);
  }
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

//endregion Making one Windows base

//region Answering the base path

/**
 Answers the path of the read-only Windows Hyper-V base disk on a host that is
 there and whole, making it when none stands, clearing what a maker that died
 left, waiting in one line while another maker holds the host, renewing it
 once it is older than 30 days, and refusing one whose evaluation clock ran
 out.

 @param host - host entry whose alias reaches the Windows computer

 @param onLine - sink for one-line progress and waiting messages

 @returns path of the Windows base disk on the host

 @throws Error when the base has run out, the host refuses the download or install, or the host cannot be held or read

 @example
 ```ts
 const path = await windowsBaseOf({ host: entry, onLine: function say(line) { console.log(line); } });
 ```
 */
export async function windowsBaseOf({
  host,
  onLine,
}: {
  readonly host: HostEntry;
  readonly onLine: (line: string,) => void;
},): Promise<string> {
  /**
   SSH alias of the host.
   */
  const { alias, } = host;
  /**
   Host operating system, Windows for the hyper-v backend.
   */
  const os = hostOsFor('hyper-v',);
  /**
   Root folder mvm keeps its own files in on the host.
   */
  const root = hostRootFolder(os,);
  /**
   Folder holding the bases and their records.
   */
  const folder = baseFolderOf(root,);
  /**
   Moment this call judges age at.
   */
  const now = Date.now();
  /**
   Whole Windows bases standing before this call, newest first.
   */
  const whole = newestWholeFirst(await listWindowsBaseCandidates({
    alias,
    folder,
  },),);
  /**
   Newest whole Windows base, when one stands.
   */
  const newest = whole.at(0,);
  if (newest?.record !== undefined) {
    refuseRanOutBase({
      alias,
      now,
      record: newest.record,
    },);
    if (!windowsBaseNeedsRenewal({
      madeAt: Date.parse(newest.record.madeAt,),
      now,
    },))
      return newest.path;
  }
  return await whileHoldingHost({
    alias,
    onLine,
    work: async function underHold(): Promise<string> {
      /**
       Whole Windows bases still standing once the hold is held, after any
       half-made state is cleared.
       */
      const remaining = await clearHalfMade({
        alias,
        filePrefix: HYPERV_WINDOWS_BASE_FILE_PREFIX,
        folder,
        onLine,
      },);
      /**
       Newest whole Windows base after clearing.
       */
      const fresh = newestWholeFirst(remaining,)
        .at(0,);
      if (fresh?.record !== undefined) {
        refuseRanOutBase({
          alias,
          now,
          record: fresh.record,
        },);
        if (!windowsBaseNeedsRenewal({
          madeAt: Date.parse(fresh.record.madeAt,),
          now,
        },))
          return fresh.path;
      }
      /**
       Path of the base this call made.
       */
      const madePath = await makeWindowsBase({
        alias,
        folder,
        now,
        onLine,
      },);
      /**
       File name of the base this call made.
       */
      const madeName = madePath.slice(
        Math.max(
          madePath.lastIndexOf('/',),
          madePath.lastIndexOf('\\',),
        ) + 1,
      );
      await removeOldBases({
        alias,
        fresh: madeName,
        older: remaining,
        onLine,
        root,
      },);
      return madePath;
    },
  },);
}

//endregion Answering the base path

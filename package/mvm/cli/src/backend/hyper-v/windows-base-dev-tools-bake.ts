/**
 Baking one Windows dev-tools base on a Hyper-V host: copy the plain Windows
 base beside it, boot a temporary machine on that copy with the network device
 the downloads need, run the shared Windows dev-tools recipe inside the guest
 over PowerShell Direct with host calls that carry deadlines of their own, shut
 the guest down, and keep the finished disk as a base whose name and record
 carry the recipe digest. A failed or cut-off bake leaves the old bases whole
 and gives back its own machine, disk and folder.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  MS_PER_HOUR,
  MS_PER_MINUTE,
} from '@monochromatic-dev/const-core/ts';

import {
  hostRootFolder,
  removeHostFile,
  writeHostText,
} from '../hosts/host-files.ts';
import {
  baseFolderOf,
  hostPath,
  recordPathOf,
  type HyperVBaseMaking,
  type FoundBase,
} from './base-image-facts.ts';
import {
  hashBaseOnHost,
  inspectCandidate,
  isWholeBase,
  listBaseCandidates,
  markReadOnlyOnHost,
  runPowerShell,
} from './base-image-host.ts';
import { removeOldBases, } from './base-image-making.ts';
import {
  ignoreLine,
  oneHyperVHost,
  removeHostText,
} from './base-image-bake-on-host-helpers.ts';
import { giveBackWindowsAttempt, runHostPowerShellFile, } from './windows-base-attempt.ts';
import { writeHostBinary, } from './create-local-files.ts';
import { parseCreatedMachineId, deadlineDestroyScript, } from './create-scripts.ts';
import { registerDeadlineTaskScript, } from './scheduled-task.ts';
import {
  HYPERV_WINDOWS_BASE_FILE_PREFIX,
  baseFileNameAtWindows,
  windowsBaseNeedsRenewal,
  windowsBaseRanOut,
  windowsCredentialsPathOf,
  windowsToolsMakingPathOf,
} from './windows-base-facts.ts';
import {
  WINDOWS_BASE_COMPUTER_NAME,
  makeWindowsBase,
} from './windows-base-making.ts';
import {
  parseWindowsBaseReadySize,
  WINDOWS_INSTALL_MEMORY_GIB,
  WINDOWS_INSTALL_VCPUS,
} from './windows-base-progress.ts';
import { clearWindowsToolsLeftovers, } from './windows-base-clearing.ts';
import { waitForWindowsMachineDirect, } from './windows-machine-wait.ts';
import {
  windowsToolsBakeCopyScript,
  windowsToolsBakeFinishScript,
  windowsToolsBakeMachineScript,
  windowsToolsInstallGuestScript,
  windowsToolsInstallHostScript,
  windowsToolsShutdownScript,
} from './windows-base-dev-tools-scripts.ts';
import {
  windowsBaseDevToolsRecipeOf,
} from './windows-base-dev-tools-recipe.ts';
import {
  WINDOWS_DEV_TOOLS_INSTALL_SCRIPT_PATH,
} from '../../windows-dev-tools-pins.ts';

//region Constants

/**
 Milliseconds in one second.
 */
const MS_PER_SECOND = 1_000;

/**
 Memory the dev-tools bake guest gets in gibibytes: the local Windows layer's
 bake guest is capped at 6 GiB in `windows-dev-tools-template-definition.ts`
 (`WINDOWS_DEV_TOOLS_BAKE_MEMORY_MIB`), where its archive extraction completed.
 */
const WINDOWS_TOOLS_BAKE_MEMORY_GIB = 6;

/**
 Processors the dev-tools bake guest gets: the local Windows layer's bake guest
 gets 4 (`WINDOWS_DEV_TOOLS_BAKE_VCPUS`).
 */
const WINDOWS_TOOLS_BAKE_VCPUS = WINDOWS_INSTALL_VCPUS;

/**
 Longest the shared dev-tools install script may run inside the guest before the
 bake stops: the local Windows layer allows its script 30 minutes
 (`WINDOWS_DEV_TOOLS_INSTALL_TIMEOUT_MS`).
 */
export const WINDOWS_TOOLS_INSTALL_TIMEOUT_MS: number = 30 * MS_PER_MINUTE;

/**
 Extra time the host call that runs the install script gets past the script's own
 bound, for PowerShell Direct's session and the guest's shutdown request.
 */
const WINDOWS_TOOLS_INSTALL_SLACK_MS = 5 * MS_PER_MINUTE;

/**
 Bound of the host call that pushes and runs the install script: the script's own
 bound plus the session's slack, so the call outlives every script it runs.
 */
const WINDOWS_TOOLS_INSTALL_HOST_DEADLINE_MS: number = WINDOWS_TOOLS_INSTALL_TIMEOUT_MS
  + WINDOWS_TOOLS_INSTALL_SLACK_MS;

/**
 Seconds the guest may take to shut down cleanly after installing the tools.
 */
const WINDOWS_TOOLS_SHUTDOWN_SECONDS = 180;

/**
 Characters of install output kept in the failure sentence.
 */
const INSTALL_OUTPUT_TAIL_CHARS = 2_000;

//endregion Constants

//region Helpers

/**
 Whole bases sorted newest record first.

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
      const leftAt = Date.parse(left.record?.madeAt ?? '',);
      /**
       Moment the right base was made.
       */
      const rightAt = Date.parse(right.record?.madeAt ?? '',);
      return rightAt - leftAt;
    },);
}

/**
 The base file name at the end of a path, under either separator.

 @param path - path to take the last part of

 @returns last path part
 */
function fileNameOf(path: string,): string {
  return path.slice(
    Math.max(
      path.lastIndexOf('/',),
      path.lastIndexOf('\\',),
    ) + 1,
  );
}

/**
 Reads the exit status the install host script printed.

 @param stdout - host script output

 @returns exit status, or undefined when no line named it
 */
function parseToolsInstallExit(stdout: string,): number | undefined {
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (!trimmed.startsWith('MVM_BAKE_INSTALL_EXIT ',))
      continue;
    /**
     Numeric status after the marker.
     */
    const status = Number(trimmed.slice('MVM_BAKE_INSTALL_EXIT '.length,),);
    if (Number.isInteger(status,))
      return status;
  }
  return undefined;
}

//endregion Helpers

//region Baking

/**
 Bakes one Windows dev-tools base disk on a Hyper-V host over the newest whole
 plain Windows base, renewing the plain base first only when none stands, it is
 older than the renewal age, or its evaluation clock ran out.

 @param alias - SSH alias of the host, or omitted for the one hyper-v host

 @param now - moment the new base is named for, defaulting to the clock

 @param onLine - one-line progress sink

 @returns final base path on the host

 @throws Error when no lock file stands, the plain base cannot be made, or the bake fails

 @example
 ```ts
 const path = await bakeWindowsBaseDevTools({ alias: 'x13-win', onLine: console.log });
 ```
 */
export async function bakeWindowsBaseDevTools({
  alias: givenAlias,
  now = Date.now(),
  onLine = ignoreLine,
}: {
  readonly alias?: string;
  readonly now?: number;
  readonly onLine?: (line: string,) => void;
} = {},): Promise<string> {
  /**
   Moment the bake began.
   */
  const startedAt = Date.now();
  /**
   Host alias to use.
   */
  const alias = givenAlias ?? await oneHyperVHost();
  /**
   Root folder mvm keeps its files in.
   */
  const root = hostRootFolder('windows',);
  /**
   Base folder on the host.
   */
  const folder = baseFolderOf(root,);
  /**
   Credentials file path on the host.
   */
  const credentialsPath = windowsCredentialsPathOf(folder,);
  /**
   Whole Windows bases standing before this bake.
   */
  const whole = newestWholeFirst(await listBaseCandidates({
    alias,
    filePrefix: HYPERV_WINDOWS_BASE_FILE_PREFIX,
    folder,
  },),);
  await clearWindowsToolsLeftovers({
    alias,
    folder,
    onLine,
  },);
  /**
   Newest whole plain Windows base standing.
   */
  const newestPlain = whole
    .filter(function plainOnly(candidate,) {
      return candidate.record
        ?.digest
        === undefined;
    },)
    .at(0,);
  /**
   Whether a fresh plain base must be made before the layer.
   */
  const plainNeedsMaking = (newestPlain?.record === undefined)
    || windowsBaseNeedsRenewal({
      madeAt: Date.parse(newestPlain.record.madeAt,),
      now,
    },)
    || (windowsBaseRanOut({
      madeAt: Date.parse(newestPlain.record.madeAt,),
      now,
    },) !== '');
  /**
   Whole plain base the layer copies.
   */
  const plain: FoundBase = plainNeedsMaking
    ? await (async function makePlain(): Promise<FoundBase> {
      /**
       Path of the plain base just made.
       */
      const madePath = await makeWindowsBase({
        alias,
        folder,
        now,
        onLine,
      },);
      /**
       File name of the plain base just made.
       */
      const madeName = fileNameOf(madePath,);
      /**
       Candidate the inspection reads.
       */
      const inspected = await inspectCandidate({
        alias,
        fileName: madeName,
        folder,
      },);
      return inspected;
    })()
    : newestPlain;
  if (plain.record === undefined)
    throw new Error(`the plain Windows base ${plain.fileName} on host ${alias} has no whole record to bake the dev-tools layer over`,);
  /**
   Recipe for this plain base, or the sentinel when no lock file stands.
   */
  const recipe = await windowsBaseDevToolsRecipeOf({
    plain: {
      fileName: plain.fileName,
      size: plain.record.size,
    },
  },);
  if ((typeof recipe) === 'symbol')
    throw new Error('no chromapm.lock.json was found, so no Hyper-V Windows dev-tools base can be baked',);
  /**
   Tool base of this digest that already stands whole.
   */
  const existing = whole.find(function sameDigest(candidate,) {
    return candidate.record
      ?.digest
      === recipe.digest;
  },);
  if (existing !== undefined) {
    onLine(`a Windows dev-tools base for recipe digest ${recipe.digest} already stands as ${existing.fileName} on host ${alias}`,);
    return existing.path;
  }
  /**
   File name of the new base, carrying its recipe digest.
   */
  const fileName = baseFileNameAtWindows(
    new Date(now,),
    recipe.digest,
  );
  /**
   Final path of the new base on the host.
   */
  const finalPath = hostPath({
    parts: [fileName,],
    root: folder,
  },);
  /**
   Record path of the new base.
   */
  const recordPath = recordPathOf(finalPath,);
  /**
   Work folder this bake owns, under the base folder so cleanup may touch it.
   */
  const workFolder = hostPath({
    parts: [`mvm-windows-tools-${String(now,)}`,],
    root: folder,
  },);
  /**
   Disk inside the work folder the bake machine runs on.
   */
  const diskPath = hostPath({
    parts: ['disk.vhdx',],
    root: workFolder,
  },);
  /**
   Folder holding the bake machine's own files.
   */
  const machineFolder = hostPath({
    parts: ['machine',],
    root: workFolder,
  },);
  /**
   Making record path of this dev-tools bake.
   */
  const makingPath = windowsToolsMakingPathOf(folder,);
  onLine(`baking the Windows dev-tools base ${fileName} on host ${alias} over ${plain.fileName}`,);
  /**
   Whether the finished base stood whole with its record.
   */
  const standing = { record: false, };
  /**
   Giving back everything this bake owns when it leaves before the base stood.
   */
  await using givenBack = {
    async [Symbol.asyncDispose](): Promise<void> {
      if (standing.record)
        return;
      await giveBackWindowsAttempt({
        alias,
        folder,
        onLine,
        paths: {
          diskPath,
          finalPath,
          machineFolder,
          recordPath,
          workFolder,
        },
      },);
      try {
        await removeHostFile({
          alias,
          os: 'windows',
          path: makingPath,
        },);
      }
      catch (error: unknown) {
        onLine(`removing the dev-tools making record ${makingPath} on host ${alias} failed: ${caughtValueText(error,)}`,);
      }
    },
  };
  /**
   Making record written before any copy, machine or install.
   */
  const making: HyperVBaseMaking = {
    diskPath,
    fileName,
    machineFolder,
    startedAt: new Date(startedAt,)
      .toISOString(),
    workFolder,
  };
  await writeHostText({
    alias,
    os: 'windows',
    path: makingPath,
    text: JSON.stringify(making,),
  },);
  onLine(`about to copy the plain Windows base ${plain.path} to ${diskPath} on host ${alias}`,);
  /**
   What the copy script answered.
   */
  const copied = await runPowerShell({
    alias,
    deadlineMs: 10 * MS_PER_MINUTE,
    script: windowsToolsBakeCopyScript({
      diskPath,
      plainPath: plain.path,
    },),
  },);
  if ((copied.status !== 0) || (!copied.stdout
    .includes('COPY_OK',)))
    throw new Error(`copying the plain Windows base ${plain.fileName} for the dev-tools bake on host ${alias} failed with status ${String(copied.status,)}: ${copied.stdout
      .trim()}`,);
  /**
   Name Hyper-V shows for the bake machine.
   */
  const machineName = `mvm-hv-wtools-${String(now,)}`;
  onLine(`about to start the Windows dev-tools bake machine ${machineName} on ${diskPath} on host ${alias}`,);
  /**
   What the machine script answered.
   */
  const started = await runPowerShell({
    alias,
    deadlineMs: 120_000,
    script: windowsToolsBakeMachineScript({
      diskPath,
      folder: machineFolder,
      machineName,
      memoryGiB: WINDOWS_TOOLS_BAKE_MEMORY_GIB,
      vcpus: WINDOWS_TOOLS_BAKE_VCPUS,
    },),
  },);
  if (started.status !== 0)
    throw new Error(`starting the Windows dev-tools bake machine on host ${alias} failed with status ${String(started.status,)}: ${started.stdout
      .trim()}`,);
  /**
   Hyper-V identifier of the bake machine.
   */
  const machineId = parseCreatedMachineId(started.stdout,);
  onLine(`the Windows dev-tools bake machine ${machineId} runs on host ${alias}`,);
  /**
   Destroy script the deadline task runs when the bake is cut off.
   */
  const destroyPath = hostPath({
    parts: ['destroy.ps1',],
    root: workFolder,
  },);
  await writeHostText({
    alias,
    os: 'windows',
    path: destroyPath,
    text: deadlineDestroyScript({
      folder: machineFolder,
      machineId,
    },),
  },);
  /**
   Deadline instant of the bake machine, as long as the local Windows layer's
   bake unit allows its bake.
   */
  const deadlineIso = new Date(now + MS_PER_HOUR,)
    .toISOString();
  /**
   What registering the deadline task answered.
   */
  const registered = await runPowerShell({
    alias,
    deadlineMs: 120_000,
    script: registerDeadlineTaskScript({
      deadlineIso,
      destroyScriptPath: destroyPath,
      machineId,
      workingFolder: folder,
    },),
  },);
  if ((registered.status !== 0) || (!registered.stdout
    .includes('REGISTERED',)))
    throw new Error(`registering the Windows dev-tools bake deadline task on host ${alias} failed with status ${String(registered.status,)}: ${registered.stdout
      .trim()}`,);
  /**
   Computer name PowerShell Direct answered with.
   */
  const answeredName = await waitForWindowsMachineDirect({
    alias,
    computerName: WINDOWS_BASE_COMPUTER_NAME,
    credentialsPath,
    folder: machineFolder,
    machineId,
    name: 'Windows dev-tools bake',
  },);
  onLine(`the Windows dev-tools bake machine on host ${alias} answers PowerShell Direct as ${answeredName}`,);
  /**
   Install script host path inside the work folder.
   */
  const installHostPath = hostPath({
    parts: ['install-dev-tools-host.ps1',],
    root: workFolder,
  },);
  /**
   Host script that copies the recipe script into the guest and runs it there.
   */
  const installHostScript = windowsToolsInstallHostScript({
    credentialsPath,
    innerScript: windowsToolsInstallGuestScript({
      hostScriptPath: hostPath({
        parts: ['install-dev-tools.ps1',],
        root: workFolder,
      },),
      installScriptPath: WINDOWS_DEV_TOOLS_INSTALL_SCRIPT_PATH,
      machineId,
    },),
    scriptBase64: Buffer.from(recipe.script, 'utf8',)
      .toString('base64',),
    scriptPath: hostPath({
      parts: ['install-dev-tools.ps1',],
      root: workFolder,
    },),
  },);
  await writeHostBinary({
    alias,
    bytes: new TextEncoder()
      .encode(installHostScript,),
    path: installHostPath,
  },);
  onLine(`about to install the Windows dev tools inside the bake machine on host ${alias}`,);
  /**
   What the host call that runs the install script answered.
   */
  const installed = await runHostPowerShellFile({
    alias,
    deadlineMs: WINDOWS_TOOLS_INSTALL_HOST_DEADLINE_MS,
    path: installHostPath,
  },);
  for (const line of installed.stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (trimmed.startsWith('mvm dev tools:',))
      onLine(trimmed,);
  }
  /**
   Exit status the install script returned.
   */
  const installExit = parseToolsInstallExit(installed.stdout,);
  if ((installed.status !== 0) || (installExit !== 0)) {
    /**
     Combined install output, bounded for a readable error.
     */
    const output = `${installed.stderr}\n${installed.stdout}`.trim();
    /**
     Last part of that output.
     */
    const tail = (output.length > INSTALL_OUTPUT_TAIL_CHARS) ? output.slice(-INSTALL_OUTPUT_TAIL_CHARS) : output;
    throw new Error(`installing the Windows dev tools in the bake machine on host ${alias} failed: host status ${String(installed.status,)} and install exit ${String(installExit,)}. The old bases stay whole. Last output: ${tail}`,);
  }
  onLine(`the Windows dev tools are installed in the bake machine on host ${alias}; about to shut it down`,);
  /**
   What shutting the bake guest down answered.
   */
  const shutdown = await runPowerShell({
    alias,
    deadlineMs: 240_000,
    script: windowsToolsShutdownScript({
      credentialsPath,
      machineId,
      waitSeconds: WINDOWS_TOOLS_SHUTDOWN_SECONDS,
    },),
  },);
  if ((shutdown.status !== 0) || (!shutdown.stdout
    .includes('GUEST_OFF',)))
    onLine(`the bake guest on host ${alias} did not confirm its stop within ${String(WINDOWS_TOOLS_SHUTDOWN_SECONDS,)} s; the finish step turns the machine off`,);
  onLine(`about to remove the bake machine in ${machineFolder}, move ${diskPath} to ${finalPath}, and delete the work folder ${workFolder} on host ${alias}`,);
  /**
   What finishing the base disk answered.
   */
  const finished = await runPowerShell({
    alias,
    deadlineMs: 300_000,
    script: windowsToolsBakeFinishScript({
      diskPath,
      finalPath,
      machineId,
      workFolder,
    },),
  },);
  if (finished.status !== 0)
    throw new Error(`finishing the Windows dev-tools base on host ${alias} failed with status ${String(finished.status,)}: ${finished.stdout
      .trim()}`,);
  /**
   Size of the finished base disk on the host.
   */
  const size = parseWindowsBaseReadySize(finished.stdout,);
  onLine(`about to mark ${finalPath} read-only and hash it on host ${alias}`,);
  await markReadOnlyOnHost({
    alias,
    deadlineMs: 120_000,
    file: finalPath,
  },);
  /**
   SHA-256 of the finished base disk on the host.
   */
  const sha256 = await hashBaseOnHost({
    alias,
    deadlineMs: 1_800_000,
    file: finalPath,
  },);
  await writeHostText({
    alias,
    os: 'windows',
    path: recordPath,
    text: JSON.stringify({
      digest: recipe.digest,
      fileName,
      madeAt: new Date(now,)
        .toISOString(),
      sha256,
      size,
    },),
  },);
  standing.record = true;
  onLine(`about to remove the dev-tools making record ${makingPath} on host ${alias}`,);
  await removeHostText({
    alias,
    path: makingPath,
  },);
  /**
   Whole bases standing after this bake, without the new one.
   */
  const olderNow = (await listBaseCandidates({
    alias,
    filePrefix: HYPERV_WINDOWS_BASE_FILE_PREFIX,
    folder,
  },))
    .filter(function otherBase(candidate,) {
      return isWholeBase(candidate,) && (candidate.fileName !== fileName);
    },);
  await removeOldBases({
    alias,
    fresh: fileName,
    freshIsPlain: false,
    keepingDigest: recipe.digest,
    older: olderNow,
    onLine,
    root,
  },);
  /**
   Seconds the bake took, to one decimal place.
   */
  const seconds = ((Date.now() - startedAt) / MS_PER_SECOND)
    .toFixed(
    1,
    );
  onLine(`made the Windows dev-tools base ${fileName} on host ${alias} in ${seconds} s`,);
  return finalPath;
}

//endregion Baking

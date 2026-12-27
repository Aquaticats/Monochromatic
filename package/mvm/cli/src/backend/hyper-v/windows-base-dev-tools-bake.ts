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
  hostRootFolder,
  removeHostFile,
  writeHostText,
} from '../hosts/host-files.ts';
import {
  hostPath,
  recordPathOf,
  type HyperVBaseMaking,
  type FoundBase,
} from './base-image-facts.ts';
import {
  inspectCandidate,
  isWholeBase,
  listBaseCandidates,
} from './base-image-host.ts';
import { removeOldBases, } from './base-image-making.ts';
import { removeHostText, } from './base-image-bake-on-host-helpers.ts';
import { giveBackWindowsAttempt, } from './windows-base-attempt.ts';
import {
  HYPERV_WINDOWS_BASE_FILE_PREFIX,
  baseFileNameAtWindows,
  windowsBaseNeedsRenewal,
  windowsBaseRanOut,
  windowsCredentialsPathOf,
  windowsToolsMakingPathOf,
} from './windows-base-facts.ts';
import { makeWindowsBase, } from './windows-base-making.ts';
import { clearWindowsToolsLeftovers, } from './windows-base-clearing.ts';
import {
  windowsBaseDevToolsRecipeOf,
} from './windows-base-dev-tools-recipe.ts';
import {
  fileNameOf,
  newestWholeFirst,
} from './windows-base-dev-tools-bake-helpers.ts';
import { MS_PER_SECOND, } from './windows-base-dev-tools-bake-constants.ts';
import {
  copyWindowsToolsBakeDisk,
  startWindowsToolsBakeMachine,
} from './windows-base-dev-tools-bake-machine.ts';
import { installWindowsToolsInBakeMachine, } from './windows-base-dev-tools-bake-install.ts';
import {
  finishWindowsToolsBase,
  shutDownWindowsToolsBakeGuest,
} from './windows-base-dev-tools-bake-finish.ts';
//region Baking

/**
 Bakes one Windows dev-tools base on the host after its lock state is known.

 @param alias - SSH alias of the host

 @param folder - base folder on the host

 @param now - moment the new base is named for

 @param onLine - one-line progress sink

 @param root - folder holding the lock file, the environment's when absent

 @param startedAt - moment the bake began

 @returns final base path on the host

 @throws Error when no lock file stands, the plain base cannot be made, or the bake fails

 @example
 ```ts
 await bakeWindowsBaseDevToolsOnHost({ alias: 'x13-win', folder, now: Date.now(), onLine, startedAt: Date.now() });
 ```
 */
export async function bakeWindowsBaseDevToolsOnHost({
  alias,
  folder,
  now,
  onLine,
  root: givenRoot,
  startedAt,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly now: number;
  readonly onLine: (line: string,) => void;
  readonly root?: string;
  readonly startedAt: number;
},): Promise<string> {
  /**
   Root folder mvm keeps its files in.
   */
  const hostRoot = hostRootFolder('windows',);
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
    .find(function plainOnly(candidate,) {
      return candidate.record
        ?.digest
        === undefined;
    },);
  /**
   Whether a fresh plain base must be made before the layer.
   */
  const plainNeedsMaking = (newestPlain?.record === undefined)
    || windowsBaseNeedsRenewal({
      madeAt: Date.parse(newestPlain.record
        .madeAt,),
      now,
    },)
    || (windowsBaseRanOut({
      madeAt: Date.parse(newestPlain.record
        .madeAt,),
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
      size: plain.record
        .size,
    },
    ...((givenRoot === undefined) ? {} : { root: givenRoot, }),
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
  const fileName = baseFileNameAtWindows({
    digest: recipe.digest,
    madeAt: new Date(now,),
  },);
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
  await copyWindowsToolsBakeDisk({
    alias,
    diskPath,
    onLine,
    plain,
  },);
  /**
   Machine identifier and answered name the starting step proved.
   */
  const machine = await startWindowsToolsBakeMachine({
    alias,
    credentialsPath,
    diskPath,
    folder,
    machineFolder,
    now,
    onLine,
    workFolder,
  },);
  await installWindowsToolsInBakeMachine({
    alias,
    credentialsPath,
    machineId: machine.machineId,
    onLine,
    recipeScript: recipe.script,
    workFolder,
  },);
  onLine(`the Windows dev tools are installed in the bake machine on host ${alias}; about to shut it down`,);
  await shutDownWindowsToolsBakeGuest({
    alias,
    credentialsPath,
    machineId: machine.machineId,
  },);
  await finishWindowsToolsBase({
    alias,
    digest: recipe.digest,
    diskPath,
    fileName,
    finalPath,
    machineId: machine.machineId,
    now,
    onLine,
    recordPath,
    workFolder,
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
    root: hostRoot,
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

/**
 Baking one dev-tools base on a Hyper-V host from an existing whole base: copy
 the base beside it, boot a temporary machine that runs the shared recipe from
 a seed ISO, wait for it to power off, and keep the new disk once it is whole.
 */

import {
  MS_PER_HOUR,
  MS_PER_MINUTE,
} from '@monochromatic-dev/const-core/ts';

import {
  hostRootFolder,
  writeHostText,
} from '../hosts/host-files.ts';
import {
  baseFileNameAt,
  baseFolderOf,
  hostPath,
  makingPathOf,
  recordPathOf,
} from './base-image-facts.ts';
import {
  isWholeBase,
  listBaseCandidates,
  runPowerShell,
} from './base-image-host.ts';
import { writeHostBytes, } from './base-image-upload.ts';
import { hyperVBaseRecipeOf, } from './base-image-dev-tools-recipe.ts';
import { baseBakeSeedBytes, } from './base-image-dev-tools-seed.ts';
import {
  bakeMachineCreateScript,
  bakeStatusScript,
  parseBakeWatchAnswer,
} from './base-image-dev-tools-scripts.ts';
import {
  ignoreLine,
  oneHyperVHost,
  removeHostText,
  waitBakeMachineOff,
} from './base-image-bake-on-host-helpers.ts';
import {
  cloudImageUrl,
  currentUbuntuCloudDigest,
} from './base-image-conversion.ts';
import {
  makeBase,
  removeOldBases,
} from './base-image-making.ts';
import {
  clearFailedBake,
  finishBakedBase,
} from './base-image-bake-on-host-register.ts';
import { registerDeadlineTaskScript, } from './scheduled-task.ts';
import {
  deadlineDestroyScript,
  parseCreatedMachineId,
  startMachineScript,
} from './create-scripts.ts';

/**
 Minutes the host may take to read the EFI bake status.
 */
const STATUS_READ_MINUTES = 5;

//region Bake

/**
 Bakes one dev-tools base disk on a Hyper-V host from an existing whole base.

 @param alias - SSH alias of the host, or omitted for the one hyper-v host

 @param now - moment the new base is named for, defaulting to the clock

 @param onLine - one-line progress sink

 @returns final base path on the host

 @throws Error when no base to copy stands, the bake fails, or the host answers badly

 @example
 ```ts
 const path = await bakeHyperVDevToolsBase({ alias: 'x13-win', onLine: console.log });
 ```
 */
export async function bakeHyperVDevToolsBase({
  alias: givenAlias,
  now = Date.now(),
  onLine = ignoreLine,
}: {
  readonly alias?: string;
  readonly now?: number;
  readonly onLine?: (line: string,) => void;
} = {},): Promise<string> {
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
   Current recipe and archives.
   */
  const chosen = await hyperVBaseRecipeOf();
  if ((typeof chosen) === 'symbol')
    throw new Error('no chromapm.lock.json was found, so no Hyper-V dev-tools base can be baked',);
  /**
   Whole bases standing.
   */
  const whole = (await listBaseCandidates({
    alias,
    filePrefix: 'ubuntu-26.04-amd64',
    folder,
  },))
    .filter(function wholeOnly(candidate,) {
      return isWholeBase(candidate,);
    },);
  /**
   Cloud image address Canonical publishes now.
   */
  const cloudImage = cloudImageUrl();
  /**
   Digest of the current Ubuntu cloud image.
   */
  const cloudDigest = await currentUbuntuCloudDigest({ cloudImage, },);
  /**
   Newest plain base standing, matched against the current cloud image below.
   */
  const plainSource = whole
    .filter(function plainOnly(candidate,) {
      return candidate.record
        ?.digest
        === undefined;
    },)
    .toSorted(function newestFirst(
      left,
      right,
    ) {
      /**
       Record of the left base, when one stands.
       */
      const leftRecord = left.record;
      /**
       Moment the left base was made, as text.
       */
      const leftSaved = (leftRecord === undefined) ? '' : leftRecord.madeAt;
      /**
       Moment the left base was made.
       */
      const leftAt = Date.parse(leftSaved,);
      /**
       Record of the right base, when one stands.
       */
      const rightRecord = right.record;
      /**
       Moment the right base was made, as text.
       */
      const rightSaved = (rightRecord === undefined) ? '' : rightRecord.madeAt;
      /**
       Moment the right base was made.
       */
      const rightAt = Date.parse(rightSaved,);
      return rightAt - leftAt;
    },)
    .at(0,);
  /**
   Whether the newest plain base matches the cloud image Canonical offers now.
   */
  /**
   Record of the newest plain base, when one stands.
   */
  const plainRecord = (plainSource === undefined) ? undefined : plainSource.record;
  /**
   Cloud image digest the newest plain base was made from.
   */
  const plainDigest = (plainRecord === undefined) ? '' : (plainRecord.sourceDigest ?? '');
  /**
   Whether the newest plain base matches the cloud image Canonical offers now.
   */
  const plainCurrent = (plainSource !== undefined) && (plainDigest === cloudDigest);
  /**
   Path of the plain base the bake copies.
   */
  const sourcePlainPath = plainCurrent
    ? plainSource.path
    : await makeBase({
      alias,
      cloudImage,
      folder,
      now,
      onLine,
    },);
  /**
   File name of the new base with its recipe digest.
   */
  const fileName = baseFileNameAt({
    digest: chosen.digest,
    madeAt: new Date(now,),
  },);
  /**
   Final path of the new base on the host.
   */
  const basePath = hostPath({
    parts: [fileName,],
    root: folder,
  },);
  /**
   Record path of the new base.
   */
  const recordPath = recordPathOf(basePath,);
  /**
   Bake folder path.
   */
  const bakeFolder = hostPath({
    parts: [`hyper-v-bake-${String(now,)}`,],
    root,
  },);
  /**
   Machine name Hyper-V shows for the bake.
   */
  const machineName = `mvm-hv-bake-${String(now,)}`;
  /**
   Seed ISO path in the bake folder.
   */
  const seedPath = hostPath({
    parts: ['seed.iso',],
    root: bakeFolder,
  },);
  /**
   Destroy script path in the bake folder.
   */
  const destroyPath = hostPath({
    parts: ['destroy.ps1',],
    root: bakeFolder,
  },);
  onLine(`baking the Hyper-V dev-tools base ${fileName} on host ${alias}`,);
  await writeHostText({
    alias,
    os: 'windows',
    path: makingPathOf(folder,),
    text: JSON.stringify({
      fileName,
      startedAt: new Date(now,)
        .toISOString(),
    },),
  },);
  /**
   Whether the bake kept its base.
   */
  const state = { kept: false, };
  try {
    await writeHostBytes({
      alias,
      bytes: baseBakeSeedBytes({
        compiledFiles: chosen.compiledFiles,
        hostname: machineName,
        recipe: chosen.recipe,
      },),
      path: seedPath,
    },);
    /**
     What the bake create script printed.
     */
    const created = await runPowerShell({
      alias,
      deadlineMs: 10 * MS_PER_MINUTE,
      script: bakeMachineCreateScript({
        basePath,
        folder: bakeFolder,
        machineName,
        seedPath,
        sourceBase: sourcePlainPath,
      },),
    },);
    if (created.status !== 0) {
      /**
       Trimmed create output for the failure sentence.
       */
      const output = created.stdout
        .trim();
      throw new Error(`making the Hyper-V base bake machine on host ${alias} failed with status ${String(created.status,)}: ${output}`,);
    }
    /**
     Identifier of the temporary bake machine.
     */
    const machineId = parseCreatedMachineId(created.stdout,);
    /**
     Destroy script that ends the temporary machine and its folder at its deadline.
     */
    const destroyScript = deadlineDestroyScript({
      folder: bakeFolder,
      machineId,
    },);
    await writeHostText({
      alias,
      os: 'windows',
      path: destroyPath,
      text: destroyScript,
    },);
    /**
     Deadline instant of the temporary machine.
     */
    const deadlineIso = new Date(now + MS_PER_HOUR,)
      .toISOString();
    /**
     What registering the deadline task answered.
     */
    const registered = await runPowerShell({
      alias,
      script: registerDeadlineTaskScript({
        deadlineIso,
        destroyScriptPath: destroyPath,
        machineId,
        workingFolder: root,
      },),
    },);
    if ((registered.status !== 0) || (!registered.stdout
      .includes('REGISTERED',))) {
      /**
       Trimmed registration output for the failure sentence.
       */
      const output = registered.stdout
        .trim();
      throw new Error(`registering the base bake deadline task on host ${alias} failed: ${output}`,);
    }
    /**
     What starting the temporary machine answered.
     */
    const started = await runPowerShell({
      alias,
      deadlineMs: MS_PER_MINUTE,
      script: startMachineScript({ machineId, },),
    },);
    if (started.status !== 0) {
      /**
       Trimmed start output for the failure sentence.
       */
      const output = started.stdout
        .trim();
      throw new Error(`starting the Hyper-V base bake machine on host ${alias} failed with status ${String(started.status,)}: ${output}`,);
    }
    if (!await waitBakeMachineOff({
      alias,
      machineId,
    },))
      throw new Error(`the Hyper-V base bake machine on host ${alias} vanished before it powered off`,);
    await runPowerShell({
      alias,
      script: destroyScript,
    },);
    /**
     What the status file read from the base disk answered.
     */
    const statusAnswer = await runPowerShell({
      alias,
      deadlineMs: STATUS_READ_MINUTES * MS_PER_MINUTE,
      script: bakeStatusScript({
        accessFolder: hostPath({
          parts: [`bake-result-${String(now,)}`,],
          root,
        },),
        file: basePath,
      },),
    },);
    /**
     Parsed result and last recipe log lines.
     */
    const outcome = parseBakeWatchAnswer(statusAnswer.stdout,);
    if ((statusAnswer.status !== 0) || (outcome.result === 'TIMEOUT'))
      throw new Error(`the Hyper-V base bake machine on host ${alias} did not report a bake result: ${statusAnswer.stdout
        .trim()}`,);
    if (outcome.result === 'FAILED')
      throw new Error(`the dev-tools recipe failed in the Hyper-V base bake on host ${alias}: ${outcome.lines
        .join(' | ')}`,);
    await finishBakedBase({
      alias,
      basePath,
      digest: chosen.digest,
      fileName,
      madeAt: now,
      recordPath,
    },);
    state.kept = true;
    await removeHostText({
      alias,
      path: makingPathOf(folder,),
    },);
    /**
     Whole bases standing after this bake, without the new one.
     */
    const olderNow = (await listBaseCandidates({
      alias,
      filePrefix: 'ubuntu-26.04-amd64',
      folder,
    },))
      .filter(function otherBase(candidate,) {
        return isWholeBase(candidate,) && (candidate.fileName !== fileName);
      },);
    await removeOldBases({
      alias,
      fresh: fileName,
      freshIsPlain: false,
      keepingDigest: chosen.digest,
      older: olderNow,
      onLine,
      root,
    },);
    onLine(`made the Hyper-V dev-tools base ${fileName} on host ${alias}`,);
    return basePath;
  }
  catch (error: unknown) {
    if (!state.kept)
      await clearFailedBake({
        alias,
        basePath,
        fileName,
        makingPath: makingPathOf(folder,),
        recordPath,
      },);
    throw error;
  }
}

//endregion Bake

/**
 Baking one AWS dev-tools image on a small spot machine of its own: the
 repository's dev-tools recipe run over it, its machine-specific state cleared,
 an image of its disk made with mvm's tags, and the machine destroyed.

 Started detached by a `run-commit` whose region has no fresh image, so the
 person waiting for the run loses no time. One bake runs at a time through the
 provider-neutral lock. A bake that fails or is interrupted removes what it made,
 the image and snapshot included.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  devToolsRecipeOf,
  machineTracesRemovalScript,
} from '../../dev-tools-recipe.ts';
import { withVirtualizationTools, } from '../../dev-tools-virtualization.ts';
import { toolchainLockOnMain, } from '../../toolchain-lock-on-main.ts';
import { claimStoredImageBake, } from '../stored-cloud-images/index.ts';
import { awsCreate, } from './create.ts';
import { awsDestroy, } from './destroy.ts';
import {
  awsBakeMachineNameOf,
  awsStoredImageNameOf,
  awsStoredImageTags,
} from './stored-image-labels.ts';
import {
  createAwsStoredImage,
  deleteAwsStoredImage,
  describeAwsStoredImage,
  listAwsStoredImages,
  type AwsCreatedImage,
} from './stored-image-store.ts';
import {
  NO_AWS_RECORD,
  awsDataDir,
  readAwsRecord,
} from './kept-on-this-computer.ts';
import { runCommitHostMark, } from './run-commit-disk-owner.ts';
import { streamAwsCommand, } from './run-commit-stream.ts';
import { startDetachedProcess, } from '../background-process.ts';
import { repositoryRootFrom, } from '../../repository-root.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Hidden command-line word that runs the AWS dev-tools image bake in its own
 process.
 */
export const INTERNAL_AWS_BAKE_FLAG = '--internal-aws-bake';

/**
 How long a bake machine may live, in the duration `--delete-after` takes. On
 2026-12-25 a run-commit setup installed the dev tools in 378 and 410 seconds,
 * and Google Cloud made an image from a halted guest in about two minutes,
 so an hour covers a slow mirror and the image copy many times over.
 */
export const AWS_BAKE_DELETE_AFTER = '1h';

/**
 Tag text the stand-in guest reads to skip clearing this host's own files in a
 test; no guest program reads it.
 */
const AWS_CLEARING_MARKER = '# mvm-aws-bake-clear';

/**
 Shell script run as root in a bake machine before its image is made: the
 recipe's machine-trace removal, Amazon's SSM agent state, cloud-init's logs and
 seed, then `sync`.
 */
export const AWS_MACHINE_CLEARING_SCRIPT: string = [
  ...machineTracesRemovalScript()
    .split('\n',)
    .filter(function isNoShebang(line,) {
      return !line.startsWith('#!',);
    },),
  AWS_CLEARING_MARKER,
  '# Amazon SSM agent state',
  'rm --recursive --force /var/lib/amazon/ssm /var/log/amazon',
  'if command -v cloud-init >/dev/null 2>&1; then cloud-init clean --logs --seed || true; fi',
  'sync',
  '',
].join('\n',);

//endregion Constants

//region Baking

/**
 What one bake answers.
 */
export type AwsStoredImageBakeOutcome =
  | {
    readonly state: 'baked';
    readonly imageName: string;
    readonly digest: string;
  }
  | {
    readonly state: 'already-running';
  };

/**
 Removes one image this bake made, looking its snapshot ids up when it knows
 only its id or name.

 @param image - what was created, or absent when no id was learned

 @param imageId - Amazon id learned, when any

 @param imageName - name the image carries

 @param region - region the image stands in

 @param rl - logger
 */
async function removeBakeImage({
  image,
  imageId,
  imageName,
  region,
  rl,
}: {
  readonly image?: AwsCreatedImage;
  readonly imageId?: string;
  readonly imageName: string;
  readonly region: string;
  readonly rl: { readonly debug: (message: string,) => void; readonly info: (message: string,) => void; };
},): Promise<void> {
  if (image !== undefined) {
    await deleteAwsStoredImage({
      image: {
        ...image,
        digest: '',
        madeAtMs: 0,
        madeByMvm: true,
        name: image.imageName,
      },
      region,
    },);
    return;
  }
  if (imageId !== undefined) {
    /**
     Image found by its Amazon id.
     */
    const found = await describeAwsStoredImage({
      imageId,
      region,
    },);
    if (found !== undefined) {
      await deleteAwsStoredImage({
        image: found,
        region,
      },);
    }
    return;
  }
  try {
    /**
     Images the listing holds, to find one by name.
     */
    const listed = await listAwsStoredImages(region,);
    /**
     Image with this bake's name.
     */
    const named = listed.find(function sameName(candidate,) {
      return candidate.name === imageName;
    },);
    if (named !== undefined)
      await deleteAwsStoredImage({
        image: named,
        region,
      },);
  }
  catch (error: unknown) {
    rl.debug(`looking for the failed bake's image ${imageName} failed: ${caughtValueText(error,)}`,);
  }
}

/**
 Bakes one AWS dev-tools image in one region, on a small spot machine of its
 own.

 @param nowMs - time the bake starts, in milliseconds since the Unix epoch

 @param region - region the bake machine and image stand in

 * @param rl - logger

 * @param root - repository root holding `chromapm.lock.json`

 * @param signal - abort signal that makes the bake remove what it made

 * @returns the image made, or that another bake already runs
 */
export async function bakeAwsDevToolsImage({
  nowMs = Date.now(),
  region,
  rl: givenLogger,
  root: givenRoot,
  signal,
}: {
  readonly nowMs?: number;
  readonly region: string;
  readonly rl?: {
    readonly debug: (message: string,) => void;
    readonly info: (message: string,) => void;
    readonly error?: (message: string,) => void;
  };
  readonly root?: string;
  readonly signal?: AbortSignal;
},): Promise<AwsStoredImageBakeOutcome> {
  /**
   Logger scoped to this bake.
   */
  const rl = givenLogger ?? tagged({
    tag: bakeAwsDevToolsImage.name,
    l,
  },);
  /**
   Claim on this backend's bake lock.
   */
  const claim = await claimStoredImageBake({
    backend: 'aws',
    directory: awsDataDir(),
    nowMs,
  },);
  if (!claim.claimed) {
    rl.info('an AWS dev-tools image bake is already running in another command; not starting another',);
    return { state: 'already-running', };
  }
  /**
   Root the recipe's lock file is read from.
   */
  const root = givenRoot ?? await repositoryRootFrom(process.cwd(),);
  /**
   Progress this bake made, read by the guard on exit.
   */
  const progress: {
    completed: boolean;
    fullName: string;
    image?: AwsCreatedImage;
    imageId?: string;
    imageName: string;
    machineCreated: boolean;
    shortName: string;
  } = {
    completed: false,
    fullName: '',
    imageName: '',
    machineCreated: false,
    shortName: '',
  };
  /**
   Guard that removes what a failed or interrupted bake left and releases the
 * lock when this scope ends.
   */
  await using _guard = {
    async [Symbol.asyncDispose](): Promise<void> {
      if (!progress.completed) {
        rl.info('the AWS dev-tools image bake did not finish; removing what it made',);
        try {
          await removeBakeImage({
            ...((progress.image === undefined) ? {} : { image: progress.image, }),
            ...((progress.imageId === undefined) ? {} : { imageId: progress.imageId, }),
            imageName: progress.imageName,
            region,
            rl,
          },);
        }
        catch (error: unknown) {
          rl.info(`removing the failed bake's image failed too: ${caughtValueText(error,)}`,);
        }
        if (progress.machineCreated && progress.shortName !== '') {
          try {
            await awsDestroy({ word: progress.shortName, },);
          }
          catch (error: unknown) {
            rl.info(`removing the failed bake's machine failed too: ${caughtValueText(error,)}`,);
          }
        }
      }
      try {
        await claim.release();
      }
      catch (error: unknown) {
        rl.debug(`releasing the AWS bake lock failed: ${caughtValueText(error,)}`,);
      }
    },
  };
  /**
   Throws when the bake was interrupted at this step.
   *
   * @param step - step the bake was at
   */
  function throwIfAborted(step: string,): void {
    if (signal?.aborted === true)
      throw new Error(`the AWS dev-tools image bake was interrupted while ${step}`,);
  }
  throwIfAborted('starting',);
  /**
   Lock on `main` read before the recipe, when the folder has one.
   */
  const fromMain = await toolchainLockOnMain({
    rl,
    root,
  },);
  /**
   The recipe the image installs.
   */
  const recipe = withVirtualizationTools({
    recipe: await devToolsRecipeOf({
      ...fromMain,
      root,
      system: 'ubuntu',
    },),
    system: 'ubuntu',
  },);
  throwIfAborted('reading the recipe',);
  progress.shortName = awsBakeMachineNameOf({
    digest: recipe.digest,
    nowMs,
  },);
  progress.fullName = `${VM_PREFIX}${progress.shortName}`;
  progress.imageName = awsStoredImageNameOf({
    digest: recipe.digest,
    nowMs,
  },);
  rl.info(`starting the AWS dev-tools image bake machine ${progress.fullName} in ${region} on spot`,);
  progress.machineCreated = true;
  await awsCreate({
    deleteAfter: AWS_BAKE_DELETE_AFTER,
    location: region,
    memoryGiB: 4,
    name: progress.shortName,
    vcpus: 2,
  },);
  throwIfAborted('starting the bake machine',);
  /**
   Machine record Amazon's id is read from.
   */
  const record = await readAwsRecord(progress.shortName,);
  if ((record === NO_AWS_RECORD) || (record.instanceId === undefined)) {
    throw new Error(`the bake machine ${progress.fullName} has no record of its Amazon id`,);
  }
  /**
   Exit status the recipe ended with.
   */
  const recipeStatus = await streamAwsCommand({
    name: progress.shortName,
    ...((signal === undefined) ? {} : { signal, }),
    words: [
      'sh',
      '-c',
      recipe.script,
    ],
  },);
  throwIfAborted('running the recipe',);
  if (recipeStatus !== 0)
    throw new Error(`the dev-tools recipe failed on ${progress.fullName} with exit status ${String(recipeStatus,)}`,);
  /**
   Exit status clearing the machine's traces ended with.
   */
  const clearingStatus = await streamAwsCommand({
    name: progress.shortName,
    ...((signal === undefined) ? {} : { signal, }),
    words: [
      'sh',
      '-c',
      AWS_MACHINE_CLEARING_SCRIPT,
    ],
  },);
  throwIfAborted('clearing the bake machine',);
  if (clearingStatus !== 0)
    throw new Error(`clearing machine-specific state on ${progress.fullName} failed with exit status ${String(clearingStatus,)}`,);
  throwIfAborted('making the image',);
  /**
   Image this bake made.
   */
  const image = await createAwsStoredImage({
    digest: recipe.digest,
    imageName: progress.imageName,
    instanceId: record.instanceId,
    madeAtMs: nowMs,
    onCreated: function rememberId(id,) {
      progress.imageId = id;
    },
    region,
    rl,
    ...((signal === undefined) ? {} : { signal, }),
    tags: awsStoredImageTags({
      digest: recipe.digest,
      madeAtMs: nowMs,
    },),
  },);
  progress.image = image;
  rl.info(`made the AWS dev-tools image ${progress.imageName}; ending its bake machine ${progress.fullName}`,);
  await awsDestroy({ word: progress.shortName, },);
  progress.machineCreated = false;
  progress.completed = true;
  rl.info(`baked the AWS dev-tools image ${progress.imageName} with recipe digest ${recipe.digest}`,);
  return {
    digest: recipe.digest,
    imageName: progress.imageName,
    state: 'baked',
  };
}

//endregion Baking

//region Starting and worker

/**
 Environment variable set to `0` to start no dev-tools image bake beside a run,
 for a stand-in guest that has no bake of its own.
 */
export const AWS_BAKE_START_ENV = 'MVM_AWS_BAKE_START';

/**
 Starts one AWS dev-tools image bake in a detached process, so the run that
 needs it loses no time and the bake outlives that run.

 @param region - region the bake machine and image stand in

 * @param rl - logger

 * @param root - repository root, or omitted to read the working folder's

 * @returns whether a process was started
 */
export function startAwsDevToolsImageBake({
  region,
  rl,
  root,
}: {
  readonly region: string;
  readonly rl: {
    readonly debug: (message: string,) => void;
    readonly info: (message: string,) => void;
  };
  readonly root?: string;
}): boolean {
  if ((process.env[AWS_BAKE_START_ENV] ?? '') === '0') {
    rl.debug('MVM_AWS_BAKE_START is 0, so no AWS dev-tools image bake was started',);
    return false;
  }
  /**
   Entry script of this running command, which the detached worker runs again.
   */
  const [, entry,] = process.argv;
  if (entry === undefined) {
    rl.debug('no entry script name, so no AWS dev-tools image bake was started',);
    return false;
  }
  startDetachedProcess({
    args: [
      entry,
      INTERNAL_AWS_BAKE_FLAG,
      JSON.stringify({
        ...((root === undefined) ? {} : { root, }),
        region,
      },),
    ],
    executable: process.execPath,
  },);
  rl.info(`started an AWS dev-tools image bake in the background for ${region}`,);
  return true;
}

/**
 Runs the detached worker one hidden command line names.

 * @param taskJson - JSON object naming the region and optional root

 * @throws Error when the task names no region

 * @example
 ```ts
 await runAwsBakeWorker({ taskJson: '{"region":"us-east-1"}' });
 ```
 */
export async function runAwsBakeWorker({
  taskJson,
}: {
  readonly taskJson: string;
},): Promise<void> {
  /**
   Parsed task.
   */
  const parsed: unknown = JSON.parse(taskJson,);
  if ((typeof parsed) !== 'object') throw new Error('the AWS bake task is not an object',);
  if (parsed === null) throw new Error('the AWS bake task is not an object',);
  /**
   Region and root of the task.
   */
  const task = parsed as { readonly region?: unknown; readonly root?: unknown; };
  if ((typeof task.region) !== 'string') throw new Error('the AWS bake task is missing its region',);
  /**
   Aborted by a termination signal, so the bake removes what it made.
   */
  const abort = new AbortController();
  /**
   Handles one termination signal.
   */
  function onSignal(): void {
    abort.abort();
  }
  process.on(
    'SIGINT',
    onSignal,
  );
  process.on(
    'SIGTERM',
    onSignal,
  );
  try {
    await bakeAwsDevToolsImage({
      region: task.region,
      ...((typeof task.root) === 'string' ? { root: task.root, } : {}),
      signal: abort.signal,
    },);
  }
  finally {
    process.off(
      'SIGINT',
      onSignal,
    );
    process.off(
      'SIGTERM',
      onSignal,
    );
  }
}

//endregion Starting and worker

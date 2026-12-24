/**
 Baking one Google Cloud dev-tools image: one small spot machine from the plain
 Ubuntu family, or from the stored plain CachyOS image for the CachyOS one (made
 first when no fresh one is stored), the repository's dev-tools recipe run over it as `run-commit`
 reaches a machine, the machine's own state cleared, the guest halted, an image
 of its boot disk made with mvm's label, time and digest, and the machine
 destroyed. The machine is given an end at its create
 (`BAKE_HELPER_MAX_RUN_SECONDS`), so a bake that is killed leaves neither it nor
 its disk for longer than that.

 One bake of each system runs at a time through the provider-neutral lock. A bake
 that fails or is interrupted removes what it made, the image included. The
 image is a global Compute Engine resource and is used from any zone; see
 `package/mvm/cli/doc/what-a-baked-dev-tools-image-in-google-cloud-is.md`.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  devToolsRecipeOf,
  type DevToolsRecipe,
} from '../../dev-tools-recipe.ts';
import { toolchainLockOnMain, } from '../../toolchain-lock-on-main.ts';
import { claimStoredImageBake, } from '../stored-cloud-images/index.ts';
import { gcloudNetworkRoute, } from './config.ts';
import { createGcloudIapNatGate, } from './iap-nat-gate.ts';
import type { GcloudLog, } from './machine-presence.ts';
import { repositoryRootFrom, } from '../../repository-root.ts';
import {
  resolveGcloudProject,
  type GcloudProject,
} from './runner.ts';
import {
  gcloudDataDir,
  readGcloudPublicKey,
} from './ssh-key.ts';
import {
  createBakeImage,
  createBakeMachine,
  chooseBakeZone,
  waitForBakeMachine,
} from './stored-image-bake-steps.ts';
import { waitForBakeMachineHalt, } from './stored-image-bake-halt.ts';
import { throwIfAborted, } from './stored-image-bake-failure.ts';
import { removeBakeResources, } from './stored-image-bake-removal.ts';
import {
  bakeMachineNameOf,
  storedImageLabels,
  storedImageNameOf,
} from './stored-image-labels.ts';
import {
  CACHYOS_MACHINE_CLEARING_SCRIPT,
  clearBakeMachine,
  runRecipeOnBakeMachine,
} from './stored-image-guest-steps.ts';
import { gcloudCachyosImageForCreate, } from './cachyos-image-for-create.ts';
import {
  cachyosDevToolsImageLabels,
  cachyosDevToolsImageNameOf,
} from './cachyos-image-labels.ts';
import type { DevToolsSystem, } from '../../dev-tools-recipe-systems.ts';
import { resolveGcloudZones, } from './zones.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Backend name of the lock one CachyOS dev-tools bake holds, apart from the Ubuntu
 one and the plain CachyOS one.
 */
export const CACHYOS_DEV_TOOLS_BAKE_LOCK_NAME: string = 'gcloud-cachyos-devtools';

/**
 Environment variable naming the repository root the background bake reads its
 recipe from, set by the create that starts the unit.
 */
export const GCLOUD_BAKE_ROOT_ENV: string = 'MVM_GCLOUD_BAKE_ROOT';

/**
 Environment variable naming the zone the background bake starts its machine
 in, set by the create that starts the unit.
 */
export const GCLOUD_BAKE_ZONE_ENV: string = 'MVM_GCLOUD_BAKE_ZONE';

//endregion Constants

//region Shapes

/**
 What one bake call answered.

 @example
 ```ts
 const outcome = await bakeGcloudDevToolsImage({ rl });
 ```
 */
export type GcloudStoredImageBakeOutcome =
  | {
    /**
     The bake made its image and removed its temporary machine.
     */
    readonly state: 'baked';
    /**
     Name of the image made.
     */
    readonly imageName: string;
    /**
     Recipe digest written into the image's labels.
     */
    readonly digest: string;
  }
    | {
      /**
       Another bake already held the backend's bake lock.
       */
      readonly state: 'already-running';
    };

/**
 Everything one bake call may be given: the clock, the recipe or its root, the
 host public key, zone, project, logger and abort signal, most of them for tests.
 */
export type GcloudStoredImageBakeOptions = {
  /**
   Current time in milliseconds since the Unix epoch; defaults to `Date.now()`.
   */
  readonly nowMs?: number;
  /**
   Project the commands run in; defaults to the one gcloud is configured with.
   */
  readonly project?: GcloudProject;
  /**
   Recipe to run instead of the repository's own, for a test that needs none.
   */
  readonly recipe?: DevToolsRecipe;
  /**
   Logger the bake reports through.
   */
  readonly rl?: GcloudLog;
  /**
   Repository root the recipe's lock file is read from.
   */
  readonly root?: string;
  /**
   System the image holds; defaults to Ubuntu.
   */
  readonly system?: DevToolsSystem;
  /**
   Signal that interrupts the bake and makes it remove what it made.
   */
  readonly signal?: AbortSignal;
  /**
   Trimmed host public key line; read from the managed keypair when omitted.
   */
  readonly publicKey?: string;
  /**
   Zone the bake machine starts in; the first selected zone whose region has a
   router and NAT pair, or gets one, when omitted.
   */
  readonly zone?: string;
};

/**
 Progress one bake makes, read by the scope guard that removes what a failed or
 interrupted bake left and releases the lock.

 @example
 ```ts
 const progress: GcloudStoredImageBakeProgress = { completed: false, fullName: '', imageCreated: false, imageName: '', machineCreated: false, zone: '' };
 ```
 */
type GcloudStoredImageBakeProgress = {
  /**
   Whether the bake finished every step and kept its image.
   */
  completed: boolean;
  /**
   Full temporary machine name, which is also its boot disk name.
   */
  fullName: string;
  /**
   Whether this bake may have made an image.
   */
  imageCreated: boolean;
  /**
   Image name this bake makes, or empty text before the recipe is read.
   */
  imageName: string;
  /**
   Whether this bake made, or may have left, its temporary machine.
   */
  machineCreated: boolean;
  /**
   Zone the bake machine stands in.
   */
  zone: string;
};

//endregion Shapes

//region Recipe

/**
 Builds the recipe one bake runs. The Ubuntu image is made from the lock that
 `main` holds when the bake runs, because every checkout's creates boot the
 newest stored image. The CachyOS image keeps the checkout's own lock: its
 create compares recipe digests, and would bake again for a checkout that
 differs from `main`.

 @param rl - logger that says which lock the recipe was read from

 @param root - repository root the bake was started in

 @param system - system the image holds

 @returns the recipe

 @throws Error when the lock cannot be read or lacks a release the recipe needs

 @example
 ```ts
 const recipe = await bakeRecipeOf({ rl, root: '/work/monochromatic', system: 'ubuntu' });
 ```
 */
async function bakeRecipeOf({
  rl,
  root,
  system,
}: {
  readonly rl: GcloudLog;
  readonly root: string;
  readonly system: DevToolsSystem;
},): Promise<DevToolsRecipe> {
  if (system !== 'ubuntu') {
    return await devToolsRecipeOf({
      root,
      system,
    },);
  }
  /**
   The lock's text on `main`, absent when `root` has no `main` to read it from.
   */
  let lockText: string | undefined;
  try {
    lockText = await toolchainLockOnMain({ root, },);
  }
  catch (error: unknown) {
    rl.info(`asking Git for the lock on the branch main failed: ${caughtValueText(error,)}`,);
  }
  if (lockText === undefined) {
    rl.info(`the dev-tools image bake could not read the lock on the branch main of ${root}, so it reads the folder's own lock file`,);
    return await devToolsRecipeOf({
      root,
      system,
    },);
  }
  rl.info(`the dev-tools image bake reads the lock the branch main holds in ${root}`,);
  return await devToolsRecipeOf({
    lockText,
    root,
    system,
  },);
}

//endregion Recipe

//region Bake

/**
 Bakes one Google Cloud dev-tools image: claims the backend's bake lock, reads
 the recipe, creates the small spot machine, waits for SSH, runs the recipe,
 clears the machine's state, halts the guest, makes the labelled image, and
 destroys the machine.

 A bake that fails or is interrupted removes everything it made, and a second
 bake that meets the standing lock answers `already-running`.

 @param nowMs - current time in milliseconds since the Unix epoch, defaulting to this clock

 @param project - project the commands run in, defaulting to gcloud's configured project

 @param recipe - recipe to run instead of the repository's own

 @param rl - logger the bake reports through

 @param root - repository root the recipe's lock file is read from

 @param signal - abort signal that interrupts the bake and removes what it made

 @param system - system the image holds, Ubuntu when omitted

 @param publicKey - trimmed host public key line, read from the managed keypair when omitted

 @param zone - zone the bake machine starts in, checked for a router and NAT pair like every other; the first
 selected zone that has one when omitted

 @returns the image made, or that another bake already runs

 @throws Error when any step fails or the bake is interrupted; what it made is removed first

 @example
 ```ts
 const outcome = await bakeGcloudDevToolsImage({ rl });
 ```
 */
export async function bakeGcloudDevToolsImage({
  nowMs = Date.now(),
  project: givenProject,
  recipe: givenRecipe,
  rl: givenLogger,
  root: givenRoot,
  signal,
  publicKey: givenPublicKey,
  system = 'ubuntu',
  zone: givenZone,
}: GcloudStoredImageBakeOptions = {},): Promise<GcloudStoredImageBakeOutcome> {
  /**
   Logger scoped to this bake.
   */
  const rl = givenLogger
    ?? tagged({
      tag: bakeGcloudDevToolsImage.name,
      l,
    },);
  /**
   Project the commands run in.
   */
  const project = givenProject ?? await resolveGcloudProject();
  /**
   Network route the backend uses.
   */
  const route = gcloudNetworkRoute();
  /**
   Zone the create that started this bake named, when it named one.
   */
  const selectedZone = givenZone
    ?? ((process.env[GCLOUD_BAKE_ZONE_ENV] ?? '').trim() || undefined);
  /**
   Ordered zones the bake may use.
   */
  const zones = (selectedZone === undefined)
    ? await resolveGcloudZones({ project, },)
    : [selectedZone,];
  if (zones.length === 0) {
    throw new Error(`no Google Cloud zone is selected for the dev-tools image bake in project ${project.shortForm}`,);
  }
  /**
   Claim on this backend's bake lock.
   */
  const claim = await claimStoredImageBake({
    backend: (system === 'cachyos') ? CACHYOS_DEV_TOOLS_BAKE_LOCK_NAME : 'gcloud',
    directory: gcloudDataDir(),
    nowMs,
  },);
  if (!claim.claimed) {
    rl.info('a Google Cloud dev-tools image bake is already running in another command; not starting another',);
    return { state: 'already-running', };
  }
  /**
   Progress this bake made, read by the scope guard on exit.
   */
  const progress: GcloudStoredImageBakeProgress = {
    completed: false,
    fullName: '',
    imageCreated: false,
    imageName: '',
    machineCreated: false,
    zone: zones[0] ?? '',
  };
  /**
   Guard that removes what a failed or interrupted bake left and releases the
   lock when this scope ends.
   */
  await using _guard = {
    async [Symbol.asyncDispose](): Promise<void> {
      if ((!progress.completed) && (progress.machineCreated || progress.imageCreated)) {
        rl.info('the dev-tools image bake did not finish; removing what it made',);
        try {
          await removeBakeResources({
            completed: false,
            fullName: progress.fullName,
            imageCreated: progress.imageCreated,
            imageName: progress.imageName,
            machineCreated: progress.machineCreated,
            project,
            rl,
            tolerateFailures: true,
            zone: progress.zone,
          },);
        }
        catch (error: unknown) {
          rl.info(`cleaning up the failed bake failed too: ${caughtValueText(error,)}`,);
        }
      }
      try {
        await claim.release();
      }
      catch (error: unknown) {
        rl.debug(`releasing the bake lock failed: ${caughtValueText(error,)}`,);
      }
    },
  };
  throwIfAborted({
    ...((signal === undefined) ? {} : { signal }),
    step: 'starting',
  },);
  /**
   Recipe to run, read from the repository unless the caller gave one.
   */
  const recipe = givenRecipe ?? await bakeRecipeOf({
    rl,
    root: givenRoot ?? process.env[GCLOUD_BAKE_ROOT_ENV]
      ?? await repositoryRootFrom(process.cwd(),),
    system,
  },);
  throwIfAborted({
    ...((signal === undefined) ? {} : { signal }),
    step: 'reading the recipe',
  },);
  /**
   Plain CachyOS image the CachyOS bake's machine starts from, made now when no
   fresh one is stored; absent for the Ubuntu bake.
   */
  const cachyosImage = (system === 'cachyos')
    ? await gcloudCachyosImageForCreate({
      project,
      rl,
      zones,
    },)
    : undefined;
  throwIfAborted({
    ...((signal === undefined) ? {} : { signal }),
    step: 'getting the plain CachyOS image',
  },);
  progress.fullName = `${VM_PREFIX}${(system === 'cachyos') ? 'cachyos-' : ''}${
    bakeMachineNameOf({
      digest: recipe.digest,
      nowMs,
    },)
  }`;
  progress.imageName = ((system === 'cachyos') ? cachyosDevToolsImageNameOf : storedImageNameOf)({
    digest: recipe.digest,
    nowMs,
  },);
  /**
   Host public key the bake machine accepts.
   */
  const publicKey = givenPublicKey ?? await readGcloudPublicKey();
  /**
   Gate checking the IAP router and NAT pair before the machine is made.
   */
  const gate = await createGcloudIapNatGate({
    project,
    route,
    rl,
  },);
  progress.zone = await chooseBakeZone({
    gate,
    project,
    zones,
  },);
  throwIfAborted({
    ...((signal === undefined) ? {} : { signal }),
    step: 'choosing a zone',
  },);
  rl.info(`starting the dev-tools image bake machine ${progress.fullName} in ${progress.zone} on spot from ${
    (cachyosImage === undefined) ? 'the plain Ubuntu family' : `the plain CachyOS image ${cachyosImage}`
  }`,);
  progress.machineCreated = true;
  await createBakeMachine({
    ...((cachyosImage === undefined) ? {} : { cachyosImage, }),
    fullName: progress.fullName,
    project,
    publicKey,
    route,
    ...((signal === undefined) ? {} : { signal, }),
    zone: progress.zone,
  },);
  /**
   Resolved machine and connection facts the guest commands use.
   */
  const target = await waitForBakeMachine({
    fullName: progress.fullName,
    rl,
    ...((signal === undefined) ? {} : { signal, }),
  },);
  await runRecipeOnBakeMachine({
    recipe,
    rl,
    ...((signal === undefined) ? {} : { signal, }),
    target,
  },);
  await clearBakeMachine({
    rl,
    ...((system === 'cachyos') ? { script: CACHYOS_MACHINE_CLEARING_SCRIPT, } : {}),
    ...((signal === undefined) ? {} : { signal, }),
    target,
  },);
  await waitForBakeMachineHalt({
    fullName: progress.fullName,
    project,
    rl,
    ...((signal === undefined) ? {} : { signal, }),
    zone: progress.zone,
  },);
  throwIfAborted({
    ...((signal === undefined) ? {} : { signal }),
    step: 'making the image',
  },);
  progress.imageCreated = true;
  await createBakeImage({
    fullName: progress.fullName,
    imageName: progress.imageName,
    labels: ((system === 'cachyos') ? cachyosDevToolsImageLabels : storedImageLabels)({
      digest: recipe.digest,
      madeAtMs: nowMs,
    },),
    system,
    project,
    rl,
    ...((signal === undefined) ? {} : { signal, }),
    zone: progress.zone,
  },);
  await removeBakeResources({
    completed: true,
    fullName: progress.fullName,
    imageCreated: progress.imageCreated,
    imageName: progress.imageName,
    machineCreated: progress.machineCreated,
    project,
    rl,
    tolerateFailures: false,
    zone: progress.zone,
  },);
  progress.machineCreated = false;
  progress.completed = true;
  rl.info(`baked the Google Cloud dev-tools image ${progress.imageName} with recipe digest ${recipe.digest}`,);
  return {
    digest: recipe.digest,
    imageName: progress.imageName,
    state: 'baked',
  };
}

//endregion Bake

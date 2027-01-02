/**
 Baking one Beam dev-tools template: one small spot machine from Beam's plain
 Ubuntu image, the repository's dev-tools recipe run over it, the machine's own
 traces cleared, its root saved as a sealed template carrying its made-at time
 and recipe digest, and the temporary machine removed.

 One bake runs per backend at a time through the provider-neutral lock. A bake
 that fails or is interrupted removes what it made, the template included. See
 `package/mvm/cli/doc/what-a-baked-dev-tools-template-on-beam-is.md`.

 @module
 */

import { access, } from 'node:fs/promises';
import {
  dirname,
  join,
  resolve,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  devToolsRecipeOf,
  type DevToolsRecipe,
} from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe.ts';
import { claimStoredImageBake, } from '../stored-cloud-images/index.ts';
import { beamNewArgs, } from './create-failure.ts';
import { beamFailureText, } from './failure.ts';
import type { BeamLog, } from './machine-presence.ts';
import { machineFromCreateAnswer, } from './records.ts';
import { runBeam, } from './runner.ts';
import {
  clearBeamBakeMachine,
  runRecipeOnBeamBakeMachine,
  throwIfBeamBakeAborted,
} from './stored-image-bake-guest.ts';
import { removeBeamBakeResources, } from './stored-image-bake-removal.ts';
import {
  BEAM_BAKE_ROOT_ENV,
} from './stored-image-bake-start.ts';
import {
  beamBakeMachineNameOf,
  beamDevToolsTemplateDescriptionOf,
  beamDevToolsTemplateNameOf,
} from './stored-image-names.ts';
import {
  beamDataDir,
  readBeamTemplatesAt,
} from './stored-image-store.ts';
import { createBeamTemplate, } from './run-commit-template.ts';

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
 File whose folder is the repository root the recipe reads.
 */
const REPOSITORY_MARKER = 'chromapm.lock.json';

/**
 Virtual CPUs the temporary bake machine requests: the smallest tier-compatible
 bake size, matching the Google Cloud bake's two-vCPU machine.
 */
const BEAM_BAKE_VCPUS = 2;

/**
 Gibibytes of memory the temporary bake machine requests, matching the Google
 Cloud bake's four-GiB machine.
 */
const BEAM_BAKE_MEMORY_GIB = 4;

/**
 Longest one `beam vm new` or template command may take during a bake: five
 minutes, matching the create bound.
 */
const BEAM_BAKE_TIMEOUT_MS = 300_000;

//endregion Constants

//region Shapes

/**
 What one Beam template bake call answered.

 @example
 ```ts
 const outcome = await bakeBeamDevToolsImage({ rl });
 ```
 */
export type BeamStoredImageBakeOutcome =
  | {
    /**
     The bake made its template and removed its temporary machine.
     */
    readonly state: 'baked';
    /**
     Name of the template made.
     */
    readonly templateName: string;
    /**
     Recipe digest written into the template's description and name.
     */
    readonly digest: string;
  }
    | {
      /**
       A fresh stored template already carries this bake's recipe digest.
       */
      readonly state: 'already-baked';
    }
    | {
      /**
       Another bake already held the backend's bake lock.
       */
      readonly state: 'already-running';
    };

/**
 Everything one bake call may be given: the clock, the recipe or its root,
 logger and abort signal, most of them for tests.
 */
export type BeamStoredImageBakeOptions = {
  /**
   Current time in milliseconds since the Unix epoch; defaults to `Date.now()`.
   */
  readonly nowMs?: number;
  /**
   Recipe to run instead of the repository's own, for a test that needs none.
   */
  readonly recipe?: DevToolsRecipe;
  /**
   Logger the bake reports through.
   */
  readonly rl?: BeamLog;
  /**
   Repository root the recipe's lock file is read from.
   */
  readonly root?: string;
  /**
   Signal that interrupts the bake and makes it remove what it made.
   */
  readonly signal?: AbortSignal;
};

/**
 Progress one bake makes, read by the scope guard that removes what a failed or
 interrupted bake left and releases the lock.

 @example
 ```ts
 const progress: BeamStoredImageBakeProgress = { completed: false, fullName: '', machineCreated: false, templateCreated: false, templateName: '' };
 ```
 */
type BeamStoredImageBakeProgress = {
  /**
   Whether the bake finished every step and kept its template.
   */
  completed: boolean;
  /**
   Full temporary machine name.
   */
  fullName: string;
  /**
   Whether this bake made, or may have left, its temporary machine.
   */
  machineCreated: boolean;
  /**
   Whether this bake may have made a template.
   */
  templateCreated: boolean;
  /**
   Template name this bake makes, or empty text before the recipe is read.
   */
  templateName: string;
};

//endregion Shapes

//region Helpers

/**
 Finds the nearest folder at or above one starting folder that holds the
 repository's lock file.

 @param start - folder to start the search from

 @returns the folder holding the lock file, or the resolved starting folder when
 none above it does
 */
async function beamRepositoryRootFrom(start: string,): Promise<string> {
  /**
   Resolved folder the search starts from.
   */
  const resolvedStart = resolve(start,);
  for (
    let current = resolvedStart;
    ;
    current = dirname(current,)
  ) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one folder at a time up the tree, ending at the filesystem root
      await access(join(
        current,
        REPOSITORY_MARKER,
      ),);
      return current;
    }
    catch (error: unknown) {
      if (!(Error.isError(error,)))
        throw error;
    }
    if (dirname(current,) === current)
      return resolvedStart;
  }
}

/**
 Creates the small temporary bake machine from Beam's plain Ubuntu image.

 @param fullName - full name of the bake machine

 @param rl - logger the step reports through

 @param signal - abort signal that stops the create

 @throws Error when Beam refuses the create or the answer cannot be read
 */
async function createBeamBakeMachine({
  fullName,
  rl,
  signal,
}: {
  readonly fullName: string;
  readonly rl: BeamLog;
  readonly signal?: AbortSignal;
},): Promise<void> {
  rl.info(`starting the Beam dev-tools template bake machine ${fullName} on spot from Beam's plain Ubuntu image`,);
  /**
   What `beam vm new` answered.
   */
  const answer = await runBeam({
    args: beamNewArgs({
      allocation: {
        memoryGiB: BEAM_BAKE_MEMORY_GIB,
        vcpus: BEAM_BAKE_VCPUS,
      },
      fullName,
      tier: 'spot',
    },),
    deadlineMs: BEAM_BAKE_TIMEOUT_MS,
    ...((signal === undefined) ? {} : { signal }),
  },);
  throwIfBeamBakeAborted({
    ...((signal === undefined) ? {} : { signal }),
    step: 'creating the bake machine',
  },);
  if (answer.timedOut || (answer.status !== 0)) {
    throw new Error(`creating the Beam bake machine ${fullName} failed: ${beamFailureText(answer,)}`,);
  }
  machineFromCreateAnswer({
    answer,
    fullName,
  },);
}

//endregion Helpers

//region Bake

/**
 Bakes one Beam dev-tools template: claims the backend's bake lock, reads the
 recipe, creates the small spot machine, runs the recipe, clears the machine's
 traces, saves the sealed template, and removes the machine.

 A bake that fails or is interrupted removes everything it made, and a second
 bake that meets the standing lock answers `already-running`.

 @param nowMs - current time in milliseconds since the Unix epoch, defaulting to this clock

 @param recipe - recipe to run instead of the repository's own

 @param rl - logger the bake reports through

 @param root - repository root the recipe's lock file is read from

 @param signal - abort signal that interrupts the bake and removes what it made

 @returns the template made, or that another bake already runs

 @throws Error when any step fails or the bake is interrupted; what it made is
 removed first

 @example
 ```ts
 const outcome = await bakeBeamDevToolsImage({ rl });
 ```
 */
export async function bakeBeamDevToolsImage({
  nowMs = Date.now(),
  recipe: givenRecipe,
  rl: givenLogger,
  root: givenRoot,
  signal,
}: BeamStoredImageBakeOptions = {},): Promise<BeamStoredImageBakeOutcome> {
  /**
   Logger scoped to this bake.
   */
  const rl = givenLogger
    ?? tagged({
      tag: bakeBeamDevToolsImage.name,
      l,
    },);
  /**
   Claim on this backend's bake lock.
   */
  const claim = await claimStoredImageBake({
    backend: 'beam',
    directory: beamDataDir(),
    nowMs,
  },);
  if (!claim.claimed) {
    rl.info('a Beam dev-tools template bake is already running in another command; not starting another',);
    return { state: 'already-running', };
  }
  /**
   Progress this bake made, read by the scope guard on exit.
   */
  const progress: BeamStoredImageBakeProgress = {
    completed: false,
    fullName: '',
    machineCreated: false,
    templateCreated: false,
    templateName: '',
  };
  /**
   Guard that removes what a failed or interrupted bake left and releases the
   lock when this scope ends.
   */
  await using _guard = {
    async [Symbol.asyncDispose](): Promise<void> {
      if ((!progress.completed) && (progress.machineCreated || progress.templateCreated)) {
        rl.info('the Beam dev-tools template bake did not finish; removing what it made',);
        try {
          await removeBeamBakeResources({
            completed: false,
            fullName: progress.fullName,
            machineCreated: progress.machineCreated,
            rl,
            templateCreated: progress.templateCreated,
            templateName: progress.templateName,
            tolerateFailures: true,
          },);
        }
        catch (error: unknown) {
          rl.info(`cleaning up the failed Beam bake failed too: ${caughtValueText(error,)}`,);
        }
      }
      try {
        await claim.release();
      }
      catch (error: unknown) {
        rl.debug(`releasing the Beam bake lock failed: ${caughtValueText(error,)}`,);
      }
    },
  };
  throwIfBeamBakeAborted({
    ...((signal === undefined) ? {} : { signal }),
    step: 'starting',
  },);
  /**
   Recipe to run, read from the repository unless the caller gave one.
   */
  const recipe = givenRecipe ?? await devToolsRecipeOf({
    root: givenRoot
      ?? ((process.env[BEAM_BAKE_ROOT_ENV] ?? '').trim() || undefined)
      ?? await beamRepositoryRootFrom(process.cwd(),),
  },);
  throwIfBeamBakeAborted({
    ...((signal === undefined) ? {} : { signal }),
    step: 'reading the recipe',
  },);
  try {
    /**
     Stored templates after the expired sweep, newest first.
     */
    const stored = await readBeamTemplatesAt({
      nowMs,
      rl,
    },);
    /**
     Newest fresh stored template.
     */
    const [newest,] = stored.fresh;
    if (newest?.digest === recipe.digest) {
      rl.info(
        `the newest Beam dev-tools template ${newest.name} was made from this bake's recipe digest ${recipe.digest} and is under 24 hours old, so no bake is needed`,
      );
      return { state: 'already-baked', };
    }
  }
  catch (error: unknown) {
    rl.debug(`the stored dev-tools templates could not be read before baking: ${caughtValueText(error,)}`,);
  }
  progress.fullName = beamBakeMachineNameOf({
    digest: recipe.digest,
    nowMs,
  },);
  progress.templateName = beamDevToolsTemplateNameOf({
    digest: recipe.digest,
    madeAtMs: nowMs,
  },);
  progress.machineCreated = true;
  await createBeamBakeMachine({
    fullName: progress.fullName,
    rl,
    ...((signal === undefined) ? {} : { signal }),
  },);
  await runRecipeOnBeamBakeMachine({
    fullName: progress.fullName,
    recipe,
    rl,
    ...((signal === undefined) ? {} : { signal }),
  },);
  await clearBeamBakeMachine({
    fullName: progress.fullName,
    rl,
    ...((signal === undefined) ? {} : { signal }),
  },);
  throwIfBeamBakeAborted({
    ...((signal === undefined) ? {} : { signal }),
    step: 'saving the template',
  },);
  progress.templateCreated = true;
  await createBeamTemplate({
    description: beamDevToolsTemplateDescriptionOf({
      digest: recipe.digest,
      madeAtMs: nowMs,
    },),
    machineName: progress.fullName
      .startsWith(VM_PREFIX,)
      ? progress.fullName
        .slice(VM_PREFIX.length,)
      : progress.fullName,
    templateName: progress.templateName,
  },);
  await removeBeamBakeResources({
    completed: true,
    fullName: progress.fullName,
    machineCreated: progress.machineCreated,
    rl,
    templateCreated: progress.templateCreated,
    templateName: progress.templateName,
    tolerateFailures: false,
  },);
  progress.machineCreated = false;
  progress.completed = true;
  rl.info(`baked the Beam dev-tools template ${progress.templateName} with recipe digest ${recipe.digest}`,);
  return {
    digest: recipe.digest,
    state: 'baked',
    templateName: progress.templateName,
  };
}

//endregion Bake

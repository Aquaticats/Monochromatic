/**
 Choosing the stored dev-tools template one Beam create boots and starting one
 template bake beside it without waiting for that bake.

 The stored-template listing is read once before the first create attempt, the
 expired dev-tools templates it meets are removed, and every failure falls back
 to Beam's plain Ubuntu image so a stored template never fails a create.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { devToolsLockRoot, } from '../../dev-tools-image.ts';
import { NO_LOCK_ROOT, } from '../run-commit/run-commit-work-needs.ts';
import { NO_RECIPE_DIGEST, } from '../stored-cloud-images/index.ts';
import type { BeamLog, } from './machine-presence.ts';
import { startBeamDevToolsImageBake, } from './stored-image-bake-start.ts';
import {
  beamBootImageOf,
  beamUbuntuDevToolsDigestOf,
  lookUpBeamStoredImages,
} from './stored-image-choice.ts';
import type { BeamBootTemplateState, } from './stored-image-fallback.ts';

//region Starting a bake

/**
 Starts one dev-tools template bake beside a create, never awaiting the bake
 itself and never failing the create when the start cannot be arranged.

 @param rl - logger the start reports through

 @example
 ```ts
 await startBeamBakeBesideCreate({ rl });
 ```
 */
export async function startBeamBakeBesideCreate({
  rl,
}: {
  readonly rl: BeamLog;
},): Promise<void> {
  try {
    /**
     Repository root the bake reads its recipe from, or the absent sentinel.
     */
    const lockRoot = await devToolsLockRoot();
    await startBeamDevToolsImageBake({
      rl,
      ...((lockRoot === NO_LOCK_ROOT) ? {} : { root: lockRoot, }),
    },);
  }
  catch (error: unknown) {
    rl.info(`the Beam dev-tools template bake could not be started, and this create goes on without it: ${caughtValueText(error,)}`,);
  }
}

//endregion Starting a bake

//region Choosing the template

/**
 Reads the stored dev-tools templates and chooses which one this create boots,
 starting one bake beside the create when none is usable or the listing could
 not be read. A caller that named a non-default image or an explicit template
 skips the read and gets an empty choice.

 @param image - image the caller named, if any

 @param nowMs - current time in milliseconds since the Unix epoch, defaulting to this clock

 @param rl - logger the choice reports through

 @param template - explicit run-commit template the caller asked for, if any

 @returns mutable boot state with the bake start and whether a bake was requested

 @example
 ```ts
 const state = await beamCreateStoredTemplateOf({ rl });
 ```
 */
export async function beamCreateStoredTemplateOf({
  image,
  nowMs = Date.now(),
  rl,
  template,
}: {
  readonly image?: string;
  readonly nowMs?: number;
  readonly rl: BeamLog;
  readonly template?: string;
},): Promise<BeamBootTemplateState> {
  /**
   Mutable state one create's attempts read and a refused stored template clears.
   */
  const state: BeamBootTemplateState = {
    fellBackFromStoredTemplate: false,
    startBakeBeside: async function startBakeBeside(): Promise<void> {
      await startBeamBakeBesideCreate({ rl, },);
    },
    template: '',
  };
  /**
   Whether this create may use a stored dev-tools template: only a create that
   named no image or Beam's default one and no explicit run-commit template.
   */
  const wantsStoredTemplate = (template === undefined)
    && ((image === undefined) || (image === '')
      || (image === 'ubuntu'));
  if (!wantsStoredTemplate)
    return state;
  try {
    /**
     Stored templates and this checkout's recipe digest, read together before
     the machine is made; the read sweeps expired dev-tools templates it meets.
     */
    const [listing, digest,] = await Promise.all([
      lookUpBeamStoredImages({
        nowMs,
        rl,
      },),
      beamUbuntuDevToolsDigestOf({ rl, },),
    ],);
    /**
     Which template or plain image this create boots and whether a bake starts.
     */
    const choice = beamBootImageOf({
      ...((digest === NO_RECIPE_DIGEST) ? {} : { digest, }),
      ...((image === undefined) ? {} : { image, }),
      listing,
      nowMs,
    },);
    for (const note of choice.notes) {
      rl.info(note,);
    }
    if (choice.bootTemplate !== undefined)
      state.template = choice.bootTemplate;
    if (choice.startBake) {
      state.bakeRequested = true;
      await state.startBakeBeside?.();
    }
  }
  catch (error: unknown) {
    rl.info(`the stored Beam dev-tools template could not be chosen, so this create boots Beam's plain Ubuntu image and starts a dev-tools template bake beside itself: ${caughtValueText(error,)}`,);
    state.bakeRequested = true;
    await state.startBakeBeside?.();
  }
  return state;
}

//endregion Choosing the template

/**
 The entry point renewing every selected registry image only when what it is
 made from changed, sharing one base image check between entries that use the
 same cached file.

 @module
 */

import type { FixedImageSpec, } from './registry.ts';
import type { ImageRenewalOutcome, } from './renew-image-only-what-changed-steps.ts';
import { renewOneImageOnlyWhatChanged, } from './renew-one-image-only-what-changed.ts';

//region Shapes

/**
 Logger the renewal reports through.
 */
type InfoLogger = { readonly info: (message: string,) => void; };

//endregion Shapes

//region The entry point

/**
 Renews every selected registry image only when what it is made from changed.

 A dev-tools layer renews from its recipe digest; a Linux dev-tools image or a
 plain image renews from its base image and bake recipe; a Windows evaluation
 template also renews once its age reaches the evaluation renewal window.

 @param entries - selected registry names and their fixed images, in order

 @param rl - logger to report through

 @param nowMs - current clock reading, in milliseconds since the Unix epoch

 @example
 ```ts
 await updateEntriesOnlyWhatChanged({ entries: [['alpine', IMAGES.alpine]], rl });
 ```
 */
export async function updateEntriesOnlyWhatChanged({
  entries,
  nowMs = Date.now(),
  rl,
}: {
  readonly entries: readonly (readonly [
    string,
    FixedImageSpec,
  ])[];
  readonly nowMs?: number;
  readonly rl: InfoLogger;
},): Promise<void> {
  /**
   Base image outcomes shared by entries that use one cached file.
   */
  const outcomes = new Map<string, Promise<ImageRenewalOutcome>>();
  for (const [name, spec,] of entries) {
    // oxlint-disable-next-line no-await-in-loop -- images refresh sequentially to avoid resource contention
    await renewOneImageOnlyWhatChanged({
      name,
      nowMs,
      outcomes,
      rl,
      spec,
    },);
  }
}

//endregion The entry point

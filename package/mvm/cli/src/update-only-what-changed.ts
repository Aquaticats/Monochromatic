/**
 The entry point renewing every selected registry image only when what it is
 made from changed, sharing one base image check between entries that use the
 same cached file.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import type { FixedImageSpec, } from './registry.ts';
import {
  type ImageRenewalOutcome,
  oneLineOf,
} from './renew-image-only-what-changed-steps.ts';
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

 @example
 ```ts
 await updateEntriesOnlyWhatChanged({ entries: [['alpine', IMAGES.alpine]], rl });
 ```
 */
export async function updateEntriesOnlyWhatChanged({
  entries,
  rl,
}: {
  readonly entries: readonly (readonly [
    string,
    FixedImageSpec,
  ])[];
  readonly rl: InfoLogger;
},): Promise<void> {
  /**
   Base image outcomes shared by entries that use one cached file.
   */
  const outcomes = new Map<string, Promise<ImageRenewalOutcome>>();
  /**
   Entries whose renewal failed, each with what it threw.
   */
  const failures: {
    readonly name: string;
    readonly cause: unknown;
  }[] = [];
  for (const [name, spec,] of entries) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- images refresh sequentially to avoid resource contention
      await renewOneImageOnlyWhatChanged({
        name,
        outcomes,
        rl,
        spec,
      },);
    }
    catch (error: unknown) {
      // Other images do not need this one's program, so they still get their turn.
      failures.push({
        cause: error,
        name,
      },);
    }
  }
  if (failures.length > 0) {
    throw new Error(
      failures
        .map(function sentence({
          cause,
          name,
        },) {
          return `renewing ${name} failed: ${oneLineOf(caughtValueText(cause,))}`;
        },)
        .join('\n',),
      {
        cause: new AggregateError(
          failures.map(function thrown({ cause, },) {
            return cause;
          },),
          'the image renewals of this update that failed',
        ),
      },
    );
  }
}

//endregion The entry point

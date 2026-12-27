/**
 When the UTM base must be made again: it is older than a day, as the owner
 decided every stored image lives for 24 hours so it never gets stale, or the
 dev-tools recipe it was baked with changed.

 @module
 */

import { MS_PER_DAY, } from '@monochromatic-dev/const-core/ts';

//region Constants

/**
 How long a ready UTM base is used before it is made again: one day, the same
 lifetime the owner gave every stored dev-tools image.
 */
export const UTM_BASE_MAX_AGE_MS: number = MS_PER_DAY;

//endregion Constants

//region Checks

/**
 Whether a ready UTM base must be made again: it is at least a day old, its
 record names another recipe digest, or its moment cannot be read.

 @param baseRecipeDigest - recipe digest the standing base was baked with

 @param madeAt - moment the base finished, as the record's ISO text

 @param nowMs - current clock reading, in milliseconds since the Unix epoch

 @param recipeDigest - recipe digest this checkout's lock names

 @returns whether a fresh base is needed

 @example
 ```ts
 utmBaseNeedsRebuild({ baseRecipeDigest: 'a', madeAt: '2026-12-26T00:00:00.000Z', nowMs: Date.parse('2026-12-27T00:00:00.000Z'), recipeDigest: 'a' }); // true
 ```
 */
export function utmBaseNeedsRebuild({
  baseRecipeDigest,
  madeAt,
  nowMs,
  recipeDigest,
}: {
  readonly baseRecipeDigest: string;
  readonly madeAt: string;
  readonly nowMs: number;
  readonly recipeDigest: string;
},): boolean {
  /**
   Moment the base finished, or NaN when the record's text cannot be read.
   */
  const madeAtMs = Date.parse(madeAt,);
  if (!Number.isFinite(madeAtMs,))
    return true;
  if ((nowMs - madeAtMs) >= UTM_BASE_MAX_AGE_MS)
    return true;
  return baseRecipeDigest !== recipeDigest;
}

//endregion Checks

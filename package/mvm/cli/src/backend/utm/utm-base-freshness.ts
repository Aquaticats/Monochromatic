/**
 When the UTM base must be made again, and which standing base one call uses:
 a base older than a day is replaced beside its use, one of another recipe or
 no base at all is waited for, and never more than one base is made at a time.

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

/**
 One ready base a call may choose from.

 @example
 ```ts
 const base: UtmBaseForChoice = { madeAt: '2026-12-27T00:00:00.000Z', recipeDigest: 'a' };
 ```
 */
export type UtmBaseForChoice = {
  /**
   Recipe digest the base was baked with.
   */
  readonly recipeDigest: string;
  /**
   Moment the base finished, as an ISO timestamp.
   */
  readonly madeAt: string;
};

/**
 What a call found among the standing bases: a fresh base of its recipe, a base
 of its recipe only too old, a base of another recipe, or none.

 @example
 ```ts
 const choice: UtmBaseChoice<UtmBaseForChoice> = { kind: 'missing' };
 ```
 */
export type UtmBaseChoice<T extends UtmBaseForChoice,> =
  | {
    readonly kind: 'fresh';
    readonly base: T;
  }
    | {
      readonly kind: 'stale';
      readonly base: T;
    }
    | {
      readonly kind: 'other-recipe';
      readonly base: T;
    }
    | {
      readonly kind: 'missing';
    };

/**
 Chooses the base one call uses: a fresh base of this recipe when one stands,
 otherwise a base of this recipe only too old, otherwise the newest base of
 another recipe, otherwise none. The newest by made moment wins among equals.

 @param bases - ready bases standing on the host

 @param recipeDigest - recipe digest this checkout's lock names

 @param nowMs - current clock reading, in milliseconds since the Unix epoch

 @returns what the call should use or wait for

 @example
 ```ts
 chooseUtmBase({ bases: [{ madeAt: '2026-12-27T00:00:00.000Z', recipeDigest: 'a' }], nowMs: Date.parse('2026-12-27T01:00:00.000Z'), recipeDigest: 'a' }).kind; // 'fresh'
 ```
 */
export function chooseUtmBase<T extends UtmBaseForChoice,>({
  bases,
  nowMs,
  recipeDigest,
}: {
  readonly bases: readonly T[];
  readonly nowMs: number;
  readonly recipeDigest: string;
},): UtmBaseChoice<T> {
  /**
   Bases sorted newest made moment first.
   */
  const newest = [...bases,]
    .toSorted(function newestFirst(
      left,
      right,
    ) {
      return Date.parse(right.madeAt,) - Date.parse(left.madeAt,);
    },);
  /**
   Newest fresh base of this recipe, when one stands.
   */
  const fresh = newest.find(function freshOfRecipe(base,) {
    return (base.recipeDigest === recipeDigest)
      && (!utmBaseNeedsRebuild({
        baseRecipeDigest: base.recipeDigest,
        madeAt: base.madeAt,
        nowMs,
        recipeDigest,
      },));
  },);
  if (fresh !== undefined) {
    return {
      base: fresh,
      kind: 'fresh',
    };
  }
  /**
   Newest base of this recipe that is only too old.
   */
  const stale = newest.find(function staleOfRecipe(base,) {
    return base.recipeDigest === recipeDigest;
  },);
  if (stale !== undefined) {
    return {
      base: stale,
      kind: 'stale',
    };
  }
  /**
   Newest base of another recipe.
   */
  const [other,] = newest;
  if (other !== undefined) {
    return {
      base: other,
      kind: 'other-recipe',
    };
  }
  return { kind: 'missing', };
}

//endregion Checks

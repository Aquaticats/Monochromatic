/**
 Unit tests for the UTM base freshness rule: a base older than a day or baked
 with another recipe digest is made again, and one under a day with this recipe
 stays.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  chooseUtmBase,
  UTM_BASE_MAX_AGE_MS,
  utmBaseNeedsRebuild,
} from '../../../dist/final/node/index.mjs';

/**
 Moment the fixture base was made.
 */
const MADE_AT = '2026-12-26T00:00:00.000Z';

/**
 Moment the fixture base was made, in milliseconds.
 */
const MADE_AT_MS = Date.parse(MADE_AT,);

await describe({
  name: 'UTM base freshness',
  children: [
    it({
      name: 'keeps a base under a day old baked with this recipe',
      fn: async () => {
        expect(utmBaseNeedsRebuild({
          baseRecipeDigest: 'recipe-a',
          madeAt: MADE_AT,
          nowMs: (MADE_AT_MS + UTM_BASE_MAX_AGE_MS) - 1,
          recipeDigest: 'recipe-a',
        },),).toBe(false,);
      },
    },),
    it({
      name: 'asks for a fresh base once it is a day old',
      fn: async () => {
        expect(utmBaseNeedsRebuild({
          baseRecipeDigest: 'recipe-a',
          madeAt: MADE_AT,
          nowMs: MADE_AT_MS + UTM_BASE_MAX_AGE_MS,
          recipeDigest: 'recipe-a',
        },),).toBe(true,);
      },
    },),
    it({
      name: 'asks for a fresh base when the recipe digest changed',
      fn: async () => {
        expect(utmBaseNeedsRebuild({
          baseRecipeDigest: 'recipe-a',
          madeAt: MADE_AT,
          nowMs: MADE_AT_MS + 1,
          recipeDigest: 'recipe-b',
        },),).toBe(true,);
      },
    },),
    it({
      name: 'asks for a fresh base when its made moment cannot be read',
      fn: async () => {
        expect(utmBaseNeedsRebuild({
          baseRecipeDigest: 'recipe-a',
          madeAt: 'not a moment',
          nowMs: 0,
          recipeDigest: 'recipe-a',
        },),).toBe(true,);
      },
    },),
    it({
      name: 'uses an old base of this recipe while the fresh one is made',
      fn: async () => {
        expect(chooseUtmBase({
          bases: [{ madeAt: MADE_AT, recipeDigest: 'recipe-a', },],
          nowMs: MADE_AT_MS + UTM_BASE_MAX_AGE_MS,
          recipeDigest: 'recipe-a',
        },).kind,).toBe('stale',);
      },
    },),
    it({
      name: 'prefers a fresh base of this recipe over an older one',
      fn: async () => {
        /**
         Fresh base fixture.
         */
        const fresh = { madeAt: '2026-12-27T00:00:00.000Z', recipeDigest: 'recipe-a', };
        expect(chooseUtmBase({
          bases: [
            { madeAt: MADE_AT, recipeDigest: 'recipe-a', },
            fresh,
          ],
          nowMs: MADE_AT_MS + UTM_BASE_MAX_AGE_MS + 1,
          recipeDigest: 'recipe-a',
        },),).toEqual({ base: fresh, kind: 'fresh', },);
      },
    },),
    it({
      name: 'uses an old base of this recipe over a newer fresh base of another recipe',
      fn: async () => {
        /**
         Old base of this recipe.
         */
        const own = { madeAt: MADE_AT, recipeDigest: 'recipe-a', };
        expect(chooseUtmBase({
          bases: [
            { madeAt: '2026-12-27T00:00:00.000Z', recipeDigest: 'recipe-b', },
            own,
          ],
          nowMs: MADE_AT_MS + UTM_BASE_MAX_AGE_MS + 1,
          recipeDigest: 'recipe-a',
        },),).toEqual({ base: own, kind: 'stale', },);
      },
    },),
    it({
      name: 'waits for another recipe, not a base of this recipe that is only old',
      fn: async () => {
        expect(chooseUtmBase({
          bases: [{ madeAt: MADE_AT, recipeDigest: 'recipe-old', },],
          nowMs: MADE_AT_MS + UTM_BASE_MAX_AGE_MS,
          recipeDigest: 'recipe-new',
        },).kind,).toBe('other-recipe',);
      },
    },),
    it({
      name: 'answers missing when no base stands',
      fn: async () => {
        expect(chooseUtmBase({
          bases: [],
          nowMs: MADE_AT_MS,
          recipeDigest: 'recipe-a',
        },),).toEqual({ kind: 'missing', },);
      },
    },),
  ],
},);

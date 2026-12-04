/**
 The writer's members, the reviewer's list the owner asked for on 2026-11-27 with Neuralwatt's standard
 DeepSeek lane re-opened just before its flex lane on 2026-12-04, read from the built package's own pool
 table.
 @module

 `doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md`,
 "The writer's members become the reviewer's": the owner typed "Change writer's list to match the reviewer's list."
 The same record, "Neuralwatt's standard pool is open again, just before the flex pool": the owner typed
 "Re-open the Neuralwatt standard pool, placed just before the flex pool." The provider named `deepseek` is
 never a member of either pool. The cases below fail if it comes back, or if the two pools stop asking the
 same members in the same order, so a later edit to `src/model-pools.ts` cannot quietly change either.
 */

import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import {
  POOL_DEFINITIONS,
  poolMembers,
} from '../dist/final/node/index.mjs';
import { labelOf, REVIEWER_TARGETS, WRITER_TARGETS, } from './member-order-fixture.ts';

/**
 Public model id of the writer pool's virtual model, whose physical model carries the members.
 */
const WRITER_POOL_ID = 'writer-pool';

/**
 Public model id of the reviewer pool's physical model.
 */
const REVIEWER_POOL_ID = 'reviewer-pool';

/**
 Provider whose DeepSeek models both Neuralwatt lanes run.
 */
const NEURALWATT_PROVIDER = 'neuralwatt';

/**
 Model id Neuralwatt's standard DeepSeek lane runs, which takes no `-flex` suffix.
 */
const STANDARD_LANE_MODEL = 'deepseek-v4.1-flash';

/**
 Model id Neuralwatt's DeepSeek flex lane runs.
 */
const FLEX_LANE_MODEL = 'deepseek-v4.1-flash-flex';

/**
 Provider no pool may ever ask, for any run.
 */
const FORBIDDEN_PROVIDER = 'deepseek';

/**
 Provider and model of every member a pool asks, as `provider/id`.
 */
type MemberLabel = Readonly<{
  provider: string;
  id: string
}>;

/**
 Member labels each pool asks, in the order that pool asks them.

 @returns one label list per pool, in the order the pools are defined
 */
function membersOfEachPool(): readonly (readonly MemberLabel[])[] {
  return POOL_DEFINITIONS.map(function membersOf(pool,) {
    return pool.members.map(function labelOfMember(member,) {
      return {
        provider: member.provider,
        id: member.id,
      };
    },);
  },);
}

/**
 Member labels one pool asks, as `provider/id`.

 @param modelId - physical pool model Pi asks the router for

 @returns the labels in the order the pool asks them
 */
function labelsOf(modelId: string,): readonly string[] {
  return poolMembers(modelId,)
    .map(function labelOfMember(member,) {
      return `${member.provider}/${member.id}`;
    },);
}

/**
 Exact member labels the writer pool asks, in the owner's order.
 */
const WRITER_LABELS: readonly string[] = WRITER_TARGETS.map(function labelOfTarget(target,) {
  return labelOf(target,);
},);

/**
 Exact member labels the reviewer pool asks, which the writer's list matches.
 */
const REVIEWER_LABELS: readonly string[] = REVIEWER_TARGETS.map(function labelOfTarget(target,) {
  return labelOf(target,);
},);

await describe({
  name: 'the writer pool',
  children: [
    it({
      name: 'asks the reviewer\'s members in the reviewer\'s order',
      fn: async function ownerOrder() {
        expect(labelsOf(WRITER_POOL_ID,),).toEqual(WRITER_LABELS,);
      },
    },),
    it({
      name: 'asks Neuralwatt\'s standard DeepSeek lane just before its flex lane, as the owner placed it on 2026-12-04',
      fn: async function standardLaneBeforeFlex() {
        /**
         The labels the writer pool asks, in the pool's own order.
         */
        const asked = membersOfEachPool().flat();
        /**
         Where each Neuralwatt lane stands among them.
         */
        const standardAt = asked.findIndex(function isTheStandardLane(member,) {
          return (member.provider === NEURALWATT_PROVIDER) && (member.id === STANDARD_LANE_MODEL);
        },);
        const flexAt = asked.findIndex(function isTheFlexLane(member,) {
          return (member.provider === NEURALWATT_PROVIDER) && (member.id === FLEX_LANE_MODEL);
        },);
        // Both lanes are asked at all: a list that dropped either fails here instead of passing on a missing position.
        expect(standardAt,).toBeGreaterThanOrEqual(0,);
        expect(flexAt,).toBeGreaterThanOrEqual(0,);
        // "placed just before the flex pool": no member stands between the two Neuralwatt lanes.
        expect(flexAt - standardAt,).toBe(1,);
        expect(labelsOf(WRITER_POOL_ID,).at(-1,),).toBe(`${NEURALWATT_PROVIDER}/${FLEX_LANE_MODEL}`,);
        expect(labelsOf(WRITER_POOL_ID,).at(-2,),).toBe(`${NEURALWATT_PROVIDER}/${STANDARD_LANE_MODEL}`,);
      },
    },),
    it({
      name: 'asks exactly the members the reviewer pool asks, in the same order',
      fn: async function matchesReviewer() {
        expect(labelsOf(WRITER_POOL_ID,),).toEqual(labelsOf(REVIEWER_POOL_ID,),);
        expect(WRITER_LABELS,).toEqual(REVIEWER_LABELS,);
        // One list serves both pools, not two lists that happen to agree today.
        for (const members of membersOfEachPool()) {
          expect(members,).toEqual(membersOfEachPool()[0],);
        }
      },
    },),
    it({
      name: 'asks no member of the provider named deepseek',
      fn: async function noForbiddenProvider() {
        expect(poolMembers(WRITER_POOL_ID,)
          .filter(function isTheForbiddenProvider(member,) {
            return member.provider === FORBIDDEN_PROVIDER;
          },),).toEqual([],);
      },
    },),
    it({
      name: 'offers one virtual writer and one virtual reviewer model',
      fn: async function twoPools() {
        expect(POOL_DEFINITIONS.map(function modelIdOf(pool,) {
          return pool.modelId;
        },),).toEqual([WRITER_POOL_ID, REVIEWER_POOL_ID,],);
      },
    },),
    it({
      name: 'asks no member of the provider named deepseek in any pool',
      fn: async function noForbiddenProviderAnywhere() {
        for (const pool of POOL_DEFINITIONS) {
          expect(pool.members
            .filter(function isTheForbiddenProvider(member,) {
              return member.provider === FORBIDDEN_PROVIDER;
            },),).toEqual([],);
        }
      },
    },),
  ],
},);

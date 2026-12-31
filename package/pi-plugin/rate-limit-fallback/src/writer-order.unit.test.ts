/**
 The members both virtual pools ask, read from the built package's own pool table and held to the one record of
 them, `@monochromatic-dev/pi-shared-model-pool`.
 @module

 `doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md` holds the owner's decisions on the
 members and their order. The cases below fail if the built router asks anything but that record, if the two
 pools stop asking the same members in the same order, if Neuralwatt's closed standard lane comes back, or if
 the provider named `deepseek`, which is never used, becomes a member.
 */

import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import {
  POOL_DEFINITIONS,
  poolMembers,
} from '../dist/final/node/index.mjs';
import {
  NEURALWATT_DEEPSEEK_STANDARD_MODEL,
  OPENFERENCE_FREE_DEEPSEEK_MODEL,
  OPENROUTER_EMBER_MODEL,
  VERCEL_AI_GATEWAY_EMBER_MODEL,
  WRITER_AND_REVIEWER_MODELS,
} from '@monochromatic-dev/pi-shared-model-pool/ts';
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
 Exact member labels the writer pool asks, in the owner's order, with `openference-free` first and Ember last.
 */
const WRITER_LABELS: readonly string[] = [
  labelOf(OPENFERENCE_FREE_DEEPSEEK_MODEL,),
  ...WRITER_TARGETS.map(function labelOfTarget(target,) {
    return labelOf(target,);
  },),
  labelOf(OPENROUTER_EMBER_MODEL,),
  labelOf(VERCEL_AI_GATEWAY_EMBER_MODEL,),
];

/**
 Exact member labels the reviewer pool asks, which the writer's list matches.
 */
const REVIEWER_LABELS: readonly string[] = [
  labelOf(OPENFERENCE_FREE_DEEPSEEK_MODEL,),
  ...REVIEWER_TARGETS.map(function labelOfTarget(target,) {
    return labelOf(target,);
  },),
  labelOf(OPENROUTER_EMBER_MODEL,),
  labelOf(VERCEL_AI_GATEWAY_EMBER_MODEL,),
];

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
      name: 'asks the members of the one record of them, in that record\'s order',
      fn: async function asksTheRecord() {
        expect(labelsOf(WRITER_POOL_ID,),).toEqual(WRITER_AND_REVIEWER_MODELS.map(function labelOfModel(model,) {
          return labelOf(model,);
        },),);
      },
    },),
    it({
      name: 'asks no member on Neuralwatt\'s standard lane, which the owner closed on 2026-12-15',
      fn: async function noStandardLane() {
        expect(labelsOf(WRITER_POOL_ID,),).not.toContain(labelOf(NEURALWATT_DEEPSEEK_STANDARD_MODEL,),);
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

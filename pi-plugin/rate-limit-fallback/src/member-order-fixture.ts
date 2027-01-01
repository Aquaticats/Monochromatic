/**
 Pool members as the stand-in registry returns them, in the order the one record of them gives.
 @module
 */

import type {
  Api,
  Model,
} from '@earendil-works/pi-ai';
import { WRITER_AND_REVIEWER_MODELS, } from '@monochromatic-dev/pi-shared-model-pool/ts';
import { PHYSICAL_MODELS, } from './stand-in-pi-fixture.ts';

/**
 Provider and physical model id of one member, the pair that names it exactly.
 */
type MemberLabel = Readonly<{
  provider: string;
  id: string
}>;

/**
 Catalog record for one physical member named by its exact provider and model.

 @param provider - provider id as Pi reports it

 @param id - physical model id

 @returns catalog model the stand-in registry would return

 @throws Error when the fixture has no such target
 */
function targetOf({
  provider,
  id,
}: MemberLabel,): Model<Api> {
  for (const model of PHYSICAL_MODELS) {
    if ((model.provider === provider) && (model.id === id))
      return model;
  }
  throw new Error(`No fixture model for ${provider}/${id}`,);
}

/**
 Members both pools ask, each by its place in the one record of them. The first, `openference-free`, is left out:
 the stand-in registry does not hold it, and the pools skip an unregistered member.
 */
const [, FIRST, SECOND, THIRD, FOURTH,] = WRITER_AND_REVIEWER_MODELS;

/**
 Writer members as the stand-in registry returns them, in the order of
 `@monochromatic-dev/pi-shared-model-pool`. Read from that record and not spelled out, so the list lives in one
 place; `src/writer-order.unit.test.ts` holds the built package to it.
 */
export const WRITER_TARGETS: readonly [
  Model<Api>,
  Model<Api>,
  Model<Api>,
  Model<Api>,
] = [
  targetOf(FIRST,),
  targetOf(SECOND,),
  targetOf(THIRD,),
  targetOf(FOURTH,),
];

/**
 Reviewer members in preference order, which are the writer's.
 */
export const REVIEWER_TARGETS: typeof WRITER_TARGETS = WRITER_TARGETS;

/**
 Exact member label, as the pool logs it and the terminal record names it.

 @param model - physical member or catalog target

 @returns `provider/id`, which is unique even when two members share a provider

 @example
 ```ts
 labelOf({ provider: 'neuralwatt', id: 'deepseek-v4.1-flash' }); // 'neuralwatt/deepseek-v4.1-flash'
 ```
 */
export function labelOf(model: MemberLabel,): string {
  return `${model.provider}/${model.id}`;
}

/**
 Read Ember's catalog records from Pi's installed catalog for the overflow-member fixtures.
 @module
 */

import type {
  Api,
  Model,
} from '@earendil-works/pi-ai';
import { getBuiltinModels, } from '@earendil-works/pi-ai/providers/all';
import {
  OPENROUTER_EMBER_MODEL,
  type PooledModel,
  VERCEL_AI_GATEWAY_EMBER_MODEL,
} from '@monochromatic-dev/pi-shared-model-pool/ts';

/**
 One pool member's record among the models Pi's catalog holds for its provider.

 @param member - pool member to look up

 @param models - catalog models of that member's provider

 @returns catalog model with member's id

 @throws Error when Pi's catalog does not hold that model
 */
function catalogModelOf({
  member,
  models,
}: {
  readonly member: PooledModel;
  readonly models: readonly Model<Api>[];
},): Model<Api> {
  for (const model of models) {
    if (model.id === member.id)
      return model;
  }
  throw new Error(`Pi's catalog holds no ${member.provider}/${member.id}`,);
}

/**
 The Ember models Pi's installed catalog holds, with their windows and prices as Pi states them.

 @returns Pi's catalog models for Vercel AI Gateway's Ember and OpenRouter's, in the order the pool asks them

 @throws Error when Pi's catalog does not hold one of them

 @example
 ```ts
 const [vercelEmber, openRouterEmber,] = emberModelsFromPiCatalog();
 ```
 */
export function emberModelsFromPiCatalog(): readonly [
  Model<Api>,
  Model<Api>,
] {
  return [
    catalogModelOf({
      member: VERCEL_AI_GATEWAY_EMBER_MODEL,
      models: getBuiltinModels('vercel-ai-gateway',),
    },),
    catalogModelOf({
      member: OPENROUTER_EMBER_MODEL,
      models: getBuiltinModels('openrouter',),
    },),
  ];
}

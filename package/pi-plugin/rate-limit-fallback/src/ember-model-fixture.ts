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
  VERCEL_AI_GATEWAY_EMBER_MODEL,
} from '@monochromatic-dev/pi-shared-model-pool/ts';

/**
 One model's record in Pi's installed catalog.

 @param provider - provider whose catalog is read, spelled out because Pi types the names it knows

 @param id - model id within that provider

 @returns catalog model with that id

 @throws Error when Pi's catalog does not hold that model
 */
function catalogModelOf({
  provider,
  id,
}: {
  readonly provider: Parameters<typeof getBuiltinModels>[0];
  readonly id: string;
},): Model<Api> {
  for (const model of getBuiltinModels(provider,)) {
    if (model.id === id)
      return model;
  }
  throw new Error(`Pi's catalog holds no ${provider}/${id}`,);
}

/**
 The Ember models Pi's installed catalog holds, with their windows and prices as Pi states them.

 @returns Pi's catalog models for OpenRouter's Ember and Vercel AI Gateway's, in the order the pool asks them

 @throws Error when Pi's catalog does not hold one of them

 @example
 ```ts
 const [openRouterEmber, vercelEmber,] = emberModelsFromPiCatalog();
 ```
 */
export function emberModelsFromPiCatalog(): readonly [
  Model<Api>,
  Model<Api>,
] {
  return [
    catalogModelOf({
      provider: 'openrouter',
      id: OPENROUTER_EMBER_MODEL.id,
    },),
    catalogModelOf({
      provider: 'vercel-ai-gateway',
      id: VERCEL_AI_GATEWAY_EMBER_MODEL.id,
    },),
  ];
}

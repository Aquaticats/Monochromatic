/**
 Read Ember's catalog record from Pi's installed catalog for the overflow-member fixtures.
 @module
 */

import type {
  Api,
  Model,
} from '@earendil-works/pi-ai';
import { getBuiltinModels, } from '@earendil-works/pi-ai/providers/all';
import { VERCEL_AI_GATEWAY_EMBER_MODEL, } from '@monochromatic-dev/pi-shared-model-pool/ts';

/**
 The Ember model Pi's installed catalog holds, with its window and prices as Pi states them.

 @returns Pi's catalog model for Vercel AI Gateway's Ember

 @throws Error when Pi's catalog does not hold that model

 @example
 ```ts
 const ember = emberModelFromPiCatalog();
 ```
 */
export function emberModelFromPiCatalog(): Model<Api> {
  /**
   Models Pi's catalog holds for the Vercel AI Gateway provider.
   */
  const models = getBuiltinModels('vercel-ai-gateway',);
  for (const model of models) {
    if (model.id === VERCEL_AI_GATEWAY_EMBER_MODEL.id)
      return model;
  }
  throw new Error(`Pi's catalog holds no ${VERCEL_AI_GATEWAY_EMBER_MODEL.provider}/${VERCEL_AI_GATEWAY_EMBER_MODEL.id}`,);
}

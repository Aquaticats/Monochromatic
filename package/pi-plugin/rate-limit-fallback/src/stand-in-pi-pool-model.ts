/**
 Selecting a catalog model the stand-in extension registered, for tests that verify one model
 through the extension's own provider shim. @module
 */

import type {
  Api,
  Model,
  Provider,
} from '@earendil-works/pi-ai';

//region Stand-in catalog lookup

/**
 Select a catalog model supplied by the extension.

 @param provider - registered pool provider

 @param id - id to verify and retrieve

 @returns registered chat model

 @example
 ```ts
 const writer = poolModel({ provider, id: 'writer' });
 ```
 */
export function poolModel({
  provider,
  id,
}: {
  provider: Provider;
  id: string
},): Model<Api> {
  for (const candidate of provider.getModels()) {
    if (((candidate.type === undefined) || (candidate.type === 'chat')) && (candidate.id === id))
      return candidate;
  }
  throw new Error(`Missing pool model ${id}`,);
}

//endregion Stand-in catalog lookup

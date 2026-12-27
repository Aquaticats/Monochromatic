/**
 The Vercel Token Pass catalog, projected at load time from Pi's own built-in
 Vercel AI Gateway rows.

 Every row is copied from the installed `@earendil-works/pi-ai` catalog through
 its declared `./providers/vercel-ai-gateway.models` export and only its
 `provider` field changes to this route's id, so context window,
 output cap, prices, reasoning, input modalities, compat and image limits all
 stay Pi's own and are never typed here.
 A featured id the installed catalog lacks produces one warning naming the id,
 rather than a silent drop; today's Pi 1.10.0 catalog lacks
 `deepseek/deepseek-v4.1-flash-1214`.

 @module
 */

import type {
  Model,
} from '@earendil-works/pi-ai';
import {
  VERCEL_AI_GATEWAY_MODELS,
} from '@earendil-works/pi-ai/providers/vercel-ai-gateway.models';
import {
  tagged,
  type Logger,
} from '@monochromatic-dev/logger-core/ts';
import {
  type VERCEL_TOKEN_PASS_API,
  VERCEL_TOKEN_PASS_PROVIDER_ID,
} from './constants.ts';
import {
  VERCEL_TOKEN_PASS_FEATURED_MODEL_IDS,
} from './featured-models.data.ts';

//region Types

/**
 One row of Pi's installed built-in Vercel AI Gateway catalog.
 */
export type VercelAiGatewayModelRow = Model<typeof VERCEL_TOKEN_PASS_API>;

/**
 pi chat model the Vercel Token Pass provider serves,
 pinned to the anthropic-messages api the built-in Vercel rows use.
 */
export type VercelTokenPassModel = Model<typeof VERCEL_TOKEN_PASS_API>;

/**
 Catalog lookup the loader reads;
 defaults to the installed `@earendil-works/pi-ai` catalog and is injectable
 for tests of a featured id a catalog lacks.
 */
export type VercelAiGatewayCatalog = Readonly<Record<string, VercelAiGatewayModelRow>>;

//endregion Types

//region Load-time projection

/**
 Copy each featured id's built-in Vercel AI Gateway row into a model this route
 serves, warning once for every featured id the catalog lacks.

 @param logger - package logger, re-tagged for this loader

 @param catalog - built-in Vercel catalog rows keyed by model id

 @param featuredModelIds - featured Token Pass ids in documentation order

 @returns the projected rows in featured order, each carrying this provider id

 @example
 ```typescript
 const models = loadVercelTokenPassModels({ logger });
 ```
 */
export function loadVercelTokenPassModels({
  logger,
  catalog = VERCEL_AI_GATEWAY_MODELS,
  featuredModelIds = VERCEL_TOKEN_PASS_FEATURED_MODEL_IDS,
}: {
  readonly logger: Logger;
  readonly catalog?: VercelAiGatewayCatalog;
  readonly featuredModelIds?: readonly string[];
},): VercelTokenPassModel[] {
  /**
   Logger tagged for this load, so warnings name the loader.
   */
  const l = tagged({
    tag: loadVercelTokenPassModels.name,
    l: logger,
  },);
  /**
   Catalog rows indexed by their own id, so id lookup never depends on the
   catalog object's key spelling or a typed assertion.
   */
  const rowsById = new Map<string, VercelAiGatewayModelRow>();
  for (const row of Object.values(catalog,))
    rowsById.set(
      row.id,
      row,
    );
  /**
   Projected rows in featured order.
   */
  const models: VercelTokenPassModel[] = [];
  for (const id of featuredModelIds) {
    /**
     Built-in row for this featured id, absent when the installed Pi catalog
     does not carry it.
     */
    const source = rowsById.get(id,);
    if (source === undefined) {
      l.warn(
        `featured Vercel Token Pass model "${id}" is absent from Pi's built-in vercel-ai-gateway catalog, so this provider cannot list it; upgrade @earendil-works/pi-ai to a release whose catalog carries it`,
      );
      continue;
    }
    models.push({
      ...source,
      provider: VERCEL_TOKEN_PASS_PROVIDER_ID,
    },);
  }
  return models;
}

//endregion Load-time projection

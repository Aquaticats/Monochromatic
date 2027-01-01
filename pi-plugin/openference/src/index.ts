/**
 Pi extension that registers the Openference provider and the virtual provider `openference-free`.

 @module
 */

import {
  createProvider,
  envApiKeyAuth,
} from '@earendil-works/pi-ai';
import { openAICompletionsApi, } from '@earendil-works/pi-ai/api/openai-completions.lazy';
import {
  readStoredCredential,
  type ExtensionAPI,
  type ExtensionContext,
  type ModelRouteRequest,
} from '@earendil-works/pi-coding-agent';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import { OPENFERENCE_FREE_DEEPSEEK_MODEL, } from '@monochromatic-dev/pi-shared-model-pool/ts';
import {
  modelIdAt,
  PAID_MODEL_ID,
} from './free-model.ts';
import {
  BASE_URL,
  toModels,
  type ListingEntry,
  type OpenferenceModel,
} from './models.ts';

export { modelIdAt, } from './free-model.ts';
export { toModels, } from './models.ts';

/**
 Longest wait for the model list, so a stalled endpoint cannot hold up pi's start.
 Reads measured 2026-12-25 took under 0.3 s.
 */
const LIST_TIMEOUT_MS = 10_000;

/**
 Read the models the stored key may use, or every public model without a key.

 @returns pi models, none when the list cannot be read
 */
async function readModels(): Promise<OpenferenceModel[]> {
  /**
   Credential pi stores for this provider.
   */
  const stored = readStoredCredential('openference',);
  /**
   Key pi stores, else the environment's.
   */
  const key = stored?.type === 'api_key' ? stored.key : process.env
    .OPENFERENCE_API_KEY;
  try {
    /**
     Openference's answer.
     */
    const response = await fetch(
      `${BASE_URL}/models`,
      {
        headers: key === undefined ? {} : { Authorization: `Bearer ${key}`, },
        signal: AbortSignal.timeout(LIST_TIMEOUT_MS,),
      },
    );
    if (!response.ok)
      throw new Error(`HTTP ${String(response.status,)}`,);
    /* oxlint-disable-next-line typescript/no-unsafe-type-assertion -- the shape is Openference's documented answer, and a different one fails in the `catch` below. */
    return toModels((await response.json() as { readonly data: readonly ListingEntry[]; }).data,);
  }
  catch (error) {
    tagged({ tag: 'pi-plugin-openference', },)
      .warn(`the Openference model list could not be read, so it offers no models until pi restarts: ${String(error,)}`,);
    return [];
  }
}

/**
 Register both providers. Pi waits for this before it picks a model.

 @param pi - pi extension API

 @example
 ```typescript
 await openferenceExtension(pi);
 ```
 */
export default async function openferenceExtension(pi: ForeignBorrowed<ExtensionAPI>,): Promise<void> {
  /**
   Models of the `openference` provider.
   */
  const models = await readModels();
  pi.registerProvider(createProvider({
    id: 'openference',
    name: 'Openference',
    baseUrl: BASE_URL,
    auth: { apiKey: envApiKeyAuth(
      'Openference API key',
      ['OPENFERENCE_API_KEY',],
    ), },
    models,
    api: openAICompletionsApi(),
  },),);
  /**
   Model whose limits `openference-free` shows; the free one has the same.
   */
  const paid = models.find(function isPaid(model: ForeignBorrowed<OpenferenceModel>,) {
    return model.id === PAID_MODEL_ID;
  },);
  pi.registerVirtualModel({
    ...OPENFERENCE_FREE_DEEPSEEK_MODEL,
    name: 'DeepSeek V4.1 Flash 1214 (free until Jan 31)',
    thinkingLevels: [
      'off',
      'low',
      'high',
      'max',
    ],
    contextWindow: paid?.contextWindow ?? 0,
    maxTokens: paid?.maxTokens ?? 0,
    route(
      { thinkingLevel, }: ForeignBorrowed<ModelRouteRequest>,
      { modelRegistry, }: ForeignBorrowed<ExtensionContext>,
    ) {
      /**
       Openference model for today.
       */
      const id = modelIdAt(new Date(),);
      /**
       That model in pi's catalog, the only place pi accepts one from.
       */
      const model = modelRegistry.find(
        'openference',
        id,
      );
      if (model === undefined)
        throw new Error(`503: ${id} is not in Pi's catalog: Openference does not offer it to this key, or another plugin hides it.`,);
      return {
        model,
        thinkingLevel,
      };
    },
  },);
}

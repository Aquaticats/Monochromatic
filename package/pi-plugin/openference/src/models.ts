/**
 Openference's live model list, mapped onto pi's model shape.

 @module
 */

import type { Model, } from '@earendil-works/pi-ai';
import { MILLION, } from '@monochromatic-dev/const-core/ts';

/**
 Base of every Openference endpoint.
 */
export const BASE_URL = 'https://api.openference.com/v1';

/**
 pi chat model one listing entry becomes.
 */
export type OpenferenceModel = Model<'openai-completions'>;

/**
 The members of one `GET /v1/models` entry this package reads
 (https://docs.openference.com/api-reference/models).
 */
export type ListingEntry = {
  readonly id: string;
  readonly display_name?: string;
  readonly context_length?: number;
  readonly max_output_tokens?: number;
  readonly input_modalities: readonly string[];
  readonly output_modalities: readonly string[];
  readonly pricing: {
    readonly prompt: string;
    readonly completion: string;
    readonly cache_read?: string;
  };
  readonly reasoning?: { readonly supported_efforts?: readonly string[]; };
};

/**
 pi's thinking levels, which Openference names the same way.
 */
const LEVELS = [
  'minimal',
  'low',
  'medium',
  'high',
  'xhigh',
  'max',
] as const;

/**
 Convert a listed price of one token to dollars per million tokens.

 @param price - decimal string, `-1` for a model not priced by token

 @returns rate pi prices by
 */
function perMillion(price: string,): number {
  return Math.max(
    0,
    Number(price,),
  ) * MILLION;
}

/**
 Map the listing's chat models onto pi's model shape, leaving out image and video models.

 @param entries - the listing's `data`

 @returns pi models in listing order

 @example
 ```typescript
 toModels(listing.data);
 ```
 */
export function toModels(entries: readonly ListingEntry[],): OpenferenceModel[] {
  return entries.flatMap(function toModel(entry,) {
    if ((entry.context_length === undefined) || (!entry.output_modalities
      .includes('text',)))
      return [];
    /**
     Levels the model lists. Thinking that is only on or off lists none, and `high` turns it on.
     */
    const efforts = entry.reasoning
      ?.supported_efforts
      ?? ['high',];
    return [{
      id: entry.id,
      name: entry.display_name ?? entry.id,
      api: 'openai-completions',
      provider: 'openference',
      baseUrl: BASE_URL,
      input: entry.input_modalities
        .includes('image',)
        ? [
          'text',
          'image',
        ]
        : ['text',],
      cost: {
        input: perMillion(entry.pricing
          .prompt,),
        output: perMillion(entry.pricing
          .completion,),
        cacheRead: perMillion(entry.pricing
          .cache_read
          ?? entry.pricing
            .prompt,),
        cacheWrite: 0,
      },
      contextWindow: entry.context_length,
      maxTokens: entry.max_output_tokens ?? entry.context_length,
      reasoning: entry.reasoning !== undefined,
      thinkingLevelMap: {
        // Sent rather than left out, because some models think at their highest level by default.
        off: 'none',
        ...Object.fromEntries(LEVELS.map(function toLevel(level,) {
          return [
            level,
            efforts.includes(level,) ? level : null,
          ];
        },),),
      },
    },];
  },);
}

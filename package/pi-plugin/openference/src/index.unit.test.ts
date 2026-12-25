/**
 Tests of the Openference model mapping and of the days `openference-free` covers.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  modelIdAt,
  toModels,
} from '../dist/final/node/index.mjs';

/**
 Chat model as `GET /v1/models` listed one on 2026-12-25.
 */
const ENTRY = {
  id: 'DeepSeek-V4.1-Flash-1214',
  display_name: 'DeepSeek V4.1 Flash 1214',
  context_length: 1_048_576,
  max_output_tokens: 384_000,
  input_modalities: ['text', 'image',],
  output_modalities: ['text',],
  pricing: {
    prompt: '0.000002',
    completion: '0.000004',
    cache_read: '0.000001',
  },
  reasoning: { supported_efforts: ['max', 'high', 'low',], },
};

await describe({
  name: toModels.name,
  children: [
    it({
      name: 'maps a listed chat model',
      fn: async () => {
        expect(toModels([ENTRY,],),)
          .toEqual([{
            id: ENTRY.id,
            name: ENTRY.display_name,
            api: 'openai-completions',
            provider: 'openference',
            baseUrl: 'https://api.openference.com/v1',
            input: ['text', 'image',],
            cost: {
              input: 2,
              output: 4,
              cacheRead: 1,
              cacheWrite: 0,
            },
            contextWindow: ENTRY.context_length,
            maxTokens: ENTRY.max_output_tokens,
            reasoning: true,
            thinkingLevelMap: {
              off: 'none',
              minimal: null,
              low: 'low',
              medium: null,
              high: 'high',
              xhigh: null,
              max: 'max',
            },
          },],);
      },
    },),
    it({
      name: 'fills in what an entry leaves out',
      fn: async () => {
        /**
         Model listed with no name, output limit, cached price, vision or reasoning, and no token price.
         */
        const [model,] = toModels([{
          id: 'plain',
          context_length: 1_000,
          input_modalities: ['text',],
          output_modalities: ['text',],
          pricing: {
            prompt: '-1',
            completion: '-1',
          },
        },],);
        expect(model?.name,)
          .toBe('plain',);
        expect(model?.maxTokens,)
          .toBe(1_000,);
        expect(model?.input,)
          .toEqual(['text',],);
        expect(model?.reasoning,)
          .toBe(false,);
        expect(model?.cost,)
          .toEqual({
            input: 0,
            output: 0,
            cacheRead: 0,
            cacheWrite: 0,
          },);
      },
    },),
    it({
      name: 'leaves out models that answer with no text or list no window',
      fn: async () => {
        /**
         The chat model without its window.
         */
        const { context_length: _window, ...windowless } = ENTRY;
        expect(toModels([
          {
            ...ENTRY,
            output_modalities: ['image',],
          },
          windowless,
        ],),)
          .toEqual([],);
      },
    },),
  ],
},);

await describe({
  name: modelIdAt.name,
  children: [
    it({
      name: 'uses the paid model until Dec 26, the free one through Jan 31, and then fails',
      fn: async () => {
        for (const [at, id,] of [
          ['2026-12-25T23:59:59Z', 'DeepSeek-V4.1-Flash-1214',],
          ['2026-12-26T00:00:00Z', 'DeepSeek-V4.1-Flash-1214-Free',],
          ['2027-01-31T23:59:59Z', 'DeepSeek-V4.1-Flash-1214-Free',],
        ] as const) {
          /**
           Model for that moment.
           */
          const actual = modelIdAt(new Date(at,),);
          expect(actual,)
            .toBe(id,);
        }
        expect(function afterTheEnd() {
          modelIdAt(new Date('2027-02-01T00:00:00Z',),);
        },)
          .toThrow('402: ',);
      },
    },),
  ],
},);

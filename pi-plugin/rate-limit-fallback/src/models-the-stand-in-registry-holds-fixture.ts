/**
 The models the stand-in registry holds: every pool member, the closed standard lane, and one model no pool asks.
 @module
 */

import {
  NEURALWATT_DEEPSEEK_FLEX_MODEL,
  NEURALWATT_DEEPSEEK_STANDARD_MODEL,
  OPENCODE_GO_DEEPSEEK_MODEL,
  type PooledModel,
  QWEN_PLAN_DEEPSEEK_MODEL,
  SYNTHETIC_DEEPSEEK_MODEL,
} from '@monochromatic-dev/pi-shared-model-pool/ts';

/**
 Independently pin each expected setup, including authenticated quota origins.
 The OpenAI entry serves the installed-adapter fixtures only: no pool has an OpenAI member.
 The Qwen origin is a stand-in, not the provider's endpoint; the real value is the builtin's
 (`package/pi-plugin/qwen-token-plan-individual/src/constants.ts:46`), and the quota tests never
 reach it because that provider has no quota endpoint.
 */
export const TARGETS: readonly (PooledModel & Readonly<{
  api: string;
  baseUrl: string
}>)[] = [
  {
    provider: 'openai',
    api: 'openai-responses',
    id: 'gpt-6.2-sol',
    baseUrl: 'https://api.openai.com/v1',
  },
  {
    ...QWEN_PLAN_DEEPSEEK_MODEL,
    api: 'openai-completions',
    baseUrl: 'https://qwen.example/v1',
  },
  {
    ...SYNTHETIC_DEEPSEEK_MODEL,
    api: 'openai-completions',
    baseUrl: 'https://api.synthetic.new/v2',
  },
  {
    ...OPENCODE_GO_DEEPSEEK_MODEL,
    api: 'openai-completions',
    baseUrl: 'https://opencode.ai/inference/go/v1',
  },
  {
    ...NEURALWATT_DEEPSEEK_STANDARD_MODEL,
    api: 'openai-completions',
    baseUrl: 'https://api.neuralwatt.com/v1',
  },
  {
    ...NEURALWATT_DEEPSEEK_FLEX_MODEL,
    api: 'openai-completions',
    baseUrl: 'https://api.neuralwatt.com/v1',
  },
];

/**
 The Vercel Token Pass featured model ids and the documentation they come from.

 No machine-readable source publishes this list: the gateway's public
 `GET /v1/models` carries no Token Pass marker, its
 `GET /v1/models/{creator}/{model}/endpoints` lists serving providers such as
 Wafer but no Token Pass scope, and the Vercel CLI's setup reads a list embedded
 in its own source (`vercel-labs/fx` commit cba4c4d, `token_pass.zig`) rather
 than an API. So the list stays in this one data file.

 Sources, both pages last updated 2026-12-17 (read 2026-12-19):
 - https://vercel.com/docs/ai-gateway/token-pass
 - https://vercel.com/docs/ai-gateway/token-pass/models-and-routing

 @module
 */

//region Sources

/**
 Documentation pages the featured list was copied from,
 with the last-updated date both pages state.
 */
export const VERCEL_TOKEN_PASS_FEATURED_MODEL_SOURCES = {
  pages: [
    'https://vercel.com/docs/ai-gateway/token-pass',
    'https://vercel.com/docs/ai-gateway/token-pass/models-and-routing',
  ],
  lastUpdated: '2026-12-17',
} as const;

//endregion Sources

//region Model ids

/**
 Featured model ids in the order the documentation lists them.
 Fast variants are not featured and are deliberately absent.
 */
export const VERCEL_TOKEN_PASS_FEATURED_MODEL_IDS = [
  'moonshotai/kimi-k3',
  'moonshotai/kimi-k3.1-pro',
  'zai/glm-5.3',
  'zai/glm-5.3-flash',
  'deepseek/deepseek-v4.1-flash',
  'deepseek/deepseek-v4.1-flash-1017',
  'deepseek/deepseek-v4.1-flash-1214',
  'amazon/ergo-1.0',
] as const;

//endregion Model ids

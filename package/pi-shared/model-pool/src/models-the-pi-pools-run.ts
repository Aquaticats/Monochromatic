/**
 Which provider and model each Pi pool runs, and the order the virtual writer and reviewer ask them in.

 This is the only place either is written. The router (`package/pi-plugin/rate-limit-fallback`), the subagent
 driver (`package/pi-shared/subagent-driver`), the NeuralWatt plugin (`package/pi-plugin/neuralwatt`), and their
 test fixtures read it, so moving a pool to another checkpoint or tier is one edit here. The owner asked for that
 on 2026-12-15: "Make sure we only record the model/pool list in one place for driver, virtual model, and
 whatever."

 What a pool is beyond its model stays with the package that uses it: how many runs it takes at once and why one
 is closed are the driver's (`src/pool-limits.ts` there), and when a request moves on is the router's.

 The decisions behind every entry and the order are in
 `doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md`.

 @module
 */

//region The shape of one entry

/**
 One model a pool runs, named as Pi names it on a command line and in its model registry.
 */
export type PooledModel = Readonly<{
  /**
   Provider id, the word after `--provider=`.
   */
  provider: string;

  /**
   Model id, the word after `--model=`.
   */
  id: string;
}>;

//endregion The shape of one entry

//region The models the virtual writer and reviewer ask

/**
 DeepSeek V4.1 Flash on Openference, which `package/pi-plugin/openference` registers and which fails after 2027-01-31.

 The owner, 2026-12-25: "make openference-free the first pool in the pi writer/reviewer pools."
 */
export const OPENFERENCE_FREE_DEEPSEEK_MODEL: PooledModel = {
  provider: 'openference-free',
  id: 'deepseek-v4.1-flash-1214',
};

/**
 DeepSeek V4.1 Flash on the owner's individual Qwen token plan.
 */
export const QWEN_PLAN_DEEPSEEK_MODEL: PooledModel = {
  provider: 'qwen-token-plan-individual',
  id: 'deepseek-v4.1-flash-1214',
};

/**
 DeepSeek V4.1 Flash on Synthetic, the one member no pool of the driver counts.
 */
export const SYNTHETIC_DEEPSEEK_MODEL: PooledModel = {
  provider: 'synthetic',
  id: 'hf:deepseek-ai/DeepSeek-V4.1-Flash-1214',
};

/**
 DeepSeek V4.1 Flash on `opencode-go`, which names no checkpoint.
 */
export const OPENCODE_GO_DEEPSEEK_MODEL: PooledModel = {
  provider: 'opencode-go',
  id: 'deepseek-v4.1-flash',
};

/**
 DeepSeek V4.1 Flash on NeuralWatt's flex lane, at the tier that waits a minute at most for capacity.

 NeuralWatt lists no tiered id, so its plugin adds this one to Pi's catalog, and its rate-limit endpoint is asked
 about the lane under the plain id (`plainFlexIdOf` in `flex-lane-of-a-neuralwatt-model-id.ts`).
 */
export const NEURALWATT_DEEPSEEK_FLEX_MODEL: PooledModel = {
  provider: 'neuralwatt',
  id: 'deepseek-v4.1-flash-flex-10',
};

/**
 Muse Ember 1.1 through OpenRouter, asked after every plan member and just before Vercel's route to the same model.

 The owner's words on 2026-12-31: "Add openrouter muse ember 1.1 to our pool.", and later that day: "Put openrouter
 just before vercel in the pool, because openrouter's credits are expiring on 23rd and 25th." Its window and prices
 come from Pi's catalog at run time, not from here.
 */
export const OPENROUTER_EMBER_MODEL: PooledModel = {
  provider: 'openrouter',
  id: 'meta/muse-ember-1.1',
};

/**
 Muse Ember 1.1 through Vercel AI Gateway, the last member, which both virtual selections ask after every other one
 refuses, whatever the refusal was.

 The owner's words on 2026-12-19: "Still wrong. I meant put Ember as the last member in the pool so we never
 run out of concurrency." Vercel is the route because two trial runs through it met no rate limit where the
 same model through Vertex met 72. Its window and prices come from Pi's catalog at run time, not from here.
 */
export const VERCEL_AI_GATEWAY_EMBER_MODEL: PooledModel = {
  provider: 'vercel-ai-gateway',
  id: 'meta/muse-ember-1.1',
};

/**
 Members both virtual selections ask, in the order they ask them.

 One list for both, because the owner typed "Change writer's list to match the reviewer's list." on 2026-11-27.
 The provider named `deepseek` is never a member. A tuple rather than an array, so a consumer that names each
 member by its place stops compiling when a member is added or leaves.

 Ember's routes are always last here, after every member whose allowance a quota read orders; the router keeps
 them last whatever that order is.
 */
export const WRITER_AND_REVIEWER_MODELS: readonly [
  PooledModel,
  PooledModel,
  PooledModel,
  PooledModel,
  PooledModel,
  PooledModel,
  PooledModel,
] = [
  OPENFERENCE_FREE_DEEPSEEK_MODEL,
  QWEN_PLAN_DEEPSEEK_MODEL,
  SYNTHETIC_DEEPSEEK_MODEL,
  OPENCODE_GO_DEEPSEEK_MODEL,
  NEURALWATT_DEEPSEEK_FLEX_MODEL,
  OPENROUTER_EMBER_MODEL,
  VERCEL_AI_GATEWAY_EMBER_MODEL,
];

//endregion The models the virtual writer and reviewer ask

//region The virtual selections

/**
 Provider id the router registers, which a run on a virtual selection names.
 */
export const VIRTUAL_SELECTION_PROVIDER = 'rate-limit-fallback';

/**
 Model id of the virtual writer.
 */
export const VIRTUAL_WRITER_ID = 'writer';

/**
 Model id of the virtual reviewer.
 */
export const VIRTUAL_REVIEWER_ID = 'reviewer';

//endregion The virtual selections

//region The models only the driver's pools run

/**
 DeepSeek V4.1 Flash on NeuralWatt's standard lane, which the owner closed on 2026-12-15 and no virtual selection asks.

 The driver still names it, because a run whose command line names no model reads as this one.
 */
export const NEURALWATT_DEEPSEEK_STANDARD_MODEL: PooledModel = {
  provider: 'neuralwatt',
  id: 'deepseek-v4.1-flash',
};

/**
 Kimi K3.1 Pro on NeuralWatt's flex lane, which the owner closed on 2026-11-15.
 */
export const NEURALWATT_KIMI_FLEX_MODEL: PooledModel = {
  provider: 'neuralwatt',
  id: 'kimi-k3.1-pro-flex',
};

/**
 Qwen 4 Max on the owner's individual Qwen token plan, which every review of a change runs on. It was the model's preview until
 2026-12-15, when the plan's listing held the release and no longer the preview.
 */
export const QWEN_PLAN_QWEN4_MAX_MODEL: PooledModel = {
  provider: 'qwen-token-plan-individual',
  id: 'qwen4-max',
};

//endregion The models only the driver's pools run

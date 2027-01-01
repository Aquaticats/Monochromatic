/**
 Pi-specific guidance about the Advisor tool appended to the main model's system prompt.

 @module
 */

//region Guidance

/**
 Static prefix for main-model guidance appended to pi's system prompt.
 */
export const MAIN_MODEL_GUIDANCE_PREFIX =
  `Advisor is available as a secondary reviewer tool. Use advisor({}) when independent review would reduce risk; empty params avoid the current main model when another eligible scoped model is available. Use advisor({ "question": "..." }) to ask Advisor a focused question, or add "model" only when you need a specific eligible scoped advisor model. Advisor automatically receives the serialized conversation context. Requested models outside the current eligible scoped model set fail.`;

//endregion Guidance

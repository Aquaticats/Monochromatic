/**
 What a NeuralWatt model id says about the flex lane it runs on.

 NeuralWatt names a flex lane by a suffix on the model id, and a tier of that lane by a number after the suffix
 (https://docs.neuralwatt.com/guides/flex-tier.md, "Named tiers (limited preview)"). Its model listing and its
 rate-limit endpoint know the plain lane alone: `GET https://api.neuralwatt.com/v1/rate_limits` answered
 `400 "Unknown model(s): deepseek-v4.1-flash-flex-10"` on 2026-12-15. All flex requests of an account share one
 low-priority concurrency pool (the same page, "Rate limits and concurrency"), so a tier is asked about under the
 plain lane's id.

 @module
 */

/**
 Suffix that names the flex lane of a NeuralWatt model.
 */
export const FLEX_LANE_SUFFIX = '-flex';

/**
 Suffix that names the `flex-10` tier of that lane, the one tier a pool runs.
 */
export const FLEX_10_TIER_SUFFIX = '-flex-10';

/**
 Id NeuralWatt's listing and rate-limit endpoint know a model by: the plain flex lane's for a model on the
 `flex-10` tier, and the model's own for every other.

 @param id - NeuralWatt model id

 @returns id without its tier

 @example
 ```ts
 plainFlexIdOf('glm-5.3-flex-10'); // 'glm-5.3-flex'
 ```
 */
export function plainFlexIdOf(id: string,): string {
  return id.endsWith(FLEX_10_TIER_SUFFIX,)
    ? `${id.slice(
      0,
      -FLEX_10_TIER_SUFFIX.length,
    )}${FLEX_LANE_SUFFIX}`
    : id;
}

/**
 Whether a NeuralWatt model id names a flex lane, at any tier.

 @param id - NeuralWatt model id

 @returns `true` for the plain lane and for its `flex-10` tier

 @example
 ```ts
 runsOnAFlexLane('glm-5.3-flex-10'); // true
 ```
 */
export function runsOnAFlexLane(id: string,): boolean {
  return plainFlexIdOf(id,)
    .endsWith(FLEX_LANE_SUFFIX,);
}

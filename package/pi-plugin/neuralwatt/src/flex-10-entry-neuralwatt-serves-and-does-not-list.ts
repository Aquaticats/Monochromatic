/**
 The catalog entry of the `flex-10` model a Pi pool runs, which Neuralwatt serves and lists nowhere.

 Neuralwatt sells named flex tiers as a limited preview: an enrolled account selects one by appending the
 tier to a flex model's id, and `flex-10` waits 60 seconds at most for capacity where plain flex waits five
 minutes at most (https://docs.neuralwatt.com/guides/flex-tier.md, "Named tiers (limited preview)" and
 "Pricing"). Its `/v1/models` answer holds no tiered id, with or without the account's key (read
 2026-12-15T08:21:35-05:00), so a catalog built from that answer alone leaves Pi unable to resolve the model
 the writer and reviewer pools ask.

 Only the model a pool runs gets an entry, read from `@monochromatic-dev/pi-shared-model-pool`. Pi's `model-retirement` plugin reads `-flex-10` as a newer version of
 `-flex` and stops offering the plain one, so an entry for every flex model would take each plain flex model
 out of the picker.

 @module
 */

import type {
  NeuralWattModelFacts,
  NeuralWattModelPricing,
} from '@monochromatic-dev/agent-harness-shared-neuralwatt-listing/ts';
import {
  FLEX_LANE_SUFFIX,
  NEURALWATT_DEEPSEEK_FLEX_MODEL,
  plainFlexIdOf,
} from '@monochromatic-dev/pi-shared-model-pool/ts';

//region The ids and the price

/**
 Model id of the pool's flex model, which selects the tier when it names one.
 */
export const POOL_FLEX_MODEL_ID: string = NEURALWATT_DEEPSEEK_FLEX_MODEL.id;

/**
 Model id of the plain flex lane, whose window, inputs and efforts the tier shares.
 */
const PLAIN_FLEX_MODEL_ID = plainFlexIdOf(POOL_FLEX_MODEL_ID,);

/**
 Model id of the standard lane, whose listed price the tier's price is a share of.
 */
const STANDARD_MODEL_ID = PLAIN_FLEX_MODEL_ID.slice(
  0,
  -FLEX_LANE_SUFFIX.length,
);

/**
 Share of the standard price the tier charges, from the "Pricing" table of
 https://docs.neuralwatt.com/guides/flex-tier.md ("10% off", multiplier `0.90`), because no listing publishes it.
 */
export const FLEX_10_PRICE_MULTIPLIER = 0.9;

//endregion The ids and the price

//region The entry

/**
 Price the tier charges, from the standard lane's listed price.

 @param standard - listed pricing of the standard lane

 @returns that pricing at the tier's share, each rate the listing leaves out left out here too
 */
function pricingAtFlex10(standard: NeuralWattModelPricing,): NeuralWattModelPricing {
  /**
   Rates the listing may each leave out.
   */
  const {
    inputPerMillion,
    outputPerMillion,
    cachedInputPerMillion,
    cachedOutputPerMillion,
  } = standard;
  return {
    ...standard,
    ...(inputPerMillion === undefined
      ? {}
      : { inputPerMillion: inputPerMillion * FLEX_10_PRICE_MULTIPLIER, }),
    ...(outputPerMillion === undefined
      ? {}
      : { outputPerMillion: outputPerMillion * FLEX_10_PRICE_MULTIPLIER, }),
    ...(cachedInputPerMillion === undefined
      ? {}
      : { cachedInputPerMillion: cachedInputPerMillion * FLEX_10_PRICE_MULTIPLIER, }),
    ...(cachedOutputPerMillion === undefined
      ? {}
      : { cachedOutputPerMillion: cachedOutputPerMillion * FLEX_10_PRICE_MULTIPLIER, }),
    serviceTier: 'flex',
    flexDiscountMultiplier: FLEX_10_PRICE_MULTIPLIER,
  };
}

/**
 Add the tier's entry right after the plain flex lane it is a tier of.

 A listing without that lane gets no entry, because nothing then says the model is served at all. A listing
 that names the pool's model itself keeps its own entry, which is also what happens when the pool runs the
 plain lane.

 @param facts - model facts the listing mapping produced

 @returns the same facts with the tier's entry added, in listing order

 @example
 ```typescript
 const served = withFlex10Entry({ facts: mapNeuralWattListing({ listing }) });
 ```
 */
export function withFlex10Entry({
  facts,
}: {
  readonly facts: readonly NeuralWattModelFacts[];
},): readonly NeuralWattModelFacts[] {
  if (facts.some(function isTheTier(one,) {
    return one.id === POOL_FLEX_MODEL_ID;
  },))
    return facts;
  /**
   Facts of the standard lane, absent when the listing names no such lane.
   */
  const standard = facts.find(function isTheStandardLane(one,) {
    return one.id === STANDARD_MODEL_ID;
  },);
  return facts.flatMap(function withItsTier(one,): readonly NeuralWattModelFacts[] {
    if (one.id !== PLAIN_FLEX_MODEL_ID)
      return [one,];
    /**
     What the tier shares with the plain flex lane, which is everything but the price.
     */
    const {
      pricing: _plainFlexPricing,
      ...shared
    } = one;
    return [
      one,
      {
        ...shared,
        id: POOL_FLEX_MODEL_ID,
        name: `${standard?.name ?? STANDARD_MODEL_ID} (flex-10)`,
        ...(standard?.pricing === undefined ? {} : { pricing: pricingAtFlex10(standard.pricing,), }),
      },
    ];
  },);
}

//endregion The entry

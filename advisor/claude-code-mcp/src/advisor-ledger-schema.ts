/**
 Valibot schema for one complete call ledger line.

 @module
 */

import * as v from 'valibot';

import { NON_NEGATIVE_MINIMUM, } from './advisor-ledger-constants.ts';
import type { AdvisorLedgerEntry, } from './advisor-ledger-types.ts';

//region Schemas

/**
 Schema for one required non-empty ledger string.
 */
const NonEmptyStringSchema: v.GenericSchema<string> = v.pipe(
  v.string(),
  v.minLength(1,),
);

/**
 Schema for a non-negative finite ledger number.
 */
const NonNegativeNumberSchema: v.GenericSchema<number> = v.pipe(
  v.number(),
  v.finite(),
  v.minValue(NON_NEGATIVE_MINIMUM,),
);

/**
 Schema for a non-negative whole ledger number.
 */
const NonNegativeIntegerSchema: v.GenericSchema<number> = v.pipe(
  v.number(),
  v.finite(),
  v.integer(),
  v.minValue(NON_NEGATIVE_MINIMUM,),
);

/**
 Schema for one complete ledger line.
 */
export const LedgerEntrySchema: v.GenericSchema<AdvisorLedgerEntry> = v.object({
  time: NonEmptyStringSchema,
  sessionId: NonEmptyStringSchema,
  toolCallId: NonEmptyStringSchema,
  model: v.exactOptional(NonEmptyStringSchema,),
  fallbackReason: v.exactOptional(NonEmptyStringSchema,),
  serializedTextBytes: NonNegativeIntegerSchema,
  tokens: NonNegativeIntegerSchema,
  seconds: NonNegativeNumberSchema,
  outcome: NonEmptyStringSchema,
},);

//endregion Schemas

/**
 What one member's terminal failure means: the event that ends the request here, or the sentinel
 standing for a request handed to the following member. @module
 */

import type { TerminalError, } from './pool-observations.ts';

//region Decision result

/**
 The one decision that yields nothing: the member handed the request on with its own answer recorded.

 A sentinel rather than a nullish value, so absence stays out of this package's types (`AGENTS.md`
 rule `no-nullish-union`): the only other value a decision can be is the event the caller hands Pi.
 */
export const MOVES_ON: unique symbol = Symbol(
  'sentinel standing for a request handed to the following member',
);

/**
 What one member's terminal failure means: the event that ends the request here, or {@link MOVES_ON}.
 */
export type AttemptDecision = TerminalError | typeof MOVES_ON;


//endregion Decision result

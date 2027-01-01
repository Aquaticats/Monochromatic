/**
 Deciding whether a run starts again on another machine after its provider took
 one away, and when the next one must not be spot.

 @module
 */

import type { RunCommitMachineGoneReason, } from './machine-gone.ts';

//region Losses

/**
 One machine its provider took away during a run.
 */
export type LostMachine = {
  /**
   How long the machine stood, in seconds, as the line about it prints them.
   */
  readonly durationSeconds: string;
  /**
   Name the provider knew the machine by.
   */
  readonly fullName: string;
  /**
   Zone or region the machine stood in, when the provider named it.
   */
  readonly place?: string;
  /**
   Provider word of the machine.
   */
  readonly provider: string;
};

/**
 Machines a run loses before it asks for one that is not spot: one loss is
 ordinary for spot capacity, and a second in the same run says that spot
 capacity is short at the moment.
 */
export const LOSSES_BEFORE_NO_SPOT = 2;

/**
 Whether the provider may have ended the machine without the command having a
 part in it. An unknown reason counts, because the caller asked not to lose the
 work and the question to the provider can fail; a machine that shut itself
 down, or that somebody ended, does not.

 @param reason - provider's reason for the end, or nothing when the machine was not reported gone

 @returns whether the command may run again

 @example
 ```ts
 providerTookTheMachine({ kind: 'spot-taken-back' }); // true
 ```
 */
export function providerTookTheMachine(reason?: RunCommitMachineGoneReason,): boolean {
  if (reason === undefined)
    return false;
  return (reason.kind !== 'because') || (reason.byProvider === true);
}

/**
 Whether one more machine is asked for after a loss, so that a run ends by
 itself: a run that may leave spot ends with the loss of the machine that was
 not spot, and a run that asked for spot alone ends when a provider takes a
 second machine, which comes only after every other provider was asked.

 @param earlierLosses - machines lost before this one

 @param onlySpot - whether the caller asked for spot machines alone

 @param provider - provider of the machine just lost

 @returns whether the command starts again

 @example
 ```ts
 startsAgainAfterALoss({ earlierLosses: [], onlySpot: false, provider: 'beam' }); // true
 ```
 */
export function startsAgainAfterALoss({
  earlierLosses,
  onlySpot,
  provider,
}: {
  readonly earlierLosses: readonly LostMachine[];
  readonly onlySpot: boolean;
  readonly provider: string;
},): boolean {
  if (!onlySpot)
    return earlierLosses.length < LOSSES_BEFORE_NO_SPOT;
  return !earlierLosses.some(function sameProvider(loss,) {
    return loss.provider === provider;
  },);
}

//endregion Losses

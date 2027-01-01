/**
 The order a job is asked of the places this chain can send it to, and the words
 that say that order.

 `create`, `run-commit` and `sizes` all read the order here, so a listing cannot
 state a place order the chain does not follow.

 @module
 */

import type { MachineKind, } from '../machine-kind.ts';

//region Types

/**
 Where this workstation stands in the order one job is asked of places: first
 while its room admits the job, last when only its load sent the job away, and
 never when its route cannot run the job.

 @example
 ```ts
 const standing: WorkstationStanding = 'last';
 ```
 */
export type WorkstationStanding = 'first' | 'last' | 'never' | 'not-rented';

/**
 One place a job is asked of: this workstation's local route, or the cloud
 offers of the job's kind.

 @example
 ```ts
 const place: AskPlace = 'cloud-offers';
 ```
 */
export type AskPlace = 'this-workstation' | 'cloud-offers';

//endregion Types

//region The order

/**
 The places one job is asked of, in the order the chain asks them.

 @param standing - where this workstation stands

 @returns the places in the order asked

 @example
 ```ts
 askOrder({ standing: 'last' }); // ['cloud-offers', 'this-workstation']
 ```
 */
export function askOrder({
  standing,
}: {
  readonly standing: WorkstationStanding;
},): readonly AskPlace[] {
  if (standing === 'first')
    return [
      'this-workstation',
      'cloud-offers',
    ];
  if (standing === 'last')
    return [
      'cloud-offers',
      'this-workstation',
    ];
  return ['cloud-offers',];
}

/**
 Says which place comes when, in the order {@link askOrder} gives, for a `sizes`
 listing's header.

 @param kind - kind of machine the job runs on

 @param standing - where this workstation stands

 @returns one sentence naming the places in the order the chain asks them

 @example
 ```ts
 describeAskOrder({ kind: 'container', standing: 'last' });
 // "the fitting containers and virtual machines of Beam, Google Cloud and AWS by price first, then this workstation's Podman last when no cloud takes the job, which costs nothing by the hour"
 ```
 */
export function describeAskOrder({
  kind,
  standing,
}: {
  readonly kind: MachineKind;
  readonly standing: WorkstationStanding;
},): string {
  /**
   This workstation's route for this kind of job, as a person reads it.
   */
  const local = (kind === 'container')
    ? "this workstation's Podman"
    : "this workstation's libvirt";
  /**
   The cloud offers of this kind, as a person reads them.
   */
  const clouds = (kind === 'container')
    ? 'the fitting containers and virtual machines of Beam, Google Cloud and AWS by price'
    : 'the fitting virtual machines of Beam, Google Cloud and AWS by price';
  /**
   One phrase per place, in the order the chain asks them.
   */
  const phrases: string[] = askOrder({ standing, },)
    .map(function phraseOf(place,) {
      return (place === 'this-workstation') ? local : clouds;
    },);
  if (standing === 'never')
    return `${phrases.join(' then ',)}, while ${local} cannot run the job`;
  if (standing === 'not-rented')
    return `${phrases.join(' then ')}, because a rental kind asks only places that rent`;
  if (standing === 'first')
    return `${phrases[0] ?? ''} first, then ${phrases[1] ?? ''}, and ${local} costs nothing by the hour`;
  return `${phrases[0] ?? ''} first, then ${phrases[1] ?? ''} last when no cloud takes the job, which costs nothing by the hour`;
}

//endregion The order

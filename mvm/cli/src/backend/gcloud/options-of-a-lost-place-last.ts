/**
 Puts the options in the place of a machine its provider took away behind every
 other option of a create.

 @module
 */

import type { GcloudCreateOption, } from './create-size-types.ts';

/**
 Moves the options in a lost machine's zone or region behind every other
 option, so the next start asks another place first.

 @param lostPlace - zone or region of the machine taken away, when known

 @param options - options in their order

 @returns options with those of the lost place last

 @example
 ```ts
 const ordered = optionsWithLostPlaceLast({ lostPlace: 'us-central1-a', options });
 ```
 */
export function optionsWithLostPlaceLast({
  lostPlace,
  options,
}: {
  readonly lostPlace?: string;
  readonly options: readonly GcloudCreateOption[];
},): readonly GcloudCreateOption[] {
  if ((lostPlace === undefined) || (lostPlace === ''))
    return options;
  /**
   Options outside the lost place.
   */
  const elsewhere: GcloudCreateOption[] = [];
  /**
   Options inside the lost place.
   */
  const here: GcloudCreateOption[] = [];
  for (const option of options) {
    /**
     Zone and region this option asks in.
     */
    const {
      attempt: {
        region,
        zone,
      },
    } = option;
    if ((zone === lostPlace) || (region === lostPlace))
      here.push(option,);
    else
      elsewhere.push(option,);
  }
  return [
    ...elsewhere,
    ...here,
  ];
}

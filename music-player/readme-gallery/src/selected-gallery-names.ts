/**
 The gallery accepts a selection for one session, several sessions or particular images.

 @packageDocumentation
 */

import { CheckFailureError, } from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';

/**
 Select images or sessions in capture order so a partial refresh preserves the other measurements.

 @param names - valid image or session names

 @param only - comma-separated names or an empty string for every entry

 @returns each requested name once

 @throws CheckFailureError for an unknown name

 @example
 ```ts
 selectedGalleryNames({ names: ['day', 'night',], only: 'night', },);
 ```
 */
export function selectedGalleryNames(
  {
    names,
    only,
  }: {
    readonly names: readonly string[];
    readonly only: string;
  },
): readonly string[] {
  if (only === '')
    return names;
  /**
   Validate every name before writing a file. Duplicate requests use one search.
   */
  const known = new Set(names,);
  /**
   A selection can span both platform records.
   */
  const requested = new Set(only.split(',',),);
  for (const name of requested) {
    if (!known.has(name,))
      throw new CheckFailureError(`No gallery entry named "${name}". Expected one of ${names.join(', ',)}.`,);
  }
  return names.filter(function included(name,) {
    return requested.has(name,);
  },);
}

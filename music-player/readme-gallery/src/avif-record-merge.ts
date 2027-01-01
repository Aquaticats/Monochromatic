/**
 Merging a newly measured AVIF batch into an earlier run's record without dropping untouched captures.

 @example
 ```ts
 import { carriedAvifRecord, } from './avif-record-merge.ts';

 carriedAvifRecord({ names: ['a', 'b',], previous: { images: [a1, b1,], }, searched: [a2,], },);
 ```

 @packageDocumentation
 */

import type { AvifRecord, } from './records.ts';

/**
 The AVIF record a run writes: for each image of the two captures, in their order, what this run measured, or else what
 an earlier run's record holds for it, so a run narrowed to one image keeps every other image's measurements.

 An image that neither run measured has no entry, and an entry of the earlier record whose image no capture holds any
 more is dropped, so the record never names a file the captures do not.

 @param names - every image of both captures, in the order the run walks them

 @param previous - the record an earlier run wrote, with no images when none did

 @param searched - what this run measured, which replaces the earlier run's entry for the same image

 @returns the record to write

 @example
 ```ts
 carriedAvifRecord({ names: ['a', 'b',], previous: { images: [a1, b1,], }, searched: [a2,], },); // { images: [a2, b1,] }
 ```
 */
export function carriedAvifRecord(
  {
    names,
    previous,
    searched,
  }: {
    readonly names: readonly string[];
    readonly previous: AvifRecord;
    readonly searched: AvifRecord['images'];
  },
): AvifRecord {
  /**
   The earlier run's entries by image name.
   */
  const earlier = new Map(previous
    .images
    .map(function byName(image,) {
      return [
        image.name,
        image,
      ] as const;
    },),);
  /**
   This run's entries by image name.
   */
  const fresh = new Map(searched.map(function byName(image,) {
    return [
      image.name,
      image,
    ] as const;
  },),);
  return {
    images: names.flatMap(function entryOf(name,) {
      /**
       The entry this image keeps: this run's, else the earlier run's, else none.
       */
      const kept = fresh.get(name,) ?? earlier.get(name,);
      return kept === undefined ? [] : [kept,];
    },),
  };
}

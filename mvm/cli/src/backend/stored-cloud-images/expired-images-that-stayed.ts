/**
 Ending an update with an error when an expired stored image may still stand.

 Every stored cloud image goes after a day, and an update is what removes one no
 create has met. An update that only logged a failed listing or a failed removal
 would end well, and whatever started it, the daily update for one, would never
 learn that an image stayed.

 @module
 */

//region Error

/**
 An update did its other work, and an expired stored image stands or may stand.

 @example
 ```ts
 throw new ExpiredImagesStayedError('the stored dev-tools images could not be listed');
 ```
 */
export class ExpiredImagesStayedError extends Error {
  /**
   Name printed before the message.
   */
  public override readonly name: string = 'ExpiredImagesStayedError';
}

//endregion Error

//region Check

/**
 One expired image or template a sweep could not remove.
 */
type RemovalFailure = {
  /**
   Name of what stayed.
   */
  readonly name: string;
  /**
   Why it stayed.
   */
  readonly reason: string;
};

/**
 Throws when a sweep of expired stored images left one, or could not look.

 @param backend - backend word the ways forward name

 @param failures - expired images the sweep could not remove

 @param listingFailure - why the listing could not be read; absent when it was read

 @param what - plural words for what is stored, such as `dev-tools images`

 @throws {@link ExpiredImagesStayedError} When the listing failed or a removal did

 @example
 ```ts
 throwWhenExpiredImagesStayed({ backend: 'gcloud', failures: [], what: 'dev-tools images', },);
 ```
 */
export function throwWhenExpiredImagesStayed({
  backend,
  failures,
  listingFailure,
  what,
}: {
  readonly backend: string;
  readonly failures: readonly RemovalFailure[];
  readonly listingFailure?: string;
  readonly what: string;
},): void {
  if (listingFailure !== undefined) {
    throw new ExpiredImagesStayedError(
      `the stored ${what} could not be listed, so an expired one may still stand: ${listingFailure}. Run the update again, or see what stands with: mvm --backend ${backend} leftovers`,
    );
  }
  if (failures.length > 0) {
    throw new ExpiredImagesStayedError(
      `expired ${what} could not be removed: ${
        failures.map(function nameAndReason({
          name,
          reason,
        },) {
          return `${name} (${reason})`;
        },)
          .join('; ',)
      }. Remove one by name with: mvm --backend ${backend} remove-image <name>`,
    );
  }
}

//endregion Check

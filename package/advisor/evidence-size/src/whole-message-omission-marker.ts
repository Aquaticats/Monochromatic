/**
 Text of the one marker a whole-message cut puts where the middle was.

 @module
 */

//region Constants

/**
 Opening of the text a whole-message omission marker carries.
 */
const OMISSION_MARKER_OPENING = '[advisor: ';

/**
 Ending of the text a whole-message omission marker carries.
 */
const OMISSION_MARKER_ENDING =
  ' left out from the middle of the conversation]';

/**
 Count that takes the singular noun instead of the plural one.
 */
const SINGLE_COUNT = 1;

//endregion Constants

//region Public API

/**
 Build the one omission marker's text from the counts it reports.

 @param options - whole items and characters left out

 @returns marker text naming both counts

 @example
 ```typescript
 omissionMarkerText({ omittedItems: 2, omittedChars: 40 });
 ```
 */
export function omissionMarkerText(
  options: {
    readonly omittedItems: number;
    readonly omittedChars: number;
  },
): string {
  /**
   Counts the marker reports.
   */
  const {
    omittedItems,
    omittedChars,
  } = options;
  /**
   Noun agreeing with the number of whole items left out.
   */
  const itemNoun = omittedItems === SINGLE_COUNT ? 'item' : 'items';
  /**
   Number of whole items as text, used once in the marker.
   */
  const itemCount = String(omittedItems,);
  /**
   Number of characters as text, used once in the marker.
   */
  const charCount = String(omittedChars,);
  return `${OMISSION_MARKER_OPENING}${itemCount} ${itemNoun}`
    + ` and ${charCount} characters${OMISSION_MARKER_ENDING}`;
}

//endregion Public API

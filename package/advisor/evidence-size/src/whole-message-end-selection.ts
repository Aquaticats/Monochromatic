/**
 Choosing which whole items stay at the two ends of a fitted conversation.

 @module
 */

import { omissionMarkerText, } from './whole-message-omission-marker.ts';
import {
  WHOLE_MESSAGES_CANNOT_BE_SHORTER,
  type WholeMessageLike,
} from './whole-message-fit-result.ts';

//region Types

/**
 One end of the kept prefix and suffix a shrink can next leave out.
 */
export type BoundaryChoice =
  | { readonly found: false }
    | {
      readonly found: true;
      readonly fromHead: boolean;
      readonly chars: number;
    };

/**
 Ends a fit keeps, with the counts its marker names.
 */
export type KeptEndSelection = {
  /**
   Items kept from the start of the list.
   */
  readonly headItems: number;
  /**
   Items kept from the end of the list.
   */
  readonly tailItems: number;
  /**
   Items left out between the kept prefix and suffix.
   */
  readonly omittedItems: number;
  /**
   Characters of the left-out item texts.
   */
  readonly omittedChars: number;
  /**
   Characters of the kept item texts.
   */
  readonly keptChars: number;
  /**
   Marker text naming the omitted counts.
   */
  readonly markerText: string;
};

//endregion Types

//region Constants

/**
 Fewest items that still have an interior message a first cut can omit.
 */
const INTERIOR_CUT_MIN_ITEMS = 3;

//endregion Constants

//region Selection

/**
 Share the room between the two ends until no more whole item fits either.

 Each next item goes to the end currently holding fewer characters, so the
 kept prefix and suffix carry comparable character amounts. An item that does
 not fit its end blocks that end: subsequent items are past it and cannot be
 kept without breaking the contiguous prefix or suffix.

 @param options - items, their total characters, and the room to stay within

 @returns kept ends and marker details, or the sentinel when no cut fits

 @example
 ```typescript
 selectKeptEnds({ items, totalChars: 100, budgetChars: 80 });
 ```
 */
export function selectKeptEnds(
  options: {
    readonly items: readonly WholeMessageLike[];
    readonly totalChars: number;
    readonly budgetChars: number;
  },
): KeptEndSelection | typeof WHOLE_MESSAGES_CANNOT_BE_SHORTER {
  /**
   Inputs this selection scans.
   */
  const {
    items,
    totalChars,
    budgetChars,
  } = options;
  return (function scanEnds():
    KeptEndSelection | typeof WHOLE_MESSAGES_CANNOT_BE_SHORTER {
    /**
     Cursor of the next item from the start.
     */
    let headIndex = 0;
    /**
     Cursor of the next item from the end.
     */
    let tailIndex = items.length - 1;
    /**
     Items accepted from the start.
     */
    let headItems = 0;
    /**
     Items accepted from the end.
     */
    let tailItems = 0;
    /**
     Characters accepted from the start.
     */
    let headChars = 0;
    /**
     Characters accepted from the end.
     */
    let tailChars = 0;
    /**
     Characters accepted from both ends together.
     */
    let keptChars = 0;
    /**
     Whether the next head item could not fit.
     */
    let headBlocked = false;
    /**
     Whether the next tail item could not fit.
     */
    let tailBlocked = false;
    while ((headIndex <= tailIndex) && ((!headBlocked) || (!tailBlocked))) {
      /**
       Whether the head is the side whose next whole item is tried.
       */
      const tryHead = (!headBlocked) && (tailBlocked || (headChars <= tailChars));
      if (tryHead) {
        /**
         Next candidate item from the head.
         */
        const candidate = items[headIndex];
        if (candidate === undefined) {
          headBlocked = true;
          continue;
        }
        /**
         Characters this candidate's text holds.
         */
        const candidateChars = candidate
          .text
          .length;
        /**
         Kept characters if this candidate joins the prefix.
         */
        const nextKeptChars = keptChars + candidateChars;
        /**
         Items still left out if this candidate joins the prefix.
         */
        const nextOmittedItems = items.length
          - headItems
          - tailItems
          - 1;
        if (nextOmittedItems === 0) {
          headBlocked = true;
          continue;
        }
        /**
         Characters still left out for the marker's count.
         */
        const nextOmittedChars = totalChars - nextKeptChars;
        /**
         Marker length for the counts this candidate would leave out.
         */
        const nextMarkerLength = omissionMarkerText({
          omittedItems: nextOmittedItems,
          omittedChars: nextOmittedChars,
        },)
          .length;
        if ((nextKeptChars + nextMarkerLength) > budgetChars) {
          headBlocked = true;
          continue;
        }
        headIndex += 1;
        headItems += 1;
        headChars += candidateChars;
        keptChars = nextKeptChars;
        continue;
      }
      /**
       Next candidate item from the tail.
       */
      const candidate = items[tailIndex];
      if (candidate === undefined) {
        tailBlocked = true;
        continue;
      }
      /**
       Characters this candidate's text holds.
       */
      const candidateChars = candidate
        .text
        .length;
      /**
       Kept characters if this candidate joins the suffix.
       */
      const nextKeptChars = keptChars + candidateChars;
      /**
       Items still left out if this candidate joins the suffix.
       */
      const nextOmittedItems = items.length
        - headItems
        - tailItems
        - 1;
      if (nextOmittedItems === 0) {
        tailBlocked = true;
        continue;
      }
      /**
       Characters still left out for the marker's count.
       */
      const nextOmittedChars = totalChars - nextKeptChars;
      /**
       Marker length for the counts this candidate would leave out.
       */
      const nextMarkerLength = omissionMarkerText({
        omittedItems: nextOmittedItems,
        omittedChars: nextOmittedChars,
      },)
        .length;
      if ((nextKeptChars + nextMarkerLength) > budgetChars) {
        tailBlocked = true;
        continue;
      }
      tailIndex -= 1;
      tailItems += 1;
      tailChars += candidateChars;
      keptChars = nextKeptChars;
    }
    /**
     Items left out between the accepted prefix and suffix.
     */
    const omittedItems = items.length
      - headItems
      - tailItems;
    /**
     Characters of those left-out item texts.
     */
    const omittedChars = totalChars - keptChars;
    /**
     Marker naming the final omitted counts.
     */
    const markerText = omissionMarkerText({
      omittedItems,
      omittedChars,
    },);
    if ((keptChars + markerText.length) > budgetChars)
      return WHOLE_MESSAGES_CANNOT_BE_SHORTER;
    return {
      headItems,
      tailItems,
      omittedItems,
      omittedChars,
      keptChars,
      markerText,
    };
  })();
}

/**
 Choose the first middle item a shrink from an uncut fit leaves out.

 The largest interior item is chosen so the first retry buys the most room,
 as the package's part removal does. A list too short to have an interior
 chooses its largest item instead.

 @param items - non-empty items in conversation order

 @returns index of the item to leave out first

 @example
 ```typescript
 chooseInitialOmittedIndex(items);
 ```
 */
export function chooseInitialOmittedIndex(
  items: readonly WholeMessageLike[],
): number {
  /**
   First index a first cut may omit, which skips the endpoints when one exists.
   */
  const startIndex = items.length >= INTERIOR_CUT_MIN_ITEMS ? 1 : 0;
  /**
   End of the scan, which stops before the last item when an interior exists.
   */
  const endIndex = items.length >= INTERIOR_CUT_MIN_ITEMS
    ? items.length - 1
    : items.length;
  return (function scanMiddle(): number {
    /**
     Index of the longest item seen so far.
     */
    let bestIndex = startIndex;
    /**
     Length of the longest item seen so far, below zero before any is seen.
     */
    let bestChars = -1;
    for (let index = startIndex; index < endIndex; index += 1) {
      /**
       Candidate item at this index.
       */
      const candidate = items[index];
      if (candidate === undefined)
        continue;
      /**
       Characters this candidate's text holds.
       */
      const candidateChars = candidate
        .text
        .length;
      if (candidateChars > bestChars) {
        bestChars = candidateChars;
        bestIndex = index;
      }
    }
    return bestIndex;
  })();
}

/**
 Choose the larger message bordering the omitted middle to leave out next.

 The head boundary wins a tie so the choice stays deterministic while both
 ends still lose one message each in turn.

 @param options - items and the kept item counts of each end

 @returns which boundary to remove and its character count, or none when no
 kept item remains

 @example
 ```typescript
 chooseBoundaryRemoval({ items, headItems: 2, tailItems: 1 });
 ```
 */
export function chooseBoundaryRemoval(
  options: {
    readonly items: readonly WholeMessageLike[];
    readonly headItems: number;
    readonly tailItems: number;
  },
): BoundaryChoice {
  /**
   Inputs this boundary choice reads.
   */
  const {
    items,
    headItems,
    tailItems,
  } = options;
  if (headItems === 0) {
    if (tailItems === 0)
      return { found: false, };
    /**
     First kept item of a suffix with no kept prefix item.
     */
    const tailItem = items[items.length - tailItems];
    if (tailItem === undefined)
      return { found: false, };
    return {
      found: true,
      fromHead: false,
      chars: tailItem
        .text
        .length,
    };
  }
  if (tailItems === 0) {
    /**
     Last kept item of a prefix with no kept suffix item.
     */
    const headItem = items[headItems - 1];
    if (headItem === undefined)
      return { found: false, };
    return {
      found: true,
      fromHead: true,
      chars: headItem
        .text
        .length,
    };
  }
  /**
   Last kept item on the head side of the omitted middle.
   */
  const headItem = items[headItems - 1];
  /**
   First kept item on the tail side of the omitted middle.
   */
  const tailItem = items[items.length - tailItems];
  if ((headItem === undefined) || (tailItem === undefined))
    return { found: false, };
  /**
   Characters the head boundary item's text holds.
   */
  const headChars = headItem
    .text
    .length;
  /**
   Characters the tail boundary item's text holds.
   */
  const tailChars = tailItem
    .text
    .length;
  return headChars >= tailChars
    ? {
      found: true,
      fromHead: true,
      chars: headChars,
    }
    : {
      found: true,
      fromHead: false,
      chars: tailChars,
    };
}

//endregion Selection

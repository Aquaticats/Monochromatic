/**
 Fitting a conversation to a character room by leaving out whole messages.

 The items are opaque text carriers: this module knows only each item's text
 and order, never where a conversation's items came from. A fit keeps a prefix
 and a suffix of the list and puts one omission marker between them, saying how
 many items and characters were left out. A size-less refusal asks again with
 {@link shrinkWholeMessages}, which leaves out strictly more whole items and
 shortens the result until no whole-message cut can be shorter.

 @module
 */

import {
  chooseBoundaryRemoval,
  chooseInitialOmittedIndex,
  selectKeptEnds,
} from './whole-message-end-selection.ts';
import { omissionMarkerText, } from './whole-message-omission-marker.ts';
import {
  WHOLE_MESSAGES_CANNOT_BE_SHORTER,
  type FitWholeMessagesOptions,
  type ShrinkWholeMessagesOptions,
  type WholeMessageEntry,
  type WholeMessageFit,
  type WholeMessageLike,
} from './whole-message-fit-result.ts';

//region Public API

/**
 Fit ordered items to a character room by leaving out whole middle messages.

 Items that fit together stay unchanged with no marker. Otherwise a prefix
 from the start and a suffix from the end stay around one omission marker at
 the point where the middle was removed; an oversized first or last item is
 left out rather than split. The room is shared between the two ends by
 giving the next whole item to whichever end currently holds fewer
 characters, so neither end takes most of the kept text and an oversized item
 at one end does not spend room the other end can use.

 @param options - items in order and the character room they may occupy

 @returns the fitted entries, counts, and whether anything was cut, or
 {@link WHOLE_MESSAGES_CANNOT_BE_SHORTER} when not even the marker fits

 @example
 ```typescript
 const fit = fitWholeMessages({ items, maxChars });
 ```
 */
export function fitWholeMessages<T extends WholeMessageLike>(
  options: FitWholeMessagesOptions<T>,
): WholeMessageFit<T> | typeof WHOLE_MESSAGES_CANNOT_BE_SHORTER {
  /**
   Items and room this fit reads.
   */
  const {
    items,
    maxChars,
  } = options;
  /**
   Non-negative character room the result may occupy.
   */
  const budgetChars = Math.max(
    0,
    maxChars,
  );
  /**
   Characters all item texts occupy together.
   */
  const totalChars = totalTextChars(items,);
  if (totalChars <= budgetChars) {
    return {
      entries: keptEntries(items,),
      cut: false,
      omittedItems: 0,
      omittedChars: 0,
      chars: totalChars,
      maxChars: budgetChars,
    };
  }
  /**
   Prefix and suffix ends that fit beside their omission marker.
   */
  const selection = selectKeptEnds({
    items,
    totalChars,
    budgetChars,
  },);
  if (selection === WHOLE_MESSAGES_CANNOT_BE_SHORTER)
    return WHOLE_MESSAGES_CANNOT_BE_SHORTER;
  /**
   Characters the selection's kept texts and marker occupy together.
   */
  const chars = selection.keptChars
    + selection.markerText
      .length;
  return {
    entries: assembleEntries({
      items,
      headItems: selection.headItems,
      tailItems: selection.tailItems,
      markerText: selection.markerText,
      omittedItems: selection.omittedItems,
      omittedChars: selection.omittedChars,
    },),
    cut: true,
    omittedItems: selection.omittedItems,
    omittedChars: selection.omittedChars,
    chars,
    maxChars: budgetChars,
  };
}

/**
 Ask again with strictly more whole messages left out after a size-less refusal.

 The next cut expands the omitted middle until it leaves out at least one
 more whole item than the previous fit and occupies fewer characters, so the
 request sent again is strictly shorter. The first cut from an uncut fit
 leaves out the largest middle item; each later cut leaves out the larger of
 the two messages bordering the omitted middle, the head one on a tie, which
 buys the most characters per retry.

 @param options - items and the previous fit the provider refused

 @returns shorter fit with more items left out, or
 {@link WHOLE_MESSAGES_CANNOT_BE_SHORTER} when no whole-message cut can be
 shorter

 @example
 ```typescript
 const next = shrinkWholeMessages({ items, previous });
 ```
 */
export function shrinkWholeMessages<T extends WholeMessageLike>(
  options: ShrinkWholeMessagesOptions<T>,
): WholeMessageFit<T> | typeof WHOLE_MESSAGES_CANNOT_BE_SHORTER {
  /**
   Items and previous fit this shrink reads.
   */
  const {
    items,
    previous,
  } = options;
  /**
   Number of items the previous fit was produced from.
   */
  const itemCount = items.length;
  if (previous.omittedItems >= itemCount)
    return WHOLE_MESSAGES_CANNOT_BE_SHORTER;
  /**
   Characters all item texts occupy together.
   */
  const totalChars = totalTextChars(items,);
  /**
   Kept item counts on each side of the previous omission marker.
   */
  const previousEnds = (function countPreviousEnds(): {
    readonly headItems: number;
    readonly tailItems: number;
  } {
    /**
     Items kept before the previous omission marker.
     */
    let headItems = 0;
    /**
     Items kept after the previous omission marker.
     */
    let tailItems = 0;
    /**
     Whether the previous marker has been passed.
     */
    let sawOmission = false;
    for (const entry of previous.entries) {
      if (entry.kind === 'omission') {
        sawOmission = true;
        continue;
      }
      if (sawOmission)
        tailItems += 1;
      else
        headItems += 1;
    }
    return {
      headItems,
      tailItems,
    };
  })();
  return (function shrinkUntilShorter():
    WholeMessageFit<T> | typeof WHOLE_MESSAGES_CANNOT_BE_SHORTER {
    /**
     Items currently kept from the start of the item list.
     */
    let {headItems} = previousEnds;
    /**
     Items currently kept from the end of the item list.
     */
    let {tailItems} = previousEnds;
    /**
     Characters of all currently kept item texts.
     */
    let keptChars = totalChars - previous.omittedChars;
    if (!previous.cut) {
      /**
       First middle item to leave out, chosen by the largest interior text.
       */
      const firstOmittedIndex = chooseInitialOmittedIndex(items,);
      /**
       First omitted item, read before indices move.
       */
      const firstOmittedItem = items[firstOmittedIndex];
      if (firstOmittedItem === undefined)
        return WHOLE_MESSAGES_CANNOT_BE_SHORTER;
      headItems = firstOmittedIndex;
      tailItems = itemCount
        - firstOmittedIndex
        - 1;
      keptChars -= firstOmittedItem
        .text
        .length;
    }
    else {
      /**
       Larger message bordering the previous omitted middle.
       */
      const firstRemoval = chooseBoundaryRemoval({
        items,
        headItems,
        tailItems,
      },);
      if (!firstRemoval.found)
        return WHOLE_MESSAGES_CANNOT_BE_SHORTER;
      if (firstRemoval.fromHead)
        headItems -= 1;
      else
        tailItems -= 1;
      keptChars -= firstRemoval.chars;
    }
    for (;;) {
      /**
       Whole items currently left out between the kept ends.
       */
      const omittedItems = itemCount
        - headItems
        - tailItems;
      /**
       Characters of those left-out item texts.
       */
      const omittedChars = totalChars - keptChars;
      /**
       Marker naming the current omitted counts.
       */
      const markerText = omissionMarkerText({
        omittedItems,
        omittedChars,
      },);
      /**
       Characters the cut would occupy with its marker.
       */
      const chars = keptChars + markerText.length;
      if (
        (omittedItems > previous.omittedItems)
          && (chars < previous.chars)
          && (chars <= previous.maxChars)
      ) {
        return {
          entries: assembleEntries({
            items,
            headItems,
            tailItems,
            markerText,
            omittedItems,
            omittedChars,
          },),
          cut: true,
          omittedItems,
          omittedChars,
          chars,
          maxChars: previous.chars - 1,
        };
      }
      /**
       Next larger message bordering the omitted middle.
       */
      const removal = chooseBoundaryRemoval({
        items,
        headItems,
        tailItems,
      },);
      if (!removal.found)
        return WHOLE_MESSAGES_CANNOT_BE_SHORTER;
      if (removal.fromHead)
        headItems -= 1;
      else
        tailItems -= 1;
      keptChars -= removal.chars;
    }
  })();
}

//endregion Public API

//region Rendering

/**
 Wrap every item as kept, for the case where nothing is left out.

 @param items - items in conversation order

 @returns entries carrying those items unchanged
 */
function keptEntries<T extends WholeMessageLike>(
  items: readonly T[],
): readonly WholeMessageEntry<T>[] {
  return items.map(function keptEntry(item: T,): WholeMessageEntry<T> {
    return {
      kind: 'item',
      item,
    };
  },);
}

/**
 Place the kept prefix, one omission marker, and the kept suffix in order.

 @param options - items, kept end counts, and marker details

 @returns entries a reader sees in conversation order
 */
function assembleEntries<T extends WholeMessageLike>(
  options: {
    readonly items: readonly T[];
    readonly headItems: number;
    readonly tailItems: number;
    readonly markerText: string;
    readonly omittedItems: number;
    readonly omittedChars: number;
  },
): readonly WholeMessageEntry<T>[] {
  /**
   Items, kept end counts, and marker details this assembly reads.
   */
  const {
    items,
    headItems,
    tailItems,
    markerText,
    omittedItems,
    omittedChars,
  } = options;
  return (function buildEntries(): WholeMessageEntry<T>[] {
    /**
     Entries collected in conversation order.
     */
    const entries: WholeMessageEntry<T>[] = [];
    /**
     First tail item index, at or after the omitted middle.
     */
    const tailStart = items.length - tailItems;
    for (const [index, item,] of items.entries()) {
      if (index === headItems) {
        entries.push({
          kind: 'omission',
          text: markerText,
          omittedItems,
          omittedChars,
        },);
      }
      if ((index < headItems) || (index >= tailStart)) {
        entries.push({
          kind: 'item',
          item,
        },);
      }
    }
    return entries;
  })();
}

/**
 Count the characters every item text occupies together.

 @param items - items to measure

 @returns sum of item text lengths
 */
function totalTextChars(
  items: readonly WholeMessageLike[],
): number {
  return items.reduce(
    function addTextLength(
      total: number,
      item: WholeMessageLike,
    ): number {
      /**
       Characters this item's text holds.
       */
      const itemChars = item
        .text
        .length;
      return total + itemChars;
    },
    0,
  );
}

//endregion Rendering

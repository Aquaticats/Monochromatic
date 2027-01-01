/**
 Types and sentinel shared by the whole-message fitting code.

 @module
 */

//region Types

/**
 One ordered conversation item this module may keep or leave out.
 */
export type WholeMessageLike = {
  /**
   Text the item contributes to the conversation's characters.
   */
  readonly text: string;
};

/**
 One item kept by a whole-message fit.
 */
export type WholeMessageKept<T extends WholeMessageLike> = {
  /**
   Discriminant separating a kept item from an omission marker.
   */
  readonly kind: 'item';
  /**
   Original item, unchanged and in its original order.
   */
  readonly item: T;
};

/**
 The one marker a whole-message fit inserts where the middle was removed.
 */
export type WholeMessageOmission = {
  /**
   Discriminant separating the marker from a kept item.
   */
  readonly kind: 'omission';
  /**
   Marker text naming every count that was left out.
   */
  readonly text: string;
  /**
   Whole items left out of the middle.
   */
  readonly omittedItems: number;
  /**
   Characters of those left-out item texts.
   */
  readonly omittedChars: number;
};

/**
 One entry of a fitted conversation, in the order a reader sees it.
 */
export type WholeMessageEntry<T extends WholeMessageLike> =
  | WholeMessageKept<T>
    | WholeMessageOmission;

/**
 Result of fitting an ordered item list to a character room.
 */
export type WholeMessageFit<T extends WholeMessageLike> = {
  /**
   Kept items in order, with the one omission marker where the middle was.
   */
  readonly entries: readonly WholeMessageEntry<T>[];
  /**
   Whether any whole item was left out.
   */
  readonly cut: boolean;
  /**
   Whole items left out, zero when nothing was cut.
   */
  readonly omittedItems: number;
  /**
   Characters of left-out item texts, zero when nothing was cut.
   */
  readonly omittedChars: number;
  /**
   Characters the result occupies: kept item texts plus marker text.
   */
  readonly chars: number;
  /**
   Character room the fit was asked to stay within.
   */
  readonly maxChars: number;
};

/**
 Inputs for fitting an ordered item list to a character room.
 */
export type FitWholeMessagesOptions<T extends WholeMessageLike> = {
  /**
   Items in conversation order.
   */
  readonly items: readonly T[];
  /**
   Characters the kept item texts and any marker may occupy together.
   */
  readonly maxChars: number;
};

/**
 Inputs for the next cut after a refusal that named no size.
 */
export type ShrinkWholeMessagesOptions<T extends WholeMessageLike> = {
  /**
   Items the previous fit was produced from, in conversation order.
   */
  readonly items: readonly T[];
  /**
   The fit the provider refused.
   */
  readonly previous: WholeMessageFit<T>;
};

//endregion Types

//region Constants

/**
 Sentinel returned when leaving out more whole items cannot shorten the text.

 The refusal then stands: every whole item it can leave out is already gone,
 or the marker needed to name them would make the evidence no shorter.
 */
export const WHOLE_MESSAGES_CANNOT_BE_SHORTER: unique symbol = Symbol(
  'advisor/conversation-cannot-be-shorter-by-whole-messages',
);

//endregion Constants

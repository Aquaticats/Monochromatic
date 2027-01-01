/**
 Deterministic head-and-tail truncation of serialized context.

 @module
 */

import { CONTEXT_TRUNCATION_MARKER, } from './constants.ts';

//region Public API

/**
 Truncate context with stable head and tail preservation.

 When the budget cannot hold the omission marker, returns empty text so the
 budget still holds; unmarked partial context would read as complete evidence.

 @param text - text to truncate
 
 @param maxChars - maximum character budget
 
 @returns possibly truncated text and flag
 
 @example
 ```typescript
 truncateContext({ text: 'abcdef', maxChars: 5 });
 ```
 */
export function truncateContext(
  {
    text,
    maxChars,
  }: {
    readonly text: string;
    readonly maxChars: number;
  },
): {
  readonly text: string;
  readonly truncated: boolean;
} {
  /**
   Non-negative character budget that no result may exceed.
   */
  const budgetChars = Math.max(
    0,
    maxChars,
  );
  if (text.length
    <= budgetChars) {
    return {
      text,
      truncated: false,
    };
  }
  if (budgetChars
    < CONTEXT_TRUNCATION_MARKER.length) {
    return {
      text: '',
      truncated: true,
    };
  }

  /**
   Character budget left after the omission marker.
   */
  const remainingChars = budgetChars
    - CONTEXT_TRUNCATION_MARKER
      .length;
  /**
   Head segment length.
   */
  const headChars = Math.ceil(remainingChars / 2,);
  /**
   Tail segment length.
   */
  const tailChars = remainingChars - headChars;

  /**
   Tail text, empty when no tail budget remains.
   */
  const tailText = tailChars === 0 ? '' : text.slice(-tailChars,);

  return {
    text: `${
      text.slice(
        0,
        headChars,
      )
    }${CONTEXT_TRUNCATION_MARKER}${tailText}`,
    truncated: true,
  };
}

//endregion Public API

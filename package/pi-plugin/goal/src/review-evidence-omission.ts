/**
 Where the reviewer's evidence text is cut, and how the cut is disclosed to the model.
 
 @module
 */

import { ReviewerContextTooLargeError, } from './reviewer-budget-errors.ts';

//region Evidence omission markers

/**
 Separator between finalized evidence chunks.
 */
const EVIDENCE_SEPARATOR = '\n\n---\n\n';

/**
 Explicit marker prepended when older post-start evidence is omitted.
 */
const TRUNCATION_MARKER = '[Older post-start evidence omitted to fit reviewer context.]';

/**
 Marker preceding tail-clipped newest evidence entry.
 */
const PARTIAL_NEWEST_ENTRY_MARKER = '[Beginning of newest evidence entry omitted.]';

//endregion Evidence omission markers

//region Newest-entry clipping

/**
 Tail-clip newest entry with explicit structural omission marker.
 
 @param chunks - ordered evidence chunks
 
 @param maximumCharacters - remaining transcript characters
 
 @returns marked partial newest evidence or empty text
 
 @example
 ```ts
 partialNewestEvidence({ chunks: ['long evidence'], maximumCharacters: 32 });
 ```
 */
function partialNewestEvidence(
  {
    chunks,
    maximumCharacters,
  }: {
    readonly chunks: readonly string[];
    readonly maximumCharacters: number;
  },
): string {
  if (maximumCharacters <= PARTIAL_NEWEST_ENTRY_MARKER.length)
    return '';
  /**
   Newest finalized evidence chunk.
   */
  const newest = chunks.at(-1,);
  if (newest === undefined)
    return '';
  /**
   Tail characters available after explicit partial-entry marker.
   */
  const tailCharacters = maximumCharacters
    - PARTIAL_NEWEST_ENTRY_MARKER.length
    - 1;
  return `${PARTIAL_NEWEST_ENTRY_MARKER}\n${newest.slice(-tailCharacters,)}`;
}

//endregion Newest-entry clipping

//region Evidence fitting

/**
 Retain newest transcript chunks within character budget.
 
 @param chunks - ordered post-start evidence chunks
 
 @param maximumCharacters - model-specific transcript budget
 
 @returns transcript and truncation marker status
 
 @throws when omission marker itself cannot fit
 
 @example
 ```ts
 truncateTranscript({ chunks: ['old', 'new'], maximumCharacters: 64 });
 ```
 */
function truncateTranscript(
  {
    chunks,
    maximumCharacters,
  }: {
    readonly chunks: readonly string[];
    readonly maximumCharacters: number;
  },
): {
  readonly transcript: string;
  readonly truncated: boolean
} {
  /**
   Complete transcript before model-specific truncation.
   */
  const complete = chunks.join(EVIDENCE_SEPARATOR,);
  if (complete.length <= maximumCharacters) {
    return {
      transcript: complete,
      truncated: false,
    };
  }
  if (maximumCharacters < TRUNCATION_MARKER.length) {
    throw new ReviewerContextTooLargeError(
      'Reviewer context cannot fit required transcript omission marker',
    );
  }
  /**
   Characters available after mandatory omission marker and separator.
   */
  const retainedBudget = maximumCharacters
    - TRUNCATION_MARKER.length
    - EVIDENCE_SEPARATOR.length;
  /**
   Newest complete chunks retained immutably from right to left.
   */
  const retained = chunks
    .toReversed()
    .reduce<{
      readonly characters: number;
      readonly chunks: readonly string[];
    }>(
    function retainNewest(
      state,
      chunk,
    ) {
        /**
         Newer chunks already retained by reduction.
         */
      const { chunks: retainedChunks, } = state;
        /**
         Separator characters needed before retained newer chunks.
         */
      const separatorCharacters = retainedChunks.length === 0
        ? 0
        : EVIDENCE_SEPARATOR.length;
        /**
         Characters required for this complete older chunk.
         */
      const required = chunk.length + separatorCharacters;
      if ((state.characters + required) > retainedBudget)
        return state;
      return {
        characters: state.characters + required,
        chunks: [
          chunk,
          ...retainedChunks,
        ],
      };
    },
    {
      characters: 0,
      chunks: [],
    },
    );
  /**
   Retained newest complete chunks.
   */
  const { chunks: retainedChunks, } = retained;
  /**
   Retained newest evidence, with marked partial newest chunk fallback.
   */
  const retainedText = retainedChunks.length === 0
    ? partialNewestEvidence({
      chunks,
      maximumCharacters: retainedBudget,
    },)
    : retainedChunks.join(EVIDENCE_SEPARATOR,);
  return {
    transcript: retainedText === ''
      ? TRUNCATION_MARKER
      : `${TRUNCATION_MARKER}${EVIDENCE_SEPARATOR}${retainedText}`,
    truncated: true,
  };
}

/**
 Strip this module's own leading omission marker from a fitted transcript.
 
 @param transcript - transcript fitted by {@link truncateTranscript}
 
 @returns transcript without the leading marker and its separator
 
 @example
 ```ts
 withoutOmissionMarker('[Older post-start evidence omitted to fit reviewer context.]\n\n---\n\nnew');
 // 'new'
 ```
 */
function withoutOmissionMarker(transcript: string,): string {
  if (!transcript.startsWith(TRUNCATION_MARKER,))
    return transcript;
  return transcript.slice(TRUNCATION_MARKER.length + EVIDENCE_SEPARATOR.length,);
}

/**
 Fit evidence whose oldest entries have been left out after a refusal for size.
 
 The omission marker stands in the transcript exactly once, inside the character
 budget, so the model reads one statement that older evidence was left out
 however much of it was dropped.
 
 @param chunks - evidence entries the transcript may carry, oldest first
 
 @param maximumCharacters - model-specific transcript budget
 
 @returns transcript carrying the omission marker once
 
 @example
 ```ts
 evidenceTextAfterOmission({ chunks: ['new'], maximumCharacters: 200, olderEntriesDropped: true });
 ```
 */
function evidenceTextAfterOmission(
  {
    chunks,
    maximumCharacters,
    olderEntriesDropped,
  }: {
    readonly chunks: readonly string[];
    readonly maximumCharacters: number;
    readonly olderEntriesDropped: boolean;
  },
): {
  readonly transcript: string;
  readonly truncated: boolean
} {
  if (!olderEntriesDropped)
    return truncateTranscript({
      chunks,
      maximumCharacters,
    },);
  /**
   Marker and separator the transcript must open with.
   */
  const opening = `${TRUNCATION_MARKER}${EVIDENCE_SEPARATOR}`;
  if (maximumCharacters < opening.length)
    return {
      transcript: TRUNCATION_MARKER,
      truncated: true,
    };
  /**
   Transcript fitted under the characters the opening leaves.
   */
  const fitted = truncateTranscript({
    chunks,
    maximumCharacters: maximumCharacters - opening.length,
  },);
  return {
    transcript: `${opening}${withoutOmissionMarker(fitted.transcript,)}`,
    truncated: true,
  };
}

//endregion Evidence fitting

export {
  EVIDENCE_SEPARATOR,
  evidenceTextAfterOmission,
  PARTIAL_NEWEST_ENTRY_MARKER,
  partialNewestEvidence,
  TRUNCATION_MARKER,
  truncateTranscript,
};

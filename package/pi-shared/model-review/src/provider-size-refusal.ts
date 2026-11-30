/**
 What a provider's refusal says about the size of a review request.

 @module
 */

import {
  type AssistantMessage,
  isContextOverflow,
} from '@earendil-works/pi-ai';
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';

import type { StructuredReviewProviderError, } from './stream-collection.ts';

//region Ceiling wording Pi's own list does not read

/**
 Wording one provider on this machine answers a request that outgrew its window with.

 Folded text, so a refusal that capitalizes it differently still reads. Pi 1.7.0's overflow list
 reads none of its words (`@earendil-works/pi-ai` dist/utils/overflow.js), which is why a second
 reader exists at all: four runs ended on the text on 2026-11-29
 (`package/pi-plugin/rate-limit-fallback/doc/captures.md`, "Synthetic's size refusal, quoted form").

 This is a copy of one entry of a sibling plugin's table, and not a silent one: that plugin's
 `SIZE_REFUSAL_WORDINGS` (`package/pi-plugin/rate-limit-fallback/src/rate-limit-evidence.ts`) holds
 the same wording, and no package of this workspace may depend on a Pi plugin, because loading it
 would register its provider alongside the caller's own transport
 (`package/pi-shared/model-review/README.md`, "Consumer boundary"). A shared refusal package would be
 the home for it once a second reader needs the same table instead of the same wording.
 */
const UNLISTED_SIZE_WORDINGS: readonly string[] = ['context limit exceeded',];

//endregion Ceiling wording Pi's own list does not read

//region Numeric figures a refusal names

/**
 A plain decimal digit.
 */
const DIGIT_START = '0';

/**
 Last plain decimal digit.
 */
const DIGIT_END = '9';

/**
 Digits a refusal may group with a comma or an underscore, as `262,144` is written.
 */
const FIGURE_GROUPERS: ReadonlySet<string> = new Set([
  ',',
  '_',
],);

/**
 Whether one character is a plain decimal digit.

 @param character - one character of the refusal text

 @returns whether the character is `0` to `9`

 @example
 ```ts
 isDigit('7'); // true
 ```
 */
function isDigit(character: string,): boolean {
  return (character >= DIGIT_START) && (character <= DIGIT_END);
}

/**
 Whether one character groups digits inside a figure.

 @param character - one character of the refusal text

 @returns whether the character is a comma or an underscore

 @example
 ```ts
 isFigureGrouper(','); // true
 ```
 */
function isFigureGrouper(character: string,): boolean {
  return FIGURE_GROUPERS.has(character,);
}

/**
 Read the digits standing at one position, keeping grouped figures whole.

 A refusal that opens with a status writes it before its body, so the leading figure is skipped:
 a status is not a count of anything. Every later run of digits is read as one figure, with the
 separators a provider groups thousands by removed.

 @param text - folded refusal text

 @returns figures in the order they stand, without the leading status

 @example
 ```ts
 refusalFigures('400 "Input length (265330) exceeds model's maximum context length (262144)."');
 // [265330, 262144]
 ```
 */
function refusalFigures(text: string,): readonly number[] {
  /**
   Figures read after the text's own opening figure.
   */
  const figures: number[] = [];
  /**
   Position under inspection.
   */
  let index = 0;
  while (index < text.length) {
    if (!isDigit(text[index] ?? '',)) {
      index += 1;
      continue;
    }
    /**
     Start of the digit run being read.
     */
    const start = index;
    /**
     Characters of the run with grouping separators removed.
     */
    let digits = '';
    while (index < text.length) {
      /**
       Character at the run's current position.
       */
      const character = text[index] ?? '';
      if (isDigit(character,)) {
        digits += character;
        index += 1;
        continue;
      }
      /**
       Character after this one, which decides whether a group separator continues the figure.
       */
      const after = text[index + 1] ?? '';
      if (isFigureGrouper(character,) && isDigit(after,)) {
        index += 1;
        continue;
      }
      break;
    }
    /**
     Value of one grouped run of digits, kept whole through its separators.
     */
    const figure = Math.trunc(Number(digits,),);
    if ((start > 0) && Number.isFinite(figure,))
      figures.push(figure,);
  }
  return figures;
}

//endregion Numeric figures a refusal names

//region Reading one terminal provider failure

/**
 What one terminal provider failure says about the size of the request it refused.
 
 A refusal for size is recognised by Pi's own overflow detector, so the review path and Pi's own
 compaction agree on every wording Pi learns, and by the one recorded wording that detector does
 not read. Neither reading is a copy of Pi's list.
 
 The figures are read whatever the recognition, because whether a figure is a ceiling is the
 caller's rule: only the caller knows how large the request it sent was.
 
 @example
 ```ts
 readProviderSizeRefusal({ stopReason: 'error', errorMessage: '400 "Context limit exceeded"', provider: 'synthetic' });
 // { refusedForSize: true, figures: [] }
 ```
 */
type ProviderSizeRefusalReading =
  | SizeNotRefused
    | SizeRefused;

/**
 The provider did not refuse this request for its size, so nothing about shortening follows.
 */
type SizeNotRefused = {
  readonly refusedForSize: false;
};

/**
 The provider refused this request for its size.
 */
type SizeRefused = {
  readonly refusedForSize: true;
  /**
   Counts the refusal names, in the order they stand, without the leading status.
   */
  readonly figures: readonly number[];
};

/**
 Build the assistant message shape Pi's overflow detector reads.

 Only `stopReason`, `errorMessage` and `provider` decide its answer when no window is compared,
 so the rest of the record carries the values a failed request leaves.

 @param stopReason - terminal stop reason the provider reported

 @param errorMessage - provider diagnostic it wrote

 @param provider - provider that answered

 @returns assistant message holding the failure and nothing else

 @example
 ```ts
 failedAssistantMessage({ stopReason: 'error', errorMessage: '400', provider: 'synthetic' });
 ```
 */
function failedAssistantMessage(
  {
    stopReason,
    errorMessage,
    provider,
  }: {
    readonly stopReason: 'aborted' | 'error';
    readonly errorMessage: string;
    readonly provider: string;
  },
): AssistantMessage {
  return {
    role: 'assistant',
    content: [],
    api: 'openai-completions',
    provider,
    model: '',
    usage: {
      input: 0,
      output: 0,
      cacheRead: 0,
      cacheWrite: 0,
      totalTokens: 0,
      cost: {
        input: 0,
        output: 0,
        cacheRead: 0,
        cacheWrite: 0,
        total: 0,
      },
    },
    stopReason,
    errorMessage,
    timestamp: 0,
  };
}

/**
 Read one terminal provider failure as a refusal for the size of the request.

 @param error - terminal provider failure the review transport raised

 @param provider - provider that answered, which Pi's own detector reads for one provider's bodyless form

 @returns whether the provider refused for size, and the figures it named

 @example
 ```ts
 readProviderSizeRefusal({
   error: new StructuredReviewProviderError({ stopReason: 'error', errorMessage: '400 "Context limit exceeded"' }),
   provider: 'synthetic',
 }); // { refusedForSize: true, figures: [] }
 ```
 */
function readProviderSizeRefusal(
  {
    error,
    provider,
  }: {
    readonly error: ForeignBorrowed<StructuredReviewProviderError>;
    readonly provider: string;
  },
): ProviderSizeRefusalReading {
  /**
   Provider diagnostic the terminal event carried, empty when it sent none.
   */
  const errorMessage = error.errorMessage ?? '';
  if (error.stopReason !== 'error')
    return { refusedForSize: false, };
  /**
   Case-folded diagnostic, so a provider that capitalizes a wording differently still reads.
   */
  const folded = errorMessage.toLocaleLowerCase('en-US',);
  /**
   Whether Pi's own detector reads this failure, or the one recorded wording it does not.
   */
  const refusedForSize = isContextOverflow(
    failedAssistantMessage({
      stopReason: 'error',
      errorMessage,
      provider,
    },),
  )
    || UNLISTED_SIZE_WORDINGS.some(function statesSize(wording,) {
      return folded.includes(wording,);
    },);
  if (!refusedForSize)
    return { refusedForSize: false, };
  return {
    refusedForSize: true,
    figures: refusalFigures(folded,),
  };
}

//endregion Reading one terminal provider failure

export { readProviderSizeRefusal, };
export type {
  ProviderSizeRefusalReading,
  SizeNotRefused,
  SizeRefused,
};

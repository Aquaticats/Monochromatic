/**
 Rendering the answer text the advisor tool returns, with the last line naming
 the answering model, earlier fallback reasons, unknown record kinds and any
 whole-message cut.

 @module
 */

import type { WholeMessageFit, } from '@monochromatic-dev/advisor-evidence-size/ts';
import type { ConversationSkip, } from '@monochromatic-dev/claude-code-plugin-session-transcript/ts';

import type { SerializedConversationItem, } from './serialized-conversation-types.ts';
import type { ReviewerFallback, } from './reviewer-types.ts';

//region Helpers

/**
 Collapse newlines and carriage returns so a reason stays on one line,
 and drop the full stops it ends with so the sentence it is placed in ends once.

 @param text - reason text that may carry line breaks

 @returns one-line text with surrounding whitespace and final full stops removed

 @example
 ```ts
 singleLineReason('a\nb');
 ```
 */
function singleLineReason(text: string,): string {
  /**
   Reason on one line with outer white space removed.
   */
  const oneLine = text
    .split('\n',)
    .join(' ',)
    .split('\r',)
    .join(' ',)
    .trim();
  for (let end = oneLine.length; end > 0; end -= 1) {
    if (oneLine[end - 1] !== '.') {
      return oneLine.slice(
        0,
        end,
      );
    }
  }
  return '';
}

/**
 Choose a singular or plural noun for a count.

 @param singular - noun for exactly one item

 @param count - number of items

 @returns singular when the count is one, otherwise the plural form with `s`

 @example
 ```ts
 pluralNoun({ singular: 'message', count: 2 }); // 'messages'
 ```
 */
function pluralNoun(
  {
    singular,
    count,
  }: {
    readonly singular: string;
    readonly count: number;
  },
): string {
  return count === 1 ? singular : `${singular}s`;
}

/**
 Describe fallback reasons in one sentence fragment.

 @param fallbacks - earlier model failures reported by the reviewer run

 @returns plain fragment naming each model, its outcome and its reason

 @example
 ```ts
 fallbackReasonsText([{ model: 'fable', outcome: 'error-result', reason: 'unavailable' }]);
 ```
 */
function fallbackReasonsText(fallbacks: readonly ReviewerFallback[],): string {
  return fallbacks
    .map(function describeFallback(fallback,): string {
      return `${fallback.model} (${fallback.outcome}): ${singleLineReason(fallback.reason,)}`;
    },)
    .join('; ',);
}

/**
 Collect the unknown record kinds the parser reported, with their counts.

 @param skipped - parser skips carried by the conversation read

 @returns fragments naming each unknown raw record type and count

 @example
 ```ts
 unknownRecordKindText(fixtures);
 ```
 */
function unknownRecordKindText(skipped: readonly ConversationSkip[],): string {
  /**
   One fragment per unknown record kind in skip order.
   */
  const parts: string[] = [];
  for (const skip of skipped) {
    if (skip.reason === 'unknown-record-kind')
      parts.push(`${JSON.stringify(skip.recordType,)} (${String(skip.count,)})`,);
  }
  return parts.join(', ',);
}

//endregion Helpers

//region Public API

/**
 Build the complete answer text the advisor tool returns.

 The reviewer's answer comes first unchanged, then a blank line and one status
 last line that names the model that answered, why any earlier model did not,
 any unknown record kinds the parser skipped, and whether the review saw a cut
 conversation with the whole messages and characters left out.

 @param answer - reviewer answer text

 @param model - reported name of the answering model

 @param requestedModel - order entry asked for the answering model

 @param fallbacks - earlier model failures in order

 @param fit - whole-message fit whose kept entries the reviewer read

 @param skipped - parser skips carried by the conversation read

 @param conversation - name of the conversation that was read

 @returns answer text followed by the one-line status

 @example
 ```ts
 formatAdvisorAnswer({ answer, model, requestedModel, fallbacks, fit, skipped, conversation: 'the main conversation' });
 ```
 */
export function formatAdvisorAnswer(
  {
    answer,
    model,
    requestedModel,
    fallbacks,
    fit,
    skipped,
    conversation,
  }: {
    readonly answer: string;
    readonly model: string;
    readonly requestedModel: string;
    readonly fallbacks: readonly ReviewerFallback[];
    readonly fit: WholeMessageFit<SerializedConversationItem>;
    readonly skipped: readonly ConversationSkip[];
    readonly conversation: string;
  },
): string {
  /**
   Sentences joined into the final status line.
   */
  const statusParts: string[] = [`Reviewed by ${model} (asked for ${requestedModel}) from ${conversation}.`,];
  if (fallbacks.length > 0) {
    statusParts.push(
      `Earlier reviewer models did not answer: ${fallbackReasonsText(fallbacks,)}.`,
    );
  }
  /**
   Unknown record kinds the parser skipped, ready for the status line.
   */
  const unknownKindsText = unknownRecordKindText(skipped,);
  if (unknownKindsText.length > 0) {
    statusParts.push(`The session parser skipped unknown record kinds: ${unknownKindsText}.`,);
  }
  if (fit.cut) {
    /**
     Whole messages left out of the middle.
     */
    const omittedMessages = pluralNoun({
      singular: 'whole message',
      count: fit.omittedItems,
    },);
    /**
     Characters of those left-out messages.
     */
    const omittedCharacters = pluralNoun({
      singular: 'character',
      count: fit.omittedChars,
    },);
    statusParts.push(
      `The review saw a cut conversation: ${String(fit.omittedItems,)} ${omittedMessages} and ${String(fit.omittedChars,)} ${omittedCharacters} were left out from the middle.`,
    );
  }
  return `${answer}\n\n${statusParts.join(' ',)}`;
}

//endregion Public API

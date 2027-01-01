/**
 What a run's assistant messages answered, as each message ends: the last text it said, the longest text since the last prompt the
 driver delivered, whether the last answer held any words, and whether it ended in a call written as text.

 The longest text is the report when a run answered a later notice with a short confirmation, which is what the summary keeps apart
 from `lastAssistantText` so the report survives that answer.

 @module
 */

import { endsInACallWrittenAsText, } from './an-answer-that-ends-in-a-call-written-as-text.ts';
import type { AssistantMessage, } from './read-assistant-message.ts';

/**
 What a run's assistant messages have answered so far.
 */
export type AssistantAnswersOfARun = {
  /**
   Notes one finished assistant message, keeping its text as the last answer and as the longest one when it is.
   */
  readonly noteAssistantAnswer: (message: AssistantMessage) => void;

  /**
   Starts the longest-text stretch again, for a prompt the driver delivered: an earlier report is not the one that prompt's answer
   is read beside.
   */
  readonly notePromptDelivered: () => void;

  /**
   The text of the last assistant message that held words, with what a later empty message leaves as it was.
   */
  readonly lastText: () => string;

  /**
   The longest text an assistant message said since the last prompt the driver delivered, and empty text when none did.
   */
  readonly longestText: () => string;

  /**
   Whether the very last assistant message said nothing, which the last text cannot answer because a text from earlier stands.
   */
  readonly lastAnswerWasEmpty: () => boolean;

  /**
   Whether the very last assistant message ended in a tool call written out as text, which made no call.
   */
  readonly lastAnswerEndedInACallWrittenAsText: () => boolean;
};

/**
 Starts watching what a run's assistant messages answered.

 @returns what the run's assistant messages have answered so far

 @example
 ```ts
 const answers = startAssistantAnswersOfARun();
 ```
 */
export function startAssistantAnswersOfARun(): AssistantAnswersOfARun {
  /**
   What the run's assistant messages have said so far.
   */
  const state = {
    lastText: '',
    longestText: '',
    lastAnswerWasEmpty: false,
    lastAnswerEndedInACallWrittenAsText: false,
  };
  return {
    noteAssistantAnswer: function noteAssistantAnswer(message,): void {
      /**
       What the message says.
       */
      const { text, } = message;
      if (text !== '') {
        state.lastText = text;
        /**
         The longest text kept before this one.
         */
        const kept = state.longestText;
        if (kept.length < text.length) {
          state.longestText = text;
        }
      }
      state.lastAnswerWasEmpty = (text === '');
      state.lastAnswerEndedInACallWrittenAsText = endsInACallWrittenAsText({
        text,
        parts: message.parts,
      },);
    },
    notePromptDelivered: function notePromptDelivered(): void {
      state.longestText = '';
    },
    lastText: function lastText(): string {
      return state.lastText;
    },
    longestText: function longestText(): string {
      return state.longestText;
    },
    lastAnswerWasEmpty: function lastAnswerWasEmpty(): boolean {
      return state.lastAnswerWasEmpty;
    },
    lastAnswerEndedInACallWrittenAsText: function lastAnswerEndedInACallWrittenAsText(): boolean {
      return state.lastAnswerEndedInACallWrittenAsText;
    },
  };
}

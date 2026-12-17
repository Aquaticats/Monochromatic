/**
 Single-correct quiz question properties, derived question ID, and option validation.
 
 @module
 */

import { fingerprint32, } from 'farmhashjs';

import type { Locale, } from '../i18n/index.ts';
import type { SafeHtml, } from '../lib/jsx-to-html.ts';

//region Types

/**
 One answer choice in a {@link QuestionRadio}.
 */
export type QuestionOption = {
  /**
   Visible text on the radio's label; full MDX/JSX supported.
   */
  readonly label: SafeHtml | string;

  /**
   Per-option explanation shown when this option is chosen; full MDX/JSX supported.
   */
  readonly explanation: SafeHtml | string;

  /**
   Marks the correct answer; exactly one option per question must set this.
   */
  readonly correct?: boolean;
};

/**
 Props for {@link QuestionRadio}.
 */
export type QuestionProps = {
  /**
   Scenario prose shown above the options; full MDX/JSX supported.
   */
  readonly scenario: SafeHtml | string;

  /**
   Answer choices; must contain at least two entries with exactly one marked correct.
   */
  readonly options: readonly QuestionOption[];

  /**
   Locale the question renders in; the label table supplying the verdict words.
   */
  readonly lang: Locale;
};

//endregion Types

//region ID derivation

/**
 Hex digit count for a 32-bit hash (padded representation).
 */
const HEX_DIGITS_32 = 8;

/**
 Hex radix for Number.prototype.toString.
 */
const HEX_RADIX = 16;

/**
 Extracts the HTML string from a `SafeHtml` wrapper, or returns the string as-is.
 
 @param value - rendered JSX fragment or plain string
 
 @returns underlying string for hashing
 */
function toHtmlString(value: SafeHtml | string,): string {
  return (typeof value) === 'string' ? value : value.html;
}

/**
 Derives a deterministic radio-group ID from a question's content.
 
 Hashes the scenario, every option label, and each option's correct flag.
 Explanations are intentionally excluded; they can be revised without
 invalidating the ID, which keeps radio group names stable across edits.
 
 @param props - question props
 
 @returns 8-digit hex ID suitable for `name="q-{id}"` input grouping

 @example
 ```ts
 deriveQuestionId({
   scenario: 'Pick one.',
   options: [{ label: 'A', explanation: '', correct: true, }],
   lang: 'en',
 });
 ```
 */
export function deriveQuestionId(props: QuestionProps,): string {
  /**
   Hash input fragments joined with NUL to keep field boundaries unambiguous.
   */
  const parts = [toHtmlString(props.scenario,),];
  for (const opt of props.options) {
    parts.push(
      toHtmlString(opt.label,),
      opt.correct
        === true ? '1' : '0'
    );
  }
  return fingerprint32(
    parts.join('\u0000',),
  )
    .toString(HEX_RADIX,)
    .padStart(
    HEX_DIGITS_32,
    '0',
    );
}

//endregion ID derivation

//region Validation

/**
 Minimum option count for a meaningful multiple-choice question.
 */
const MIN_OPTIONS = 2;

/**
 Required count of options with `correct: true`.
 */
const REQUIRED_CORRECT_COUNT = 1;

/**
 Rejects malformed question props with a descriptive error.
 
 @param props - question props to validate
 
 @throws if option count is below {@link MIN_OPTIONS} or the correct-flag count is not {@link REQUIRED_CORRECT_COUNT}

 @example
 ```ts
 validate({
   scenario: 'Pick one.',
   options: [
     { label: 'A', explanation: '', correct: true, },
     { label: 'B', explanation: '', },
   ],
   lang: 'en',
 });
 ```
 */
export function validate(props: QuestionProps,): void {
  if (props.options
    .length
    < MIN_OPTIONS) {
    throw new Error(
      `Question needs at least ${MIN_OPTIONS} options; got ${props.options
        .length}.`,
    );
  }
  /**
   Number of options marked correct; must equal REQUIRED_CORRECT_COUNT for radio questions.
   */
  const correctCount = props
    .options
    .filter(function isCorrect(o,) {
      return o.correct
        === true;
    },)
    .length;
  if (correctCount !== REQUIRED_CORRECT_COUNT) {
    throw new Error(
      `Question needs exactly ${REQUIRED_CORRECT_COUNT} correct option; got ${correctCount}.`,
    );
  }
}

//endregion Validation

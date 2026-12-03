/**
 MDX multi-correct quiz question component.
 
 Renders a single question with one or more correct answers, using
 CSS-only state reveal. Each option is an independent checkbox; the
 user can toggle any combination. When an option is checked, its
 explanation appears, the label takes the theme's verdict hue, and a
 check or close icon beside the locale's own word names the verdict,
 so colour is never the only channel. No JavaScript; all state lives in
 the `:checked` attribute of the native checkbox inputs.
 
 Use this variant when the lesson is "pick every option that applies"
 rather than "pick the single best answer." Use {@link QuestionRadio}
 for single-correct questions.
 
 @example
 ```mdx
 <question-checkbox
   scenario={<>A shuffle toggle in a music player.</>}
   options={[
     { label: <>Button</>, correct: true, explanation: <>…</> },
     { label: <>Something else</>, correct: true, explanation: <>…</> },
     { label: <>Link</>, explanation: <>…</> },
   ]}
 />
 ```
 */
import {
  cssEm,
  cssPercent,
  cssRem,
  cssVar,
  hCss as $,
} from '@monochromatic-dev/hyperscript-core/ts';

import { fingerprint32, } from 'farmhashjs';

import {
  i18n,
  type Locale,
} from '../i18n/index.ts';
import { icon, } from '../lib/icon/icon.ts';
import {
  jsx,
  type SafeHtml,
} from '../lib/jsx-to-html.ts';
import {
  FONT_WEIGHT_EMPHASIS,
  GAP,
  GAP_SMALL,
} from '../style/constants.ts';

//region Types

/**
 One answer choice in a {@link QuestionCheckbox}.
 */
export type QuestionOption = {
  /**
   Visible text on the checkbox's label; full MDX/JSX supported.
   */
  readonly label: SafeHtml | string;

  /**
   Per-option explanation shown when this option is checked; full MDX/JSX supported.
   */
  readonly explanation: SafeHtml | string;

  /**
   Marks a correct answer; at least one option per question must set this.
   */
  readonly correct?: boolean;
};

/**
 Props for {@link QuestionCheckbox}.
 */
type QuestionProps = {
  /**
   Scenario prose shown above the options; full MDX/JSX supported.
   */
  readonly scenario: SafeHtml | string;

  /**
   Answer choices; must contain at least two entries with at least one marked correct.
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
 Extracts HTML string from a `SafeHtml` wrapper, or returns the string as-is.
 
 @param value - rendered JSX fragment or plain string
 
 @returns underlying string for hashing
 */
function toHtmlString(value: SafeHtml | string,): string {
  return (typeof value) === 'string' ? value : value.html;
}

/**
 Derives a deterministic group ID from a question's content.
 
 Hashes scenario, every option label, and each option's correct flag.
 Explanations are intentionally excluded so they can be revised without
 invalidating the ID.
 
 @param props - question props
 
 @returns 8-digit hex ID suitable for `name="q-{id}"` input grouping
 */
function deriveQuestionId(props: QuestionProps,): string {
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
 Minimum count of options that must be marked `correct: true`.
 */
const MIN_CORRECT_COUNT = 1;

/**
 Rejects malformed question props with a descriptive error.
 
 @param props - question props to validate
 
 @throws if option count is below {@link MIN_OPTIONS} or correct count is below {@link MIN_CORRECT_COUNT}
 */
function validate(props: QuestionProps,): void {
  if (props.options
    .length
    < MIN_OPTIONS) {
    throw new Error(
      `Question needs at least ${MIN_OPTIONS} options; got ${props.options
        .length}.`,
    );
  }
  /**
   Number of options marked correct; checked against MIN_CORRECT_COUNT for validity.
   */
  const correctCount = props
    .options
    .filter(function isCorrect(o,) {
      return o.correct
        === true;
    },)
    .length;
  if (correctCount < MIN_CORRECT_COUNT) {
    throw new Error(
      `Question needs at least ${MIN_CORRECT_COUNT} correct option; got ${correctCount}.`,
    );
  }
}

//endregion Validation

//region Render

/**
 Material Symbols codepoints marking a right and a wrong answer.
 
 Kept as a table of `icon('name')` literals so the font subsetter's source
 scan keeps both glyphs; a call whose argument is an expression would be
 invisible to it.
 */
const VERDICT_ICONS = {
  correct: icon('check',),
  wrong: icon('close',),
} as const;

/**
 Renders the word and icon that name a picked option's verdict.
 
 Colour alone cannot carry the verdict (`AGENTS.md` rule `CXD`), so the label
 gains a check or close icon beside the locale's own word. The stylesheet keeps
 it hidden until the option is picked, so an unselected option names no verdict
 and a screen reader hears one only after the option is chosen.
 
 @param lang - locale supplying the verdict word
 
 @param verdict - whether the option is marked correct
 
 @returns `<span class="verdict">` holding the icon and the word
 */
function renderVerdict(
  {
    lang,
    verdict,
  }: {
    readonly lang: Locale;
    readonly verdict: 'correct' | 'wrong';
  },
): SafeHtml {
  return jsx(
    'span',
    {
      className: 'verdict',
      children: [
        jsx(
          'span',
          {
            className: 'material-symbols-outlined',
            'aria-hidden': 'true',
            children: VERDICT_ICONS[verdict],
          },
        ),
        jsx(
          'span',
          {
            children: i18n.label(
              lang,
              verdict === 'correct' ? 'verdictCorrect' : 'verdictWrong',
            ),
          },
        ),
      ],
    },
  );
}

/**
 Renders one option as a checkbox input + label + hidden explanation.
 
 @param qId - parent question's derived ID (shared `name` across siblings)
 
 @param idx - zero-based option index (unique input `id` suffix)
 
 @param opt - option data
 
 @param lang - locale supplying the verdict word shown once the option is picked
 
 @returns rendered option fragment
 */
function renderOption(
  {
    qId,
    idx,
    opt,
    lang,
  }: {
    readonly qId: string;
    readonly idx: number;
    readonly opt: QuestionOption;
    readonly lang: Locale;
  },
): SafeHtml {
  /**
   Unique input identifier; linked from the sibling label's htmlFor.
   */
  const inputId = `q-${qId}-${idx}`;
  /**
   Built incrementally so the `data-correct` attribute is set only when applicable.
   */
  const inputProps: Record<string, unknown> = {
    type: 'checkbox',
    name: `q-${qId}`,
    id: inputId,
  };
  if (opt.correct
    === true)
    inputProps['data-correct'] = '';
  return jsx(
    'div',
    {
      className: 'option',
      children: [
        jsx(
          'input',
          inputProps,
        ),
        jsx(
          'label',
          {
            htmlFor: inputId,
            children: [
              opt.label,
              renderVerdict({
                lang,
                verdict: opt.correct
                  === true ? 'correct' : 'wrong',
              },),
            ],
          },
        ),
        jsx(
          'div',
          {
            className: 'explanation',
            children: opt.explanation,
          },
        ),
      ],
    },
  );
}

/**
 Renders a multi-correct quiz question with CSS-only reveal behavior.
 
 The outer `<p>` carries a derived `id` and the option `<fieldset>` points at
 it with `aria-labelledby`, so a screen reader announces the scenario as the
 name of the option group instead of leaving it unnamed.
 
 @param props - question props
 
 @returns rendered `<question-checkbox>` element
 
 @throws if option count or correct-flag count is invalid
 
 @example
 ```ts
 QuestionCheckbox({
   scenario: 'Pick every option that applies.',
   options: [
     { label: 'A', correct: true, explanation: 'yes' },
     { label: 'B', correct: true, explanation: 'also yes' },
     { label: 'C', explanation: 'no' },
   ],
   lang: 'en',
 });
 ```
 */
export function QuestionCheckbox(props: QuestionProps,): SafeHtml {
  validate(props,);
  /**
   Derived stable id grouping all option inputs of this question.
   */
  const qId = deriveQuestionId(props,);
  /**
   Identifier the question's fieldset points at, so the scenario paragraph names the option group.
   */
  const scenarioId = `q-${qId}-scenario`;
  return jsx(
    'question-checkbox',
    {
      'data-is': '',
      children: [
        jsx(
          'p',
          {
            className: 'scenario',
            id: scenarioId,
            children: props.scenario,
          },
        ),
        jsx(
          'fieldset',
          {
            'aria-labelledby': scenarioId,
            children: props.options
              .map(function mapOption(
                opt,
                idx,
              ) {
                return renderOption({
                  qId,
                  idx,
                  opt,
                  lang: props.lang,
                },);
              },),
          },
        ),
      ],
    },
  );
}

//endregion Render

//region CSS

/**
 Slight font-size reduction for the per-option explanation text, in em.
 */
const EXPLANATION_FONT_SIZE_EM = 0.95;

/**
 Percent multiplier for the flex-basis that forces the explanation onto its own row.
 */
const FULL_ROW = 100;

/**
 Gap between a label's own text and its verdict badge, in rem.
 */
const VERDICT_GAP = GAP_SMALL / 2;

/**
 Structural and state-reveal styles for the multi-correct question component.
 
 Scoped entirely under `question-checkbox`. Uses `:has()` and adjacent-sibling
 selectors to show and color explanations based on checkbox `:checked` state
 without any JavaScript. Takes its correct and wrong hues from the same
 `--color-ok` and `--color-err` tokens as {@link QuestionRadio}, so the two
 variants agree on what an answer's verdict looks like in either theme, and
 reveals the same check or close icon and locale's verdict word, so the hue is
 one channel of two rather than the only one.
 
 @returns CSS string for the multi-correct component
 
 @example
 ```ts
 const styles = css();
 ```
 */
export function css(): string {
  return $({
    rule: 'question-checkbox',
    decls: {
      display: 'block',
      'margin-block': cssRem(GAP,),
    },
    children: [
      $({
        rule: '.scenario',
        decls: {
          'margin-block-end': cssRem(GAP_SMALL,),
          'font-weight': FONT_WEIGHT_EMPHASIS,
        },
      },),
      $({
        rule: '.option',
        decls: {
          display: 'flex',
          'flex-wrap': 'wrap',
          'align-items': 'baseline',
          gap: cssRem(GAP_SMALL,),
          'margin-block': cssRem(GAP_SMALL,),
        },
        children: [
          $({
            rule: 'input',
            decls: { 'flex-shrink': 0, },
          },),
          $({ 
            rule: 'label',
            decls: {
              cursor: 'pointer',
              display: 'inline-flex',
              'align-items': 'center',
              'flex-wrap': 'wrap',
              gap: cssRem(VERDICT_GAP,),
            },
          },),
          $({ 
            rule: '.verdict',
            decls: {
              display: 'none',
              'align-items': 'center',
              gap: cssRem(VERDICT_GAP,),
              'white-space': 'nowrap',
            },
          },),
          $({
            rule: '.explanation',
            decls: {
              display: 'none',
              'flex-basis': cssPercent(FULL_ROW,),
              'margin-inline-start': cssRem(GAP,),
              color: cssVar('color-muted',),
              'font-size': cssEm(EXPLANATION_FONT_SIZE_EM,),
            },
          },),
          $({ 
            rule: '&:has(input:checked) .explanation',
            decls: { display: 'block', },
          },),
          $({ 
            rule: '&:has(input:checked) .verdict',
            decls: { display: 'inline-flex', },
          },),
        ],
      },),
      $({
        rule: 'input:checked[data-correct] + label',
        decls: {
          color: cssVar('color-ok',),
          'font-weight': FONT_WEIGHT_EMPHASIS,
        },
      },),
      $({
        rule: 'input:checked:not([data-correct]) + label',
        decls: {
          color: cssVar('color-err',),
          'font-weight': FONT_WEIGHT_EMPHASIS,
        },
      },),
    ],
  },);
}

//endregion CSS

/**
 Multi-correct quiz question markup, verdict badge, and option rendering.
 
 @module
 */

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
  deriveQuestionId,
  type QuestionOption,
  type QuestionProps,
  validate,
} from './question-checkbox-props.ts';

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

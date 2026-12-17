/**
 Styles for the multi-correct quiz question component.
 
 @module
 */

import {
  cssEm,
  cssPercent,
  cssRem,
  cssVar,
  hCss as $,
} from '@monochromatic-dev/hyperscript-core/ts';

import {
  FONT_WEIGHT_EMPHASIS,
  GAP,
  GAP_SMALL,
} from '../style/constants.ts';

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

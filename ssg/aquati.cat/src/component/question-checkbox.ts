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

/**
 One answer choice in a {@link QuestionCheckbox}.
 */
export { type QuestionOption, } from './question-checkbox-props.ts';

/**
 Renders a multi-correct quiz question with CSS-only reveal behavior.
 */
export { QuestionCheckbox, } from './question-checkbox-render.ts';

/**
 Structural and state-reveal styles for the multi-correct question component.
 */
export { css, } from './question-checkbox-styles.ts';

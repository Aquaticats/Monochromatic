/**
 MDX single-correct quiz question component.
 
 Renders a single multiple-choice question with CSS-only state reveal.
 Each option is a radio input. When the user picks any option, the
 explanation for that option appears. Picks are never locked; the
 user can change their answer at any time. No JavaScript; all state
 lives in the `:checked` attribute of the native radio inputs.
 
 A picked option names its verdict twice over: a hue from the site's
 `--color-ok` and `--color-err` tokens, and a word beside a check or
 close icon, so colour is never the only channel.
 
 Designed to be reusable across quizzes: variable option count, no
 hardcoded A to E letter scheme. Labels and explanations accept full
 MDX/JSX fragments.
 
 @example
 ```mdx
 <question-radio
   scenario={<>A "Sign out" button in the top nav.</>}
   options={[
     { label: <>Link</>, explanation: <>Would be CSRF-vulnerable.</> },
     { label: <>Button</>, correct: true, explanation: <>Destructive action.</> },
   ]}
 />
 ```
 */

/**
 One answer choice in a {@link QuestionRadio}.
 */
export { type QuestionOption, } from './question-radio-props.ts';

/**
 Renders a single-correct quiz question with CSS-only reveal behavior.
 */
export { QuestionRadio, } from './question-radio-render.ts';

/**
 Structural and state-reveal styles for the single-correct question component.
 */
export { css, } from './question-radio-styles.ts';

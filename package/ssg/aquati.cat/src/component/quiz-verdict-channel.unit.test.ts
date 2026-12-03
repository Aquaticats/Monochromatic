/**
 Tests for the second visible channel beside a quiz verdict's colour.
 
 A quiz marks a picked answer right or wrong, and the label's hue was the only
 thing that said which (`SURVEY.visible-defects-of-a-build-of-main-2026-12-02.md`,
 finding D3). `AGENTS.md` rule `CXD` asks for two visible channels, so the
 verdict is also a word in the page's locale beside a check or close icon.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createMdxComponents,
  type Locale,
  QuestionCheckbox,
  type QuestionCheckboxOption,
  QuestionRadio,
  type QuestionRadioOption,
  questionCheckboxStyles,
  questionRadioStyles,
  renderMdx,
} from '../../dist/final/node/index.mjs';

//region Fixtures

/**
 Option set shared by both question kinds: two marked correct so one fixture
 serves the single-correct and the multi-correct component.
 */
const OPTIONS = [
  {
    label: 'Button',
    correct: true,
    explanation: 'Triggers the action in place.',
  },
  {
    label: 'Link',
    explanation: 'Navigates rather than submits.',
  },
] as const satisfies readonly (QuestionRadioOption | QuestionCheckboxOption)[];

/**
 Scenario shared by both question kinds.
 */
const SCENARIO = 'Pick the control that submits the form.';

/**
 The two verdict words each locale's table owes an answer, and the locale codes.
 */
const VERDICT_WORD_CASES = [
  {
    lang: 'ca',
    correct: 'Correcte',
    wrong: 'Aquesta no',
  },
  {
    lang: 'en',
    correct: 'Correct',
    wrong: 'Not this one',
  },
  {
    lang: 'zh',
    correct: '正确',
    wrong: '不是这个',
  },
] as const satisfies readonly {
  readonly lang: Locale;
  readonly correct: string;
  readonly wrong: string;
}[];

/**
 Question components paired with their stylesheet, so every case runs twice.
 */
const COMPONENTS = [
  {
    name: QuestionRadio.name,
    html: function radioHtml(lang: Locale,): string {
      return QuestionRadio({
        scenario: SCENARIO,
        options: OPTIONS,
        lang,
      },).html;
    },
    styles: questionRadioStyles(),
  },
  {
    name: QuestionCheckbox.name,
    html: function checkboxHtml(lang: Locale,): string {
      return QuestionCheckbox({
        scenario: SCENARIO,
        options: OPTIONS,
        lang,
      },).html;
    },
    styles: questionCheckboxStyles(),
  },
] as const;

//endregion Fixtures

//region Helpers

/**
 Every `display` value a stylesheet declares, in source order.
 
 @param styles - generated CSS to scan
 
 @returns declared values, empty when the block declares none
 
 @example
 ```ts
 displayValuesIn('.a{display:none}');
 // ['none']
 ```
 */
function displayValuesIn(styles: string,): string[] {
  /**
   Marker prefixing every emitted `display` declaration.
   */
  const marker = 'display:';

  return styles
    .split(marker,)
    .slice(1,)
    .map(function valueBeforeEnd(part,) {
      /**
       Offsets of the delimiters that can end a declaration; `-1` means absent.
       */
      const ends = [
        part.indexOf(';',),
        part.indexOf('}',),
      ]
        .filter(function isPresent(index,) {
          return index !== (-1);
        },);
      /**
       Offset where this declaration's value stops, or the whole remainder when neither delimiter follows.
       */
      const stop = ends.length > 0 ? Math.min(...ends,) : part.length;
      return part.slice(
        0,
        stop,
      )
        .trim();
    },);
}

/**
 The PUA codepoints an HTML fragment renders through the icon font.
 
 @param html - rendered question markup
 
 @returns codepoints in source order
 
 @example
 ```ts
 iconCodepointsIn('<span class="material-symbols-outlined">\ue5ca</span>');
 // ['\ue5ca']
 ```
 */
function iconCodepointsIn(html: string,): string[] {
  return [...html,].filter(function isPrivateUse(char,) {
    return char >= '\ue000' && char <= '\uf8ff';
  },);
}

//endregion Helpers

await describe({
  name: 'quiz verdict second channel',
  children: [
    ...COMPONENTS.flatMap(function componentCases(component,) {
      return VERDICT_WORD_CASES.flatMap(function localeCases(verdictCase,) {
        return [
          it({
            name: `names a correct answer "${verdictCase.correct}" in ${component.name} for ${verdictCase.lang}`,
            fn: async function namesCorrectAnswer(): Promise<void> {
              /**
               Rendered question in one locale.
               */
              const html = component.html(verdictCase.lang,);

              expect(html,).toContain(`<span>${verdictCase.correct}</span>`,);
            },
          },),
          it({
            name: `names a wrong answer "${verdictCase.wrong}" in ${component.name} for ${verdictCase.lang}`,
            fn: async function namesWrongAnswer(): Promise<void> {
              /**
               Rendered question in one locale.
               */
              const html = component.html(verdictCase.lang,);

              expect(html,).toContain(`<span>${verdictCase.wrong}</span>`,);
            },
          },),
        ];
      },);
    },),
    ...COMPONENTS.map(function badgeCases(component,) {
      return it({
        name: `hides the verdict badge and its icon from assistive technology in ${component.name}`,
        fn: async function hidesIconFromAssistiveTechnology(): Promise<void> {
          /**
           Rendered question carrying both verdict badges.
           */
          const html = component.html('en',);

          expect(html,).toContain('<span class="verdict">',);
          expect(html,).toContain('<span class="material-symbols-outlined" aria-hidden="true">',);
        },
      },);
    },),
    ...COMPONENTS.map(function iconCases(component,) {
      return it({
        name: `marks the two verdicts with two different icons in ${component.name}`,
        fn: async function marksTwoVerdictsWithTwoIcons(): Promise<void> {
          /**
           Icon codepoints the rendered question holds, one per option.
           */
          const codepoints = iconCodepointsIn(component.html('en',),);

          expect(codepoints,).toHaveLength(OPTIONS.length,);
          expect(new Set(codepoints,).size,).toBe(codepoints.length,);
        },
      },);
    },),
    ...COMPONENTS.map(function styleCases(component,) {
      return it({
        name: `keeps the verdict badge hidden until an option is picked in ${component.name}`,
        fn: async function keepsBadgeHiddenUntilPicked(): Promise<void> {
          expect(component.styles,).toContain('.verdict{display:none',);
          expect(component.styles,).toContain(':has(input:checked) .verdict{display:inline-flex',);
        },
      },);
    },),
    ...COMPONENTS.map(function sharedStylesheetCases(component,) {
      return it({
        name: `declares a display value for the badge besides hiding it in ${component.name}`,
        fn: async function declaresRevealedDisplay(): Promise<void> {
          /**
           Display values the stylesheet declares, hiding included.
           */
          const displays = displayValuesIn(component.styles,);

          expect(displays,).toContain('none',);
          expect(displays,).toContain('inline-flex',);
        },
      },);
    },),
    describe({
      name: createMdxComponents.name,
      children: [
        it({
          name: 'binds the locale into the MDX question scope',
          fn: async function bindsLocaleIntoQuestions(): Promise<void> {
            /**
             Component map an MDX render in Catalan would resolve against.
             */
            const components = createMdxComponents('ca',);

            expect(components.QuestionRadio({
              scenario: SCENARIO,
              options: OPTIONS,
            },).html,).toContain('<span>Correcte</span>',);
            expect(components.QuestionCheckbox({
              scenario: SCENARIO,
              options: OPTIONS,
            },).html,).toContain('<span>Correcte</span>',);
          },
        },),
      ],
    },),
    describe({
      name: renderMdx.name,
      children: [
        it({
          name: 'renders a Chinese post question with its Chinese verdict word',
          fn: async function rendersChineseVerdict(): Promise<void> {
            /**
             Rendered body of a post whose only content is a radio question.
             */
            const html = await renderMdx({
              body: `<QuestionRadio scenario="Pick one." options={[
                { label: 'Button', correct: true, explanation: 'Right.' },
                { label: 'Link', explanation: 'Wrong.' },
              ]} />`,
              lang: 'zh',
            },);

            expect(html,).toContain('<span>正确</span>',);
            expect(html,).not.toContain('<span>Correct</span>',);
          },
        },),
      ],
    },),
  ],
},);

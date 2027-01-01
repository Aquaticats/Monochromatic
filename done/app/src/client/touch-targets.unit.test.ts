/**
 Interactive controls keep the repository's 48px minimum touch target.

 The toggle switch host, the task card complete button, and the search tag
 chips each pay the minimum touch target mixin, so their rendered hit areas do
 not fall below the Material minimum the other controls already meet. The
 assertions read the generated stylesheets shipped by the built package.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

const {
  searchStyles,
  TASK_CARD_STYLES,
  TOGGLE_SWITCH_STYLES,
  TOUCH_TARGET,
} = await import('../../dist/final/node/index.mjs');

/**
 Minimum touch target size in the unit the generated stylesheet declares.
 */
const MIN_TOUCH_TARGET = `${String(TOUCH_TARGET,)}rem`;

/**
 Index `matchingBraceEnd` returns when no matching closing brace exists.
 */
const BRACE_NOT_FOUND = -1;

/**
 Compacts stylesheet text so whitespace does not affect rule checks.

 @param css - stylesheet text

 @returns stylesheet text with all whitespace removed

 @example
 ```ts
 const compact = compactCss(searchStyles);
 ```
 */
function compactCss(css: string,): string {
  return css
    .replaceAll(' ', '',)
    .replaceAll('\n', '',)
    .replaceAll('\t', '',)
    .replaceAll('\r', '',);
}

/**
 Finds the closing brace of the block opened at `open`, ignoring nested blocks.

 @param compact - whitespace-free stylesheet text

 @param open - index of the opening brace

 @returns index of the matching closing brace, or {@link BRACE_NOT_FOUND}

 @example
 ```ts
 const end = matchingBraceEnd('.a{color:red}', 2);
 ```
 */
function matchingBraceEnd(compact: string, open: number,): number {
  const result = Array.from(compact.slice(open,),).reduce(
    (state, character, offset) => {
      if (state.end !== BRACE_NOT_FOUND)
        return state;
      if (character === '{')
        return { depth: state.depth + 1, end: BRACE_NOT_FOUND, };
      if (character === '}') {
        const depth = state.depth - 1;
        return depth === 0
          ? { depth, end: open + offset, }
          : { depth, end: BRACE_NOT_FOUND, };
      }
      return state;
    },
    { depth: 0, end: BRACE_NOT_FOUND, },
  );
  return result.end;
}

/**
 Reads the body of the first rule whose selector is `selector`.

 @param css - stylesheet text

 @param selector - selector text, for example `.checkbox`

 @returns compact body between the rule's braces, or the empty string when no
 rule matches

 @example
 ```ts
 const body = ruleBody(TASK_CARD_STYLES, '.checkbox');
 ```
 */
function ruleBody(css: string, selector: string,): string {
  const compact = compactCss(css,);
  const needle = `${selector}{`;
  const start = compact.indexOf(needle,);
  if (start === BRACE_NOT_FOUND)
    return '';
  const open = (start + needle.length) - 1;
  const end = matchingBraceEnd(compact, open,);
  if (end === BRACE_NOT_FOUND)
    return '';
  return compact.slice(open + 1, end,);
}

await describe({
  name: '',
  children: [
    describe({
      name: 'minimum touch targets',
      children: [
        it({
          name: 'gives the toggle switch host the minimum hit area',
          fn: async () => {
            const hostBody = ruleBody(TOGGLE_SWITCH_STYLES, ':host',);
            expect(hostBody,).toContain(`min-inline-size:${MIN_TOUCH_TARGET}`,);
            expect(hostBody,).toContain(`min-block-size:${MIN_TOUCH_TARGET}`,);
          },
        },),
        it({
          name: 'gives the task card complete button the minimum hit area',
          fn: async () => {
            const checkboxBody = ruleBody(TASK_CARD_STYLES, '.checkbox',);
            expect(checkboxBody,).toContain(`min-inline-size:${MIN_TOUCH_TARGET}`,);
            expect(checkboxBody,).toContain(`min-block-size:${MIN_TOUCH_TARGET}`,);
          },
        },),
        it({
          name: 'gives search tag chips the minimum hit area',
          fn: async () => {
            const chipBody = ruleBody(searchStyles, '.tag-chip',);
            expect(chipBody,).toContain(`min-inline-size:${MIN_TOUCH_TARGET}`,);
            expect(chipBody,).toContain(`min-block-size:${MIN_TOUCH_TARGET}`,);
          },
        },),
      ],
    },),
  ],
},);

/**
 The popover panel gives its text the foreground colour the drawer links use.

 A popover element takes the browser's user-agent `canvastext` colour, which is
 black even in the dark scheme, so the panel's close button inherited black on a
 dark background. The panel must set the same foreground token the links use,
 and the button inherits it.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Returns the declaration block of a top-level rule whose selector is exactly
 `selector`, ignoring whitespace before the opening brace.

 @param css - compiled stylesheet text

 @param selector - exact selector text, for example `.panel`

 @returns declarations between the braces, or undefined when no rule matches

 @example
 ```ts
 const declarations = declarationsFor(SIDE_DRAWER_PANEL_STYLES, '.panel');
 ```
 */
function declarationsFor(css: string, selector: string,): string | undefined {
  let from = 0;
  while (from < css.length) {
    const at = css.indexOf(selector, from,);
    if (at === -1)
      return undefined;
    from = at + selector.length;
    const previous = at === 0 ? '' : css[at - 1];
    if (previous !== '' && previous !== '}' && previous !== ' ' && previous !== '\n' && previous !== '\t' && previous !== '\r')
      continue;
    let cursor = from;
    while (cursor < css.length && (css[cursor] === ' ' || css[cursor] === '\n' || css[cursor] === '\t' || css[cursor] === '\r'))
      cursor += 1;
    if (css[cursor] !== '{')
      continue;
    const end = css.indexOf('}', cursor,);
    if (end === -1)
      return undefined;
    return css.slice(cursor + 1, end,);
  }
  return undefined;
}

const { SIDE_DRAWER_PANEL_STYLES, } = await import('../../../dist/final/node/index.mjs');

await describe({
  name: '',
  children: [
    describe({
      name: 'SIDE_DRAWER_PANEL_STYLES',
      children: [
        it({
          name: 'gives the popover panel the drawer link foreground colour',
          fn: async () => {
            /**
             Declaration block of the top-level `.panel` rule.
             */
            const declarations = declarationsFor(SIDE_DRAWER_PANEL_STYLES, '.panel',);
            expect(declarations,).toBeDefined();
            if (declarations === undefined)
              return;
            /**
             The block with whitespace removed, so formatting does not matter.
             */
            const compact = declarations
              .replaceAll(' ', '',)
              .replaceAll('\n', '',)
              .replaceAll('\t', '',)
              .replaceAll('\r', '',);
            expect(compact,).toContain('color:var(--fg)',);
          },
        },),
      ],
    },),
  ],
},);

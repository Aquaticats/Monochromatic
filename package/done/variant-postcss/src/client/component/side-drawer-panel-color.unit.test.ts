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

 @returns declarations between the braces, or an empty string when no rule matches

 @example
 ```ts
 const declarations = declarationsFor(SIDE_DRAWER_PANEL_STYLES, '.panel');
 ```
 */
function declarationsFor(css: string, selector: string,): string {
  const block = css
    .split('}',)
    .find((part) => {
      if (!part.includes('{',))
        return false;
      const brace = part.indexOf('{',);
      return part.slice(0, brace,).trim() === selector;
    },);
  if (block === undefined)
    return '';
  const open = block.indexOf('{',);
  return block.slice(open + 1,);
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
            expect(declarations,).not.toBe('',);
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

/**
 Done animations and transitions stop when the person asks for less motion.

 The drawer slide and scrim fade, the new-task panel expansion, and the toggle
 thumb slide keep their layout but finish immediately under
 `prefers-reduced-motion: reduce`. Default motion stays for everyone else. The
 assertions read the generated stylesheets the built package ships.

 @module
 */

import { readFile, } from 'node:fs/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

const {
  SIDE_DRAWER_PANEL_STYLES,
  TOGGLE_SWITCH_STYLES,
} = await import('../../dist/final/node/index.mjs');

/**
 Built global stylesheet compiled from `src/client/styles.css`.
 */
const globalStyles = await readFile(
  new URL('../../dist/css/styles.css', import.meta.url,),
  'utf8',
);

/**
 Media query that requests reduced motion, compacted like the stylesheet text.
 */
const REDUCED_MOTION_QUERY = '@media(prefers-reduced-motion:reduce)';

/**
 Duration declaration that removes animation while keeping its final state.
 */
const NO_ANIMATION = 'animation-duration:0s;';

/**
 Duration declaration that removes a transition while keeping state visible.
 */
const NO_TRANSITION = 'transition-duration:0s;';

/**
 Compacts stylesheet text so whitespace does not affect rule checks.

 @param css - stylesheet text

 @returns stylesheet text with all whitespace removed

 @example
 ```ts
 const compact = compactCss(globalStyles);
 ```
 */
function compactCss(css: string,): string {
  return css
    .replaceAll(' ', '',)
    .replaceAll('\n', '',)
    .replaceAll('\t', '',)
    .replaceAll('\r', '',);
}

await describe({
  name: '',
  children: [
    describe({
      name: 'reduced motion',
      children: [
        it({
          name: 'stops the new task panel expansion',
          fn: async () => {
            const compact = compactCss(globalStyles,);
            expect(compact,).toContain(
              `${REDUCED_MOTION_QUERY}{.new-task-panel[data-animating]{${NO_ANIMATION}}}`,
            );
          },
        },),
        it({
          name: 'stops the drawer slide and scrim fade',
          fn: async () => {
            const compact = compactCss(SIDE_DRAWER_PANEL_STYLES,);
            expect(compact,).toContain(
              `${REDUCED_MOTION_QUERY}{.panel:popover-open{${NO_ANIMATION}}.panel:popover-open>.panel-drawer{${NO_ANIMATION}}}`,
            );
          },
        },),
        it({
          name: 'stops the toggle thumb transition',
          fn: async () => {
            const compact = compactCss(TOGGLE_SWITCH_STYLES,);
            expect(compact,).toContain(
              `${REDUCED_MOTION_QUERY}{.thumb{${NO_TRANSITION}}}`,
            );
          },
        },),
      ],
    },),
  ],
},);

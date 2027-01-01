/**
 The Doodle zoom toast fades out instantly when reduced motion is requested.

 The toast keeps its open and closed opacity states, but its transition
 duration drops to zero under `prefers-reduced-motion: reduce`. Default motion
 stays for everyone else. The assertion reads the generated stylesheet the
 built package ships.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

const { renderToastStyles, } = await import('../dist/final/node/index.mjs');

/**
 Media query that requests reduced motion, compacted like the stylesheet text.
 */
const REDUCED_MOTION_QUERY = '@media(prefers-reduced-motion:reduce)';

/**
 Duration declaration that removes the toast transition while keeping opacity.
 */
const NO_TRANSITION = 'transition-duration:0s';

/**
 Compacts stylesheet text so whitespace does not affect rule checks.

 @param css - stylesheet text

 @returns stylesheet text with all whitespace removed

 @example
 ```ts
 const compact = compactCss(renderToastStyles().join(''));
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
      name: 'toast reduced motion',
      children: [
        it({
          name: 'removes the zoom toast transition duration under reduced motion',
          fn: async () => {
            const compact = compactCss(renderToastStyles().join('',),);
            expect(compact,).toContain(
              `${REDUCED_MOTION_QUERY}{#zoom-toast{${NO_TRANSITION}}}`,
            );
          },
        },),
      ],
    },),
  ],
},);

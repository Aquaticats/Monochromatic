/**
 Time to turn an HTML notice into text grows with the notice, not with its square.

 The toolchain's notice of the standard library is the largest text this package converts. The timing runs one shape at
 two sizes in turns on this thread's processor time and checks the ratio of the two, never an absolute time. Work in
 proportion to the text measures near 2 and work in proportion to its square near 4.

 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { expectLinearTimeGrowth, } from '@monochromatic-dev/test-harness-core-expect/ts';

import { htmlToText, } from '../dist/final/neutral/index.mjs';

/**
 Time ratio per doubling that separates the two growths, as in `package/agent-harness-shared/text-scan`, whose shapes
 measured up to 2.54 for work in proportion and 3.23 and more for work that takes the square.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

await describe({
  name: htmlToText.name,
  children: [
    it({
      name: 'converts a notice in time that grows with its paragraphs',
      fn: async () => {
        /**
         Notices already made, by size: one made anew for every round would be collected during a timed call.
         */
        const made = new Map<number, string>();
        /**
         Timings of the two sizes.
         */
        const {
          base,
          doubled,
          ratio,
        } = expectLinearTimeGrowth({
          grow: function noticeOf(paragraphs: number,): string {
            /**
             The notice of this size, made on the first round that asks.
             */
            const notice = made.get(paragraphs,)
              ?? '<h2>A crate</h2>\n<p>Copyright &quot;someone&quot; &amp; others<br/>&lt;https://example.invalid&gt;</p>\n\n\n'
                .repeat(paragraphs,);
            made.set(
              paragraphs,
              notice,
            );
            return notice;
          },
          run: htmlToText,
          size: 20_000,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        console.log(
          `paragraphs: size ${String(base.size,)} best ${base.bestMs.toFixed(1,)} ms, size ${
            String(doubled.size,)
          } best ${doubled.bestMs.toFixed(1,)} ms, ratio ${ratio.toFixed(2,)}`,
        );
      },
    },),
  ],
},);

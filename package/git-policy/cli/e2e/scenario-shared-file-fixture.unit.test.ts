import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  FIRST_HUNK,
  HUNK_LINES,
  overlappingSecondStart,
} from './scenario-shared-file-fixture.ts';

/**
 Whether two hunk starts share at least one rewritten line.

 @param left - first hunk start

 @param right - second hunk start

 @returns true when the two hunks intersect
 */
function overlap({
  left,
  right,
}: Readonly<{
  left: number;
  right: number;
}>,): boolean {
  return Math.max(
    left,
    right,
  ) < Math.min(
    left + HUNK_LINES,
    right + HUNK_LINES,
  );
}

await describe({
  name: 'shared-file hunk overlap',
  children: [
    it({
      name: 'every seeded overlapping hunk start overlaps the first hunk',
      fn: async () => {
        /**
         Seeded first hunk starts whose overlapping second hunk does not intersect it.
         */
        const misses: Readonly<{
          firstFrom: number;
          secondFrom: number;
        }>[] = [];
        for (let firstFrom = FIRST_HUNK.min; firstFrom <= FIRST_HUNK.max; firstFrom++) {
          /**
           Second agent's hunk start.
           */
          const secondFrom = overlappingSecondStart(firstFrom,);
          if (!overlap({
            left: firstFrom,
            right: secondFrom,
          },))
            misses.push({
              firstFrom,
              secondFrom,
            },);
        }
        expect(misses,).toEqual([],);
      },
    },),
  ],
},);

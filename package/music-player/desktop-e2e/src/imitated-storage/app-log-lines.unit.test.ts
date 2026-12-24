/**
 Tests for telling the app's log lines apart. The lines are made-up stand-ins holding only the words looked for.

 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  countsUnderrun,
  saysTrackWasMeasured,
  showsListWithRows,
  showsMovedFocus,
} from './app-log-lines.ts';

await describe({
  name: '',
  children: [
    describe({
      name: showsListWithRows.name,
      children: [
        it({
          name: 'asks for a count of rows that is not zero, after the words of the projection',
          fn: async ({ expect, }) => {
            expect([
              'the library screen was projected rows=12',
              'the library screen was projected folders=2 rows=0 rows=3',
              'the library screen was projected rows=0',
              'rows=3 the library screen was projected',
              'another line rows=3',
            ].map(function shows(line,): boolean {
              return showsListWithRows(line,);
            },),).toEqual([true, true, false, false, false,],);
          },
        },),
      ],
    },),
    describe({
      name: countsUnderrun.name,
      children: [
        it({
          name: 'finds an underrun or a short callback in any letter case',
          fn: async ({ expect, }) => {
            expect(['UnderRun', 'Short_Callbacks=4', 'short_callbacks=0',].map(function counts(line,): boolean {
              return countsUnderrun(line,);
            },),).toEqual([true, true, false,],);
          },
        },),
      ],
    },),
    it({
      name: 'tells a moved focus and a measured track',
      fn: async ({ expect, }) => {
        expect([
          showsMovedFocus('{"reason":"focus"}',),
          showsMovedFocus('{"reason":"click"}',),
          saysTrackWasMeasured('measured; upsert queued key=a',),
          saysTrackWasMeasured('measured key=a',),
        ],).toEqual([true, false, true, false,],);
      },
    },),
  ],
},);

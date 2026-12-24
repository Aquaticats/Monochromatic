/**
 Tests for telling the end of measuring from the app's log. The lines are shortened from a start on 2026-12-24 in which
 a second sweep took over within a millisecond.

 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { newestSweepHasEnded, } from './newest-sweep-has-ended.ts';

/**
 A sweep that another one replaced: it writes that it finished.
 */
const REPLACED = [
  'INFO music_player::measure: warming sweep started tracks=2000 workers=4 generation=1 listed=false',
  'DEBUG music_player::measure: a newer sweep took over generation=1',
  'INFO music_player::measure: warming sweep finished generation=1',
];

/**
 Start of the sweep that replaced it.
 */
const SECOND_START = 'INFO music_player::measure: warming sweep started tracks=2000 workers=4 generation=2 listed=false';

/**
 End of the sweep that replaced it.
 */
const SECOND_END = 'INFO music_player::measure: warming sweep finished generation=2';

await describe({
  name: newestSweepHasEnded.name,
  children: [
    it({
      name: 'is false before any sweep started',
      fn: async ({ expect, }) => {
        expect(newestSweepHasEnded([],),).toBe(false,);
      },
    },),
    it({
      name: 'is false when the only sweep that finished was replaced, also before the next one starts',
      fn: async ({ expect, }) => {
        expect(newestSweepHasEnded(REPLACED,),).toBe(false,);
        expect(newestSweepHasEnded([...REPLACED, SECOND_START,],),).toBe(false,);
      },
    },),
    it({
      name: 'is true once the newest sweep finished',
      fn: async ({ expect, }) => {
        expect(newestSweepHasEnded([...REPLACED, SECOND_START, SECOND_END,],),).toBe(true,);
      },
    },),
  ],
},);

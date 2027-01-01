/**
 Tests that the SIGKILL step's library leaves tracks unmeasured when the player first writes levels while measuring, so
 the kill lands in the middle of the sweep whatever the machine's speed.

 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { killStateOf, } from './music-folder-cache-kill-state.ts';
import {
  KILL_LIBRARY_TRACKS,
  KILL_LIBRARY_TRACKS_LEFT_AT_FIRST_WRITE,
  LEVELS_WAITING_BEFORE_A_WRITE_WHILE_MEASURING,
} from './music-folder-cache-library.ts';

/**
 Levels the facts file holds after the write while measuring first becomes due.
 */
const LEVELS_AT_FIRST_WRITE = LEVELS_WAITING_BEFORE_A_WRITE_WHILE_MEASURING + 1;

await describe({
  name: 'the kill library at the first write while measuring',
  children: [
    it({
      name: 'leaves its margin of tracks unmeasured, so the kill state is kill and not too-late',
      fn: async ({ expect, },) => {
        expect(KILL_LIBRARY_TRACKS - LEVELS_AT_FIRST_WRITE,).toBeGreaterThanOrEqual(
          KILL_LIBRARY_TRACKS_LEFT_AT_FIRST_WRITE,
        );
        expect(killStateOf({
          written: LEVELS_AT_FIRST_WRITE,
          total: KILL_LIBRARY_TRACKS,
          sweepEnded: false,
        },),).toBe('kill',);
      },
    },),
  ],
},);

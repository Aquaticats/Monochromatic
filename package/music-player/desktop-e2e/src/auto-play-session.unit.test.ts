/**
 Tests for the auto-play session's setting-off click check: it observes the row indexes it clicks instead of relying on
 a holder the first check filled.
 
 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { offClickSelectsAndStopsPlaying, } from './auto-play-session.ts';
import { CheckFailureError, } from './errors.ts';
import { WIDE_POINTS, } from './layout.ts';
import type { Session, } from './session.ts';
import type { UiState, } from './ui-state.ts';

/**
 The library index of row A, the first track row under the click points.
 */
const ROW_A_INDEX = 3;

/**
 The library index of row B, the second track row under the click points.
 */
const ROW_B_INDEX = 4;

/**
 Builds a stand-in first launch with row B selected and paused and the setting off.
 
 @returns a session fake the check drives
 
 @example
 ```ts
 const session = clickStandIn();
 ```
 */
function clickStandIn(): Session {
  const holder = {
    state: {
      seq: 1,
      current_index: ROW_B_INDEX,
      playing: false,
      auto_play_on_select: false,
    } as UiState,
  };

  return {
    last: async () => holder.state,
    seq: async () => holder.state.seq,
    shot: async () => '',
    click: async ({ y, }: { y: number; },) => {
      const index = y === WIDE_POINTS.trackRow.y
        ? ROW_A_INDEX
        : ROW_B_INDEX;
      const wasCurrent = holder.state.current_index === index;
      holder.state = {
        ...holder.state,
        seq: holder.state.seq + 1,
        current_index: index,
        playing: wasCurrent ? !holder.state.playing : false,
      };
    },
    waitState: async ({ after, predicate, what, }: { after?: number; predicate: (candidate: UiState,) => boolean; what: string; },) => {
      if (((after ?? 0) < holder.state.seq) && predicate(holder.state,))
        return holder.state;
      throw new CheckFailureError(`timed out waiting for ${what}`,);
    },
  } as unknown as Session;
}

await describe({
  name: offClickSelectsAndStopsPlaying.name,
  children: [
    it({
      name: 'selects row A paused, plays it, then selects row B paused from the state the app reports',
      fn: async ({ expect, }) => {
        const detail = await offClickSelectsAndStopsPlaying(clickStandIn(),);
        expect(detail,).toContain(`row A ${String(ROW_A_INDEX,)}`,);
        expect(detail,).toContain(`row B ${String(ROW_B_INDEX,)}`,);
      },
    },),
  ],
},);

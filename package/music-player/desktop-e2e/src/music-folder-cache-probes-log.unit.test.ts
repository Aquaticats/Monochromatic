/**
 Tests for the probes that read the track list on screen: the title walk waits for the ring to move and ignores an
 unrelated badge line that comes between the key and the ring change.
 
 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { CheckFailureError, } from './errors.ts';
import { visibleTrackTitles, } from './music-folder-cache-probes-log.ts';
import type { Session, } from './session.ts';
import {
  decodeUiState,
  NO_INDEX,
  type UiState,
} from './ui-state.ts';
import type { WaitForState, } from './ui-state-log.ts';

/**
 Fields of a stand-in player state before one title read replaces the ring fields.
 */
const BASE_FIELDS = {
  auto_play_on_select: false,
  badges: [],
  current_index: NO_INDEX,
  deck_disabled: false,
  duration: 0,
  first_run_title: '',
  focus: '',
  focus_request: 0,
  folder: 'Album',
  folder_scroll: 0,
  menu_height: 0,
  menu_open: false,
  menu_ring: NO_INDEX,
  menu_width: 0,
  menu_x: 0,
  menu_y: 0,
  mode: 1,
  picker_open: false,
  playing: false,
  position: 0,
  reason: '',
  ring_folder: '',
  ring_track: NO_INDEX,
  ring_track_title: '',
  ring_visible: false,
  route: 'Player',
  search_query: '',
  search_ring: NO_INDEX,
  seq: 1,
  settings_selected: 0,
  settings_row: '',
  memory_limit_mb: NO_INDEX,
  text_size_folder_name_px: 14,
  text_size_group_heading_px: 20,
  text_size_pane_title_px: 20,
  text_size_track_title_px: 14,
  track_scroll: 0,
  unfolded: true,
  zone: 'surface',
} as const;

/**
 Marker returned when no state line matched a wait.
 */
const NO_STATE_MATCH = Symbol('absent state line in the stand-in state log');

/**
 Builds a stand-in player whose track list holds the titles and whose Down key either moves the ring after a badge line
 or stays on the first row.
 
 @param titles - titles of the rows in screen order
 
 @param stuckAtFirst - whether Down leaves the ring on the first row
 
 @returns the session stand-in
 
 @example
 ```ts
 const session = standIn({ titles: ['One', 'Two',], stuckAtFirst: false, },);
 ```
 */
function standIn(
  {
    titles,
    stuckAtFirst,
  }: {
    readonly stuckAtFirst: boolean;
    readonly titles: readonly string[];
  },
): Session {
  const states: UiState[] = [decodeUiState({ ...BASE_FIELDS, },),];
  const pending: (() => void)[] = [];

  /**
   The latest state in the log.
   
   @returns that state
   */
  function current(): UiState {
    return states.at(-1) as UiState;
  }

  /**
   Appends one state with the ring on a row.
   
   @param ring - row number
 
   @param title - title of that row
 
   @param reason - log reason
   */
  function logRing(
    ring: number,
    title: string,
    reason: string,
  ): void {
    states.push({
      ...current(),
      ring_track: ring,
      ring_track_title: title,
      ring_visible: true,
      reason,
      seq: states.length + 1,
    },);
  }

  const session = {
    async chord({ key, mods, }: { readonly key: string; readonly mods: readonly string[]; },) {
      if ((key === '2') && (mods.length === 1) && (mods[0] === 'alt')) {
        states.push({
          ...current(),
          focus: 'track-list',
          zone: 'track-list',
          reason: 'focus',
          seq: states.length + 1,
        },);
      }
    },
    async last() {
      return current();
    },
    async seq() {
      return current().seq;
    },
    async tap(key: string,) {
      if (key === 'home')
        logRing(
          0,
          titles[0] ?? '',
          'key',
        );
      else if (key === 'down') {
        const next = current().ring_track + 1;
        if ((!stuckAtFirst) && (next < titles.length)) {
          pending.push(function ringMovesLater(): void {
            logRing(
              next,
              titles[next] ?? '',
              'key',
            );
          },);
          states.push({
            ...current(),
            reason: 'badges',
            seq: states.length + 1,
          },);
        }
      }
    },
    async waitState({ after, predicate, what, }: WaitForState,) {
      /**
       The first state newer than the press that matches the wait, or the marker.
       
       @returns that state or the marker
       */
      function findWanted(): UiState | typeof NO_STATE_MATCH {
        return states.find(function matches(state,): boolean {
          return ((after ?? 0) < state.seq) && predicate(state,);
        },) ?? NO_STATE_MATCH;
      }
      /**
       Looks again after letting one pending async state line arrive.
       
       @returns the matched state
       
       @throws CheckFailureError when no state matches
       */
      function settlePending(): UiState {
        const found = findWanted();
        if (found !== NO_STATE_MATCH)
          return found;
        if (pending.length === 0)
          throw new CheckFailureError(`timed out waiting for ${what}`,);
        pending.shift()?.();
        return settlePending();
      }
      return settlePending();
    },
  };
  return session as unknown as Session;
}

await describe({
  name: visibleTrackTitles.name,
  children: [
    it({
      name: 'reads every row title when a badge line comes between each Down key and the ring moving',
      fn: async ({ expect, },) => {
        const titles = ['01 One', '02 Two', '03 Three', '04 Four', '05 Five',];
        const session = standIn({
          titles,
          stuckAtFirst: false,
        },);
        expect(await visibleTrackTitles(session,),).toStrictEqual([...titles,],);
      },
    },),
    it({
      name: 'stops after the first title when the track list Down key moves the ring nowhere',
      fn: async ({ expect, },) => {
        const session = standIn({
          titles: ['01 One', '02 Two',],
          stuckAtFirst: true,
        },);
        expect(await visibleTrackTitles(session,),).toStrictEqual(['01 One',],);
      },
    },),
  ],
},);

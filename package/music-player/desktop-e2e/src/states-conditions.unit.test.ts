/**
 Tests for the states conditions: a folder being read shows a disabled deck either with the reading pane or with the
 rows streamed so far, and never with the no-folder-open pane.
 
 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { isReading, } from './states-conditions.ts';
import {
  decodeUiState,
  NO_INDEX,
} from './ui-state.ts';

/**
 Fields of a stand-in state before one case replaces a field.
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
  folder: '',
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

await describe({
  name: isReading.name,
  children: [
    it({
      name: 'holds while rows stream during the read with the deck off and the reading pane hidden',
      fn: async ({ expect, },) => {
        const state = decodeUiState({
          ...BASE_FIELDS,
          deck_disabled: true,
          first_run_title: '',
          folder: 'Aaa Folder',
        },);
        expect(isReading(state,),).toBe(true,);
      },
    },),
    it({
      name: 'holds while the reading pane shows before any row was listed',
      fn: async ({ expect, },) => {
        const state = decodeUiState({
          ...BASE_FIELDS,
          deck_disabled: true,
          first_run_title: 'Reading your library',
        },);
        expect(isReading(state,),).toBe(true,);
      },
    },),
    it({
      name: 'fails when the window says no folder is open',
      fn: async ({ expect, },) => {
        const state = decodeUiState({
          ...BASE_FIELDS,
          deck_disabled: true,
          first_run_title: 'No folder is open',
        },);
        expect(isReading(state,),).toBe(false,);
      },
    },),
    it({
      name: 'fails once the library is ready and the deck works',
      fn: async ({ expect, },) => {
        const state = decodeUiState({
          ...BASE_FIELDS,
          deck_disabled: false,
          folder: 'Aaa Folder',
        },);
        expect(isReading(state,),).toBe(false,);
      },
    },),
  ],
},);

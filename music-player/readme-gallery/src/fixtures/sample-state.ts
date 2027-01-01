/**
 A stand-in `ui_state` line of the app, for the tests that read a state condition. The field names and the values that
 mean "nothing" are `package/music-player/desktop-e2e/src/ui-state.ts`'s own (`NO_INDEX` is -1); the values themselves
 are a stand-in and no claim about the app rests on them.

 @module
 */

import {
  NO_INDEX,
  type UiState,
} from '@monochromatic-dev/music-player-desktop-e2e/ts/ui-state.ts';

/**
 Text the first-run pane shows in the stand-in, which any non-empty text satisfies.
 */
const FIRST_RUN_TEXT = 'Add a folder to start';

/**
 A state of the app with every field at its "nothing has happened" value, overridden by what a test cares about.

 @param overrides - the fields the test cares about

 @returns the state

 @example
 ```ts
 sampleState({ playing: true, },);
 ```
 */
export function sampleState(overrides: Partial<UiState> = {},): UiState {
  return {
    auto_play_on_select: false,
    badges: [],
    current_index: 0,
    deck_disabled: false,
    duration: 0,
    first_run_title: '',
    focus: '',
    focus_request: 0,
    folder: '',
    folder_scroll: 0,
    menu_height: 0,
    menu_open: false,
    menu_ring: -1,
    menu_width: 0,
    menu_x: 0,
    menu_y: 0,
    memory_limit_mb: NO_INDEX,
    mode: 0,
    picker_open: false,
    playing: false,
    position: 0,
    reason: '',
    ring_folder: '',
    ring_track: -1,
    ring_track_title: '',
    ring_visible: false,
    route: 'Player',
    search_query: '',
    search_ring: -1,
    seq: 1,
    settings_row: '',
    settings_selected: 0,
    text_size_folder_name_px: 14,
    text_size_group_heading_px: 12,
    text_size_pane_title_px: 20,
    text_size_track_title_px: 14,
    track_scroll: 0,
    unfolded: false,
    zone: 'surface',
    ...overrides,
  };
}

/**
 Text the stand-in first-run pane shows, so a test can assert on it instead of a literal.

 @returns the text

 @example
 ```ts
 firstRunText(), // 'Add a folder to start'
 ```
 */
export function firstRunText(): string {
  return FIRST_RUN_TEXT;
}

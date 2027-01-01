/**
 Text-size values, state readers, and conditions of the text-size session.
 
 @module
 */

import type { UiState, } from './ui-state.ts';

/**
 Pane title size of a fresh configuration, in pixels.
 */
const DEFAULT_PANE_TITLE_PX = 20;

/**
 Group heading size of a fresh configuration, in pixels.
 */
const DEFAULT_GROUP_HEADING_PX = 20;

/**
 Folder name size of a fresh configuration, in pixels.
 */
const DEFAULT_FOLDER_NAME_PX = 14;

/**
 Track title size of a fresh configuration, in pixels.
 */
const DEFAULT_TRACK_TITLE_PX = 14;

/**
 How much one press of Right makes a size larger, and one press of Left makes it smaller, in pixels.
 */
const STEP_PX = 1;

/**
 The smallest size a stepper reaches: Left stops there.
 */
export const SMALLEST_PX = 10;

/**
 The largest size a stepper reaches: Right stops there.
 */
export const LARGEST_PX = 32;

/**
 Pane title size after one press of Right from the default, in pixels.
 */
export const PANE_TITLE_ONE_RIGHT_PX: number = DEFAULT_PANE_TITLE_PX + STEP_PX;

/**
 Pane title size after two presses of Right from the default, in pixels.
 */
export const PANE_TITLE_TWO_RIGHTS_PX: number = PANE_TITLE_ONE_RIGHT_PX + STEP_PX;

/**
 Track title size after one press of Right from the default, in pixels.
 */
export const TRACK_TITLE_ONE_RIGHT_PX: number = DEFAULT_TRACK_TITLE_PX + STEP_PX;

/**
 Track title size after two presses of Right from the default, in pixels.
 */
export const TRACK_TITLE_TWO_RIGHTS_PX: number = TRACK_TITLE_ONE_RIGHT_PX + STEP_PX;

/**
 The four sizes of a state, in the order of the Settings rows.
 */
export type Sizes = readonly [
  paneTitle: number,
  groupHeading: number,
  folderName: number,
  trackTitle: number,
];

/**
 Sizes that differ from the default; a size left out stays the default.
 */
export type SizeChanges = {
  readonly folderName?: number;
  readonly groupHeading?: number;
  readonly paneTitle?: number;
  readonly trackTitle?: number;
};

/**
 Builds the four sizes as the default ones with some replaced, so that every wanted size is the default moved by the
 presses that are expected, never a typed number.

 @param changes - the sizes that differ from the default

 @returns the four sizes

 @example
 ```ts
 defaultSizesWith({ paneTitle: PANE_TITLE_ONE_RIGHT_PX, },);
 ```
 */
export function defaultSizesWith(changes: SizeChanges,): Sizes {
  return [
    changes.paneTitle ?? DEFAULT_PANE_TITLE_PX,
    changes.groupHeading ?? DEFAULT_GROUP_HEADING_PX,
    changes.folderName ?? DEFAULT_FOLDER_NAME_PX,
    changes.trackTitle ?? DEFAULT_TRACK_TITLE_PX,
  ];
}

/**
 The four sizes of a fresh configuration.
 */
export const DEFAULT_SIZES: Sizes = defaultSizesWith({},);

/**
 The two sizes the first launch sets last and the second launch finds again after the restart.
 */
export const SAVED_SIZES: Sizes = defaultSizesWith({
  paneTitle: PANE_TITLE_ONE_RIGHT_PX,
  trackTitle: TRACK_TITLE_TWO_RIGHTS_PX,
},);

/**
 The Folder names sizes that Left passes through from the default down to the smallest size, in order.
 */
export const FOLDER_NAME_SIZES_ON_THE_WAY_DOWN: readonly number[] = Array.from(
  { length: (DEFAULT_FOLDER_NAME_PX - SMALLEST_PX) / STEP_PX, },
  function folderNameAfterLeftPresses(
    _unused: unknown,
    index: number,
  ): number {
    return DEFAULT_FOLDER_NAME_PX - ((index + 1) * STEP_PX);
  },
);

/**
 Reads the four sizes of a state.

 @param state - a state of the app

 @returns the pane title, group heading, folder name and track title sizes

 @example
 ```ts
 sizesOf(state,); // [20, 20, 14, 14]
 ```
 */
export function sizesOf(state: UiState,): Sizes {
  return [
    state.text_size_pane_title_px,
    state.text_size_group_heading_px,
    state.text_size_folder_name_px,
    state.text_size_track_title_px,
  ];
}

/**
 Condition factory: the four sizes are exactly the given ones.

 @param wanted - the four sizes

 @returns the condition

 @example
 ```ts
 sizesAre(DEFAULT_SIZES,);
 ```
 */
export function sizesAre(wanted: Sizes,): (state: UiState,) => boolean {
  return function hasSizes(state: UiState,): boolean {
    return JSON.stringify(sizesOf(state,),) === JSON.stringify(wanted,);
  };
}

/**
 Condition: the Settings page shows.

 @param state - a state of the app

 @returns whether the page is Settings

 @example
 ```ts
 isSettingsPage(state,);
 ```
 */
export function isSettingsPage(state: UiState,): boolean {
  return state.route === 'Settings';
}

/**
 Condition: the player page shows.

 @param state - a state of the app

 @returns whether the page is the player

 @example
 ```ts
 isPlayerRoute(state,);
 ```
 */
export function isPlayerRoute(state: UiState,): boolean {
  return state.route === 'Player';
}

/**
 Condition: a folder is shown, so the player page is up.

 @param state - a state of the app

 @returns whether a folder shows

 @example
 ```ts
 hasFolder(state,);
 ```
 */
export function hasFolder(state: UiState,): boolean {
  return state.folder !== '';
}

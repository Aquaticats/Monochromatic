/**
 The arithmetic of one gallery image: how wide the compositor renders a window, at which scale, how wide the README may
 show the result, and what each image is called.

 The owner's rule of 2026-12-02 is that every image holds at least three of its own pixels for each CSS pixel it is
 displayed at, and GitHub's README column is at most 1012 CSS px wide. So an image that is allowed to fill the column
 needs at least 3036 pixels across; an image narrower than that has to be displayed at a smaller width, and
 `displayWidthCss` is the width the README must give it.

 @example
 ```ts
 import { captureScale, } from './capture-plan.ts';

 captureScale({ widthCss: 1012, },); // 3
 ```

 @packageDocumentation
 */

import {
  NO_INDEX,
  type UiState,
} from '@monochromatic-dev/music-player-desktop-e2e/ts/ui-state.ts';

/**
 Widest the README column is on github.com, measured on 2026-12-02 in a logged-out browser at window widths from 1440
 to 2560 CSS px, in both the blob and the tree views. A Markdown image displays at the smaller of its natural width and
 this column.
 */
export const README_COLUMN_PX = 1_012;

/**
 Image pixels the owner requires for each CSS pixel the README shows.
 */
export const IMAGE_PIXELS_PER_DISPLAYED_PIXEL = 3;

/**
 The compositor never renders below the window's own logical size, so a capture is never softened by downscaling.
 */
export const MIN_RENDER_SCALE = 1;

/**
 Largest output scale the nested compositor offers, from its `--help`.
 */
export const MAX_RENDER_SCALE = 3;

/**
 Denominator of the compositor's scale steps: `--scale` moves in steps of 1/120 between 0.5 and 3, from its `--help`.
 */
export const SCALE_STEP_DENOMINATOR = 120;

/**
 Smallest number of image pixels across that a README column filled at the required density needs.
 */
export const COLUMN_PIXELS: number = README_COLUMN_PX * IMAGE_PIXELS_PER_DISPLAYED_PIXEL;

/**
 The smallest compositor scale, in the compositor's own steps, that gives a window at least `COLUMN_PIXELS` across.

 A window narrower than the column cannot be widened by any scale, so the answer is the compositor's ceiling and the
 README shows that image at `displayWidthCss` instead of the column.

 @param widthCss - the window's width in logical pixels

 @returns the scale to pass to `--scale`

 @example
 ```ts
 captureScale({ widthCss: 1440, },); // 2.1083333333333334
 ```
 */
export function captureScale({ widthCss, }: { readonly widthCss: number },): number {
  /**
   Steps the scale needs to reach the column's pixels.
   */
  const neededSteps = Math.ceil((COLUMN_PIXELS / widthCss) * SCALE_STEP_DENOMINATOR,);
  return Math.min(
    MAX_RENDER_SCALE,
    Math.max(
      MIN_RENDER_SCALE,
      neededSteps / SCALE_STEP_DENOMINATOR,
    ),
  );
}

/**
 The width in pixels of a screenshot of a window at one scale, which is what the compositor's `--size` times `--scale`
 gives.

 @param widthCss - the window's width in logical pixels

 @param scale - the output scale

 @returns the pixel width, rounded the way the compositor rounds a fractional scale

 @example
 ```ts
 pixelWidth({ widthCss: 1012, scale: 3, },); // 3036
 ```
 */
export function pixelWidth(
  {
    widthCss,
    scale,
  }: {
    readonly scale: number;
    readonly widthCss: number;
  },
): number {
  return Math.round(widthCss * scale,);
}

/**
 The CSS width the README must give an image for it to hold the required pixels per displayed pixel.

 A Markdown image without a width attribute shows at the smaller of its pixel width and the column, so an image at or
 above the column's pixel count fills the column and needs no attribute.

 @param pixels - the image's width in pixels

 @returns the CSS width to put on the image; `README_COLUMN_PX` means "the column, no attribute needed"

 @example
 ```ts
 displayWidthCss({ pixels: 1329, },); // 443
 ```
 */
export function displayWidthCss({ pixels, }: { readonly pixels: number },): number {
  return Math.min(
    README_COLUMN_PX,
    Math.floor(pixels / IMAGE_PIXELS_PER_DISPLAYED_PIXEL,),
  );
}

/**
 Whether an image is wide enough to fill the README column at the required density, so the README needs no width
 attribute for it.

 @param pixels - the image's width in pixels

 @returns true when the image covers the column's pixels

 @example
 ```ts
 isColumnWide({ pixels: 3036, },); // true
 ```
 */
export function isColumnWide({ pixels, }: { readonly pixels: number },): boolean {
  return pixels >= COLUMN_PIXELS;
}

/**
 The two colour schemes every view is captured in.
 */
export const SCHEMES = [
  'light',
  'dark',
] as const;

/**
 One colour scheme of the app.
 */
export type Scheme = typeof SCHEMES[number];

/**
 The accent the gallery uses when it shows no accent of its own. The first gallery used it, and it is the left-hand
 image of the accent row.
 */
export const DEFAULT_ACCENT = '4E5E8B';

/**
 The three accents the accent row shows, in the order the row does. #2563EB is a Tailwind blue-600, #0F766E a
 Tailwind teal-700, and #4E5E8B the indigo the first gallery used.
 */
export const ACCENT_ROW = [
  '4E5E8B',
  '2563EB',
  '0F766E',
] as const;

/**
 The states the gallery has to show, each captured once on its main shape and, for the player and Search, on every
 other shape.

 The states D141 asks for (`package/music-player/design/decisions.md`, answered 2026-12-02T21:13:15-05:00) are all
 here, including each page (`settings`, `search`, `licenses`), the `details` dialog, the `copy` notice and the
 Undo message after Move to trash (`trash`), the four selected modes of the mode control, the deck playing and paused,
 the empty library, Search with results and with none, and the template editor in its three forms (`settings`'s right
 pane, `template-none`, and the narrow window's `editor` page).
 */
export const VIEWS = [
  'library',
  'wrapped',
  'text-size',
  'memory',
  'search',
  'settings',
  'licenses',
  'menu',
  'hints',
  'empty',
  'player',
  'paused',
  'folders',
  'details',
  'copy',
  'trash',
  'search-none',
  'mode-repeat',
  'mode-shuffle-folder',
  'mode-shuffle-all',
  'editor',
  'template-none',
  'permissions',
  'round-button',
  'deck-open',
] as const;

/**
 One user-visible state of the desktop app.
 */
export type ViewName = typeof VIEWS[number];

/**
 Names one gallery image so a reader of the folder knows the view, the window shape and the colour scheme without
 opening it.

 The accent is part of the name only when it is not the default, because the accent row is the only place an accent is
 the subject.

 @param view - the state the image shows

 @param shape - the window shape

 @param scheme - the colour scheme

 @param accent - the accent the app was given, which the name carries when it is not `DEFAULT_ACCENT`

 @returns the file name without an extension

 @example
 ```ts
 imageName({ view: 'search', shape: 'ultrawide', scheme: 'dark', accent: DEFAULT_ACCENT, },);
 // 'desktop-search-ultrawide-dark'
 ```
 */
export function imageName(
  {
    view,
    shape,
    scheme,
    accent,
  }: {
    readonly accent: string;
    readonly scheme: Scheme;
    readonly shape: string;
    readonly view: ViewName;
  },
): string {
  return [
    'desktop',
    view,
    shape,
    scheme,
    ...accent === DEFAULT_ACCENT ? [] : [accent,],
  ].join('-',);
}

/**
 The line the app writes at info level when its warming sweep has measured every track, which is the moment the rows
 show their lengths and peaks. Producer: `package/music-player/desktop-app/src/measure.rs`, the `tracing::info!` call
 whose message is this string.
 */
export const SWEEP_FINISHED_MARKER = 'warming sweep finished';

/**
 The playback mode number the window's `playback-mode` property holds for Repeat (0).

 Producer: `package/music-player/desktop-app/ui/app_window.slint`, the comment above `property <int> playback-mode`
 ("0 Repeat, 1 In order, 2 Shuffle displayed page, 3 Shuffle all").
 */
export const MODE_REPEAT = 0;

/**
 The playback mode number of In order (1), the mode every capture starts in.
 */
export const MODE_IN_ORDER = 1;

/**
 The playback mode number of Shuffle displayed page (2), which the deck labels with the folder's name.
 */
export const MODE_SHUFFLE_FOLDER = 2;

/**
 The playback mode number of Shuffle all (3).
 */
export const MODE_SHUFFLE_ALL = 3;

/**
 The line the app writes when a feedback message appears, which is the moment a notice or an Undo message is on
 screen. Producer: `package/music-player/desktop-app/src/ui_overlays.rs`, the `tracing::info!` call in
 `add_message` whose message is this string.
 */
export const FEEDBACK_SHOWN_MARKER = 'feedback message shown in the window';

/**
 The line the app writes when the File details dialog opens. Producer:
 `package/music-player/desktop-app/src/ui_menu.rs`, the `tracing::info!` call in `show_details` whose message is this
 string.
 */
export const FILE_DETAILS_MARKER = 'file details shown';

/**
 The states a capture waits for before it shoots, each one a condition on the app's own `ui_state` lines.
 */
export const STATE_CONDITIONS = [
  'player-shown',
  'playing',
  'minute-in',
  'paused',
  'search-open',
  'settings-shown',
  'licenses-shown',
  'permissions-shown',
  'text-size-shown',
  'memory-number-focused',
  'memory-chosen',
  'editor-shown',
  'menu-open',
  'picker-open',
  'empty-library',
  'mode-in-order',
  'mode-repeat',
  'mode-shuffle-folder',
  'mode-shuffle-all',
] as const;

/**
 One state of the app a step can wait for.
 */
export type StateCondition = typeof STATE_CONDITIONS[number];

/**
 Tells whether the app is in the state a step waits for.

 @param condition - which state

 @param state - one `ui_state` line of the app

 @returns whether the app is there

 @example
 ```ts
 stateConditionHolds({ condition: 'playing', state, },);
 ```
 */
/**
 Tells whether the app shows the player page.

 @param candidate - one `ui_state` line of the app

 @returns whether the player page is up

 @example
 ```ts
 isPlayerState(sampleState(),);
 ```
 */
function isPlayerState(candidate: UiState,): boolean {
  return candidate.route === 'Player';
}

/**
 Tells whether a track is playing.

 @param candidate - one `ui_state` line of the app

 @returns whether playback is running

 @example
 ```ts
 isPlayingState(sampleState({ playing: true, },),); // true
 ```
 */
function isPlayingState(candidate: UiState,): boolean {
  return candidate.playing;
}

/**
 The Alt+Shift+Right step in the desktop player's ui_keys_actions.rs, in seconds.
 */
export const LONG_SEEK_SECONDS = 60;

/**
 Accept the seek only after the app reports playback at least a minute into the track.

 @param candidate - snapshot from the player after the shortcut

 @returns whether the deck can be captured
 */
function isMinuteIn(candidate: UiState,): boolean {
  return candidate.playing && (candidate.position >= LONG_SEEK_SECONDS);
}

/**
 Tells whether a track is selected and stopped, which is the deck's paused face.

 @param candidate - one `ui_state` line of the app

 @returns whether a track is selected and no audio plays

 @example
 ```ts
 isPausedState(sampleState({ current_index: 3, playing: false, },),); // true
 ```
 */
function isPausedState(candidate: UiState,): boolean {
  return (!candidate.playing) && (candidate.current_index !== NO_INDEX);
}

/**
 Tells whether the Search page is up.

 @param candidate - one `ui_state` line of the app

 @returns whether the Search page is the route

 @example
 ```ts
 isSearchState(sampleState({ route: 'Search', },),); // true
 ```
 */
function isSearchState(candidate: UiState,): boolean {
  return candidate.route === 'Search';
}

/**
 Tells whether the Settings page is up.

 @param candidate - one `ui_state` line of the app

 @returns whether the Settings page is the route

 @example
 ```ts
 isSettingsState(sampleState({ route: 'Settings', },),); // true
 ```
 */
function isSettingsState(candidate: UiState,): boolean {
  return candidate.route === 'Settings';
}

/**
 Tells whether the Licenses page is up.

 @param candidate - one `ui_state` line of the app

 @returns whether the Licenses page is the route

 @example
 ```ts
 isLicensesState(sampleState({ route: 'Licenses', },),); // true
 ```
 */
function isLicensesState(candidate: UiState,): boolean {
  return candidate.route === 'Licenses';
}

/**
 Tells whether the Text size page is up.

 @param candidate - one `ui_state` line of the app

 @returns whether the Text size page is the route

 @example
 ```ts
 isTextSizeState(sampleState({ route: 'TextSize', },),); // true
 ```
 */
function isTextSizeState(candidate: UiState,): boolean {
  return candidate.route === 'TextSize';
}

/**
 Tells whether the Permissions page is up.

 @param candidate - one `ui_state` line of the app

 @returns whether the Permissions page is the route

 @example
 ```ts
 isPermissionsState(sampleState({ route: 'Permissions', },),); // true
 ```
 */
function isPermissionsState(candidate: UiState,): boolean {
  return candidate.route === 'Permissions';
}

/**
 Tells whether the Memory page is up with its number holding the keyboard.

 @param candidate - one `ui_state` line of the app

 @returns whether the Memory page reports its number as the focused control

 @example
 ```ts
 isMemoryNumberFocused(sampleState({ focus: 'memory-number', route: 'Memory', },),); // true
 ```
 */
function isMemoryNumberFocused(candidate: UiState,): boolean {
  return (candidate.route === 'Memory') && (candidate.focus === 'memory-number');
}

/**
 Tells whether a memory size was chosen instead of Automatic, which makes Reset to Automatic active.

 @param candidate - one `ui_state` line of the app

 @returns whether the app reported a chosen whole-MB limit

 @example
 ```ts
 isMemoryChosen(sampleState({ memory_limit_mb: 128, },),); // true
 ```
 */
function isMemoryChosen(candidate: UiState,): boolean {
  return candidate.memory_limit_mb !== NO_INDEX;
}

/**
 Tells whether the narrow window's template editor page is up.

 @param candidate - one `ui_state` line of the app

 @returns whether the editor page is the route

 @example
 ```ts
 isEditorState(sampleState({ route: 'TemplateEditor', },),); // true
 ```
 */
function isEditorState(candidate: UiState,): boolean {
  return candidate.route === 'TemplateEditor';
}

/**
 Tells whether the deck shows one playback mode.

 @param mode - the mode number the app shows for that mode

 @returns a test of a state line

 @example
 ```ts
 isModeState(3,)(sampleState({ mode: 3, },),); // true
 ```
 */
function isModeState(mode: number,): (candidate: UiState) => boolean {
  return function hasMode(candidate,): boolean {
    return candidate.mode === mode;
  };
}

/**
 Tells whether the track menu is open.

 @param candidate - one `ui_state` line of the app

 @returns whether the menu is up

 @example
 ```ts
 isMenuOpenState(sampleState({ menu_open: true, },),); // true
 ```
 */
function isMenuOpenState(candidate: UiState,): boolean {
  return candidate.menu_open;
}

/**
 Tells whether the folder picker is open.

 @param candidate - one `ui_state` line of the app

 @returns whether the picker is up

 @example
 ```ts
 isPickerOpenState(sampleState({ picker_open: true, },),); // true
 ```
 */
function isPickerOpenState(candidate: UiState,): boolean {
  return candidate.picker_open;
}

/**
 Tells whether the library holds nothing to play, which the app shows as its first-run pane.

 @param candidate - one `ui_state` line of the app

 @returns whether the first-run pane is up with no track selected

 @example
 ```ts
 isEmptyLibraryState(sampleState({ current_index: -1, first_run_title: 'Add a folder', },),); // true
 ```
 */
function isEmptyLibraryState(candidate: UiState,): boolean {
  return (candidate.route === 'Player')
    && (candidate.current_index === NO_INDEX)
    && (candidate.first_run_title !== '');
}

/**
 The test of each state, in the order the states are listed.

 A `Record` rather than a chain, so a new state cannot be added without a test for it: the record's type names every
 one.
 */
const STATE_TESTS: Readonly<Record<StateCondition, (candidate: UiState) => boolean>> = {
  'player-shown': isPlayerState,
  playing: isPlayingState,
  'minute-in': isMinuteIn,
  paused: isPausedState,
  'search-open': isSearchState,
  'settings-shown': isSettingsState,
  'licenses-shown': isLicensesState,
  'permissions-shown': isPermissionsState,
  'text-size-shown': isTextSizeState,
  'memory-number-focused': isMemoryNumberFocused,
  'memory-chosen': isMemoryChosen,
  'editor-shown': isEditorState,
  'menu-open': isMenuOpenState,
  'picker-open': isPickerOpenState,
  'empty-library': isEmptyLibraryState,
  'mode-in-order': isModeState(MODE_IN_ORDER,),
  'mode-repeat': isModeState(MODE_REPEAT,),
  'mode-shuffle-folder': isModeState(MODE_SHUFFLE_FOLDER,),
  'mode-shuffle-all': isModeState(MODE_SHUFFLE_ALL,),
};

/**
 Tells whether the app is in the state a step waits for.

 @param condition - which state

 @param state - one `ui_state` line of the app

 @returns whether the app is there

 @example
 ```ts
 stateConditionHolds({ condition: 'playing', state, },);
 ```
 */
export function stateConditionHolds(
  {
    condition,
    state,
  }: {
    readonly condition: StateCondition;
    readonly state: UiState;
  },
): boolean {
  return STATE_TESTS[condition](state,);
}

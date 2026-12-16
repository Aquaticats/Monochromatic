/**
 Window sizes, focus orders and pointer targets that the checks rely on.
 
 @example
 ```ts
 import { WIDE_WINDOW, } from './layout.ts';
 ```
 
 @packageDocumentation
 */

import type { Box, } from './image.ts';

/**
 The wide window, in which the folder list and the track list sit side by side.
 */
export const WIDE_WINDOW = {
  width: 1_000,
  height: 800,
} as const;

/**
 The narrow window, in which the layout folds and the folder list becomes a picker overlay.
 */
export const NARROW_WINDOW = {
  width: 443,
  height: 900,
} as const;

/**
 Focus labels in Tab order on the player page in the wide layout.
 */
export const UNFOLDED_ORDER: readonly string[] = [
  'open-pill',
  'folder-list',
  'track-list',
  'seek',
  'previous',
  'play',
  'next',
  'mode-group',
  'search',
  'settings',
];

/**
 Focus labels in Tab order on the player page in the folded layout.
 */
export const FOLDED_ORDER: readonly string[] = [
  'folder-trigger',
  'open-pill',
  'track-list',
  'seek',
  'previous',
  'play',
  'next',
  'mode-group',
  'search',
  'settings',
];

/**
 Where the focus ring of the Open folder pill is, in pixels of the wide window: the area measured on 2026-12-03 by
 `src/ring-session.ts` (`PILL_AREA`). The pill sits at the right end of the 500 px left pane, in the 56 px unfolded
 header (`ui/bars.slint`, `UnfoldedFoldersHeader` and `OpenPill`).
 */
const OPEN_PILL_RING_AREA: Box = {
  x: 330,
  y: 0,
  width: 180,
  height: 60,
};

/**
 Height of the unfolded folder header above the picker, in pixels (`ui/app_window.slint`, `UnfoldedFoldersHeader`
 height and the picker's `y`).
 */
const UNFOLDED_HEADER_HEIGHT_PX = 56;

/**
 Height of the first group heading row above the first folder name, in pixels (`ui/folders.slint`).
 */
const FIRST_FOLDER_HEADING_HEIGHT_PX = 38;

/**
 Height of one folder name row, in pixels (`ui/folders.slint`).
 */
const FOLDER_NAME_ROW_HEIGHT_PX = 48;

/**
 How far the focus ring reaches outside its element, in pixels: the 2 px near ring and the 1 px outer ring
 (`ui/focus.slint`).
 */
const FOCUS_RING_REACH_PX = 3;

/**
 Width of the area searched around the first folder name row, in pixels, wide enough for the name rows the checks show.
 */
const FOLDER_LIST_FIRST_ROW_RING_AREA_WIDTH_PX = 240;

/**
 Where the focus ring of the first folder name row is, in pixels of the wide window.

 Producers: `ui/folders.slint` places the picker under the unfolded header, starts the names 12 px right of the 48 px rail,
 gives the first heading row 38 px and every name row 48 px; `ui/focus.slint` gives the ring a 3 px reach around the row.
 The ring starts on the current folder, which is the first folder at launch, so this is the first name row.
 */
const FOLDER_LIST_FIRST_ROW_RING_AREA: Box = {
  x: 48,
  y: (UNFOLDED_HEADER_HEIGHT_PX + FIRST_FOLDER_HEADING_HEIGHT_PX) - FOCUS_RING_REACH_PX,
  width: FOLDER_LIST_FIRST_ROW_RING_AREA_WIDTH_PX,
  height: FOLDER_NAME_ROW_HEIGHT_PX + (2 * FOCUS_RING_REACH_PX),
};

/**
 The two areas in which the wide session's focus-ring check looks for the ring before and after Tab.
 */
export const WIDE_RING_AREAS: {
  readonly folderListFirstRow: Box;
  readonly openPill: Box;
} = {
  openPill: OPEN_PILL_RING_AREA,
  folderListFirstRow: FOLDER_LIST_FIRST_ROW_RING_AREA,
};

/**
 Pointer targets in the wide window, in pixels.
 */
export const WIDE_POINTS = {
  /**
   A folder row in the folder list.
   */
  folderRow: {
    x: 100,
    y: 118,
  },
  /**
   The Search button at the top right, where its badge also sits.
   */
  searchButton: {
    x: 911,
    y: 28,
  },
  /**
   A track row, for the context menu.
   */
  trackRow: {
    x: 700,
    y: 80,
  },
} as const;

/**
 The distance between a feedback message's bottom edge and whatever owns the bottom edge of the pane it floats over.
 Producer: `package/music-player/desktop-app/ui/theme.slint`, `Theme.feedback-owner-separation`, which D29 asks for
 (16 dp, a logical pixel on the desktop).
 */
const TOAST_GAP_ABOVE_THE_PANE_PX = 16;

/**
 The height of one message card, in logical pixels.
 Producer: `package/music-player/desktop-app/ui/overlays.slint`, the card's `height: max(48px, row.preferred-height)`, and a
 one-line message stays at that 48 px floor.
 */
const TOAST_CARD_HEIGHT_PX = 48;

/**
 The y of the click point on the body of a single-line toast in the wide window: the middle of the card, which ends the
 owner separation above the window's bottom edge (D29, D83).
 */
const TOAST_BODY_Y: number = (WIDE_WINDOW.height - TOAST_GAP_ABOVE_THE_PANE_PX)
  - (TOAST_CARD_HEIGHT_PX / 2);

/**
 One pointer point in window pixels: the coordinates a click command takes.
 */
export type WindowPoint = {
  readonly x: number;
  readonly y: number;
};

/**
 Pointer targets of the click-through checks, in pixels of the wide window (1000 by 800, the track pane from x 500).
 */
export const WIDE_CLICK_POINTS: {
  readonly toastBody: WindowPoint;
  readonly underSearch: readonly [
    WindowPoint,
    WindowPoint,
    WindowPoint,
  ];
} = {
  /**
   Points over the track rows of the right pane, which the Search page covers while it is open.
   */
  underSearch: [
    {
      x: 700,
      y: 300,
    },
    {
      x: 800,
      y: 230,
    },
    {
      x: 900,
      y: 150,
    },
  ],
  /**
   A point on the body of a single-line toast at the bottom of the right pane, left of its text: the card starts 12 px
   inside the pane, is 48 px tall, and ends the feedback overlay's owner separation (16 px) above the track pane's
   bottom edge, which is the window's (D29, D83). A track row sits under it.
   */
  toastBody: {
    x: 530,
    y: TOAST_BODY_Y,
  },
};

/**
 Vertical distance between the click point of one track row and the next, in pixels: a row is about 72 px tall with its
 supporting line, and the second row spans the 70 px to 140 px below the first row's top edge.
 */
export const TRACK_ROW_STEP_PX = 90;

/**
 The click point of the second track row, in pixels: one row below the first.
 */
const SECOND_ROW_POINT_Y: number = WIDE_POINTS.trackRow
  .y
  + TRACK_ROW_STEP_PX;

/**
 The vertical position of every click-through point that lands on a track row, in pixels.
 */
const CLICK_THROUGH_POINT_Y: readonly number[] = [
  SECOND_ROW_POINT_Y,
  ...WIDE_CLICK_POINTS.underSearch
    .map(function pointY(point,): number {
      return point.y;
    },),
  WIDE_CLICK_POINTS.toastBody
    .y,
];

/**
 How many track rows the click-through points reach, derived from the lowest of them: the first row's click point is
 `WIDE_POINTS.trackRow.y`, and each row below it sits `TRACK_ROW_STEP_PX` further down, so the lowest point needs the row
 it lands in and every row above it.
 */
export const CLICK_THROUGH_TRACK_ROWS: number = Math.ceil(
  (Math.max(...CLICK_THROUGH_POINT_Y,)
    - WIDE_POINTS.trackRow
      .y) / TRACK_ROW_STEP_PX,
) + 1;

/**
 Pointer targets of the click-through check in the narrow window (443 by 900), in pixels.
 */
export const NARROW_CLICK_POINTS = {
  /**
   Points that, on the player page, press the pause button, a mode segment and a track row, all hidden by Search.
   */
  underSearch: [
    {
      x: 221,
      y: 804,
    },
    {
      x: 66,
      y: 859,
    },
    {
      x: 200,
      y: 300,
    },
  ],
  /**
   The mode segment among them, which changes the playback mode on the player page.
   */
  modeSegment: {
    x: 66,
    y: 859,
  },
} as const;

/**
 The accents and color schemes the screenshot checks cover.
 */
export const VISUAL_VARIANTS = [
  {
    scheme: 'dark',
    accent: '3B82F6',
  },
  {
    scheme: 'dark',
    accent: '22C55E',
  },
  {
    scheme: 'light',
    accent: '3B82F6',
  },
  {
    scheme: 'light',
    accent: '22C55E',
  },
] as const;

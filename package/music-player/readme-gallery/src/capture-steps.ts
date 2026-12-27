/**
 What one step of a capture is, and the values a step names: one step of a session, the chords that reach the app's
 pages and lists, the searches that find a known track, and the times a frame is given to settle.

 The step sets themselves, which combine these values into the views one session shoots, are beside this file in
 `capture-step-views.ts`; the split keeps each file inside the package's line bound.

 @example
 ```ts
 import { SEARCH_CHORD, } from './capture-steps.ts';

 SEARCH_CHORD; // { mods: ['ctrl'], key: 'f' }
 ```

 @packageDocumentation
 */

import type {
  StateCondition,
  ViewName,
} from './capture-plan.ts';

/**
 One step of a capture. A step either waits for something or acts on the app.
 */
export type CaptureStep =
  | {
    readonly does: 'wait';
    /**
     Milliseconds to wait.
     */
    readonly ms: number;
  }
    | {
      readonly does: 'waitForState';
      readonly condition: StateCondition;
    }
    | {
      readonly does: 'waitForLog';
    /**
     Text the app's log must hold, from a producer named where the constant is defined.
     */
      readonly marker: string;
    }
    | {
      /**
       Waits for any one of several log lines, such as the two lines a dialog writes when it opens fast or slow.
       */
      readonly does: 'waitForAnyLog';
      /**
       Texts the app's log may hold; the wait ends when any arrives.
       */
      readonly markers: readonly string[];
    }
    | {
      readonly does: 'chord';
      readonly key: string;
      readonly mods: readonly string[];
    }
    | {
      readonly does: 'tap';
      readonly key: string;
    }
    | {
      readonly does: 'down';
      readonly key: string;
    }
    | {
      readonly does: 'up';
      readonly key: string;
    }
    | {
      readonly does: 'type';
      readonly text: string;
    }
    | {
      readonly does: 'click';
    /**
     Where the click lands, in the window's own logical pixels, which the compositor multiplies by the output scale.
     */
      readonly x: number;
      readonly y: number;
    }
    | {
      readonly does: 'shot';
      readonly view: ViewName;
    };

/**
 The key that selects the track list of the app (D106).
 */
export const TRACK_LIST_CHORD = {
  key: '2',
  mods: ['alt',],
} as const;

/**
 The key that opens Search (D106).
 */
export const SEARCH_CHORD = {
  key: 'f',
  mods: ['ctrl',],
} as const;

/**
 The key that reveals the playing track (D102: "Jump to the playing track Ctrl+G"), which selects the player page, closes
 the picker and puts the track list's ring on the row the deck plays.
 */
export const REVEAL_PLAYING_CHORD = {
  key: 'g',
  mods: ['ctrl',],
} as const;

/**
 The key that opens Settings (D106).
 */
export const SETTINGS_CHORD = {
  key: 's',
  mods: [
    'ctrl',
    'alt',
  ],
} as const;

/**
 The Search query of every Search view: three letters that several invented titles and folders hold, so the results
 list shows more than the row the ring is on.
 */
export const SEARCH_QUERY = 'lan';

/**
 The Search query the player views use to reach one known track on every window shape.

 It matches `03 Paper Lanterns` of `Aster Vale/Salt Garden`, whose album has six rows, so the player views show a full
 folder rather than whichever folder the app happened to open. The first capture of the gallery reached the folder `7`
 by pressing Enter on the first row, which showed one row and a one-character name: a real view, but not the one the
 player images are for.
 */
export const PLAY_TRACK_QUERY = 'paper';

/**
 Time between selecting a row and playing it. The app answers the first Enter with a selection and the second with
 playback, and the state line of the selection has to arrive before the second Enter is sent (D124).
 */
export const SELECT_SETTLE_MS = 700;

/**
 Time playback is left running before the seek shortcut, so the elapsed clock of the deck is not `0:00` and the
 player looks like a player.
 */
export const PLAY_SETTLE_MS = 4_000;

/**
 Time after a seek before the frame is shot, so the deck shows the new position.
 */
export const SEEK_SETTLE_MS = 800;

/**
 Time after the app logs a notice before the frame is shot, so the card is drawn before the screenshot is taken.
 */
export const NOTICE_SETTLE_MS = 400;

/**
 Time after scrolling the File details dialog before its second picture is shot, so the list has redrawn.
 */
export const DETAILS_SCROLL_SETTLE_MS = 600;

/**
 Time after typing a Search query before the frame is shot. The app's `ui_state` line does not follow typing
 (recorded on 2026-10-14, when the gallery was retaken by hand), so the wait stands in for a state to wait on.
 */
export const TYPE_SETTLE_MS = 2_500;

/**
 Time a modifier is held before the key hint badges are shot. The badges appear on a held modifier and the recorded
 gallery held Ctrl for 900 ms.
 */
export const HINTS_HOLD_MS = 900;

/**
 Time after the settings page opens before the frame is shot: the field list of the template editor is drawn from the
 example track, and that arrives with the page.
 */
export const SETTINGS_SETTLE_MS = 1_200;

/**
 The center of the round playback button in the 370 by 427 short window (D162): 56 px wide, 16 px from the right and
 bottom edges.
 */
export const SHORT_ROUND_BUTTON_X = 326;

/**
 The center of the round playback button down the 370 by 427 short window.
 */
export const SHORT_ROUND_BUTTON_Y = 383;

/**
 Time for the round button's deck to open before its picture is shot.
 */
export const DECK_OPEN_SETTLE_MS = 900;

/**
 The x of the narrow window's folder button, in logical pixels, measured on the 443 px wide header of the recorded
 gallery (a click at 60, 28).
 */
export const NARROW_FOLDER_BUTTON_X = 60;

/**
 The y of the folder button in the header, in logical pixels, for every shape.
 */
export const HEADER_CONTROL_Y = 28;

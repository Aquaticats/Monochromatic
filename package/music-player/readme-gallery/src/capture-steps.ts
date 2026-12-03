/**
 The steps one capture session runs: the keyboard and mouse actions that reach each view, and the waits that keep a
 frame from being shot before the app is there.

 @example
 ```ts
 import { twoPaneSteps, } from './capture-steps.ts';

 twoPaneSteps('two-pane',).length;
 ```

 @packageDocumentation
 */

import {
  SWEEP_FINISHED_MARKER,
  type StateCondition,
  type ViewName,
} from './capture-plan.ts';
import {
  SHAPES,
  type ShapeName,
} from './window-shapes.ts';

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
 Time playback is left running before the seek bar is clicked, so the elapsed clock of the deck is not `0:00` and the
 player looks like a player.
 */
export const PLAY_SETTLE_MS = 4_000;

/**
 Time after a seek click before the frame is shot, so the deck shows the new position.
 */
export const SEEK_SETTLE_MS = 800;

/**
 Time after typing a Search query before the frame is shot. The app's `ui_state` line does not follow typing (recorded
 on 2026-10-14 in `doc/handover/music-player-readme-and-gallery.md`), so the wait stands in for a state to wait on.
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
 Distance of the seek bar above the bottom of the window, in logical pixels. Measured on the 1000 by 800 two-pane
 window (a click at y 648) and on the 443 by 900 narrow window (y 748) of the 2026-10-14 gallery; the deck is anchored
 to the bottom, so the distance carries to every shape.
 */
export const SEEK_BAR_FROM_BOTTOM_PX = 152;

/**
 Where the seek click lands across the window, as a fraction of its width. A tenth of the bar finds a position about a
 minute into the track, which is what the recorded gallery did with a click at x 190 of a 1000 px window.
 */
export const SEEK_CLICK_FRACTION = 0.19;

/**
 The x of the narrow window's folder button, in logical pixels, measured on the 443 px wide header of the recorded
 gallery (a click at 60, 28).
 */
export const NARROW_FOLDER_BUTTON_X = 60;

/**
 The y of the folder button in the header, in logical pixels, for every shape.
 */
export const HEADER_CONTROL_Y = 28;

/**
 The seek bar's position for a window of one shape.

 @param shape - the window shape

 @returns the click that seeks, in the window's logical pixels

 @example
 ```ts
 seekClick('two-pane',); // { x: 192, y: 648 }
 ```
 */
export function seekClick(shape: ShapeName,): {
  readonly x: number;
  readonly y: number
} {
  return {
    x: Math.round(SHAPES[shape]
      .widthCss
      * SEEK_CLICK_FRACTION,),
    y: SHAPES[shape]
      .heightCss
      - SEEK_BAR_FROM_BOTTOM_PX,
  };
}

/**
 The steps that take the app from its first frame to a playing track, with the analysis finished so every row shows
 its length and peak.

 The wait on the log is the app's own finishing line, not a guess: without it the peak column and the deck's duration
 are still empty when the frame is shot.

 @returns the steps, in order

 @example
 ```ts
 playingSteps().at(0); // { does: 'waitForLog', marker: 'warming sweep finished' }
 ```
 */
export function playingSteps(): readonly CaptureStep[] {
  return [
    {
      does: 'waitForLog',
      marker: SWEEP_FINISHED_MARKER,
    },
    {
      does: 'waitForState',
      condition: 'player-shown',
    },
    {
      does: 'chord',
      ...SEARCH_CHORD,
    },
    {
      does: 'waitForState',
      condition: 'search-open',
    },
    {
      does: 'type',
      text: PLAY_TRACK_QUERY,
    },
    {
      does: 'wait',
      ms: TYPE_SETTLE_MS,
    },
    {
      does: 'tap',
      key: 'enter',
    },
    {
      does: 'wait',
      ms: SELECT_SETTLE_MS,
    },
    {
      does: 'tap',
      key: 'enter',
    },
    {
      does: 'waitForState',
      condition: 'playing',
    },
  ];
}

/**
 The steps that seek into the playing track and shoot the playing player.

 @param shape - the window shape, which decides where the seek bar is

 @returns the steps, in order

 @example
 ```ts
 seekSteps('narrow',);
 ```
 */
export function seekSteps(shape: ShapeName,): readonly CaptureStep[] {
  /**
   Where the seek bar is on this shape.
   */
  const seek = seekClick(shape,);
  return [
    {
      does: 'wait',
      ms: PLAY_SETTLE_MS,
    },
    {
      does: 'click',
      x: seek.x,
      y: seek.y,
    },
    {
      does: 'wait',
      ms: SEEK_SETTLE_MS,
    },
  ];
}

/**
 The steps of a Search view: open the page, type the query, wait for the results, shoot, and close the page.

 @returns the steps, in order

 @example
 ```ts
 searchSteps();
 ```
 */
export function searchSteps(): readonly CaptureStep[] {
  return [
    {
      does: 'chord',
      ...SEARCH_CHORD,
    },
    {
      does: 'waitForState',
      condition: 'search-open',
    },
    {
      does: 'type',
      text: SEARCH_QUERY,
    },
    {
      does: 'wait',
      ms: TYPE_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'search',
    },
    {
      does: 'tap',
      key: 'escape',
    },
  ];
}

/**
 The steps of the Settings view: open the page, wait for its field list, shoot, and close the page.

 @returns the steps, in order

 @example
 ```ts
 settingsSteps();
 ```
 */
export function settingsSteps(): readonly CaptureStep[] {
  return [
    {
      does: 'chord',
      ...SETTINGS_CHORD,
    },
    {
      does: 'waitForState',
      condition: 'settings-shown',
    },
    {
      does: 'wait',
      ms: SETTINGS_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'settings',
    },
    {
      does: 'tap',
      key: 'escape',
    },
  ];
}

/**
 Every view the standard two-pane window shows: the playing library, the track menu, the key hint badges, Search and
 Settings.

 The track menu acts on the row the track list has the ring on, and opening a track from Search leaves the list with no
 ring at all (`ring_track: -1`), so the menu key does nothing: the first full capture of the gallery timed out on
 `menu-open` for that reason (2026-12-03T09:35-05:00). Ctrl+G, the jump-to-the-playing-track key of D102, puts the ring
 back on the row the deck plays and closes the picker, so the menu that opens is the menu of the playing track.

 @param shape - the window shape, which decides where the seek bar is

 @returns the steps after the track plays, in order

 @example
 ```ts
 twoPaneSteps('two-pane',);
 ```
 */
export function twoPaneSteps(shape: ShapeName,): readonly CaptureStep[] {
  return [
    ...playingSteps(),
    ...seekSteps(shape,),
    {
      does: 'shot',
      view: 'library',
    },
    {
      does: 'chord',
      ...REVEAL_PLAYING_CHORD,
    },
    {
      does: 'chord',
      ...TRACK_LIST_CHORD,
    },
    {
      does: 'tap',
      key: 'menu',
    },
    {
      does: 'waitForState',
      condition: 'menu-open',
    },
    {
      does: 'shot',
      view: 'menu',
    },
    {
      does: 'tap',
      key: 'escape',
    },
    {
      does: 'down',
      key: 'ctrl',
    },
    {
      does: 'wait',
      ms: HINTS_HOLD_MS,
    },
    {
      does: 'shot',
      view: 'hints',
    },
    {
      does: 'up',
      key: 'ctrl',
    },
    ...searchSteps(),
    ...settingsSteps(),
  ];
}

/**
 The views a shape other than the two-pane window shows: its player and its Search page, which is what the owner asked
 for on every other shape.

 @param shape - the window shape

 @returns the steps, in order

 @example
 ```ts
 playerAndSearchSteps('ultrawide',);
 ```
 */
export function playerAndSearchSteps(shape: ShapeName,): readonly CaptureStep[] {
  return [
    ...playingSteps(),
    ...seekSteps(shape,),
    {
      does: 'shot',
      view: 'player',
    },
    ...searchSteps(),
  ];
}

/**
 The views the narrow window shows: its player, its folder picker, and its Search page.

 @returns the steps, in order

 @example
 ```ts
 narrowSteps();
 ```
 */
export function narrowSteps(): readonly CaptureStep[] {
  return [
    ...playerAndSearchSteps('narrow',),
    {
      does: 'click',
      x: NARROW_FOLDER_BUTTON_X,
      y: HEADER_CONTROL_Y,
    },
    {
      does: 'waitForState',
      condition: 'picker-open',
    },
    {
      does: 'shot',
      view: 'folders',
    },
  ];
}

/**
 The steps of an empty library: the wait for the analysis is not made, because an empty library has nothing to
 measure, and the first-run pane is the state to wait for.

 @returns the steps, in order

 @example
 ```ts
 emptyLibrarySteps();
 ```
 */
export function emptyLibrarySteps(): readonly CaptureStep[] {
  return [
    {
      does: 'waitForState',
      condition: 'empty-library',
    },
    {
      does: 'shot',
      view: 'empty',
    },
  ];
}

/**
 The steps of the template editor over the loose-only library: the Settings page, whose right pane is the editor for the
 selected template, shot under its own view name.

 The editor's Folder field is the state D137 changes ("None for this track" instead of "No value yet"); the view is
 shot on the library whose files are all loose, so the example track sits in no folder and the field has to say so.

 This view plays no track: the loose-only library holds no `03 Paper Lanterns`, so the steps that reach a playing track
 by Search would wait for playback that never starts. The first full capture of the gallery timed out there.

 @returns the steps, in order

 @example
 ```ts
 templateNoneSteps();
 ```
 */
export function templateNoneSteps(): readonly CaptureStep[] {
  return [
    {
      does: 'waitForLog',
      marker: SWEEP_FINISHED_MARKER,
    },
    {
      does: 'waitForState',
      condition: 'player-shown',
    },
    {
      does: 'chord',
      ...SETTINGS_CHORD,
    },
    {
      does: 'waitForState',
      condition: 'settings-shown',
    },
    {
      does: 'wait',
      ms: SETTINGS_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'template-none',
    },
  ];
}

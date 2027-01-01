/**
 The step sets each session of the capture table runs: the two-pane window's every view, the player and Search on another
 shape, the narrow window with its own editor page, the empty library, and the template editor over loose files.

 @example
 ```ts
 import { twoPaneSteps, } from './capture-step-sessions.ts';

 twoPaneSteps().length;
 ```

 @packageDocumentation
 */

import {
  SWEEP_FINISHED_MARKER,
} from './capture-plan.ts';
import {
  DECK_OPEN_SETTLE_MS,
  HEADER_CONTROL_Y,
  HINTS_HOLD_MS,
  NARROW_FOLDER_BUTTON_X,
  REVEAL_PLAYING_CHORD,
  SETTINGS_CHORD,
  SETTINGS_SETTLE_MS,
  SHORT_ROUND_BUTTON_X,
  SHORT_ROUND_BUTTON_Y,
  TRACK_LIST_CHORD,
  type CaptureStep,
} from './capture-steps.ts';
import {
  modeSteps,
  pausedSteps,
} from './capture-step-deck.ts';
import {
  trackMessageSteps,
} from './capture-step-notices.ts';
import {
  searchNoneSteps,
  searchSteps,
  settingsAndLicensesSteps,
} from './capture-step-pages.ts';
import {
  playFromSearchSteps,
  playingSteps,
  seekSteps,
} from './capture-step-playing.ts';

/**
 Every view the standard two-pane window shows: the playing library, the track menu, the key hint badges, Search,
 then the copy notice, File details, the other modes, Search with no results and the paused deck. The Settings-list
 views belong to the taller `two-pane-tall` window instead.

 The track menu acts on the row the track list has the ring on, and opening a track from Search leaves the list with no
 ring at all (`ring_track: -1`), so the menu key does nothing: the first full capture of the gallery timed out on
 `menu-open` for that reason (2026-12-03T09:35-05:00). Ctrl+G, the jump-to-the-playing-track key of D102, puts the ring
 back on the row the deck plays and closes the picker, so the menu that opens is the menu of the playing track.

 @returns the steps after the track plays, in order

 @example
 ```ts
 twoPaneSteps();
 ```
 */
export function twoPaneSteps(): readonly CaptureStep[] {
  return [
    ...playingSteps(),
    ...seekSteps(),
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
    ...trackMessageSteps(),
    ...modeSteps(),
    ...searchNoneSteps(),
    ...pausedSteps(),
    ...playFromSearchSteps('equally',),
    ...seekSteps(),
    {
      does: 'shot',
      view: 'wrapped',
    },
  ];
}


/**
 The Settings-list views of the taller two-pane window: the Settings list, the Text size page, the Memory page and the
 Licenses page, all shot at 916 px so the Permissions row the Settings picture names stays in view below the 116 px
 taller list of D194.

 @returns the steps, in order

 @example
 ```ts
 settingsViewsSteps();
 ```
 */
export function settingsViewsSteps(): readonly CaptureStep[] {
  return [
    ...playingSteps(),
    ...settingsAndLicensesSteps(),
  ];
}

/**
 The views a shape other than the two-pane window shows: its player and its Search page, which is what the owner asked
 for on every other shape.

 @returns the steps, in order

 @example
 ```ts
 playerAndSearchSteps();
 ```
 */
export function playerAndSearchSteps(): readonly CaptureStep[] {
  return [
    ...playingSteps(),
    ...seekSteps(),
    {
      does: 'shot',
      view: 'player',
    },
    ...searchSteps(),
  ];
}


/**
 The short window's views (D162): the round playback button while a song plays, and the deck opened over the list by a
 press on the button.

 @returns the steps, in order

 @example
 ```ts
 shortSteps();
 ```
 */
export function shortSteps(): readonly CaptureStep[] {
  return [
    ...playingSteps(),
    ...seekSteps(),
    {
      does: 'shot',
      view: 'round-button',
    },
    {
      does: 'click',
      x: SHORT_ROUND_BUTTON_X,
      y: SHORT_ROUND_BUTTON_Y,
    },
    {
      does: 'wait',
      ms: DECK_OPEN_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'deck-open',
    },
    {
      does: 'tap',
      key: 'escape',
    },
  ];
}

/**
 The views the narrow window shows: its player, its folder picker, its Search page, and its own template editor page.

 A window narrower than the two-pane test opens a Settings row as a page of its own (route 3), which the two-pane window
 shows in its right pane instead, so the editor page is a state only this shape has.

 @returns the steps, in order

 @example
 ```ts
 narrowSteps();
 ```
 */
export function narrowSteps(): readonly CaptureStep[] {
  return [
    ...playerAndSearchSteps(),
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
    {
      does: 'tap',
      key: 'escape',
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
      does: 'tap',
      key: 'enter',
    },
    {
      does: 'waitForState',
      condition: 'editor-shown',
    },
    {
      does: 'wait',
      ms: SETTINGS_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'editor',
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

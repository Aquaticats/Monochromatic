/**
 The steps one Android capture session runs: the taps, keys and waits that reach each view, expressed as the app's own
 accessibility labels rather than as screen coordinates.

 A coordinate found on the Fold's cover display means nothing on a 360 dp phone, so every tap names the control it
 presses: the dump of the running app's accessibility tree gives the node's bounds, and the tap lands in the middle of
 them. The same labels wait for a view: a session is at its Search page when the page's own "Clear search" control is
 in the tree, not when a fixed sleep has passed.

 The label strings here are the app's own, copied from `uiautomator dump` of the running app on 2026-12-03, and each
 one is named where it is defined.

 @example
 ```ts
 import { coverSteps, } from './steps.ts';

 coverSteps().length;
 ```

 @packageDocumentation
 */


/**
 The views the Android gallery shows, in the order the list introduces them.

 The Android app draws the deck on every page, so it has no separate player page: the `player` view is the playing
 library on a setup other than the main device, and the `library` view is the same screen on the main device.

 The track menu is opened the way a person opens it on a phone: a long press on the row. The key bindings' own route
 (`KeyOpenRowMenu` on `ContextMenu` or Alt+Enter, `core/KeyBindings.kt`) reached nothing when a run sent it with
 `adb shell input`, while the row's long press is a gesture the platform delivers.
 */
export const ANDROID_VIEWS = [
  'library',
  'menu',
  'folders',
  'search',
  'settings',
  'template-none',
  'empty',
  'player',
] as const;

/**
 One view the Android gallery shows.
 */
export type AndroidViewName = typeof ANDROID_VIEWS[number];

/**
 Which part of the accessibility tree a step names.
 */
export type LabelKind = 'description' | 'text';

/**
 How a label is compared with the node's own string.
 */
export type LabelMatchKind = 'contains' | 'exact' | 'prefix';

/**
 One named control of the app, as the accessibility tree spells it.
 */
export type LabelMatch = {
  readonly kind: LabelKind;
  readonly match: LabelMatchKind;
  readonly value: string;
};

/**
 Names a node by its visible text, exactly.

 @param value - the text the node shows

 @returns the match

 @example
 ```ts
 text('Aster Vale',);
 ```
 */
export function text(value: string,): LabelMatch {
  return {
    kind: 'text',
    match: 'exact',
    value,
  };
}

/**
 Names a node whose visible text holds a string, which is how a duration or a peak is waited for without knowing it.

 @param value - text the node must hold

 @returns the match

 @example
 ```ts
 textContaining('dBTP',);
 ```
 */
export function textContaining(value: string,): LabelMatch {
  return {
    kind: 'text',
    match: 'contains',
    value,
  };
}

/**
 Names a node by its accessibility description, exactly.

 @param value - the description the node carries

 @returns the match

 @example
 ```ts
 description('Settings',);
 ```
 */
export function description(value: string,): LabelMatch {
  return {
    kind: 'description',
    match: 'exact',
    value,
  };
}

/**
 Names a node whose accessibility description starts with a string, which is how the folder button is found whatever
 folder it currently names.

 @param value - the beginning of the description

 @returns the match

 @example
 ```ts
 descriptionPrefix('Folder: ',);
 ```
 */
export function descriptionPrefix(value: string,): LabelMatch {
  return {
    kind: 'description',
    match: 'prefix',
    value,
  };
}

/**
 One step of an Android session: a wait, an action on the app, or a shot.
 */
export type AndroidStep =
  | {
    readonly does: 'wait';
    /**
     Milliseconds to wait, for a state the app does not report in its accessibility tree.
     */
    readonly ms: number;
  }
    | {
      readonly does: 'key';
    /**
     Key name, as Android's `input keyevent` spells it.
     */
      readonly key: string;
    }
    | {
      readonly does: 'chord';
      readonly key: string;
      readonly mods: readonly string[];
    }
    | {
      /**
       Types a query into the Search field, clearing what it held first, and proves the field reads exactly the query.
       */
      readonly does: 'typeIntoSearch';
      readonly text: string;
    }
    | {
      /**
       Closes the on-screen keyboard and proves the platform hid it, so no system surface sits in the frame.
       */
      readonly does: 'closeKeyboard';
    }
    | {
      /**
       Presses and holds one control, which is how a person opens a row's menu.
       */
      readonly does: 'longPress';
      readonly label: LabelMatch;
    }
    | {
      readonly does: 'tap';
      readonly label: LabelMatch;
    }
    | {
      readonly does: 'tapFraction';
      readonly label: LabelMatch;
    /**
     Where along the control the tap lands, as a fraction of its width from the left edge.
     */
      readonly fraction: number;
    }
    | {
      /**
       A press that starts playback when the deck shows its Play control, so a session whose track stopped keeps going.
       */
      readonly does: 'ensurePlaying';
    }
    | {
      /**
       A press that refuses the system's music-permission dialog when the app asks again at launch.
       */
      readonly does: 'refusePermissionDialog';
    }
    | {
      readonly does: 'waitFor';
      readonly label: LabelMatch;
      readonly timeoutMs: number;
    }
    | {
      readonly does: 'shot';
      readonly view: AndroidViewName;
    };

/**
 Milliseconds a wait on one accessibility label is given. The app's own sweep over the pushed library is the longest
 thing a session waits for, and it runs on the service's own thread.
 */
export const LABEL_WAIT_MS = 180_000;

/**
 Time playback is left running before the seek tap, so the deck's clock is not `0:00`.
 */
export const PLAY_SETTLE_MS = 4_000;

/**
 Time after a seek tap before the frame is shot, so the deck shows the new position.
 */
export const SEEK_SETTLE_MS = 800;

/**
 Time after typing a query before the frame is shot. The app's accessibility tree does follow typing, but the search
 runs on its own thread, so the results are waited for and this only settles the highlight.
 */
export const TYPE_SETTLE_MS = 2_500;

/**
 Time after a panel opens or closes before the next step, so the frame behind it has been redrawn.
 */
export const PANEL_SETTLE_MS = 800;

/**
 Where along the seek bar the player views tap, so the deck's position is not the beginning of the track. A fifth of
 the bar is about a minute into the invented tracks, as the desktop gallery's own click is.
 */
export const SEEK_FRACTION = 0.19;

/**
 The folder whose tracks the gallery plays, chosen because it holds nine tracks across two albums and its third track
 is the one the desktop gallery plays.
 */
export const PLAY_FOLDER = 'Aster Vale';

/**
 The track every playing view plays: the third of `Aster Vale/Salt Garden`, whose row carries a length and a true
 peak, as the desktop gallery's playing track does.
 */
export const PLAY_TRACK = '03 Paper Lanterns';

/**
 The Search query of every Search view: three letters several invented titles and folders hold, so the results list
 shows more than one row. It is the desktop gallery's own query.
 */
export const SEARCH_QUERY = 'lan';

/**
 The Search query that reaches the playing track, which the desktop gallery uses for the same reason: it matches
 `03 Paper Lanterns` and nothing else, so the first result is the track the gallery plays.
 */
export const PLAY_TRACK_QUERY = 'paper';

/**
 The first action of the row menu, which every track offers and which the track list shows nowhere else: a session waits
 on it to know the menu opened, rather than on a sleep.
 */
export const MENU_FIRST_ACTION = 'Start shuffle from here';

/**
 A folder the track list of the playing folder cannot show, which the folder picker does show. A session waits on it
 to know the picker is open, not on a sleep.
 */
export const PICKER_ONLY_FOLDER = 'Brindle Moss';

/**
 The steps that start the playing track, by finding it in Search.

 The keyboard is closed twice: once after the query, so the results are visible on the two-pane layouts where the Search
 field keeps the focus, and once after the result opens the track, because a layout that keeps the field alive would
 otherwise shoot the system's keyboard over the deck.

 Search is the one way to a known track that every setup offers: the cover layout keeps its folders behind a picker that
 opens on the folder the app last had, so the gallery's folder is only where the app already was, while the Search
 field is in the top row of every layout and the result opens the track's own folder and plays it.

 @returns the steps, in order

 @example
 ```ts
 playSteps();
 ```
 */
export function playSteps(): readonly AndroidStep[] {
  return [
    {
      does: 'tap',
      label: description('Search music',),
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
    {
      does: 'typeIntoSearch',
      text: PLAY_TRACK_QUERY,
    },
    {
      does: 'wait',
      ms: TYPE_SETTLE_MS,
    },
    {
      does: 'closeKeyboard',
    },
    {
      does: 'waitFor',
      label: text(PLAY_TRACK,),
      timeoutMs: LABEL_WAIT_MS,
    },
    {
      does: 'tap',
      label: text(PLAY_TRACK,),
    },
    {
      does: 'ensurePlaying',
    },
    {
      does: 'closeKeyboard',
    },
  ];
}

/**
 The steps that seek into the playing track, so the deck shows a position rather than the start of the track.

 @returns the steps, in order

 @example
 ```ts
 seekSteps();
 ```
 */
export function seekSteps(): readonly AndroidStep[] {
  return [
    {
      does: 'wait',
      ms: PLAY_SETTLE_MS,
    },
    {
      does: 'tapFraction',
      label: description('Track position',),
      fraction: SEEK_FRACTION,
    },
    {
      does: 'wait',
      ms: SEEK_SETTLE_MS,
    },
  ];
}

/**
 The steps of a Search view: open the page, type the query, close the keyboard, shoot the results, and close the page.

 The keyboard is closed before the shot because it is a system surface that covers half the page and can carry a
 vendor's name, and because the recorded Android method closed it too.

 @returns the steps, in order

 @example
 ```ts
 searchSteps();
 ```
 */
export function searchSteps(): readonly AndroidStep[] {
  return [
    {
      does: 'tap',
      label: description('Search music',),
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
    {
      does: 'typeIntoSearch',
      text: SEARCH_QUERY,
    },
    {
      does: 'wait',
      ms: TYPE_SETTLE_MS,
    },
    {
      does: 'closeKeyboard',
    },
    {
      does: 'waitFor',
      label: description('Clear search',),
      timeoutMs: LABEL_WAIT_MS,
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'search',
    },
    {
      does: 'key',
      key: 'KEYCODE_BACK',
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
  ];
}

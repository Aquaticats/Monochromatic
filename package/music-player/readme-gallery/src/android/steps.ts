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
  'wrapped',
  'menu',
  'folders',
  'search',
  'search-none',
  'settings',
  'permissions',
  'licenses',
  'template-none',
  'player',
  'deck-opened',
  'paused',
  'details',
  'details-scrolled',
  'trash',
  'mode-shuffle-folder',
  'notification',
  'lock-screen',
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
  /**
   Limit title matching to results under the search field when the deck is also on screen.
   */
  readonly inSearchResults?: boolean;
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
 Names a node whose accessibility description holds a string, which is how the round button of a short window is found
 whatever track it names.

 @param value - text the description must hold

 @returns the match

 @example
 ```ts
 descriptionContaining('Opens the playback controls',);
 ```
 */
export function descriptionContaining(value: string,): LabelMatch {
  return {
    kind: 'description',
    match: 'contains',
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
       Taps a control when the current screen shows it, and does nothing when it does not, which is how one step set
       works on a tall window with the deck docked and on a short window where the deck is a round button.
       */
      readonly does: 'tapIfPresent';
      readonly label: LabelMatch;
    }
    | {
      /**
       Swipes upwards across the page, which scrolls a list taller than the window, such as the Settings list on the
       inner display after the Permissions row arrived.
       */
      readonly does: 'swipeUp';
      readonly fromYFraction: number;
      readonly toYFraction: number;
    }
    | {
      /**
       Drags the track list to its top with downward swipes, so light and dark pictures of one view show the same
       rows and no row is cut under the top bar.
       */
      readonly does: 'scrollListToTop';
      readonly swipes: number;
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
      /**
       Waits for any one of several lines in the app's log, such as the two lines a dialog writes when it opens fast or
       slow.
       */
      readonly does: 'waitForAnyLog';
      readonly markers: readonly string[];
      readonly timeoutMs: number;
    }
    | {
      readonly does: 'waitFor';
      readonly label: LabelMatch;
      readonly timeoutMs: number;
    }
    | {
      readonly does: 'shot';
      readonly view: AndroidViewName;
    }
    | {
      /**
       Opens one platform surface, crops the display to the media card the platform draws for the app's session, shoots
       it, and puts the platform back the way it was.
       */
      readonly does: 'shootCard';
      readonly surface: CardSurface;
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
 Time the guest is given to finish turning its display off before it is woken again, so the lock screen is the surface
 that answers the wake rather than the app that was on screen.
 */
export const SLEEP_SETTLE_MS = 1_500;

/**
 Time the platform is given to draw its media card after a surface opens: the shade animates in, and the lock screen is
 composed after the wake.
 */
export const CARD_SETTLE_MS = 2_500;

/**
 Time a feedback card is given to expire on its own before the next step.

 Every kind of message stays four seconds (`core/FeedbackQueue.kt`, the three `FEEDBACK_*_DURATION_MS` rows), and the
 capture shoots within the first two; waiting the message out rather than tapping its dismiss control keeps the next
 notice from stacking on a card the shot already holds.
 */
export const FEEDBACK_EXPIRY_MS = 5_000;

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
 The action of the row menu that shows a track's file details. Producer:
 `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackMenuAction.kt`, the label of `DETAILS`, which
 `TrackMenuPopup.kt` draws.
 */
export const MENU_DETAILS_ACTION = 'File details';

/**
 The action of the row menu that moves a track's file to the trash.
 */
export const MENU_TRASH_ACTION = 'Move to trash';

/**
 The beginning every feedback card's dismiss description carries: "Dismiss message" for an error, "Dismiss notice" for a
 notice, and "Dismiss Undo message" for Undo. A capture waits on this prefix, so a card whose kind differs from the one
 the step expected is still shot and read in the image rather than failing the wait.

 Producer: `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FeedbackOverlay.kt`,
 `feedbackDismissDescription`.
 */
export const DISMISS_PREFIX = 'Dismiss ';

/**
 The spoken label of the feedback card's dismiss control on a plain notice. Producer:
 `android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FeedbackOverlay.kt`, `feedbackDismissDescription`.
 */
export const DISMISS_NOTICE = 'Dismiss notice';

/**
 The spoken label of the feedback card's dismiss control on an Undo message, from the same producer.
 */
export const DISMISS_UNDO = 'Dismiss Undo message';

/**
 The spoken label of the deck's centre control while a track plays. Producer: `TransportDeck.kt`,
 `contentDescription = if (playing) "Pause" else "Play"`.
 */
export const DECK_PAUSE = 'Pause';

/**
 The spoken label of the deck's centre control while the deck is paused, from the same producer.
 */
export const DECK_PLAY = 'Play';

/**
 The spoken label of the mode control's In order segment, which every image but the Shuffle one shows selected.
 Producer: `TransportDeck.kt`, `modeAccessibleLabelFor`, where `IN_ORDER` reads "Play in order".
 */
export const MODE_IN_ORDER = 'Play in order';

/**
 The spoken label of the mode control's Shuffle segment, which carries the folder's name. Producer:
 `TransportDeck.kt`, `modeAccessibleLabelFor`, where `SHUFFLE_PAGE` reads "Shuffle " and the folder label.
 */
export const MODE_SHUFFLE_FOLDER_PREFIX = 'Shuffle ';

/**
 The Search query that matches nothing in the pushed library, for the page's own no-results state.
 */
export const SEARCH_NONE_QUERY = 'qqq';

/**
 The phrase the platform puts in the accessibility description of the media card it draws from the app's media session.

 Measured on 2026-12-03T21:34-05:00 from a dump of the running emulator's notification shade: the card is one
 `android.view.View` whose description reads `03 Paper Lanterns is playing from Music Player`. The capture finds the
 card by this phrase, so it crops to the rectangle the platform gives the app's own card rather than to a guess. The
 capture of that evening found the card by it on both surfaces (the `notification` and `lock-screen` entries of
 `doc/captures.md`).
 */
export const MEDIA_CARD_DESCRIPTION_MARKER = ' is playing from ';

/**
 The two platform surfaces the media card is captured from: the notification shade the app's playback notification
 fills, and the lock screen the same media session is drawn on.
 */
export const CARD_SURFACES = [
  'notification',
  'lock-screen',
] as const;

/**
 One surface the media card is shot from.
 */
export type CardSurface = typeof CARD_SURFACES[number];

/**
 The track the second colour scheme's trash session moves, and the query that reaches it.

 The two schemes take two different files out of the one library the guest is pushed once per device, so the second
 session still finds its track.
 */
export const TRASH_TRACK_SECOND = '03 Last Crossing';

/**
 The Search query that reaches the second colour scheme's trash track: one word, because `adb shell input text` splits
 the words it is given and only the first would reach the field.
 */
export const TRASH_TRACK_QUERY_SECOND = 'crossing';

/**
 The positive button of the platform's own trash confirmation, which the capture taps after the row menu's Move to
 trash.

 Measured on 2026-12-03T21:15:45-05:00 from the dump of the running emulator: the sheet reads "Allow Music Player to move
 this audio file to trash?" with the buttons "Deny" and "Allow". A run that cannot find this label fails at the tap and
 prints the labels on screen, rather than shooting a frame with the sheet over the app. The capture of that evening
 tapped it in both trash sessions (the `trash` entries of `doc/captures.md`).
 */
export const TRASH_CONFIRM = 'Allow';

/**
 The headline the Search page shows when a completed query matched nothing. Producer:
 `core/SearchPageModel.kt`, `SEARCH_NO_MATCH_PREFIX` ("No results for “").
 */
export const SEARCH_NO_MATCH_TEXT = 'No results for';

/**
 The spoken label of the Licenses page's Back control, which tells the capture the page is up. Producer:
 `LicensesPage.kt`, `LICENSES_BACK_DESCRIPTION`.
 */
export const LICENSES_BACK = 'Back to Settings';

/**
 The spoken label of the Settings page's Back control. Producer: `SettingsPage.kt`, the `settingsHeader` call whose
 `backDescription` is this string.
 */
export const SETTINGS_BACK = 'Back to player';

/**
 A folder the track list of the playing folder cannot show, which the folder picker does show. A session waits on it
 to know the picker is open, not on a sleep.
 */
export const PICKER_ONLY_FOLDER = 'Brindle Moss';

/**
 The steps that start the playing track, by finding it in Search.

 The query and the row it waits for can be given, which the trash sessions use so the two colour schemes take two
 different files out of the pushed library.

 The keyboard is closed twice: once after the query, so the results are visible on the two-pane layouts where the Search
 field keeps the focus, and once after the result opens the track, because a layout that keeps the field alive would
 otherwise shoot the system's keyboard over the deck.

 The mode control is set to In order after the track starts: the app saves the playback mode with its settings, so a
 session would otherwise inherit whichever mode the guest's last run left, and every image but the mode one shows In
 order.

 Search is the one way to a known track that every setup offers: the cover layout keeps its folders behind a picker that
 opens on the folder the app last had, so the gallery's folder is only where the app already was, while the Search
 field is in the top row of every layout and the result opens the track's own folder and plays it.

 @returns the steps, in order

 @example
 ```ts
 playSteps();
 ```
 */
export function playSteps(
  {
    query = PLAY_TRACK_QUERY,
    track = PLAY_TRACK,
  }: {
    readonly query?: string;
    readonly track?: string;
  } = {},
): readonly AndroidStep[] {
  /**
   The deck can expose the exact same title as the result on a two-pane display.
   */
  const result = {
    ...text(track,),
    inSearchResults: true,
  };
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
      text: query,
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
      label: result,
      timeoutMs: LABEL_WAIT_MS,
    },
    {
      does: 'tap',
      label: result,
    },
    {
      does: 'waitFor',
      label: description('Settings',),
      timeoutMs: LABEL_WAIT_MS,
    },
    {
      does: 'tapIfPresent',
      label: descriptionContaining('Opens the playback controls',),
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
    {
      does: 'ensurePlaying',
    },
    {
      does: 'tap',
      label: description(MODE_IN_ORDER,),
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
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

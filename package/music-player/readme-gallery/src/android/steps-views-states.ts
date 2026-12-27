/**
 The steps of the states the main device shows beyond its pages: the File details dialog, the paused deck,
 the mode control's Shuffle segment, and Search with no results.

 They sit beside the page steps in `steps-views.ts`, which composes them into the main device's session.

 @example
 ```ts
 import { pausedSteps, } from './steps-views-states.ts';

 pausedSteps().length;
 ```

 @packageDocumentation
 */

import {
  FILE_DETAILS_MARKER,
  FILE_DETAILS_READING_MARKER,
} from '../capture-plan.ts';
import {
  DECK_PAUSE,
  DECK_PLAY,
  description,
  descriptionPrefix,
  LABEL_WAIT_MS,
  MENU_DETAILS_ACTION,
  MENU_FIRST_ACTION,
  MODE_IN_ORDER,
  MODE_SHUFFLE_FOLDER_PREFIX,
  PANEL_SETTLE_MS,
  PLAY_TRACK,
  SEARCH_NO_MATCH_TEXT,
  SEARCH_NONE_QUERY,
  text,
  textContaining,
  TYPE_SETTLE_MS,
  type AndroidStep,
} from './steps.ts';

/**
 The text of the button in `FileDetailsDialog.kt` that dismisses the dialog on the selected track.
 */
const CLOSE_DETAILS = 'Close';

/**
 Hold the playing row and select File details by its text, which can include a true peak after the action name.
 Wait for the dialog's Close button and for the log line that says it opened with its facts or is reading a slow
 drive, capture the facts, scroll the list down, capture its later groups, then tap Close to return to the library.

 Copy filename has no step set here because Android shows no message when a clipboard write succeeds: the row's only
 message is its failure, which the inventory records as an error state the gallery does not show.

 @returns the steps, in order

 @example
 ```ts
 detailsSteps();
 ```
 */
export function detailsSteps(): readonly AndroidStep[] {
  return [
    {
      does: 'scrollListToTop',
      swipes: 4,
    },
    {
      does: 'longPress',
      label: text(PLAY_TRACK,),
    },
    {
      does: 'waitFor',
      label: text(MENU_FIRST_ACTION,),
      timeoutMs: LABEL_WAIT_MS,
    },
    {
      does: 'tap',
      label: textContaining(MENU_DETAILS_ACTION,),
    },
    {
      does: 'waitFor',
      label: text(CLOSE_DETAILS,),
      timeoutMs: LABEL_WAIT_MS,
    },
    {
      does: 'waitForAnyLog',
      markers: [
        FILE_DETAILS_MARKER,
        FILE_DETAILS_READING_MARKER,
      ],
      timeoutMs: LABEL_WAIT_MS,
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'details',
    },
    {
      does: 'swipeUp',
      fromYFraction: 0.75,
      toYFraction: 0.35,
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'details-scrolled',
    },
    {
      does: 'tap',
      label: text(CLOSE_DETAILS,),
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
  ];
}

/**
 The steps of the paused deck: stop the playing track with the deck's own control, wait for the control that says
 Play, shoot the paused deck, and start it again so the later views show a playing library.

 @returns the steps, in order

 @example
 ```ts
 pausedSteps();
 ```
 */
export function pausedSteps(): readonly AndroidStep[] {
  return [
    {
      does: 'tap',
      label: description(DECK_PAUSE,),
    },
    {
      does: 'waitFor',
      label: description(DECK_PLAY,),
      timeoutMs: LABEL_WAIT_MS,
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'paused',
    },
    {
      does: 'tap',
      label: description(DECK_PLAY,),
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
  ];
}

/**
 The steps of the mode control's Shuffle segment: tap the segment that carries the folder's name, wait for the deck to
 redraw, shoot it, and put the control back on In order.

 The mode is saved with the app's settings, so a session that left Shuffle selected would hand it to every session after
 it; the last step returns the control to the mode every other image shows.

 @returns the steps, in order

 @example
 ```ts
 shuffleFolderModeSteps();
 ```
 */
export function shuffleFolderModeSteps(): readonly AndroidStep[] {
  return [
    {
      does: 'tap',
      label: descriptionPrefix(MODE_SHUFFLE_FOLDER_PREFIX,),
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
    {
      does: 'scrollListToTop',
      swipes: 4,
    },
    {
      does: 'shot',
      view: 'mode-shuffle-folder',
    },
    {
      does: 'tap',
      label: description(MODE_IN_ORDER,),
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
  ];
}

/**
 The steps of the Search page with no results: open Search, type a query the library cannot match, close the keyboard,
 wait for the page's no-match headline, shoot it, and go back.

 @returns the steps, in order

 @example
 ```ts
 searchNoneSteps();
 ```
 */
export function searchNoneSteps(): readonly AndroidStep[] {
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
      text: SEARCH_NONE_QUERY,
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
      label: textContaining(SEARCH_NO_MATCH_TEXT,),
      timeoutMs: LABEL_WAIT_MS,
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'search-none',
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

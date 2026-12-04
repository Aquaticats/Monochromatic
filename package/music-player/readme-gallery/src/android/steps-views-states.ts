/**
 The steps of the states the main device shows beyond its pages: the notices a row menu action shows, the paused deck,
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
  DECK_PAUSE,
  DECK_PLAY,
  description,
  descriptionPrefix,
  DISMISS_PREFIX,
  FEEDBACK_EXPIRY_MS,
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
 The steps of the File details notice: hold the playing row, wait for the menu, run its File details row, wait for the
 card, shoot it, and let the card expire.

 The action is matched on the part of its label it starts with, because the File details row carries the track's true
 peak after its name (`"File details · -3.5 dBTP"`). The card is waited on by the dismiss description its kind carries,
 and it is then left to expire: a tap on the dismiss control after the shot raced the four seconds a card stays.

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
      label: descriptionPrefix(DISMISS_PREFIX,),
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
      does: 'wait',
      ms: FEEDBACK_EXPIRY_MS,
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
      does: 'shot',
      view: 'mode-shuffle-folder',
    },
    {
      does: 'tap',
      label: description('Play in order',),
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

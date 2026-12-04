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
  MENU_FIRST_ACTION,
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
 The steps of one notice a row menu action shows: hold the playing row, wait for the menu, tap the action, wait for the
 card's own dismiss control, shoot it, and dismiss it.

 The action is matched on the part of its label it starts with, because the File details row carries the track's true
 peak after its name (`"File details · -3.5 dBTP"`). The card is waited on by the dismiss description its kind carries,
 which names the kind rather than the message's wording, and it is then left to expire: a tap on the dismiss control
 after the shot raced the four seconds a card stays and found nothing.

 @param action - the menu row to run

 @param view - the view to shoot

 @returns the steps, in order

 @example
 ```ts
 menuNoticeSteps({ action: MENU_DETAILS_ACTION, view: 'details', },);
 ```
 */
export function menuNoticeSteps(
  {
    action,
    view,
  }: {
    readonly action: string;
    readonly view: 'copy' | 'details';
  },
): readonly AndroidStep[] {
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
      label: textContaining(action,),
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
      view,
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
 redraw, and shoot it.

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

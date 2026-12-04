/**
 The views a session shoots beyond the playing library: the Settings page, the template editor, the first-run pane,
 and the two step sets the session table composes from them and from `./steps.ts`.

 Splitting the step builders from the step types keeps each file under the package's own line bound, and the two files
 name each other only through the type.

 @example
 ```ts
 import { mainDeviceSteps, } from './steps-views.ts';

 mainDeviceSteps('fold-cover',).length;
 ```

 @packageDocumentation
 */

import {
  description,
  descriptionPrefix,
  LABEL_WAIT_MS,
  MENU_FIRST_ACTION,
  PANEL_SETTLE_MS,
  PLAY_TRACK,
  playSteps,
  PICKER_ONLY_FOLDER,
  searchSteps,
  seekSteps,
  text,
  textContaining,
  type AndroidStep,
} from './steps.ts';

/**
 The steps of the Settings page: open it from the header, wait for its first row, shoot it, and close it.

 @returns the steps, in order

 @example
 ```ts
 settingsSteps();
 ```
 */
export function settingsSteps(): readonly AndroidStep[] {
  return [
    {
      does: 'tap',
      label: description('Settings',),
    },
    {
      does: 'waitFor',
      label: text('Auto-play on select',),
      timeoutMs: LABEL_WAIT_MS,
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'settings',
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

/**
 The steps of the template editor over a library whose files sit in no folder: open Settings, open the `Track rows`
 template, wait for its fields, and shoot it.

 @returns the steps, in order

 @example
 ```ts
 templateNoneSteps();
 ```
 */
export function templateNoneSteps(): readonly AndroidStep[] {
  return [
    {
      does: 'tap',
      label: description('Settings',),
    },
    {
      does: 'waitFor',
      label: text('Track rows',),
      timeoutMs: LABEL_WAIT_MS,
    },
    {
      does: 'tap',
      label: text('Track rows',),
    },
    {
      does: 'waitFor',
      label: text('Fields',),
      timeoutMs: LABEL_WAIT_MS,
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'template-none',
    },
  ];
}

/**
 The steps of the first-run pane, which the app shows when it cannot read the device's music: wait for the pane's own
 action, then shoot it.

 @returns the steps, in order

 @example
 ```ts
 emptySteps();
 ```
 */
export function emptySteps(): readonly AndroidStep[] {
  return [
    {
      does: 'waitFor',
      label: text('Allow access',),
      timeoutMs: LABEL_WAIT_MS,
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'empty',
    },
  ];
}

/**
 Every view the main device shows: the playing library, its row menu, its folder picker, Search, and Settings.

 Nothing else taps the playing row: a second tap on a row that is already playing stops it, and the shot after it would
 show the deck's Play control. The menu is opened by holding the row, so no focus ring is needed first, and the state is
 read again after the seek in case the position bar's tap stops the deck.

 @returns the steps, in order

 @example
 ```ts
 mainDeviceSteps();
 ```
 */
export function mainDeviceSteps(): readonly AndroidStep[] {
  return [
    ...playSteps(),
    ...seekSteps(),
    {
      does: 'ensurePlaying',
    },
    {
      does: 'shot',
      view: 'library',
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
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'menu',
    },
    {
      does: 'key',
      key: 'KEYCODE_BACK',
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
    {
      does: 'tap',
      label: descriptionPrefix('Folder: ',),
    },
    {
      does: 'waitFor',
      label: text(PICKER_ONLY_FOLDER,),
      timeoutMs: LABEL_WAIT_MS,
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'folders',
    },
    {
      does: 'key',
      key: 'KEYCODE_BACK',
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
    ...searchSteps(),
    ...settingsSteps(),
  ];
}

/**
 The views every other setup shows: its player and its Search page, which is what the owner asked for on every shape
 other than the main one.

 @returns the steps, in order

 @example
 ```ts
 playerAndSearchSteps();
 ```
 */
export function playerAndSearchSteps(): readonly AndroidStep[] {
  return [
    ...playSteps(),
    ...seekSteps(),
    {
      does: 'ensurePlaying',
    },
    {
      does: 'shot',
      view: 'player',
    },
    ...searchSteps(),
  ];
}

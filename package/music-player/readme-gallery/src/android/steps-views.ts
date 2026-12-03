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
  type AndroidSetupName,
  usesCoverLayout,
} from './setups.ts';
import {
  description,
  descriptionPrefix,
  LABEL_WAIT_MS,
  PANEL_SETTLE_MS,
  playSteps,
  PICKER_ONLY_FOLDER,
  searchSteps,
  seekSteps,
  TRACK_LIST_CHORD,
  text,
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
 Every view the main device shows: the playing library, its folder picker, the track menu, Search, and Settings.

 The track menu acts on the row the track list has its ring on, and a layout that opened the folder through the picker
 leaves the ring wherever the tap put it, so the session selects the track list first (D106) and then asks for the
 menu, which is the menu of the playing row.

 @param setup - the setup the session runs on, which decides whether the folder list is behind a picker

 @returns the steps, in order

 @example
 ```ts
 mainDeviceSteps('fold-cover',);
 ```
 */
export function mainDeviceSteps(setup: AndroidSetupName,): readonly AndroidStep[] {
  return [
    ...playSteps({ picker: usesCoverLayout(setup,), },),
    ...seekSteps(),
    {
      does: 'shot',
      view: 'library',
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
    {
      does: 'chord',
      ...TRACK_LIST_CHORD,
    },
    {
      does: 'key',
      key: 'KEYCODE_MENU',
    },
    {
      does: 'waitFor',
      label: text('Start shuffle from here',),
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
    ...searchSteps(),
    ...settingsSteps(),
  ];
}

/**
 The views every other setup shows: its player and its Search page, which is what the owner asked for on every shape
 other than the main one.

 @param setup - the setup the session runs on

 @returns the steps, in order

 @example
 ```ts
 playerAndSearchSteps('phone-360',);
 ```
 */
export function playerAndSearchSteps(setup: AndroidSetupName,): readonly AndroidStep[] {
  return [
    ...playSteps({ picker: usesCoverLayout(setup,), },),
    ...seekSteps(),
    {
      does: 'shot',
      view: 'player',
    },
    ...searchSteps(),
  ];
}

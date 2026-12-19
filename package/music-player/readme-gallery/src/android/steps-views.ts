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

import { LONGEST_TRACK_TITLE, } from '../library-spec.data.ts';
import {
  description,
  descriptionPrefix,
  DISMISS_PREFIX,
  FEEDBACK_EXPIRY_MS,
  LABEL_WAIT_MS,
  MENU_FIRST_ACTION,
  MENU_TRASH_ACTION,
  PANEL_SETTLE_MS,
  PLAY_TRACK,
  playSteps,
  PICKER_ONLY_FOLDER,
  searchSteps,
  seekSteps,
  text,
  TRASH_CONFIRM,
  type AndroidStep,
} from './steps.ts';
import {
  licensesSteps,
  settingsSteps,
} from './steps-views-pages.ts';
import {
  detailsSteps,
  pausedSteps,
  searchNoneSteps,
} from './steps-views-states.ts';

export {
  licensesSteps,
  mediaCardSteps,
  settingsSteps,
  templateNoneSteps,
} from './steps-views-pages.ts';

/**
 The steps of the trash confirmation: play the session's own track, hold its row, open the row menu's Move to trash,
 confirm the platform's own sheet, wait for the app's Undo message, shoot it, and dismiss the message.

 The platform shows its own confirmation before a media-library delete, so the sheet's positive button is tapped by its
 label; the app's message appears only once the sheet reports success.

 @param query - the Search query that reaches this session's track

 @param track - the row the query must show, so no shot depends on which row a tap happened to open

 @returns the steps, in order

 @example
 ```ts
 trashSteps({ query: 'paper', track: '03 Paper Lanterns', },);
 ```
 */
export function trashSteps(
  {
    query,
    track,
  }: {
    readonly query: string;
    readonly track: string;
  },
): readonly AndroidStep[] {
  return [
    ...playSteps({
      query,
      track,
    },),
    ...seekSteps(),
    {
      does: 'ensurePlaying',
    },
    {
      does: 'longPress',
      label: text(track,),
    },
    {
      does: 'waitFor',
      label: text(MENU_FIRST_ACTION,),
      timeoutMs: LABEL_WAIT_MS,
    },
    {
      does: 'tap',
      label: text(MENU_TRASH_ACTION,),
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
    {
      does: 'tap',
      label: text(TRASH_CONFIRM,),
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
      view: 'trash',
    },
    {
      does: 'wait',
      ms: FEEDBACK_EXPIRY_MS,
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
    { does: 'refusePermissionDialog', },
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
    ...licensesSteps(),
    ...detailsSteps(),
    ...pausedSteps(),
    ...searchNoneSteps(),
    ...playSteps({
      query: 'equally',
      track: `01 ${LONGEST_TRACK_TITLE}`,
    },),
    ...seekSteps(),
    { does: 'ensurePlaying', },
    {
      does: 'shot',
      view: 'wrapped',
    },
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

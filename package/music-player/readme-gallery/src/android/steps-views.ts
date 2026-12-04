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
  DISMISS_PREFIX,
  FEEDBACK_EXPIRY_MS,
  LABEL_WAIT_MS,
  LICENSES_BACK,
  MENU_COPY_ACTION,
  MENU_DETAILS_ACTION,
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
  TYPE_SETTLE_MS,
  type AndroidStep,
} from './steps.ts';
import {
  menuNoticeSteps,
  pausedSteps,
  searchNoneSteps,
  shuffleFolderModeSteps,
} from './steps-views-states.ts';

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
 The steps of the Licenses page: open Settings, open the Licenses row, wait for the page's own Back control, shoot it,
 and leave both pages.

 The Settings page's Back control is waited for first, so the tap that opens the Licenses row lands on the page it
 belongs to rather than on the player underneath it.

 @returns the steps, in order

 @example
 ```ts
 licensesSteps();
 ```
 */
export function licensesSteps(): readonly AndroidStep[] {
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
      does: 'tap',
      label: text('Licenses',),
    },
    {
      does: 'waitFor',
      label: description(LICENSES_BACK,),
      timeoutMs: LABEL_WAIT_MS,
    },
    {
      does: 'wait',
      ms: PANEL_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'licenses',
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
 The steps of the platform's media card: play the track, then shoot the card the platform draws from the app's media
 session on the notification shade and on the lock screen.

 The track plays while both are shot, because the card carries the transport controls only for a session that is
 active, and the lock screen is woken over the app rather than over a cold start.

 @returns the steps, in order

 @example
 ```ts
 mediaCardSteps();
 ```
 */
export function mediaCardSteps(): readonly AndroidStep[] {
  return [
    ...playSteps(),
    ...seekSteps(),
    {
      does: 'ensurePlaying',
    },
    {
      does: 'shootCard',
      surface: 'notification',
      view: 'notification',
    },
    {
      does: 'shootCard',
      surface: 'lock-screen',
      view: 'lock-screen',
    },
  ];
}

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
    ...menuNoticeSteps({
      action: MENU_DETAILS_ACTION,
      view: 'details',
    },),
    ...menuNoticeSteps({
      action: MENU_COPY_ACTION,
      view: 'copy',
    },),
    ...shuffleFolderModeSteps(),
    ...pausedSteps(),
    ...searchNoneSteps(),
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

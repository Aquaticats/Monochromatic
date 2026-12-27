/**
 The words the capture list uses for each view, and the order it introduces them in.

 The list itself is rendered in `capture-list.ts`, which reads these records: a view's sentence and the list's order are
 vocabulary rather than rendering, and holding them here keeps each file inside the package's line bound.

 @example
 ```ts
 import { VIEW_DESCRIPTIONS, } from './capture-list-views.ts';

 VIEW_DESCRIPTIONS.library;
 ```

 @packageDocumentation
 */

import type { ViewName, } from './capture-plan.ts';
import type { AndroidViewName, } from './android/steps.ts';

/**
 What one desktop view shows, in a sentence, so the list says what a reader is looking at.
 */
export const VIEW_DESCRIPTIONS: Readonly<Record<ViewName, string>> = {
  wrapped: 'the desktop deck with both names on two lines and their ends preserved',
  'text-size': 'the Text size page of four size steppers and Reset beside the settings list',
  memory:
    'the Memory for track levels page beside the settings list, with a chosen whole-MB limit and Reset to Automatic active',
  library: 'the two-pane library with a track playing, its rows carrying their lengths and true peaks',
  search: 'the Search page over a query that matches several invented titles and folders',
  'search-none': 'the Search page over a query that matches nothing, with the page\'s own status text',
  settings:
    'the Settings list beside the template editor, with Templates, Playback including the Volume row, Appearance, Memory and About',
  licenses: 'the notices opened from Settings, beside the list when both panes fit',
  menu: 'the track menu opened from the keyboard',

  hints: 'the key hint badges, held visible with Ctrl down',
  empty: 'the first-run pane of a library that holds nothing',
  player: 'the player with a track playing and its seek position moved',
  paused: 'the deck paused, with the playing track still selected and its Play control showing',
  folders: 'the folder picker of the narrow window, open over the track list',
  details:
    'the File details dialog with its ordered groups of tags and facts, from the title through cover, chapters and links',
  'details-scrolled': 'the File details dialog after scrolling down to its later groups of facts',
  copy: 'the Copy filename notice over the track list, naming the file it put on the clipboard',
  trash: 'the Undo message after the playing track\'s file was moved to the trash, with its row gone',
  'mode-repeat': 'the mode control with Repeat selected',
  'mode-shuffle-folder': 'the mode control with Shuffle and the folder\'s name selected',
  'mode-shuffle-all': 'the mode control with Shuffle all selected',
  editor: 'the narrow window\'s template editor page, opened from a Settings row',
  'template-none':
    'the template editor over a library of loose files only, where the example track sits in no folder (D137)',
  'round-button': 'the short window with its round playback button closed',
  'deck-open': 'the short window with the deck open over the track list',
};

/**
 What one Android view shows, in a sentence.
 */
export const ANDROID_VIEW_DESCRIPTIONS: Readonly<Record<AndroidViewName, string>> = {
  wrapped: 'the cover deck sharing two lines between a long folder and a long title',
  library: 'the cover library with a track playing, its rows carrying their lengths and true peaks',
  menu: 'the row menu of the playing track, opened by holding its row, with the six actions and their access keys',
  folders: 'the folder picker of the cover layout, open over the track list',

  search: 'the Search page over a query that matches several invented titles and folders',
  'search-none': 'the Search page over a query that matches nothing, with the page\'s own no-match headline',
  settings: 'the Settings list with its media library notice, templates, playback, appearance, memory and permissions',
  permissions: 'the Permissions page of Settings with Music on this device and Notifications and their allowed or not allowed states',
  licenses: 'the notices opened from Settings, beside the list when both panes fit',
  'template-none':
    'the template editor over a library of loose files only, where the example track sits in no folder (D137)',
  player: 'the playing library and its deck, with the seek position moved',
  'deck-opened': 'the deck opened from the round button on the phone in landscape, with the seek position moved',
  paused: 'the deck paused, its centre control reading Play, with the playing track still selected',
  details:
    'the File details dialog with its ordered groups of tags and facts, from the title through cover, chapters and links',
  'details-scrolled': 'the File details dialog after scrolling down to its later groups of facts',
  trash: 'the Undo message after the playing track\'s file was moved to the platform\'s trash',
  'mode-shuffle-folder':
    'the mode control with the Shuffle segment that carries the folder\'s name selected',
  notification:
    'the media notification the platform draws from the app\'s media session, cropped to the app\'s own card',
  'lock-screen':
    'the lock screen\'s media card, drawn from the same session and cropped to the app\'s own card',
};

/**
 The Android views the list can describe, in the order it introduces them.

 It is written out rather than read from the description record's keys, so the list's order is a decision here and no
 key list is asserted into the view type.
 */
export const ANDROID_VIEW_ORDER: readonly AndroidViewName[] = [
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
];

/**
 The desktop views the list can describe, in the order it introduces them.

 Written out for the same reason as the Android order: the list's sequence is a decision here, and no key list is
 asserted into the view type.
 */
export const DESKTOP_VIEW_ORDER: readonly ViewName[] = [
  'library',
  'wrapped',
  'text-size',
  'memory',
  'menu',
  'hints',
  'search',
  'search-none',
  'settings',
  'licenses',
  'template-none',
  'editor',
  'empty',
  'player',
  'paused',
  'folders',
  'details',
  'details-scrolled',
  'copy',
  'trash',
  'mode-repeat',
  'mode-shuffle-folder',
  'mode-shuffle-all',
  'round-button',
  'deck-open',
];

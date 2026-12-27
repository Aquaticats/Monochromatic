/**
 The steps for the Copy filename notice, the File details dialog, and the
 Undo message after a file went to the trash.

 File details has no chord of its own (D114), so it is reached by the access letter of its menu row while the menu is
 open: typing the letter runs the row (`desktop-app/src/keymap.rs`, `menu_access_action`). The letter is the one
 `track_menu::access_label` underlines, `d`.

 @example
 ```ts
 import { trackMessageSteps, } from './capture-step-notices.ts';

 trackMessageSteps().length;
 ```

 @packageDocumentation
 */

import {
  FEEDBACK_SHOWN_MARKER,
  FILE_DETAILS_MARKER,
  FILE_DETAILS_READING_MARKER,
} from './capture-plan.ts';
import {
  DETAILS_SCROLL_SETTLE_MS,
  NOTICE_SETTLE_MS,
  REVEAL_PLAYING_CHORD,
  TRACK_LIST_CHORD,
  type CaptureStep,
} from './capture-steps.ts';
import {
  playingSteps,
  seekSteps,
} from './capture-step-playing.ts';

/**
 Time a feedback message is given before the next step, so two notices never stand in one frame.

 A notice stays `visible_time_ms` from `ui_overlays_model`: 2 s plus 60 ms for each character, never under 4 s and never
 over 15 s. The copy notice must be gone before the dialog opens. Producer:
 `package/music-player/desktop-app/src/ui_overlays_model.rs`, `visible_time_ms`.
 */
export const FEEDBACK_EXPIRY_MS = 16_000;

/**
 The access letter of the track menu's File details row, which runs that row while the menu is open.

 Producer: `package/music-player/desktop-app/src/track_menu.rs`, the access-letter table where `Details` is `'d'`.
 */
export const DETAILS_ACCESS_LETTER = 'd';


/**
 Shows the copy confirmation, waits for it to expire, then opens the File details dialog, shoots it, scrolls it down,
 shoots the scrolled state and closes it.

 The dialog logs `FILE_DETAILS_MARKER` when its facts are all there and `FILE_DETAILS_READING_MARKER` when a slow
 drive opens it tall first, so the step waits for whichever line arrives first. PageDown moves the dialog's focused
 list down to its later groups before the second picture.

 The row has to have the keyboard ring for the copy chord and the trash key, and opening a track from Search leaves
 the list with no ring at all, so Ctrl+G (the jump-to-the-playing-track key of D102) puts it back before Alt+2 focuses
 the list. File details has no chord of its own (D114), so it is reached through the track menu's access letters: the
 menu opens on the ringed row, and typing `DETAILS_ACCESS_LETTER` runs its File details row.


 @returns the steps, in order

 @example
 ```ts
 trackMessageSteps();
 ```
 */
export function trackMessageSteps(): readonly CaptureStep[] {
  return [
    {
      does: 'chord',
      ...REVEAL_PLAYING_CHORD,
    },
    {
      does: 'chord',
      ...TRACK_LIST_CHORD,
    },
    {
      does: 'chord',
      mods: [
        'ctrl',
        'shift',
      ],
      key: 'c',
    },
    {
      does: 'waitForLog',
      marker: FEEDBACK_SHOWN_MARKER,
    },
    {
      does: 'shot',
      view: 'copy',
    },
    {
      does: 'wait',
      ms: FEEDBACK_EXPIRY_MS,
    },
    {
      does: 'tap',
      key: 'menu',
    },
    {
      does: 'waitForState',
      condition: 'menu-open',
    },
    {
      does: 'type',
      text: DETAILS_ACCESS_LETTER,
    },
    {
      does: 'waitForAnyLog',
      markers: [
        FILE_DETAILS_MARKER,
        FILE_DETAILS_READING_MARKER,
      ],
    },
    {
      does: 'wait',
      ms: NOTICE_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'details',
    },
    {
      does: 'tap',
      key: 'pagedown',
    },
    {
      does: 'wait',
      ms: DETAILS_SCROLL_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'details-scrolled',
    },
    {
      does: 'tap',
      key: 'escape',
    },
  ];
}


/**
 The steps of Move to trash: the playing row's file is moved to the trash, and the frame is shot once the app reports
 its Undo message.

 The file really is moved, so this step set runs in its own session over a library the run copies for it.

 @returns the steps, in order

 @example
 ```ts
 trashSteps();
 ```
 */
export function trashSteps(): readonly CaptureStep[] {
  return [
    ...playingSteps(),
    ...seekSteps(),
    {
      does: 'chord',
      ...REVEAL_PLAYING_CHORD,
    },
    {
      does: 'chord',
      ...TRACK_LIST_CHORD,
    },
    {
      does: 'tap',
      key: 'delete',
    },
    {
      does: 'waitForLog',
      marker: FEEDBACK_SHOWN_MARKER,
    },
    {
      does: 'wait',
      ms: NOTICE_SETTLE_MS,
    },
    {
      does: 'shot',
      view: 'trash',
    },
  ];
}

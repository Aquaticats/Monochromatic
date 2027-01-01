/**
 Checks of the wide session that copy a track's file name by row chord, keyboard-chosen menu row and pointer-chosen
 menu row, and that read the clipboard and check the window's own Wayland clipboard was used.
 
 @example
 ```ts
 import { checkRowCopies, } from './wide-row-copies.ts';
 
 await checkRowCopies({ context, session, },);
 ```
 
 @packageDocumentation
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  chordKeys,
  tapKey,
} from './actions.ts';
import { readClipboard, } from './clipboard.ts';
import {
  isMenuClosed,
  isMenuOpen,
  menuHasFirstRow,
} from './conditions.ts';
import type { RunContext, } from './context.ts';
import { expect, } from './errors.ts';
import {
  TRACK_ROW_STEP_PX,
  WIDE_POINTS,
} from './layout.ts';
import { numbersBelow, } from './numbers-below.ts';
import {
  popupFrameDrawn,
} from './menu-popup-frame.ts';
import {
  pollUntilDeadline,
} from './poll.ts';
import {
  closeMenuIfOpen,
  press,
} from './press.ts';
import type { Session, } from './session.ts';
import {
  EFFECT_SETTLE_MS,
  STATE_POLL_MS,
} from './timing.ts';
import type { UiState, } from './ui-state.ts';

/**
 Height in pixels of one row of the track menu card, from `ui/menu.slint`'s `max(48px, row.preferred-height)`.
 */
const MENU_ROW_HEIGHT_PX = 48;

/**
 Distance in pixels from the card's bottom edge to the middle of the `Copy filename` row, which sits directly above the
 `Move to trash` row: the last row's height plus half of the `Copy filename` row.
 */
const COPY_ROW_FROM_CARD_BOTTOM_PX = MENU_ROW_HEIGHT_PX
  + (MENU_ROW_HEIGHT_PX / 2);

/**
 Zero-based index of `Copy filename` in the track menu, from `src/track_menu.rs` (`Play`, `ShuffleFromHere`, `Details`,
 `ShowInFileManager`, `CopyFilename`, `MoveToTrash`).
 */
const COPY_FILENAME_MENU_ROW_INDEX = 4;

/**
 How long the track menu gets to open or close after a pointer click.
 */
const MENU_CHANGE_TIMEOUT_MS = 4_000;

/**
 The protocol globals a clipboard-manager connection binds instead of the window's own `wl_data_device` clipboard.
 */
const CLIPBOARD_MANAGER_GLOBALS = [
  'ext_data_control_manager_v1',
  'zwlr_data_control_manager_v1',
] as const;

/**
 Condition: the track row with the keyboard ring starts with `Omega`.
 
 @param state - a state of the app
 
 @returns whether the ring is on the Omega tone row
 */
function ringOnOmega(state: UiState,): boolean {
  return state
    .ring_track_title
    .includes('Omega',);
}

/**
 Waits until the open track menu's popup surface has committed its first buffer.
 
 @param session - the wide session
 
 @param afterLine - index of the first session log line written after the menu was requested
 
 @param what - what is being waited for, in the failure message
 
 @throws CheckFailureError when no popup frame is committed within the menu timeout
 */
async function waitForPopupFrame(
  {
    session,
    afterLine,
    what,
  }: {
    readonly afterLine: number;
    readonly session: Session;
    readonly what: string;
  },
): Promise<void> {
  /**
   Whether a popup frame appeared in time.
   */
  const drawn = await pollUntilDeadline({
    timeoutMs: MENU_CHANGE_TIMEOUT_MS,
    intervalMs: STATE_POLL_MS,
    check: async function hasPopupFrame(): Promise<boolean> {
      return popupFrameDrawn({
        lines: await session.lines(),
        afterLine,
      },);
    },
  },);
  expect({
    condition: drawn,
    message: `${what}: no popup surface committed a buffer within ${String(MENU_CHANGE_TIMEOUT_MS,)} ms`,
  },);
}

/**
 Fails when the app used a separate clipboard-manager connection rather than its window's own clipboard.
 
 @param session - the wide session
 
 @throws CheckFailureError when the log names a clipboard-manager global
 */
async function expectWindowClipboardUsed(session: Session,): Promise<void> {
  /**
   All lines of the session log.
   */
  const lines = await session.lines();
  /**
   The first line that binds a clipboard-manager global, when one exists.
   The compositor announces its globals to every client (`wl_registry.global`), so a name alone says nothing.
   */
  const managerLine = lines.find(function namesClipboardManager(line,): boolean {
    return line.includes('.bind(',) && CLIPBOARD_MANAGER_GLOBALS.some(function isManagerGlobal(name,): boolean {
      return line.includes(name,);
    },);
  },);
  expect({
    condition: managerLine === undefined,
    message: `the player used a clipboard-manager connection rather than the window's clipboard: ${managerLine ?? ''}`,
  },);
}

/**
 Records the wide session's copy checks with the ring on the trash row in the last folder.
 
 @param context - the run's context
 
 @param session - the wide session, with the track list focused in the last folder
 
 @example
 ```ts
 await checkRowCopies({ context, session, },);
 ```
 */
export async function checkRowCopies(
  {
    context,
    session,
  }: {
    readonly context: RunContext;
    readonly session: Session;
  },
): Promise<void> {
  /**
   The recorder of the run.
   */
  const { recorder, } = context;
  await recorder.check({
    id: 'row/ctrl-shift-c',
    title: 'Ctrl+Shift+C copies the file name of the row under the ring to the clipboard',
    body: async function ctrlShiftCCopiesFileName(): Promise<string> {
      await session.chord({
        mods: [
          'ctrl',
          'shift',
        ],
        key: 'c',
      },);
      await wait(EFFECT_SETTLE_MS,);

      /**
       Name of the nested Wayland display, whose clipboard is read.
       */
      const display = await session.waylandDisplay();
      expect({
        condition: display !== '',
        message: 'the nested Wayland display name is unknown',
      },);

      /**
       Text on that display's clipboard.
       */
      const text = await readClipboard(display,);
      expect({
        condition: text.includes('99 Trash me',),
        message: `the clipboard holds ${JSON.stringify(text,)}`,
      },);
      await expectWindowClipboardUsed(session,);
      return `clipboard of ${display}: ${JSON.stringify(text,)}`;
    },
  },);
  await recorder.check({
    id: 'row/menu-copy-keyboard',
    title: 'the track menu chosen by keyboard copies the file name of its row through the window clipboard',
    body: async function menuCopyByKeyboard(): Promise<string> {
      await closeMenuIfOpen({ session, },);
      await press({
        session,
        act: tapKey('up',),
        until: ringOnOmega,
        what: 'the ring on the first song of the folder',
      },);
      await press({
        session,
        act: chordKeys({
          mods: ['alt',],
          key: 'enter',
        },),
        until: menuHasFirstRow,
        what: 'the menu opening on that row',
      },);
      for (const rowAbove of numbersBelow(COPY_FILENAME_MENU_ROW_INDEX,)) {
        /**
         Menu row the ring stands on after this Down.
         */
        const row = rowAbove + 1;
        // oxlint-disable-next-line eslint/no-await-in-loop -- each Down moves the menu ring one row down
        await press({
          session,
          act: tapKey('down',),
          until: function menuRingAt(state,): boolean {
            return state.menu_open && (state.menu_ring === row);
          },
          what: `the menu ring on row ${String(row,)}`,
        },);
      }
      await press({
        session,
        act: tapKey('enter',),
        until: isMenuClosed,
        what: 'Enter choosing Copy filename',
      },);
      await wait(EFFECT_SETTLE_MS,);
      /**
       Name of the nested Wayland display, whose clipboard is read.
       */
      const display = await session.waylandDisplay();
      expect({
        condition: display !== '',
        message: 'the nested Wayland display name is unknown',
      },);
      /**
       Text on that display's clipboard.
       */
      const text = await readClipboard(display,);
      expect({
        condition: text.includes('01 Omega tone',),
        message: `the clipboard holds ${JSON.stringify(text,)} after the keyboard-chosen Copy filename`,
      },);
      await expectWindowClipboardUsed(session,);
      return `keyboard menu copied ${JSON.stringify(text,)}`;
    },
  },);
  await recorder.check({
    id: 'row/menu-copy-pointer',
    title: 'the track menu chosen by pointer copies the file name of its row through the window clipboard',
    body: async function menuCopyByPointer(): Promise<string> {
      await closeMenuIfOpen({ session, },);
      /**
       Sequence number of the latest state before the right click.
       */
      const after = await session.seq();
      /**
       Number of session log lines before the right click, so the new popup's messages are found after it.
       */
      const linesBeforeClick = (await session.lines()).length;
      await session.click({
        x: WIDE_POINTS
          .trackRow
          .x,
        y: WIDE_POINTS
          .trackRow
          .y
          + TRACK_ROW_STEP_PX,
        button: 'right',
      },);
      /**
       The state with the menu open.
       */
      const open = await session.waitState({
        predicate: isMenuOpen,
        what: 'the track menu opening on the second row',
        after,
        timeoutMs: MENU_CHANGE_TIMEOUT_MS,
      },);
      await waitForPopupFrame({
        session,
        afterLine: linesBeforeClick,
        what: 'the pointer-opened track menu',
      },);
      /**
       Horizontal middle of the open menu card.
       */
      const copyX = open.menu_x + Math.floor(open.menu_width / 2);
      /**
       Middle of the `Copy filename` row in the open menu card.
       */
      const copyY = (open.menu_y + open.menu_height) - COPY_ROW_FROM_CARD_BOTTOM_PX;
      /**
       Sequence number of the latest state before the Copy filename click.
       */
      const clicked = await session.seq();
      await session.click({
        x: copyX,
        y: copyY,
      },);
      await session.waitState({
        predicate: isMenuClosed,
        what: 'the menu closing after the Copy filename click',
        after: clicked,
        timeoutMs: MENU_CHANGE_TIMEOUT_MS,
      },);
      await wait(EFFECT_SETTLE_MS,);
      /**
       Name of the nested Wayland display, whose clipboard is read.
       */
      const display = await session.waylandDisplay();
      expect({
        condition: display !== '',
        message: 'the nested Wayland display name is unknown',
      },);
      /**
       Text on that display's clipboard.
       */
      const text = await readClipboard(display,);
      expect({
        condition: text.includes('99 Trash me',),
        message: `the clipboard holds ${JSON.stringify(text,)} after the pointer-chosen Copy filename`,
      },);
      await expectWindowClipboardUsed(session,);
      return `pointer menu copied ${JSON.stringify(text,)}`;
    },
  },);
}

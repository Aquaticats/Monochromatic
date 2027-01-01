/**
 Checks of the wide session about the row chords that copy and show in the file manager, and the menu keys (Alt+Enter,
 the Menu key, Shift+F10, and the access letters).
 
 @example
 ```ts
 import { checkRowChords, } from './wide-rows.ts';
 
 await checkRowChords({ context, session, fileManagerRecord, },);
 ```
 
 @packageDocumentation
 */

import { readFile, } from 'node:fs/promises';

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
  ringIsOnTrashFile,
} from './conditions.ts';
import type { RunContext, } from './context.ts';
import { expect, } from './errors.ts';
import {
  TRACK_ROW_STEP_PX,
  WIDE_POINTS,
} from './layout.ts';
import { pollUntil, } from './poll.ts';
import {
  closeMenuIfOpen,
  noEffect,
  nothingMoved,
  press,
} from './press.ts';
import type { Session, } from './session.ts';
import { EFFECT_SETTLE_MS, } from './timing.ts';
import { indexText, } from './ui-state.ts';

/**
 How many times the file manager stub's record is read.
 */
const RECORD_LOOKS = 20;

/**
 Pause between two reads of the record.
 */
const RECORD_PAUSE_MS = 200;

/**
 Distance in pixels from the card's bottom edge to the middle of the `Copy filename` row, which sits directly above the
 48 px `Move to trash` row: the last row's height plus half of the `Copy filename` row.
 */
const COPY_ROW_FROM_CARD_BOTTOM_PX = 48 + 24;

/**
 The protocol globals a clipboard-manager connection binds instead of the window's own `wl_data_device` clipboard.
 */
const CLIPBOARD_MANAGER_GLOBALS = [
  'ext_data_control_manager_v1',
  'zwlr_data_control_manager_v1',
] as const;

/**
 Fails when the app used a separate clipboard-manager connection rather than its window's own clipboard.

 @param session - the wide session
 */
async function expectWindowClipboardUsed(session: Session,): Promise<void> {
  /**
   All lines of the session log.
   */
  const lines = await session.lines();
  /**
   The first line that binds a clipboard-manager global, when one exists.
   */
  const managerLine = lines.find(function namesClipboardManager(line,): boolean {
    return CLIPBOARD_MANAGER_GLOBALS.some(function isManagerGlobal(name,): boolean {
      return line.includes(name,);
    },);
  },);
  expect({
    condition: managerLine === undefined,
    message: `the player used a clipboard-manager connection rather than the window's clipboard: ${managerLine ?? ''}`,
  },);
}

/**
 Records the copy, file-manager and menu-key checks of the wide session, with the ring in the last folder.
 
 @param context - the run's context
 
 @param session - the wide session, with the track list focused in the last folder
 
 @param fileManagerRecord - file in which the stub that stands in for the file manager appends its arguments
 
 @example
 ```ts
 await checkRowChords({ context, session, fileManagerRecord, },);
 ```
 */
export async function checkRowChords(
  {
    context,
    session,
    fileManagerRecord,
  }: {
    readonly context: RunContext;
    readonly fileManagerRecord: string;
    readonly session: Session;
  },
): Promise<void> {
  /**
   The recorder of the run.
   */
  const { recorder, } = context;
  recorder.setGroup('row',);
  await press({
    session,
    act: tapKey('down',),
    until: ringIsOnTrashFile,
    what: 'the ring on the file to trash',
  },);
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
        until: function ringOnOmega(state,): boolean {
          return state.ring_track_title.includes('Omega',);
        },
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
      for (let row = 1; row <= 4; row += 1) {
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
      const display = await session.waylandDisplay();
      expect({
        condition: display !== '',
        message: 'the nested Wayland display name is unknown',
      },);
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
      const after = await session.seq();
      await session.click({
        x: WIDE_POINTS.trackRow.x,
        y: WIDE_POINTS.trackRow.y + TRACK_ROW_STEP_PX,
        button: 'right',
      },);
      const open = await session.waitState({
        predicate: isMenuOpen,
        what: 'the track menu opening on the second row',
        after,
        timeoutMs: 4_000,
      },);
      const copyX = open.menu_x + Math.floor(open.menu_width / 2);
      const copyY = open.menu_y + open.menu_height - COPY_ROW_FROM_CARD_BOTTOM_PX;
      const clicked = await session.seq();
      await session.click({
        x: copyX,
        y: copyY,
      },);
      await session.waitState({
        predicate: isMenuClosed,
        what: 'the menu closing after the Copy filename click',
        after: clicked,
        timeoutMs: 4_000,
      },);
      await wait(EFFECT_SETTLE_MS,);
      const display = await session.waylandDisplay();
      expect({
        condition: display !== '',
        message: 'the nested Wayland display name is unknown',
      },);
      const text = await readClipboard(display,);
      expect({
        condition: text.includes('99 Trash me',),
        message: `the clipboard holds ${JSON.stringify(text,)} after the pointer-chosen Copy filename`,
      },);
      await expectWindowClipboardUsed(session,);
      return `pointer menu copied ${JSON.stringify(text,)}`;
    },
  },);
  await recorder.check({
    id: 'row/ctrl-shift-e',
    title: 'Ctrl+Shift+E opens the file manager on the folder of the row',
    body: async function ctrlShiftEOpensFileManager(): Promise<string> {
      await session.chord({
        mods: [
          'ctrl',
          'shift',
        ],
        key: 'e',
      },);

      /**
       What the stub recorded, once it recorded anything.
       */
      const seen = { recorded: '', };
      await pollUntil({
        attempts: RECORD_LOOKS,
        intervalMs: RECORD_PAUSE_MS,
        order: 'wait-then-check',
        check: async function stubRecorded(): Promise<boolean> {
          seen.recorded = await readFile(
            fileManagerRecord,
            'utf8',
          );
          return seen.recorded !== '';
        },
      },);
      expect({
        condition: seen.recorded
          .includes('Zzz Tones',),
        message: `the file manager stub was asked for ${JSON.stringify(seen.recorded,)}`,
      },);
      return `xdg-open ${seen.recorded
        .trim()}`;
    },
  },);
  await recorder.check({
    id: 'row/shift-f10-unbound',
    title: 'Shift+F10 opens nothing: it is Run in JetBrains and is not used (D114)',
    body: async function shiftF10IsUnbound(): Promise<string> {
      await noEffect({
        session,
        act: chordKeys({
          mods: ['shift',],
          key: 'f10',
        },),
        watch: nothingMoved,
        what: 'Shift+F10 on a track row',
      },);
      return 'no menu, no page change, no shortcut use';
    },
  },);
  await recorder.check({
    id: 'row/alt-enter',
    title: 'Alt+Enter opens the row menu with its first row highlighted (D114)',
    body: async function altEnterOpensMenu(): Promise<string> {
      /**
       The state with the menu open and the first row highlighted.
       */
      const state = await press({
        session,
        act: chordKeys({
          mods: ['alt',],
          key: 'enter',
        },),
        until: menuHasFirstRow,
        what: 'the menu with its first row highlighted',
      },);
      await press({
        session,
        act: tapKey('escape',),
        until: isMenuClosed,
        what: 'the menu closing',
      },);
      return `menu_open ${state.menu_open}, menu_ring ${indexText(state.menu_ring,)}, ${state.menu_width} px wide`;
    },
  },);
  await recorder.check({
    id: 'row/menu-key',
    title: 'the Menu key opens the row menu with its first row highlighted (D114)',
    body: async function menuKeyOpensMenu(): Promise<string> {
      await closeMenuIfOpen({ session, },);

      /**
       The state with the menu open and the first row highlighted.
       */
      const state = await press({
        session,
        act: tapKey('menu',),
        until: menuHasFirstRow,
        what: 'the menu with its first row highlighted',
      },);

      // Leave the menu closed, so the checks after this one start from the same state in any run order.
      await press({
        session,
        act: tapKey('escape',),
        until: isMenuClosed,
        what: 'Escape closing the menu the Menu key opened',
      },);
      return `menu_open ${state.menu_open}, menu_ring ${indexText(state.menu_ring,)}, ${state.menu_width} px wide`;
    },
  },);
  await recorder.check({
    id: 'row/menu-access-key',
    title: 'the access letter D replaces the row menu with the File details dialog',
    body: async function accessLetterRunsRow(): Promise<string> {
      await press({
        session,
        act: chordKeys({
          mods: ['alt',],
          key: 'enter',
        },),
        until: menuHasFirstRow,
        what: 'the menu opening',
      },);

      /**
       How often an access letter ran a row before this one.
       */
      const used = await session.used('menu-access',);
      await session.shot('before-access-key',);
      await press({
        session,
        act: tapKey('d',),
        until: isMenuClosed,
        what: 'the menu closing',
      },);
      await wait(EFFECT_SETTLE_MS,);
      expect({
        condition: await session.used('menu-access',) === (used
          + 1),
        message: 'the letter D was not used as an access letter',
      },);

      /**
       The desktop logs this line from `ui_menu::show_details` once the dialog is open.
       */
      const lines = await session.lines();
      expect({
        condition: lines.some(function openedDetails(line,): boolean {
          return line.includes('file details shown',);
        },),
        message: 'the menu closed without showing file details',
      },);

      /**
       The dialog stays on screen until dismissed, including across the next shortcut.
       */
      const after = await session.shot('access-key-details',);
      await session.tap('escape',);
      return `the menu opened File details and Escape dismissed it. ${after}`;
    },
  },);
}

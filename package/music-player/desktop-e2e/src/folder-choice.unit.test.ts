/**
 Tests for choosing a folder by its name through the app's own folder list, with a stand-in for the app that models the
 three keys the walk uses: Alt+1 for the folder list, a plain letter for the first name that starts with it, Down for the
 next row, and Enter for the folder under the ring.
 
 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { CheckFailureError, } from './errors.ts';
import {
  FOLDER_WALK_STEP_TIMEOUT_MS,
  folderLetterOf,
  selectFolderByName,
} from './folder-choice.ts';
import {
  decodeUiState,
  type UiState,
} from './ui-state.ts';
import type { WaitForState, } from './ui-state-log.ts';

/**
 A state of the stand-in app, before a field is replaced.
 */
const BASE_FIELDS = {
  auto_play_on_select: false,
  badges: [],
  current_index: null,
  deck_disabled: false,
  duration: 0,
  first_run_title: '',
  focus: 'track-list',
  focus_request: 0,
  folder: 'Aaa Tones',
  folder_scroll: 0,
  menu_height: 0,
  menu_open: false,
  menu_ring: null,
  menu_width: 0,
  menu_x: 0,
  menu_y: 0,
  mode: 1,
  picker_open: false,
  playing: false,
  position: 0,
  reason: '',
  ring_folder: null,
  ring_track: null,
  ring_track_title: null,
  ring_visible: false,
  route: 'Player',
  search_query: '',
  search_ring: null,
  seq: 1,
  settings_selected: 0,
  settings_row: '',
  memory_limit_mb: null,
  text_size_folder_name_px: 12,
  text_size_group_heading_px: 12,
  text_size_pane_title_px: 12,
  text_size_track_title_px: 12,
  track_scroll: 0,
  unfolded: true,
  zone: 'surface',
} as const;

/**
 Marker returned when no state line matched a wait.
 */
const NO_STATE_MATCH = Symbol('absent state line in the stand-in state log');

/**
 The keys the walk sends, as a string, so a test can prove which ones the app got and in what order.
 */
type Key = string;

/**
 The keys the app reads as a jump to a letter: a plain letter or digit in the folder list.
 */
const JUMP_KEYS = 'abcdefghijklmnopqrstuvwxyz0123456789';

/**
 A stand-in for one session: the folder list of the app, the keys it received, and the state log the walk reads.
 */
type StandIn = {
  readonly keys: readonly Key[];
  readonly session: {
    readonly chord: (chord: { readonly key: string; readonly mods: readonly string[]; },) => Promise<void>;
    readonly last: () => Promise<UiState>;
    readonly seq: () => Promise<number>;
    readonly tap: (key: string,) => Promise<void>;
    readonly waitState: (wait: WaitForState,) => Promise<UiState>;
  };
};

/**
 Builds the stand-in app.
 
 @param names - the folder names of the list, in the app's order
 
 @param shown - the folder the track pane shows before the walk
 
 @param staggerFolderListFocus - logs a badge line after Alt+1 and the folder-list focus line only on the next look
 
 @param ignoresAltOne - makes Alt+1 leave the keyboard where it was, as a player that lost the key
 
 @returns the stand-in and the keys it receives
 
 @example
 ```ts
 const { session, keys } = standIn({ names: ['Aaa Tones', 'Mmm Tones',], shown: 'Aaa Tones', },);
 ```
 */
function standIn(
  {
    names,
    shown,
    staggerFolderListFocus = false,
    ignoresAltOne = false,
  }: {
    readonly ignoresAltOne?: boolean;
    readonly names: readonly string[];
    readonly shown: string;
    readonly staggerFolderListFocus?: boolean;
  },
): StandIn {
  /**
   Every state the app logged, oldest first; each key that changes a field logs one more.
   */
  const states: UiState[] = [
    decodeUiState({
      ...BASE_FIELDS,
      folder: shown,
    },),
  ];
  /**
   State changes that arrive after the first look at the log, as the app's async lines do.
   */
  const pending: (() => void)[] = [];
  const keys: Key[] = [];
  /**
   The state the app is in, which is the last one it logged.
   */
  function current(): UiState {
    return states.at(-1) as UiState;
  }
  /**
   Logs one new state over the current one, the way the app logs each observable change.
   */
  function log(over: (state: UiState,) => UiState,): void {
    states.push({
      ...over(current(),),
      seq: states.length + 1,
    },);
  }
  /**
   The stand-in session.
   */
  const session: StandIn['session'] = {
    async chord(chord,) {
      const movesTheKeyboard = (chord.key === '1')
        && (chord.mods.length === 1)
        && (chord.mods[0] === 'alt');
      if (movesTheKeyboard && ignoresAltOne)
        return;
      if (movesTheKeyboard && (current().focus !== 'folder-list')) {
        if (staggerFolderListFocus) {
          pending.push(function folderListFocusedLater(): void {
            log(function folderListFocused(state,) {
              return {
                ...state,
                focus: 'folder-list',
                zone: 'folder-list',
              };
            },);
          },);
          log(function badgesFromHeldAlt(state,) {
            return {
              ...state,
              reason: 'badges',
            };
          },);
        }
        else
          log(function folderListFocused(state,) {
            return {
              ...state,
              focus: 'folder-list',
              zone: 'folder-list',
            };
          },);
      }
    },
    async last() {
      return current();
    },
    async seq() {
      return current().seq;
    },
    async tap(key,) {
      keys.push(key,);
      const ring = current().ring_folder;
      if (key === 'down') {
        const next = names[names.indexOf(ring,) + 1];
        if (next !== undefined) {
          log(function ringOnNext(state,) {
            return {
              ...state,
              reason: 'key',
              ring_folder: next,
              ring_visible: true,
            };
          },);
        }
      }
      else if (key === 'enter') {
        if (ring !== '') {
          log(function folderOpened(state,) {
            return {
              ...state,
              reason: 'key',
              focus: 'track-list',
              folder: ring,
              zone: 'track-list',
            };
          },);
        }
      }
      else if ((key.length === 1) && JUMP_KEYS.includes(key,)) {
        const first = names.find(function startsWith(name,): boolean {
          return name
            .toLowerCase()
            .startsWith(key,);
        },);
        log(function letterKey(state,) {
          return {
            ...state,
            reason: 'key',
            ...(first === undefined) ? {} : { ring_folder: first, ring_visible: true, },
          };
        },);
      }
    },
    async waitState({ after, predicate, what, },) {
      /**
       The first state newer than the press that matches the wait, or the marker.
       
       @returns that state or the marker
       */
      function findWanted(): UiState | typeof NO_STATE_MATCH {
        return states.find(function matches(state,): boolean {
          return ((after ?? 0) < state.seq) && predicate(state,);
        },) ?? NO_STATE_MATCH;
      }
      /**
       Looks again after letting one pending async state line arrive.
       
       @returns the matched state
       
       @throws CheckFailureError when no state matches
       */
      function settlePending(): UiState {
        const found = findWanted();
        if (found !== NO_STATE_MATCH)
          return found;
        if (pending.length === 0)
          throw new CheckFailureError(
            `timed out after ${String(FOLDER_WALK_STEP_TIMEOUT_MS,)} ms waiting for ${what}`,
          );
        pending.shift()?.();
        return settlePending();
      }
      return settlePending();
    },
  };
  return {
    keys,
    session,
  };
}

await describe({
  name: folderLetterOf.name,
  children: [
    it({
      name: 'reads the letter the app jumps to from the first character of the name, in either case',
      fn: async ({ expect, },) => {
        expect(folderLetterOf('Mmm Tones',),).toBe('m',);
        expect(folderLetterOf('zzz tOnes',),).toBe('z',);
        expect(folderLetterOf('',),).toBe('',);
      },
    },),
  ],
},);

await describe({
  name: selectFolderByName.name,
  children: [
    it({
      name: 'jumps to the letter, steps down to the named folder, and opens it, so no pixel position decides',
      fn: async ({ expect, },) => {
        const stand = standIn({
          names: [
            'Aaa Tones',
            'Mmm Discs',
            'Mmm Tones',
            'Zzz Tones',
          ],
          shown: 'Zzz Tones',
        },);
        const shown = await selectFolderByName({
          session: stand.session,
          name: 'Mmm Tones',
          stepLimit: 7,
        },);
        expect(shown.folder,).toBe('Mmm Tones',);
        expect(stand.keys,).toStrictEqual([
          'm',
          'down',
          'enter',
        ],);
      },
    },),
    it({
      name: 'opens a folder the letter jump already landed on without a pointless Down',
      fn: async ({ expect, },) => {
        const stand = standIn({
          names: [
            'Aaa Tones',
            'Mmm Tones',
            'Nnn Tones',
          ],
          shown: 'Aaa Tones',
        },);
        const shown = await selectFolderByName({
          session: stand.session,
          name: 'Mmm Tones',
          stepLimit: 7,
        },);
        expect(shown.folder,).toBe('Mmm Tones',);
        expect(stand.keys,).toStrictEqual([
          'm',
          'enter',
        ],);
      },
    },),
    it({
      name: 'fails naming the folder, the ring it stopped on and the steps it took, when the list holds no such folder',
      fn: async ({ expect, },) => {
        const stand = standIn({
          names: [
            'Aaa Tones',
            'Mmm Tones',
          ],
          shown: 'Aaa Tones',
        },);
        let caught: unknown;
        try {
          await selectFolderByName({
            session: stand.session,
            name: 'Nnn Tones',
            stepLimit: 1,
          },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(CheckFailureError,);
        expect((caught as Error).message,).toContain('Nnn Tones',);
        expect((caught as Error).message,).toContain('Aaa Tones',);
      },
    },),
    it({
      name: 'waits for the folder-list focus when a badge line comes between Alt+1 and the focus change',
      fn: async ({ expect, },) => {
        const stand = standIn({
          names: ['Aaa Tones', 'Mmm Tones',],
          shown: 'Aaa Tones',
          staggerFolderListFocus: true,
        },);
        const shown = await selectFolderByName({
          session: stand.session,
          name: 'Mmm Tones',
          stepLimit: 3,
        },);
        expect(shown.folder,).toBe('Mmm Tones',);
      },
    },),
    it({
      name: 'fails naming the keyboard position when Alt+1 leaves it on the track list',
      fn: async ({ expect, },) => {
        const stand = standIn({
          names: ['Aaa Tones', 'Mmm Tones',],
          shown: 'Aaa Tones',
          ignoresAltOne: true,
        },);
        let caught: unknown;
        try {
          await selectFolderByName({
            session: stand.session,
            name: 'Mmm Tones',
            stepLimit: 3,
          },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(CheckFailureError,);
        expect((caught as Error).message,).toContain('Alt+1 left the keyboard on track-list',);
      },
    },),
    it({
      name: 'leaves the keyboard untouched when the folder name has no letter to jump to',
      fn: async ({ expect, },) => {
        const stand = standIn({
          names: ['Aaa Tones',],
          shown: 'Aaa Tones',
        },);
        let caught: unknown;
        try {
          await selectFolderByName({
            session: stand.session,
            name: '',
            stepLimit: 3,
          },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(CheckFailureError,);
        expect(stand.keys,).toStrictEqual([],);
      },
    },),
  ],
},);

/**
 Tests that the wide scenario checks put back what they changed for the whole session when a check ends by failing:
 held modifiers, the window size, the playback mode and an open track menu.
 
 @module
 */

import { nonNullishOrThrow, } from '@monochromatic-dev/or-throw-core/ts';
import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import type { RunContext, } from './context.ts';
import { CheckFailureError, } from './errors.ts';
import { WIDE_WINDOW, } from './layout.ts';
import type {
  CheckBody,
  Recorder,
} from './recorder.ts';
import type { Session, } from './session.ts';
import {
  decodeUiState,
  NO_INDEX,
  type UiState,
} from './ui-state.ts';
import type { WaitForState, } from './ui-state-log.ts';
import { checkBadges, } from './wide-badges.ts';
import { checkLists, } from './wide-lists.ts';
import { checkMenuPlacement, } from './wide-menu.ts';
import { checkPlayback, } from './wide-playback.ts';

/**
 Fields of a stand-in state before a test replaces them: the wide layout, the player page with a folder, paused and in
 order with no overlay open.
 */
const BASE_FIELDS = {
  auto_play_on_select: false,
  badges: [],
  current_index: NO_INDEX,
  deck_disabled: false,
  duration: 0,
  first_run_title: '',
  focus: 'track-list',
  focus_request: 0,
  folder: 'Aaa Folder',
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
  ring_folder: 'Aaa Folder',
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
  text_size_folder_name_px: 14,
  text_size_group_heading_px: 20,
  text_size_pane_title_px: 20,
  text_size_track_title_px: 14,
  track_scroll: 0,
  unfolded: true,
  zone: 'surface',
} as const;

/**
 The fields of a state that a stand-in replaces in one change.
 */
type StatePatch = Readonly<Record<string, unknown>>;

/**
 Captures the check bodies a scenario records without running them.
 
 @returns the captured bodies by check id and the recorder
 */
function captureBodies(): {
  readonly bodies: Map<string, CheckBody>;
  readonly recorder: Recorder;
} {
  const bodies = new Map<string, CheckBody>();
  const recorder = {
    async check({ id, body, }: { readonly body: CheckBody; readonly id: string; },) {
      bodies.set(id, body,);
    },
    async verify({ id, body, }: { readonly body: () => Promise<void>; readonly id: string; },) {
      bodies.set(id, async function bodyWithNoDetail(): Promise<string> {
        await body();
        return '';
      },);
    },
    setGroup() {},
  } as unknown as Recorder;
  return {
    bodies,
    recorder,
  };
}

/**
 Runs a check body and returns the error it threw.
 
 @param body - the check body to run
 
 @returns the caught error, or undefined when the body passed
 */
async function failureOf(body: CheckBody,): Promise<unknown> {
  try {
    await body();
  }
  catch (error: unknown) {
    return error;
  }
  return 'no state';
}

/**
 A stand-in session for the badge checks, with a scripted answer for each state wait.
 
 @param handleWaitState - what each state wait returns, or 'no state' to time out
 
 @returns the session and every call it received
 
 @example
 ```ts
 const stand = badgeStandIn(() => 'no state',);
 ```
 */
function badgeStandIn(
  handleWaitState: (args: {
    readonly current: () => UiState;
    readonly log: (patch: StatePatch,) => UiState;
    readonly wait: WaitForState;
  },) => UiState | 'no state',
): {
  readonly calls: string[];
  readonly session: Session;
} {
  const states: UiState[] = [decodeUiState({ ...BASE_FIELDS, },),];
  const calls: string[] = [];
  function current(): UiState {
    return states.at(-1) as UiState;
  }
  function log(patch: StatePatch,): UiState {
    const next = {
      ...current(),
      ...patch,
      seq: current().seq + 1,
    } as UiState;
    states.push(next,);
    return next;
  }
  const session = {
    async last() {
      return current();
    },
    async seq() {
      return current().seq;
    },
    async shot(name: string,) {
      calls.push(`shot ${name}`,);
      return `/scratch/${name}.png`;
    },
    async down(key: string,) {
      calls.push(`down ${key}`,);
    },
    async up(key: string,) {
      calls.push(`up ${key}`,);
    },
    async chord({ mods, key, }: { readonly key: string; readonly mods: readonly string[]; },) {
      calls.push(`chord ${mods.join('+',)}+${key}`,);
      if ((mods.length === 1) && (mods[0] === 'alt') && (key === '2'))
        log({ focus: 'track-list', },);
    },
    async waitState(wait: WaitForState,) {
      calls.push(`wait ${wait.what}`,);
      const result = handleWaitState({
        wait,
        current,
        log,
      },);
      if (result !== 'no state')
        return result;
      throw new CheckFailureError(`timed out waiting for ${wait.what}`,);
    },
  };
  return {
    calls,
    session: session as unknown as Session,
  };
}

/**
 A stand-in session for the list checks, with a scripted state wait that fails.
 
 @param failWaitAt - the `what` of the state wait that times out
 
 @returns the session, its calls and the current state
 
 @example
 ```ts
 const stand = listsStandIn({ failWaitAt: 'the folder list', },);
 ```
 */
function listsStandIn(
  { failWaitAt, }: { readonly failWaitAt: string; },
): {
  readonly calls: string[];
  readonly current: () => UiState;
  readonly session: Session;
} {
  const states: UiState[] = [decodeUiState({ ...BASE_FIELDS, },),];
  const calls: string[] = [];
  function current(): UiState {
    return states.at(-1) as UiState;
  }
  function log(patch: StatePatch,): UiState {
    const next = {
      ...current(),
      ...patch,
      seq: current().seq + 1,
    } as UiState;
    states.push(next,);
    return next;
  }
  const session = {
    async last() {
      return current();
    },
    async seq() {
      return current().seq;
    },
    async ok(line: string,) {
      calls.push(`ok ${line}`,);
    },
    async tap(key: string,) {
      calls.push(`tap ${key}`,);
      if (key === 'z')
        log({ ring_folder: 'Zzz Tones', },);
      if (key === 'enter')
        log({ folder: 'Zzz Tones', },);
    },
    async chord({ mods, key, }: { readonly key: string; readonly mods: readonly string[]; },) {
      calls.push(`chord ${mods.join('+',)}+${key}`,);
      if ((mods.length === 1) && (mods[0] === 'alt') && (key === '1'))
        log({ focus: 'folder-list', },);
    },
    async type(text: string,) {
      calls.push(`type ${text}`,);
    },
    async down(key: string,) {
      calls.push(`down ${key}`,);
    },
    async up(key: string,) {
      calls.push(`up ${key}`,);
    },
    async waitState(wait: WaitForState,) {
      calls.push(`wait ${wait.what}`,);
      if (wait.what === failWaitAt)
        throw new CheckFailureError(`timed out waiting for ${wait.what}`,);
      const state = current();
      if (((wait.after ?? 0) < state.seq) && wait.predicate(state,))
        return state;
      throw new CheckFailureError(`timed out waiting for ${wait.what}`,);
    },
  };
  return {
    calls,
    current,
    session: session as unknown as Session,
  };
}

/**
 A stand-in session for a playback mode check that answers the first mode chord with a wrong mode.
 
 @param options - the chord that starts the mode change and the wrong mode it reaches
 
 @returns the session, its calls and the current state
 
 @example
 ```ts
 const stand = modeStandIn({ mods: ['ctrl',], key: 'm', wrongMode: 3, },);
 ```
 */
function modeStandIn(
  { mods, key, wrongMode, }: {
    readonly key: string;
    readonly mods: readonly string[];
    readonly wrongMode: number;
  },
): {
  readonly calls: string[];
  readonly current: () => UiState;
  readonly session: Session;
} {
  const states: UiState[] = [decodeUiState({ ...BASE_FIELDS, },),];
  const calls: string[] = [];
  function current(): UiState {
    return states.at(-1) as UiState;
  }
  function log(patch: StatePatch,): UiState {
    const next = {
      ...current(),
      ...patch,
      seq: current().seq + 1,
    } as UiState;
    states.push(next,);
    return next;
  }
  const triggerChord = `${mods.join('+',)}+${key}`;
  const session = {
    async last() {
      return current();
    },
    async seq() {
      return current().seq;
    },
    async chord(given: { readonly key: string; readonly mods: readonly string[]; },) {
      const chord = `${given.mods.join('+',)}+${given.key}`;
      calls.push(`chord ${chord}`,);
      if (chord === triggerChord)
        log({ mode: wrongMode, },);
      else if (chord === 'ctrl+shift+2')
        log({ mode: 1, },);
    },
    async waitState(wait: WaitForState,) {
      calls.push(`wait ${wait.what}`,);
      const state = current();
      if (((wait.after ?? 0) < state.seq) && wait.predicate(state,))
        return state;
      throw new CheckFailureError(`timed out waiting for ${wait.what}`,);
    },
  };
  return {
    calls,
    current,
    session: session as unknown as Session,
  };
}

/**
 A stand-in session for the menu placement checks, with a track menu that opens at a right click and closes with
 Escape.
 
 @param options - whether the menu starts open, whether it opens at the wrong position, and whether a right click on
 an open menu does nothing as it does in the defect the checks guard against
 
 @returns the session, its calls and the current state
 
 @example
 ```ts
 const stand = menuStandIn({ initiallyOpen: true, wrongPlacement: false, ignoreClickWhenOpen: true, },);
 ```
 */
function menuStandIn(
  { initiallyOpen, wrongPlacement, ignoreClickWhenOpen, }: {
    readonly ignoreClickWhenOpen: boolean;
    readonly initiallyOpen: boolean;
    readonly wrongPlacement: boolean;
  },
): {
  readonly calls: string[];
  readonly current: () => UiState;
  readonly session: Session;
} {
  const states: UiState[] = [
    decodeUiState({
      ...BASE_FIELDS,
      ...initiallyOpen ? { menu_open: true, menu_width: 320, } : {},
    },),
  ];
  const calls: string[] = [];
  function current(): UiState {
    return states.at(-1) as UiState;
  }
  function log(patch: StatePatch,): UiState {
    const next = {
      ...current(),
      ...patch,
      seq: current().seq + 1,
    } as UiState;
    states.push(next,);
    return next;
  }
  const session = {
    async last() {
      return current();
    },
    async seq() {
      return current().seq;
    },
    async shot(name: string,) {
      calls.push(`shot ${name}`,);
      return `/scratch/${name}.png`;
    },
    async click({ x, y, button, }: { readonly button?: string; readonly x: number; readonly y: number; },) {
      calls.push(`click ${x} ${y} ${button ?? 'left'}`,);
      if (button !== 'right')
        return;
      if (current().menu_open && ignoreClickWhenOpen)
        return;
      log({
        menu_open: true,
        menu_width: 320,
        menu_x: wrongPlacement
          ? x - 50
          : Math.min(x, WIDE_WINDOW.width - 320,),
        menu_y: y,
      },);
    },
    async tap(key: string,) {
      calls.push(`tap ${key}`,);
      if ((key === 'escape') && current().menu_open)
        log({ menu_open: false, },);
    },
    async waitState(wait: WaitForState,) {
      calls.push(`wait ${wait.what}`,);
      const state = current();
      if (((wait.after ?? 0) < state.seq) && wait.predicate(state,))
        return state;
      throw new CheckFailureError(`timed out waiting for ${wait.what}`,);
    },
  };
  return {
    calls,
    current,
    session: session as unknown as Session,
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: 'badges checks release held modifiers on a failing path',
      children: [
        it({
          name: 'releases Ctrl when the badges never appear after it was pressed',
          fn: async ({ expect, }) => {
            const stand = badgeStandIn(() => 'no state',);
            const { bodies, recorder, } = captureBodies();
            await checkBadges({
              context: { recorder, } as unknown as RunContext,
              session: stand.session,
            },);
            const body = nonNullishOrThrow(bodies.get('badges/after-300ms',),);
            const caught = await failureOf(body,);
            expect(caught,).toBeInstanceOf(CheckFailureError,);
            expect(stand.calls,).toContain('down ctrl',);
            expect(stand.calls,).toContain('up ctrl',);
          },
          timeout: 30_000,
        },),
        it({
          name: 'releases Ctrl and Shift when the narrowed badge expectation fails after Shift went down',
          fn: async ({ expect, }) => {
            const stand = badgeStandIn(({ wait, log, }) => {
              if (wait.what === 'Ctrl badges')
                return log({ badges: ['search=Search',], },);
              if (wait.what === 'Ctrl+Shift badges')
                return log({ badges: ['mode-repeat=Repeat', 'search=Search',], },);
              return 'no state';
            },);
            const { bodies, recorder, } = captureBodies();
            await checkBadges({
              context: { recorder, } as unknown as RunContext,
              session: stand.session,
            },);
            const body = nonNullishOrThrow(bodies.get('badges/narrow-with-shift',),);
            const caught = await failureOf(body,);
            expect(caught,).toBeInstanceOf(CheckFailureError,);
            expect(stand.calls,).toContain('down ctrl',);
            expect(stand.calls,).toContain('down shift',);
            expect(stand.calls,).toContain('up shift',);
            expect(stand.calls,).toContain('up ctrl',);
          },
        },),
        it({
          name: 'releases Alt when the Alt badges never appear',
          fn: async ({ expect, }) => {
            const stand = badgeStandIn(() => 'no state',);
            const { bodies, recorder, } = captureBodies();
            await checkBadges({
              context: { recorder, } as unknown as RunContext,
              session: stand.session,
            },);
            const body = nonNullishOrThrow(bodies.get('badges/alt',),);
            const caught = await failureOf(body,);
            expect(caught,).toBeInstanceOf(CheckFailureError,);
            expect(stand.calls,).toContain('down alt',);
            expect(stand.calls,).toContain('up alt',);
          },
        },),
        it({
          name: 'releases Ctrl when the badge click-through check fails after Ctrl went down',
          fn: async ({ expect, }) => {
            const stand = badgeStandIn(({ wait, current, }) => {
              if (wait.what === 'the track list')
                return current();
              return 'no state';
            },);
            const { bodies, recorder, } = captureBodies();
            await checkBadges({
              context: { recorder, } as unknown as RunContext,
              session: stand.session,
            },);
            const body = nonNullishOrThrow(bodies.get('badges/no-pointer-input',),);
            const caught = await failureOf(body,);
            expect(caught,).toBeInstanceOf(CheckFailureError,);
            expect(stand.calls,).toContain('down ctrl',);
            expect(stand.calls,).toContain('up ctrl',);
          },
        },),
      ],
    },),

    describe({
      name: 'list checks put back the window size and Ctrl on a failing path',
      children: [
        it({
          name: 'releases Ctrl when reading the state after a scroll fails after Ctrl went down',
          fn: async ({ expect, }) => {
            const stand = listsStandIn({ failWaitAt: 'a state line after the scroll settled', },);
            const { bodies, recorder, } = captureBodies();
            await checkLists({
              context: { recorder, } as unknown as RunContext,
              session: stand.session,
            },);
            const body = nonNullishOrThrow(bodies.get('lists/picker-follows-search-result',),);
            const caught = await failureOf(body,);
            expect(caught,).toBeInstanceOf(CheckFailureError,);
            expect(stand.calls,).toContain('down ctrl',);
            expect(stand.calls,).toContain('up ctrl',);
          },
          timeout: 30_000,
        },),
        it({
          name: 'restores the wide window height when the picker check fails after shrinking it',
          fn: async ({ expect, }) => {
            const stand = listsStandIn({ failWaitAt: 'the folder list', },);
            const { bodies, recorder, } = captureBodies();
            await checkLists({
              context: { recorder, } as unknown as RunContext,
              session: stand.session,
            },);
            const body = nonNullishOrThrow(bodies.get('lists/picker-follows-search-result',),);
            const caught = await failureOf(body,);
            expect(caught,).toBeInstanceOf(CheckFailureError,);
            expect(stand.calls,).toContain(`ok resize ${WIDE_WINDOW.width} 400`,);
            expect(stand.calls,).toContain(`ok resize ${WIDE_WINDOW.width} ${WIDE_WINDOW.height}`,);
          },
          timeout: 30_000,
        },),
      ],
    },),

    describe({
      name: 'playback mode checks restore in-order mode on a failing path',
      children: [
        it({
          name: 'restores the in-order mode when Ctrl+M reaches the wrong mode and the wait times out',
          fn: async ({ expect, }) => {
            const stand = modeStandIn({
              mods: ['ctrl',],
              key: 'm',
              wrongMode: 3,
            },);
            const { bodies, recorder, } = captureBodies();
            await checkPlayback({
              context: {
                recorder,
                sink: {},
              } as unknown as RunContext,
              session: stand.session,
            },);
            const body = nonNullishOrThrow(bodies.get('mode/ctrl-m',),);
            const caught = await failureOf(body,);
            expect(caught,).toBeInstanceOf(CheckFailureError,);
            expect(stand.current().mode,).toBe(1,);
            expect(stand.calls,).toContain('chord ctrl+shift+2',);
          },
        },),
        it({
          name: 'restores the in-order mode when the Ctrl+Shift digit mode check fails in its first step',
          fn: async ({ expect, }) => {
            const stand = modeStandIn({
              mods: ['ctrl', 'shift',],
              key: '1',
              wrongMode: 2,
            },);
            const { bodies, recorder, } = captureBodies();
            await checkPlayback({
              context: {
                recorder,
                sink: {},
              } as unknown as RunContext,
              session: stand.session,
            },);
            const body = nonNullishOrThrow(bodies.get('mode/ctrl-shift-digits',),);
            const caught = await failureOf(body,);
            expect(caught,).toBeInstanceOf(CheckFailureError,);
            expect(stand.current().mode,).toBe(1,);
            expect(stand.calls,).toContain('chord ctrl+shift+2',);
          },
        },),
      ],
    },),

    describe({
      name: 'menu placement checks close the track menu on every path',
      children: [
        it({
          name: 'shortcut-hints-fit closes a menu a check before left open before right-clicking',
          fn: async ({ expect, }) => {
            const stand = menuStandIn({
              initiallyOpen: true,
              wrongPlacement: false,
              ignoreClickWhenOpen: true,
            },);
            const { bodies, recorder, } = captureBodies();
            await checkMenuPlacement({
              context: { recorder, } as unknown as RunContext,
              session: stand.session,
            },);
            const body = nonNullishOrThrow(bodies.get('menu/shortcut-hints-fit',),);
            const detail = await body();
            expect(detail,).toContain('320 px wide',);
            expect(stand.current().menu_open,).toBe(false,);
            expect(stand.calls,).toContain('tap escape',);
          },
        },),
        it({
          name: 'opens-at-pointer closes a menu a check before left open before right-clicking',
          fn: async ({ expect, }) => {
            const stand = menuStandIn({
              initiallyOpen: true,
              wrongPlacement: false,
              ignoreClickWhenOpen: true,
            },);
            const { bodies, recorder, } = captureBodies();
            await checkMenuPlacement({
              context: { recorder, } as unknown as RunContext,
              session: stand.session,
            },);
            const body = nonNullishOrThrow(bodies.get('menu/opens-at-pointer',),);
            const detail = await body();
            expect(detail,).toContain('click 520,80',);
            expect(stand.current().menu_open,).toBe(false,);
          },
        },),
        it({
          name: 'opens-at-pointer closes the menu it opened when its position expectation fails',
          fn: async ({ expect, }) => {
            const stand = menuStandIn({
              initiallyOpen: false,
              wrongPlacement: true,
              ignoreClickWhenOpen: true,
            },);
            const { bodies, recorder, } = captureBodies();
            await checkMenuPlacement({
              context: { recorder, } as unknown as RunContext,
              session: stand.session,
            },);
            const body = nonNullishOrThrow(bodies.get('menu/opens-at-pointer',),);
            const caught = await failureOf(body,);
            expect(caught,).toBeInstanceOf(CheckFailureError,);
            expect(stand.current().menu_open,).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);

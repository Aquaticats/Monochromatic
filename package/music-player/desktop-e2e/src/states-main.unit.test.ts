/**
 Tests for the main states checks: the in-order check starts playback itself when nothing plays, so it passes alone
 under the filter.
 
 @module
 */

import { nonNullishOrThrow, } from '@monochromatic-dev/or-throw-core/ts';
import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import type { RunContext, } from './context.ts';
import { CheckFailureError, } from './errors.ts';
import type {
  CheckBody,
  Recorder,
} from './recorder.ts';
import type { Session, } from './session.ts';
import { FIRST_FOLDER_TRACK, } from './states-conditions.ts';
import { checkMainLibrary, } from './states-main.ts';
import {
  decodeUiState,
  NO_INDEX,
  type UiState,
} from './ui-state.ts';
import type { WaitForState, } from './ui-state-log.ts';

/**
 Fields of a stand-in state before a test replaces them: the first folder of the main library is shown in the wide
 layout, ready to play, with nothing current.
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
  text_size_folder_name_px: 14,
  text_size_group_heading_px: 20,
  text_size_pane_title_px: 20,
  text_size_track_title_px: 14,
  track_scroll: 0,
  unfolded: true,
  zone: 'surface',
} as const;

/**
 A stand-in for the app on the main library: the states it logged, the keys it received, and the folder playing out.
 */
type StandIn = {
  readonly keys: readonly string[];
  readonly session: Session;
};

/**
 Builds the stand-in app.
 
 @param playing - the track current and playing at the start, or null when nothing plays
 
 @returns the stand-in session and the keys it receives
 
 @example
 ```ts
 const stand = standIn({ currentIndex: NO_INDEX, },);
 ```
 */
function standIn(
  {
    currentIndex,
    playing,
  }: {
    readonly currentIndex: number;
    readonly playing: boolean;
  },
): StandIn {
  /**
   Every state the stand-in logged, oldest first.
   */
  const states: UiState[] = [
    decodeUiState({
      ...BASE_FIELDS,
      current_index: currentIndex,
      playing,
    },),
  ];

  /**
   Every key the stand-in received.
   */
  const keys: string[] = [];

  /**
   The latest state, which is the state the stand-in is in.
   
   @returns the latest state
   */
  function current(): UiState {
    return states.at(-1) as UiState;
  }

  /**
   Logs one state over the current one.
   
   @param over - the changed state
   */
  function log(over: (state: UiState,) => UiState,): void {
    states.push({
      ...over(current(),),
      seq: states.length + 1,
    },);
  }

  /**
   The state the folder reaches next while it plays out: the second track after the first, then the stop with the
   first track loaded again.
   
   @param state - the state the folder is in
   
   @returns the next state, or undefined when it plays no further
   */
  function nextState(state: UiState,) {
    if (state.playing && (state.current_index === FIRST_FOLDER_TRACK)) {
      return {
        ...state,
        current_index: FIRST_FOLDER_TRACK + 1,
      };
    }
    if (state.playing && (state.current_index === (FIRST_FOLDER_TRACK + 1))) {
      return {
        ...state,
        current_index: FIRST_FOLDER_TRACK,
        playing: false,
        position: 0,
      };
    }
    return undefined;
  }

  const session = {
    async last() {
      return current();
    },
    async seq() {
      return current().seq;
    },
    async tap(key: string,) {
      keys.push(key,);
      if ((key === 'space') && current().playing) {
        log(function paused(state,): UiState {
          return {
            ...state,
            playing: false,
          };
        },);
        return;
      }
      if (key === 'space') {
        log(function started(state,): UiState {
          return {
            ...state,
            current_index: state.current_index === NO_INDEX
              ? FIRST_FOLDER_TRACK
              : state.current_index,
            playing: true,
            position: 0,
          };
        },);
      }
    },
    async waitState({ after, predicate, what, }: WaitForState,) {
      /**
       The first state newer than the sequence number that satisfies the predicate.
       
       @returns that state, or undefined when none does
       */
      function match() {
        return states.find(function newerAndWanted(state,): boolean {
          return ((after ?? 0) < state.seq) && predicate(state,);
        },);
      }

      const direct = match();
      if (direct !== undefined)
        return direct;
      const next = nextState(current(),);
      if (next !== undefined) {
        log(() => next,);
        const advanced = match();
        if (advanced !== undefined)
          return advanced;
      }
      throw new CheckFailureError(`timed out waiting for ${what}`,);
    },
  };

  return {
    keys,
    session: session as unknown as Session,
  };
}

/**
 Captures the check bodies the checks record, without running them.
 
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
    setGroup() {},
  } as unknown as Recorder;
  return {
    bodies,
    recorder,
  };
}

await describe({
  name: checkMainLibrary.name,
  children: [
    it({
      name: 'starts the folder playing when nothing plays, so the in-order check passes when run alone',
      fn: async ({ expect, }) => {
        const { bodies, recorder, } = captureBodies();
        const stand = standIn({
          currentIndex: NO_INDEX,
          playing: false,
        },);
        await checkMainLibrary({
          context: { recorder, } as unknown as RunContext,
          session: stand.session,
        });
        /**
         The body of the in-order check.
         */
        const body = nonNullishOrThrow(bodies.get('states/in-order-stops',),);
        /**
         The detail the check returns when it holds.
         */
        const detail = await body();
        expect(detail,).toContain('played again at track',);
        expect(stand.keys,).toEqual(['space', 'space',],);
      },
    },),
    it({
      name: 'leaves the playing second track alone, so the guard never pauses the folder it waits on',
      fn: async ({ expect, }) => {
        const { bodies, recorder, } = captureBodies();
        const stand = standIn({
          currentIndex: FIRST_FOLDER_TRACK + 1,
          playing: true,
        },);
        await checkMainLibrary({
          context: { recorder, } as unknown as RunContext,
          session: stand.session,
        });
        /**
         The body of the in-order check.
         */
        const body = nonNullishOrThrow(bodies.get('states/in-order-stops',),);
        /**
         The detail the check returns when it holds.
         */
        const detail = await body();
        expect(detail,).toContain('stopped at track',);
        expect(stand.keys,).toEqual(['space',],);
      },
    },),
  ],
},);

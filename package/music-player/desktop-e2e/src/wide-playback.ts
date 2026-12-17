/**
 Checks of the wide session about playing: Enter on a row twice, the private-sink proof, Space, the four modes, and the
 next and previous track chords.
 
 @example
 ```ts
 import { checkPlayback, } from './wide-playback.ts';
 
 await checkPlayback({ context, session, },);
 ```
 
 @packageDocumentation
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  chordKeys,
  focusIs,
  isPaused,
  isPlaying,
  tapKey,
} from './actions.ts';
import type { RunContext, } from './context.ts';
import {
  CheckFailureError,
  expect,
} from './errors.ts';
import { currentRouting, } from './pipewire.ts';
import { pollUntil, } from './poll.ts';
import {
  press,
  tabTo,
} from './press.ts';
import type { Session, } from './session.ts';
import {
  NO_INDEX,
  type UiState,
} from './ui-state.ts';
import { checkPlaybackModesAndTracks, } from './wide-playback-modes.ts';

/**
 How many times the app's streams are looked for in the PipeWire graph.
 */
const ROUTING_LOOKS = 30;

/**
 Pause between two looks at the PipeWire graph.
 */
const ROUTING_PAUSE_MS = 300;

/**
 Wait that lets a double toggle show itself after a single key press.
 */
const DOUBLE_TOGGLE_WAIT_MS = 600;

/**

 Condition: a track is selected and playing.
 
 @param state - a state of the app
 
 @returns whether a track plays
 
 @example
 ```ts
 isTrackPlaying(state,);
 ```
 */
function isTrackPlaying(state: UiState,): boolean {
  return (state.current_index !== NO_INDEX) && state.playing;
}

/**
 Records the play, audio, mode and track checks of the wide session.
 
 @param context - the run's context
 
 @param session - the wide session
 
 @example
 ```ts
 await checkPlayback({ context, session, },);
 ```
 */
export async function checkPlayback(
  {
    context,
    session,
  }: {
    readonly context: RunContext;
    readonly session: Session;
  },
): Promise<void> {
  /**
   The recorder and the private sink of the run.
   */
  const {
    recorder,
    sink,
  } = context;
  recorder.setGroup('playback',);
  await recorder.check({
    id: 'play/enter-plays-row',
    title: 'Alt+2 then Enter selects the row under the ring, and Enter again plays it (D124)',
    body: async function enterPlaysRow(): Promise<string> {
      await press({
        session,
        act: chordKeys({
          mods: ['alt',],
          key: '2',
        },),
        until: focusIs('track-list',),
        what: 'the track list',
      },);

      /**
       Title of the row under the ring.
       */
      const ring = (await session.last()).ring_track_title;

      /**
       Index of the row under the ring.
       */
      const ringIndex = (await session.last()).ring_track;

      // A row that is not the selected track is only selected by the first Enter, and paused; the second Enter plays it.
      if ((await session.last()).current_index !== ringIndex) {
        await press({
          session,
          act: tapKey('enter',),
          until: function rowIsSelectedAndPaused(state: UiState,): boolean {
            return (state.current_index === ringIndex) && (!state.playing);
          },
          what: 'the row selected and paused',
        },);
      }

      /**
       The state once the selected row plays.
       */
      const state = (await session.last()).playing
        ? await session.last()
        : await press({
          session,
          act: tapKey('enter',),
          until: isTrackPlaying,
          what: 'a playing track',
        },);
      return `ring on "${ring}", now playing index ${state.current_index}, duration ${state.duration
        .toFixed(0,)} s`;
    },
  },);
  await recorder.check({
    id: 'audio/private-sink',
    title: 'playback goes to the private null sink (node id) and nowhere else',
    body: async function playbackGoesToPrivateSink(): Promise<string> {
      /**
       The latest routing description.
       */
      const seen = { detail: '', };

      /**
       One look at the app's streams and links; a stream linked elsewhere ends the run.
       
       @returns whether the app has a link to the private sink
       */
      async function lookAtRouting(): Promise<boolean> {
        /**
         Streams and links of the app.
         */
        const routing = await currentRouting({
          appPid: session.appPid(),
          sink,
        },);
        seen.detail = routing.detail;
        return routing.linked > 0;
      }

      /**
       Whether a link showed up in time.
       */
      const linked = await pollUntil({
        attempts: ROUTING_LOOKS,
        intervalMs: ROUTING_PAUSE_MS,
        order: 'check-then-wait',
        check: lookAtRouting,
      },);
      if (!linked)
        throw new CheckFailureError(`the app never linked to the private sink: ${seen.detail}`,);
      return `${seen.detail}; sink node ${sink.nodeId}`;
    },
  },);
  await recorder.verify({
    id: 'play/space-list',
    title: 'Space toggles play and pause in the track list',
    body: async function spaceTogglesInTrackList(): Promise<void> {
      await press({
        session,
        act: tapKey('space',),
        until: isPaused,
        what: 'pause',
      },);
      await press({
        session,
        act: tapKey('space',),
        until: isPlaying,
        what: 'play',
      },);
    },
  },);
  await recorder.verify({
    id: 'play/space-folder-list',
    title: 'Space toggles play and pause in the folder list',
    body: async function spaceTogglesInFolderList(): Promise<void> {
      await press({
        session,
        act: chordKeys({
          mods: ['alt',],
          key: '1',
        },),
        until: focusIs('folder-list',),
        what: 'the folder list',
      },);
      await press({
        session,
        act: tapKey('space',),
        until: isPaused,
        what: 'pause',
      },);
      await press({
        session,
        act: tapKey('space',),
        until: isPlaying,
        what: 'play',
      },);
    },
  },);
  await recorder.verify({
    id: 'play/space-button',
    title: 'Space on the focused Play button presses it once',
    body: async function spacePressesButtonOnce(): Promise<void> {
      await tabTo({
        session,
        label: 'play',
      },);
      await press({
        session,
        act: tapKey('space',),
        until: isPaused,
        what: 'pause',
      },);
      await wait(DOUBLE_TOGGLE_WAIT_MS,);
      expect({
        condition: !(await session.last()).playing,
        message: 'Space toggled twice',
      },);
      await press({
        session,
        act: tapKey('enter',),
        until: isPlaying,
        what: 'play by Enter',
      },);
      await wait(DOUBLE_TOGGLE_WAIT_MS,);
      expect({
        condition: (await session.last()).playing,
        message: 'Enter toggled twice',
      },);
    },
  },);
  await checkPlaybackModesAndTracks({
    recorder,
    session,
  },);
}

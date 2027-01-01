/**
 Creating, rebuilding and controlling the asciinema player.
 
 The player is always created through {@link playerOptions}, which omits every
 autoplay key. Playback starts only from a reader action.
 
 @module
 */

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';

import {
  playerOptions,
} from '../player-options.ts';
import type {
  AsciinemaPlayerEventName,
  AsciinemaPlayerInstance,
  AsciinemaPlayerSource,
} from '../player-types.ts';
import {
  playerFailedMessage,
} from '../messages.ts';
import {
  playerHost,
} from './dom.ts';
import {
  currentTheme,
  state,
} from './state.ts';
import {
  clearCopyStatus,
  setControlsEnabled,
  showEnded,
  showError,
  showPaused,
  showPlaying,
  showReady,
  showSelectedSpeed,
} from './ui.ts';

/**
 Handles the player's play event.
 */
function handlePlay(): void {
  showPlaying();
}

/**
 Handles the player's playing event.
 */
function handlePlaying(): void {
  showPlaying();
}

/**
 Handles the player's pause event.
 */
function handlePause(): void {
  showPaused();
}

/**
 Handles the player's ended event.
 */
function handleEnded(): void {
  showEnded();
}

/**
 Plays the current player, reporting any player failure in the error panel.
 
 @param player - current player instance
 
 @param recordingPath - accepted recording path for the failure message
 */
async function requestPlayback({
  player,
  recordingPath,
}: {
  readonly player: AsciinemaPlayerInstance;
  readonly recordingPath: string;
},): Promise<void> {
  try {
    await player.play();
  }
  catch (error) {
    showError({
      message: playerFailedMessage({
        path: recordingPath,
        detail: caughtValueText(error,),
      },),
    },);
  }
}

/**
 Pauses the current player, reporting any player failure in the error panel.
 
 @param player - current player instance
 
 @param recordingPath - accepted recording path for the failure message
 */
async function requestPause({
  player,
  recordingPath,
}: {
  readonly player: AsciinemaPlayerInstance;
  readonly recordingPath: string;
},): Promise<void> {
  try {
    await player.pause();
  }
  catch (error) {
    showError({
      message: playerFailedMessage({
        path: recordingPath,
        detail: caughtValueText(error,),
      },),
    },);
  }
}

/**
 Toggles playback for the reader's click or key press.
 
 @internal
 */
export async function togglePlayback(): Promise<void> {
  /**
   Current player instance, if a recording is loaded.
   */
  const {
    player,
    path: recordingPath,
  } = state;
  if ((player === undefined) || (recordingPath === undefined)) {
    return;
  }
  if (state.playing) {
    await requestPause({
      player,
      recordingPath,
    },);
    return;
  }
  await requestPlayback({
    player,
    recordingPath,
  },);
}

/**
 Creates a player for a validated cast and wires its lifecycle events.
 
 The options never contain an autoplay key; playback begins only when
 `resumePlaying` is true after a reader-initiated speed or theme rebuild.
 
 @param recordingPath - accepted recording path
 
 @param castText - validated cast text
 
 @param speed - playback speed multiplier
 
 @param startAt - position in seconds to seek to after loading
 
 @param resumePlaying - whether a running recording resumes after a rebuild
 
 @internal
 */
export function createPlayer({
  recordingPath,
  castText,
  speed,
  startAt,
  resumePlaying,
}: {
  readonly recordingPath: string;
  readonly castText: string;
  readonly speed: number;
  readonly startAt: number;
  readonly resumePlaying: boolean;
},): void {
  if ((typeof AsciinemaPlayer) === 'undefined') {
    showError({
      message: playerFailedMessage({
        path: recordingPath,
        detail: 'the player library did not load',
      },),
    },);
    return;
  }
  state.player
    ?.dispose();
  playerHost.replaceChildren();
  /**
   In-memory source so the player never makes its own network request.
   */
  const source: AsciinemaPlayerSource = {
    data: castText,
    parser: 'asciicast',
  };
  /**
   Options with no autoplay key.
   */
  const options = playerOptions({
    theme: currentTheme(),
    speed,
    startAt,
  },);
  /**
   Newly created player instance.
   */
  const player = AsciinemaPlayer.create(
    source,
    playerHost,
    options,
  );
  state.player = player;
  state.speed = speed;
  /**
   Event name and handler pairs registered on the new player.
   */
  const playerEvents: readonly (readonly [
    AsciinemaPlayerEventName,
    () => void
  ])[] = [
    [
      'play',
      handlePlay,
    ],
    [
      'playing',
      handlePlaying,
    ],
    [
      'pause',
      handlePause,
    ],
    [
      'ended',
      handleEnded,
    ],
    [
      'error',
      function handlePlayerError(): void {
        showError({
          message: playerFailedMessage({
            path: recordingPath,
            detail: 'the player could not display the validated recording',
          },),
        },);
      },
    ],
  ];
  for (const [eventName, handler,] of playerEvents) {
    player.addEventListener(
      eventName,
      handler,
    );
  }
  showSelectedSpeed({ speed, },);
  setControlsEnabled({ enabled: true, },);
  clearCopyStatus();
  showReady();
  if (resumePlaying) {
    void requestPlayback({
      player,
      recordingPath,
    },);
  }
}

/**
 Rebuilds the player at a new speed or theme while keeping its position and
 whether it was playing.
 
 @param speed - new speed multiplier
 
 @param resumePlaying - whether playback continues after the rebuild
 */
function rebuildPlayer({
  speed,
  resumePlaying,
}: {
  readonly speed: number;
  readonly resumePlaying: boolean;
},): void {
  /**
   Player, recording path and cast text current when the rebuild begins.
   */
  const {
    player,
    path: recordingPath,
    castText,
  } = state;
  if ((recordingPath === undefined) || (castText === undefined)) {
    return;
  }
  /**
   Playback position preserved across the rebuild.
   */
  const startAt = player === undefined ? 0 : player.getCurrentTime();
  state.player
    ?.dispose();
  delete state.player;
  createPlayer({
    recordingPath,
    castText,
    speed,
    startAt,
    resumePlaying,
  },);
}

/**
 Changes the playback speed by rebuilding the player, since asciinema-player
 3.19.0 takes its speed only at creation.
 
 @param speed - new playback speed multiplier
 
 @internal
 */
export function changeSpeed({ speed, }: {
  readonly speed: number;
},): void {
  /**
   Whether playback continues after the rebuild.
   */
  const { playing: resumePlaying, } = state;
  state.speed = speed;
  rebuildPlayer({
    speed,
    resumePlaying,
  },);
}

/**
 Rebuilds a displayed player after the viewer's colour scheme changes.
 
 @internal
 */
export function rebuildForColorScheme(): void {
  if (state.player === undefined) {
    return;
  }
  /**
   Whether playback continues after the theme rebuild.
   */
  const {
    playing: resumePlaying,
    speed,
  } = state;
  rebuildPlayer({
    speed,
    resumePlaying,
  },);
}

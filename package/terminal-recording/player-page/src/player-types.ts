/**
 Minimal types for the vendored asciinema-player standalone library.
 
 The shape matches `index.d.ts` of asciinema-player 3.19.0 for the parts this
 page calls, as read from the pinned release's package tarball.
 
 @module
 */

import type {
  PlayerOptions,
} from './player-options.ts';

/**
 Source passed to the player; an in-memory cast never fetches again.
 */
export type AsciinemaPlayerSource = {
  /**
   Complete validated cast text held by the page.
   */
  readonly data: string;
  /**
   Parser name for asciicast JSONL.
   */
  readonly parser: 'asciicast';
};

/**
 Event names the page listens to.
 */
export type AsciinemaPlayerEventName = 'play' | 'playing' | 'pause' | 'ended' | 'error';

/**
 Player instance returned by `AsciinemaPlayer.create`.
 */
export type AsciinemaPlayerInstance = {
  /**
   Removes the player DOM and stops its work.
   */
  readonly dispose: () => void;
  /**
   Current playback position in seconds.
   */
  readonly getCurrentTime: () => number;
  /**
   Starts playback.
   */
  readonly play: () => Promise<unknown>;
  /**
   Pauses playback.
   */
  readonly pause: () => Promise<unknown>;
  /**
   Seeks to a position, percentage or marker.
   */
  readonly seek: (location: string | number) => Promise<unknown>;
  /**
   Registers one playback lifecycle listener.
   */
  readonly addEventListener: (
    eventName: AsciinemaPlayerEventName,
    handler: () => void
  ) => void;
};

/**
 Standalone player library exposed by the vendor script.
 */
export type AsciinemaPlayerLibrary = {
  /**
   Creates a player inside the host element.
   */
  readonly create: (
    source: AsciinemaPlayerSource,
    container: HTMLElement,
    options?: PlayerOptions,
  ) => AsciinemaPlayerInstance;
};

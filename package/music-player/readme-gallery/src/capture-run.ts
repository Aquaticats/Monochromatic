/**
 What a capture run passes between its own parts: where its artifacts go, how long its waits are, and what one shot
 produced.

 These are the names and bounds two modules share, kept here so neither of them has to import the other.

 @example
 ```ts
 import { PNG_DIRECTORY, } from './capture-run.ts';
 ```

 @packageDocumentation
 */

/**
 Directory that holds the gallery library below the run's output root.
 */
export const LIBRARY_DIRECTORY = 'library';

/**
 Directory of the loose-only library below the run's output root.
 */
export const LOOSE_LIBRARY_DIRECTORY = 'loose-library';

/**
 Directory of the empty library below the run's output root.
 */
export const EMPTY_LIBRARY_DIRECTORY = 'empty-library';

/**
 Directory the raw compositor screenshots go into, below the run's output root.
 */
export const RAW_SHOTS_DIRECTORY = 'shots';

/**
 Directory the stripped PNGs go into, below the run's output root.
 */
export const PNG_DIRECTORY = 'png';

/**
 Base directory of the sessions, below the run's output root: the logs, the control sockets and the scratch XDG
 directories of every session.
 */
export const SESSION_DIRECTORY = 'sessions';

/**
 Directory the sessions share for the app's own data, which holds its peak cache. Sharing it means the library is
 measured once by the first session and every later session reads the cached decisions, as the recorded captures did.
 */
export const SHARED_DATA_DIRECTORY = 'shared-data';

/**
 Milliseconds a wait on a log marker is given. The app's warming sweep measures every track of the gallery library
 before its rows show a peak, which is the longest thing a capture waits for.
 */
export const LOG_WAIT_MS = 900_000;

/**
 How often a wait on a log marker reads the log.
 */
export const LOG_POLL_MS = 500;

/**
 Milliseconds the routing proof waits for the app's stream to appear after playback starts.
 */
export const ROUTING_WAIT_MS = 20_000;

/**
 How often the routing proof asks PipeWire again.
 */
export const ROUTING_POLL_MS = 200;

/**
 What a capture needs to know: where the app is and where its files go.
 */
export type CaptureRequest = {
  /**
   Directory of the desktop app, which holds `target/release/music-player`.
   */
  readonly appDir: string;
  /**
   Session label to run alone, or the empty string to run every session.
   */
  readonly only: string;
  /**
   Directory every artifact of the capture goes below.
   */
  readonly outRoot: string;
};

/**
 One PNG a session produced.

 The image it belongs to is named rather than carried, so this type names no other module's type and the run's parts
 never import each other in a loop.
 */
export type CapturedPng = {
  /**
   The image's name without an extension, which the capture table finds it by.
   */
  readonly name: string;
  /**
   The PNG file the shot was written to.
   */
  readonly file: string;
};

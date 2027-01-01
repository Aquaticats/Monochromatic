/**
 The small and large scratch libraries the music-folder-cache session runs the app on.

 The small library has one top-level folder so the player always shows its five rows; the large library holds more
 hard links to one short tone than the player's write-while-measuring count threshold plus a margin, so the first
 levels written into the facts file while measuring leave thousands of tracks still to measure.

 @example
 ```ts
 import { buildSmallLibrary, } from './music-folder-cache-library.ts';

 const built = await buildSmallLibrary('/work/base/music-folder-cache-library',);
 ```

 @packageDocumentation
 */

/* oxlint-disable eslint/no-magic-numbers -- Fixed byte widths and format offsets come from the appended-record format, beside the named header constants. */




import {
  link,
  mkdir,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { waveBytes, } from './library.ts';

/**
 Folder the small library has, whose name the app shows.
 */
export const SMALL_LIBRARY_FOLDER = 'Album';

/**
 One known track of the small library.
 */
export type SmallLibraryTrack = {
  readonly hertz: number;
  readonly name: string;
  readonly seconds: number;
  readonly title: string;
};

/**
 The five tracks the small library starts with; `02 Two.wav` is replaced and `03 Three.wav` removed in step 3.
 */
export const SMALL_LIBRARY_TRACKS: readonly SmallLibraryTrack[] = [
  {
    name: '01 One.wav',
    title: 'One',
    seconds: 1,
    hertz: 262,
  },
  {
    name: '02 Two.wav',
    title: 'Two',
    seconds: 2,
    hertz: 294,
  },
  {
    name: '03 Three.wav',
    title: 'Three',
    seconds: 3,
    hertz: 330,
  },
  {
    name: '04 Four.wav',
    title: 'Four',
    seconds: 4,
    hertz: 349,
  },
  {
    name: '05 Five.wav',
    title: 'Five',
    seconds: 5,
    hertz: 392,
  },
];

/**
 Name of the track replaced under the same name in step 3.
 */
export const REPLACED_TRACK_NAME = '02 Two.wav';

/**
 Relative path of the added track in step 3.
 */
export const ADDED_TRACK_NAME = '06 Added.wav';

/**
 Seconds of the tone that replaces `02 Two.wav` in step 3.
 */
export const REPLACED_TWO_SECONDS = 6;

/**
 Hertz of the tone that replaces `02 Two.wav` in step 3.
 */
export const REPLACED_TWO_HERTZ = 440;

/**
 Name of the track removed in step 3.
 */
export const REMOVED_TRACK_NAME = '03 Three.wav';

/**
 Number of measured levels the player lets wait before it writes them into the music folder's facts file while it
 measures: more waiting levels than this make a write due (`WRITE_AFTER_WAITING_LEVELS` in
 `package/music-player/truepeak-core/src/music_folder_library/when_a_write_is_due.rs`, 2027-01-01).
 */
export const LEVELS_WAITING_BEFORE_A_WRITE_WHILE_MEASURING = 32_768;

/**
 Tracks the SIGKILL step's library must still leave unmeasured when the player's first write while measuring becomes
 due, so the SIGKILL lands in the middle of the sweep whatever the machine's speed.
 */
export const KILL_LIBRARY_TRACKS_LEFT_AT_FIRST_WRITE = 12_000;

/**
 Number of tracks the SIGKILL step's library holds: the count threshold's levels plus the one that makes the write due,
 then the margin that is still unmeasured when that write lands.
 */
export const KILL_LIBRARY_TRACKS: number = LEVELS_WAITING_BEFORE_A_WRITE_WHILE_MEASURING + 1
  + KILL_LIBRARY_TRACKS_LEFT_AT_FIRST_WRITE;

/**
 Seconds of the shared tone the SIGKILL step's library links.

 Each track is a hard link to this one tone, so every track still decodes its own level while the shared file stays
 short; five seconds keeps the sweep of every track to seconds rather than minutes under the session's four-core CPU
 allowance, which gives the kill margin hundreds of times the poll interval.
 */
export const KILL_TONE_SECONDS = 5;

/**
 Hertz of the shared tone the SIGKILL step's library links.
 */
const KILL_TONE_HERTZ = 330;

/**
 Builds the small library with its one `Album` folder and five tracks, replacing any earlier files there.
 
 @param library - folder the library goes into
 
 @returns the library folder and the relative paths of its five tracks
 
 @example
 ```ts
 const built = await buildSmallLibrary('/work/base/library',);
 ```
 */
export async function buildSmallLibrary(library: string,): Promise<{
  readonly library: string;
  readonly paths: readonly string[];
}> {
  await rm(
    library,
    {
      recursive: true,
      force: true,
    },
  );
  /**
   Folder holding the tracks; its name is what the app shows in the track pane.
   */
  const album = join(
    library,
    SMALL_LIBRARY_FOLDER,
  );
  await mkdir(
    album,
    { recursive: true, },
  );
  await Promise.all(SMALL_LIBRARY_TRACKS.map(function writeTrack(track,): Promise<void> {
    return writeFile(
      join(
        album,
        track.name,
      ),
      waveBytes({
        seconds: track.seconds,
        hertz: track.hertz,
      },),
    );
  },),);
  return {
    library,
    paths: SMALL_LIBRARY_TRACKS.map(function pathOf(track,): string {
      return `${SMALL_LIBRARY_FOLDER}/${track.name}`;
    },),
  };
}

/**
 Builds a library for the SIGKILL step: one folder with many hard links to one short tone.
 
 @param library - folder the library goes into
 
 @returns the library folder and the number of tracks it holds
 
 @example
 ```ts
 const killLibrary = await buildKillLibrary('/work/base/kill-library',);
 ```
 */
export async function buildKillLibrary(library: string,): Promise<{
  readonly library: string;
  readonly trackCount: number;
}> {
  await rm(
    library,
    {
      recursive: true,
      force: true,
    },
  );
  /**
   Folder holding the linked tracks.
   */
  const album = join(
    library,
    SMALL_LIBRARY_FOLDER,
  );
  await mkdir(
    album,
    { recursive: true, },
  );
  /**
   Path of the first track, whose bytes every other track links to.
   */
  const first = join(
    album,
    '0001 Long tone.wav',
  );
  await writeFile(
    first,
    waveBytes({
      seconds: KILL_TONE_SECONDS,
      hertz: KILL_TONE_HERTZ,
    },),
  );
  await Promise.all(Array.from(
    { length: KILL_LIBRARY_TRACKS - 1, },
    function linkTrack(
      _unused,
      index,
    ): Promise<void> {
      /**
       Zero-padded track number after the first.
       */
      const number = String(index + 2,)
        .padStart(
        4,
        '0',
        );
      return link(
        first,
        join(
          album,
          `${number} Long tone.wav`,
        ),
      );
    },
  ),);
  return {
    library,
    trackCount: KILL_LIBRARY_TRACKS,
  };
}

/**
 The music a run plays: tones, so that any silence in the recording is a gap the app left.

 @packageDocumentation
 */

import {
  copyFile,
  mkdir,
  writeFile,
} from 'node:fs/promises';

/**
 Sample rate of the tracks.
 */
const RATE = 44_100;

/**
 Bytes of the WAV header.
 */
const HEADER_BYTES = 44;

/**
 Builds a two-channel 16-bit WAV of one tone.

 @param seconds - length
 
 @returns the file's bytes

 @example
 ```ts
 toneWav(1,);
 ```
 */
export function toneWav(seconds: number,): Buffer {
  /**
   Bytes of sound.
   */
  const size = Math.round(seconds * RATE,) * 4;
  /**
   The whole file.
   */
  const file = Buffer.alloc(HEADER_BYTES + size,);
  file.write(
    'RIFF',
    0,
  );
  file.writeUInt32LE(
    36 + size,
    4,
  );
  file.write(
    'WAVEfmt ',
    8,
  );
  file.writeUInt32LE(
    16,
    16,
  );
  file.writeUInt16LE(
    1,
    20,
  );
  file.writeUInt16LE(
    2,
    22,
  );
  file.writeUInt32LE(
    RATE,
    24,
  );
  file.writeUInt32LE(
    RATE * 4,
    28,
  );
  file.writeUInt16LE(
    4,
    32,
  );
  file.writeUInt16LE(
    16,
    34,
  );
  file.write(
    'data',
    36,
  );
  file.writeUInt32LE(
    size,
    40,
  );
  for (const frame of Array.from(
    { length: size / 4, },
    function index(
      _unused,
      at,
    ): number {
      return at;
    },
  )) {
    /**
     One sample of a 440 Hz tone.
     */
    const sample = Math.round(8_000 * Math.sin((2 * Math.PI
      * 440
      * frame) / RATE,),);
    file.writeInt16LE(
      sample,
      HEADER_BYTES + (frame
        * 4),
    );
    file.writeInt16LE(
      sample,
      HEADER_BYTES + (frame
        * 4)
        + 2,
    );
  }
  return file;
}

/**
 Writes the library: a first folder of long tracks to play, and many folders of short ones to measure.

 @param root - folder to create
 
 @param folders - folders of short tracks
 
 @param tracksPerFolder - short tracks in each

 @example
 ```ts
 await writeLibrary({ root: '/var/tmp/library', folders: 40, tracksPerFolder: 50, },);
 ```
 */
export async function writeLibrary(
  {
    root,
    folders,
    tracksPerFolder,
  }: {
    readonly root: string;
    readonly folders: number;
    readonly tracksPerFolder: number;
  },
): Promise<void> {
  /**
   The long track, written once and copied.
   */
  const long = toneWav(60,);
  /**
   The short one.
   */
  const short = toneWav(1,);
  await mkdir(
    `${root}/00 first`,
    { recursive: true, },
  );
  // One file after another throughout: the order in which the entries are made stays the same from run to run.
  for (const track of [
    1,
    2,
    3,
    4,
  ]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- entries are made in order
    await writeFile(
      `${root}/00 first/0${String(track,)} long.wav`,
      long,
    );
  }
  for (const folder of Array.from(
    { length: folders, },
    function index(
      _unused,
      at,
    ): number {
      return at;
    },
  )) {
    /**
     This folder.
     */
    const path = `${root}/set ${String(folder,)
      .padStart(
        3,
        '0',
      )}`;
    // oxlint-disable-next-line eslint/no-await-in-loop -- entries are made in order
    await mkdir(path,);
    // oxlint-disable-next-line eslint/no-await-in-loop -- entries are made in order
    await writeFile(
      `${path}/000.wav`,
      short,
    );
    for (const track of Array.from(
      { length: tracksPerFolder - 1, },
      function index(
        _unused,
        at,
      ): number {
        return at + 1;
      },
    )) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- entries are made in order
      await copyFile(
        `${path}/000.wav`,
        `${path}/${String(track,)
          .padStart(
            3,
            '0',
          )}.wav`,
      );
    }
  }
}

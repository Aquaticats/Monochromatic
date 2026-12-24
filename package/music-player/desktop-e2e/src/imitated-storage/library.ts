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
 Channels of a track.
 */
const CHANNELS = 2;

/**
 Bytes of one channel's sample.
 */
const BYTES_PER_SAMPLE = 2;

/**
 Bits in a byte.
 */
const BITS_PER_BYTE = 8;

/**
 Bytes of one frame.
 */
const FRAME_BYTES = CHANNELS * BYTES_PER_SAMPLE;

/**
 Bytes of the format chunk's content for plain PCM.
 */
const FORMAT_CHUNK_BYTES = 16;

/**
 Format code of plain PCM.
 */
const PCM = 1;

/**
 Pitch of the tone.
 */
const TONE_HZ = 440;

/**
 Loudest sample of the tone.
 */
const TONE_PEAK = 8_000;

/**
 Where each field of the header stands.
 */
const AT = {
  riff: 0,
  riffBytes: 4,
  wave: 8,
  formatBytes: 16,
  format: 20,
  channels: 22,
  rate: 24,
  byteRate: 28,
  frameBytes: 32,
  bits: 34,
  data: 36,
  dataBytes: 40,
} as const;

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
  const size = Math.round(seconds * RATE,) * FRAME_BYTES;
  /**
   The whole file.
   */
  const file = Buffer.alloc(HEADER_BYTES + size,);
  file.write(
    'RIFF',
    AT.riff,
  );
  // The bytes after this field: the rest of the header and the sound.
  file.writeUInt32LE(
    (HEADER_BYTES - AT.wave) + size,
    AT.riffBytes,
  );
  file.write(
    'WAVEfmt ',
    AT.wave,
  );
  file.writeUInt32LE(
    FORMAT_CHUNK_BYTES,
    AT.formatBytes,
  );
  file.writeUInt16LE(
    PCM,
    AT.format,
  );
  file.writeUInt16LE(
    CHANNELS,
    AT.channels,
  );
  file.writeUInt32LE(
    RATE,
    AT.rate,
  );
  file.writeUInt32LE(
    RATE * FRAME_BYTES,
    AT.byteRate,
  );
  file.writeUInt16LE(
    FRAME_BYTES,
    AT.frameBytes,
  );
  file.writeUInt16LE(
    BYTES_PER_SAMPLE * BITS_PER_BYTE,
    AT.bits,
  );
  file.write(
    'data',
    AT.data,
  );
  file.writeUInt32LE(
    size,
    AT.dataBytes,
  );
  for (const frame of Array.from(
    { length: size / FRAME_BYTES, },
    function index(
      _unused,
      at,
    ): number {
      return at;
    },
  )) {
    /**
     One sample of the tone.
     */
    const sample = Math.round(TONE_PEAK * Math.sin((2 * Math.PI
      * TONE_HZ
      * frame) / RATE,),);
    file.writeInt16LE(
      sample,
      HEADER_BYTES + (frame * FRAME_BYTES),
    );
    file.writeInt16LE(
      sample,
      HEADER_BYTES + (frame * FRAME_BYTES)
        + BYTES_PER_SAMPLE,
    );
  }
  return file;
}

/**
 Length of a track that is played.
 */
const LONG_TRACK_SECONDS = 60;

/**
 How many long tracks the first folder holds.
 */
const LONG_TRACKS = 4;

/**
 Digits of a folder's and a track's number.
 */
const NAME_DIGITS = 3;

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
  const long = toneWav(LONG_TRACK_SECONDS,);
  /**
   The short one.
   */
  const short = toneWav(1,);
  await mkdir(
    `${root}/00 first`,
    { recursive: true, },
  );
  // One file after another throughout: the order in which the entries are made stays the same from run to run.
  for (const track of Array.from(
    { length: LONG_TRACKS, },
    function number(
      _unused,
      at,
    ): number {
      return at + 1;
    },
  )) {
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
        NAME_DIGITS,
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
            NAME_DIGITS,
            '0',
          )}.wav`,
      );
    }
  }
}

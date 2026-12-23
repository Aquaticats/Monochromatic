/**
 The music a run plays: tones, so that any silence in the recording is a gap the app left.

 @packageDocumentation
 */

import {
  copyFileSync,
  mkdirSync,
  writeFileSync,
} from 'node:fs';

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
  file.write('RIFF', 0,);
  file.writeUInt32LE(36 + size, 4,);
  file.write('WAVEfmt ', 8,);
  file.writeUInt32LE(16, 16,);
  file.writeUInt16LE(1, 20,);
  file.writeUInt16LE(2, 22,);
  file.writeUInt32LE(RATE, 24,);
  file.writeUInt32LE(RATE * 4, 28,);
  file.writeUInt16LE(4, 32,);
  file.writeUInt16LE(16, 34,);
  file.write('data', 36,);
  file.writeUInt32LE(size, 40,);
  for (let frame = 0; frame < size / 4; frame += 1) {
    /**
     One sample of a 440 Hz tone.
     */
    const sample = Math.round(8000 * Math.sin((2 * Math.PI * 440 * frame) / RATE,),);
    file.writeInt16LE(sample, HEADER_BYTES + frame * 4,);
    file.writeInt16LE(sample, HEADER_BYTES + frame * 4 + 2,);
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
 writeLibrary('/var/tmp/library', 40, 50,);
 ```
 */
export function writeLibrary(root: string, folders: number, tracksPerFolder: number,): void {
  /**
   The long track, written once and copied.
   */
  const long = toneWav(60,);
  /**
   The short one.
   */
  const short = toneWav(1,);
  mkdirSync(`${root}/00 first`, { recursive: true, },);
  for (let track = 1; track <= 4; track += 1)
    writeFileSync(`${root}/00 first/0${String(track,)} long.wav`, long,);
  for (let folder = 0; folder < folders; folder += 1) {
    /**
     This folder.
     */
    const path = `${root}/set ${String(folder,).padStart(3, '0',)}`;
    mkdirSync(path,);
    writeFileSync(`${path}/000.wav`, short,);
    for (let track = 1; track < tracksPerFolder; track += 1)
      copyFileSync(`${path}/000.wav`, `${path}/${String(track,).padStart(3, '0',)}.wav`,);
  }
}

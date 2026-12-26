/**
 Saving a picture of one Hyper-V machine's screen from the PNG Windows
 PowerShell writes with System.Drawing on the host, refusing only a machine
 that is gone, is off or gives no thumbnail, and checking that the brought-over
 file is a whole PNG with its signature and end chunk.

 @module
 */

import { randomUUID, } from 'node:crypto';
import { writeFile, } from 'node:fs/promises';
import { resolve, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { Backend, } from '../types.ts';
import { hostFolderChildPath, } from '../hosts/host-files.ts';
import { readyNoteOf, } from './machine-lookup.ts';
import { readHostFileBytes, } from './windows-machine-picture.ts';
import {
  cleanWindowsMachineHostFile,
  runWindowsMachineHostScript,
} from './windows-machine-host-script.ts';
import {
  hyperVScreenScript,
  parseHyperVScreenAnswer,
} from './screen-thumbnail.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region PNG check

/**
 Signature at the start of every PNG file.
 */
const PNG_SIGNATURE = Buffer.from(
  '89504e470d0a1a0a',
  'hex',
);

/**
 Empty IEND chunk at the end of every whole PNG file: zero length, type IEND
 and its CRC.
 */
const PNG_IEND_CHUNK = Buffer.from(
  '0000000049454e44ae426082',
  'hex',
);

/**
 Whether bytes begin with the PNG signature and end with the PNG end chunk.

 @param bytes - file bytes brought over from the host

 @returns whether the file has both the signature and the end chunk

 @example
 ```ts
 isWholePng(Buffer.from('89504e470d0a1a0a0000000049454e44ae426082', 'hex')); // true
 ```
 */
export function isWholePng(bytes: Buffer,): boolean {
  if (bytes.length < (PNG_SIGNATURE.length + PNG_IEND_CHUNK.length))
    return false;
  return bytes.subarray(
    0,
    PNG_SIGNATURE.length,
  )
    .equals(PNG_SIGNATURE,)
    && bytes.subarray(bytes.length - PNG_IEND_CHUNK.length,)
      .equals(PNG_IEND_CHUNK,);
}

//endregion PNG check

/**
 Longest the host has to answer the screen script, in milliseconds.
 */
const SCREEN_SCRIPT_DEADLINE_MILLISECONDS = 60_000;

/**
 Saves a picture of one Hyper-V machine's screen to a local PNG file, refusing
 a machine that is gone, off, gives no thumbnail, or whose brought-over file is
 not a whole PNG. A black screen is saved like any other.

 @param file - local path of the PNG to write

 @param name - machine name

 @returns the picture's local absolute path

 @throws Error when the machine is not running, has no screen picture, or the host file is not a whole PNG

 @example
 ```ts
 const saved = await hyperVScreenshot({ file: 'screen.png', name: 'win-1' });
 ```
 */
export async function hyperVScreenshot({
  file,
  name,
}: Parameters<NonNullable<Backend['screenshot']>>[0],): Promise<string> {
  /**
   Logger scoped to this picture.
   */
  const rl = tagged({
    tag: hyperVScreenshot.name,
    l,
  },);
  /**
   Host alias and ready note of the machine.
   */
  const {
    alias,
    note,
  } = await readyNoteOf({ name, },);
  /**
   Local file the caller asked for.
   */
  const target = resolve(file,);
  /**
   PNG file path beside the machine on the host.
   */
  const pngPath = hostFolderChildPath({
    child: `mvm-screen-${randomUUID()}.png`,
    folder: note.folder,
  },);
  /**
   Cleanup removing the host PNG when this call ends.
   */
  await using _cleanup = cleanWindowsMachineHostFile({
    alias,
    path: pngPath,
  },);
  /**
   What the host screen script printed.
   */
  const answer = await runWindowsMachineHostScript({
    alias,
    deadlineMs: SCREEN_SCRIPT_DEADLINE_MILLISECONDS,
    folder: note.folder,
    label: 'screen',
    script: hyperVScreenScript({
      machineId: note.machineId,
      pngPath,
    },),
  },);
  if (answer.status !== 0) {
    throw new Error(`taking a picture of machine ${name} on host ${alias} failed with status ${String(answer.status,)}: ${answer.stderr
      .trim()} ${answer.stdout
        .trim()}`,);
  }
  /**
   Parsed screen answer.
   */
  const screen = parseHyperVScreenAnswer(answer.stdout,);
  if (screen.kind === 'gone') {
    throw new Error(`machine ${name} on host ${alias} is not standing under Hyper-V any more, so there is no screen picture to save, and no file was written`,);
  }
  if (screen.kind === 'off') {
    throw new Error(`machine ${name} on host ${alias} is not running (Hyper-V state ${screen.state}), so there is no screen picture to save, and no file was written`,);
  }
  if (screen.kind === 'error') {
    throw new Error(`machine ${name} on host ${alias} has no screen picture: Hyper-V returned no thumbnail (${screen.reason}), so the machine may have no display, and no file was written`,);
  }
  if (screen.kind === 'unknown') {
    throw new Error(`taking a picture of machine ${name} on host ${alias} printed no screen answer: ${screen.text}`,);
  }
  /**
   PNG bytes the host wrote.
   */
  const png = await readHostFileBytes({
    alias,
    path: pngPath,
  },);
  if (!isWholePng(png,)) {
    throw new Error(`machine ${name} on host ${alias} wrote a file that is not a whole PNG: its signature or end chunk is missing, and no file was written`,);
  }
  await writeFile(
    target,
    png,
  );
  rl.info(`saved the screen of ${name} to ${target}`,);
  return target;
}

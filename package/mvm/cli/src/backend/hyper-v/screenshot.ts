/**
 Saving a picture of one Hyper-V machine's screen from the thumbnail its
 management service returns: raw 16-bit colour decoded here, refused when the
 machine is off, has no picture or shows an all-black frame, and encoded as PNG
 by the writer both host backends share.

 @module
 */

import { randomUUID, } from 'node:crypto';
import { writeFile, } from 'node:fs/promises';
import { resolve, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { Backend, } from '../types.ts';
import { hostFolderChildPath, } from '../hosts/host-files.ts';
import {
  encodePng,
  isAllBlack,
} from '../../screen-png.ts';
import { readyNoteOf, } from './machine-lookup.ts';
import { readHostFileBytes, } from './windows-machine-picture.ts';
import {
  cleanWindowsMachineHostFile,
  runWindowsMachineHostScript,
} from './windows-machine-host-script.ts';
import {
  decodeHyperVThumbnail,
  hyperVScreenScript,
  parseHyperVScreenAnswer,
} from './screen-thumbnail.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Longest the host has to answer the screen script, in milliseconds.
 */
const SCREEN_SCRIPT_DEADLINE_MILLISECONDS = 60_000;

/**
 Saves a picture of one Hyper-V machine's screen to a local PNG file, refusing
 a machine that is gone, off, gives no thumbnail, or shows an all-black frame.

 @param file - local path of the PNG to write

 @param name - machine name

 @returns the picture's local absolute path

 @throws Error when the machine is not running, has no screen picture, or its screen is all black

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
  throw new Error('red-proof: screenshot not wired',);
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
   Raw thumbnail file path beside the machine on the host.
   */
  const rawPath = hostFolderChildPath({
    child: `mvm-screen-${randomUUID()}.bin`,
    folder: note.folder,
  },);
  /**
   Cleanup removing the raw file when this call ends.
   */
  await using _cleanup = cleanWindowsMachineHostFile({
    alias,
    path: rawPath,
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
      rawPath,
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
   Raw thumbnail bytes the host saved.
   */
  const raw = await readHostFileBytes({
    alias,
    path: rawPath,
  },);
  /**
   Picture decoded from the raw thumbnail.
   */
  const picture = decodeHyperVThumbnail(raw,);
  if (isAllBlack(picture,)) {
    throw new Error(`the screen of machine ${name} on host ${alias} is all black, so nothing is shown yet: the machine may still be starting or have no display, and no file was written`,);
  }
  await writeFile(
    target,
    await encodePng(picture,),
  );
  rl.info(`saved the screen of ${name} (${String(picture.width,)}x${String(picture.height,)}) to ${target}`,);
  return target;
}

/**
 Saves a picture of one UTM backend machine's screen on the Mac: a Windows for
 Arm machine's QEMU monitor writes a PPM picture without a window, the Mac's
 `sips` turns it into PNG beside it, a macOS machine's helper captures its own
 virtual machine view into a PNG, and mvm brings the PNG over after checking
 its signature and end chunk; a Linux machine is pictured from its guest
 display or refused with the serial console named.

 @module
 */

import { writeFile, } from 'node:fs/promises';
import { resolve, } from 'node:path';

import {
  shellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { Backend, } from '../types.ts';
import { runOnHost, } from '../hosts/index.ts';
import { isWholePng, } from '../hosts/whole-png.ts';
import {
  macGuestKindOfNote,
  isMacStarterNote,
} from './mac-guest-note-kind.ts';
import { saveLinuxGuestScreenshot, } from './linux-guest-screenshot.ts';
import { saveMacosGuestScreenshot, } from './macos-guest-screenshot.ts';
import {
  utmAliasOf,
  notedMachine,
} from './utm-host-lookup.ts';
import { utmIpAddress, } from './utm-list.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Characters of a monitor or sips reply shown in a refusal.
 */
const REPLY_EXCERPT_CHARS = 600;

//endregion Constants

//region Windows for Arm picture

/**
 Runs the Mac script that asks QEMU's monitor socket of one attempt folder for
 a PPM picture, turns it into PNG with `sips`, prints the PNG as base64, and
 removes both files from the Mac afterwards.

 @param alias - SSH alias of the Mac

 @param folder - attempt folder holding QEMU's monitor socket

 @returns script output: first line PICTURE with base64, NOSOCK, NOPICTURE with the monitor reply, or SIPSFAILED with what sips said
 */
async function capturePngOnMac({
  alias,
  folder,
}: {
  readonly alias: string;
  readonly folder: string;
},): Promise<string> {
  /**
   Monitor socket path.
   */
  const socket = `${folder}/monitor.sock`;
  /**
   PPM picture path QEMU writes.
   */
  const picture = `${folder}/screen.ppm`;
  /**
   PNG picture path sips writes.
   */
  const png = `${folder}/screen.png`;
  /**
   File QEMU's monitor replies into.
   */
  const monitorReply = `${folder}/monitor-reply.txt`;
  /**
   File sips replies into.
   */
  const sipsReply = `${folder}/sips-reply.txt`;
  /**
   Script that empties the old picture, sends screendump, waits a bounded
   moment for the file, runs sips, and prints the PNG or what failed.
   */
  const script = `if [ ! -e ${shellQuote(socket,)} ]; then printf 'NOSOCK\\n'; exit 0; fi
: > ${shellQuote(picture,)}
printf 'screendump %s\\n' ${shellQuote(picture,)} | nc -U -w 1 ${shellQuote(socket,)} > ${shellQuote(monitorReply,)} 2>&1 || true
i=0
while [ ! -s ${shellQuote(picture,)} ] && [ "$i" -lt 50 ]; do sleep 0.1; i=$((i + 1)); done
if [ ! -s ${shellQuote(picture,)} ]; then
  printf 'NOPICTURE\\n'
  head -c ${String(REPLY_EXCERPT_CHARS,)} ${shellQuote(monitorReply,)} 2>/dev/null
  rm -f -- ${shellQuote(picture,)} ${shellQuote(monitorReply,)}
  exit 0
fi
sips -s format png ${shellQuote(picture,)} --out ${shellQuote(png,)} > ${shellQuote(sipsReply,)} 2>&1
status=$?
if [ "$status" -ne 0 ] || [ ! -s ${shellQuote(png,)} ]; then
  printf 'SIPSFAILED\\n'
  head -c ${String(REPLY_EXCERPT_CHARS,)} ${shellQuote(sipsReply,)} 2>/dev/null
  rm -f -- ${shellQuote(picture,)} ${shellQuote(png,)} ${shellQuote(monitorReply,)} ${shellQuote(sipsReply,)}
  exit 0
fi
printf 'PICTURE\\n'
base64 < ${shellQuote(png,)} | tr -d '\\n\\r'
rm -f -- ${shellQuote(picture,)} ${shellQuote(png,)} ${shellQuote(monitorReply,)} ${shellQuote(sipsReply,)}`;
  /**
   What the Mac answered.
   */
  const answer = await runOnHost({
    alias,
    deadlineMs: 60_000,
    words: [
      'sh',
      '-c',
      shellQuote(script,),
    ],
  },);
  return answer.stdout;
}

/**
 Saves the picture of a Windows for Arm machine from its QEMU monitor socket
 as PNG, refusing a missing socket, a QEMU refusal, a sips failure and a PNG
 that is not whole.

 @param alias - SSH alias of the Mac

 @param folder - attempt folder holding QEMU's monitor socket

 @param name - machine name for the messages

 @param target - local file to write

 @returns the picture's local absolute path

 @throws Error when the machine is not running, QEMU gives no picture, sips fails, or the PNG is not whole
 */
async function saveWindowsGuestScreenshot({
  alias,
  folder,
  name,
  target,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly name: string;
  readonly target: string;
},): Promise<string> {
  /**
   Logger scoped to this picture.
   */
  const rl = tagged({
    tag: saveWindowsGuestScreenshot.name,
    l,
  },);
  /**
   Mac answer with the PNG in base64 or the failure's words.
   */
  const answer = await capturePngOnMac({
    alias,
    folder,
  },);
  /**
   End of the answer's first line.
   */
  const newline = answer.indexOf('\n',);
  /**
   Word before the newline naming the answer's kind.
   */
  const kind = (newline === (-1))
    ? answer.trim()
    : answer.slice(
      0,
      newline,
    )
      .trim();
  /**
   Text after the first line, which is the base64 picture or the reply words.
   */
  const rest = (newline === (-1))
    ? ''
    : answer.slice(newline + 1,)
      .trim();
  if (kind === 'NOSOCK') {
    throw new Error(`machine ${name} on host ${alias} is not running: its attempt folder ${folder} holds no QEMU monitor socket, so there is no screen to save`,);
  }
  if (kind === 'NOPICTURE') {
    if (rest.includes('not active',) || rest.includes('Display output',)) {
      throw new Error(`machine ${name} on host ${alias} has no display output yet: QEMU's monitor answered "${rest}", so the machine may still be starting or has no display, and no file was written`,);
    }
    throw new Error(`machine ${name} on host ${alias} gave no screen picture: QEMU's monitor answered "${rest}"`,);
  }
  if (kind === 'SIPSFAILED') {
    throw new Error(`sips could not turn QEMU's PPM picture of machine ${name} on host ${alias} into PNG: ${(rest === '') ? 'sips printed nothing' : rest}`,);
  }
  if (kind !== 'PICTURE') {
    throw new Error(`machine ${name} on host ${alias} gave no screen picture: the Mac answered "${answer.slice(
      0,
      REPLY_EXCERPT_CHARS,
    )}"`,);
  }
  /**
   Decoded PNG bytes the Mac sent.
   */
  const pngBytes = Buffer.from(
    rest,
    'base64',
  );
  if (!isWholePng(pngBytes,)) {
    throw new Error(`the picture of machine ${name} on host ${alias} is not a whole PNG, so no file was written`,);
  }
  await writeFile(
    target,
    pngBytes,
  );
  rl.info(`saved the screen of ${name} (${String(pngBytes.length,)} bytes) to ${target}`,);
  return target;
}

//endregion Windows for Arm picture

//region One machine

/**
 Saves a picture of one UTM backend machine's screen to a local file.

 @param file - local path of the PNG to write

 @param name - machine name

 @returns the picture's local absolute path

 @throws Error when the machine is unknown, not running, has no display output, its helper or guest fails, the PNG is not whole, or its guest has no display

 @example
 ```ts
 const saved = await screenshot({ file: 'win.png', name: 'win-1' });
 ```
 */
export async function screenshot({
  file,
  host,
  name,
}: Parameters<NonNullable<Backend['screenshot']>>[0],): Promise<string> {
  /**
   Alias of the Mac.
   */
  const alias = await utmAliasOf((host === undefined ? {} : { host, }),);
  /**
   Note the name names.
   */
  const note = await notedMachine({
    alias,
    name,
  },);
  /**
   Local file the caller asked for.
   */
  const target = resolve(file,);
  if (isMacStarterNote(note,)) {
    /**
     Guest kind the note's folder names.
     */
    const kind = macGuestKindOfNote(note,);
    if (kind === 'macos') {
      if (note.machineId === undefined) {
        throw new Error(`machine ${name} has no UTM identifier in its note, so its screen cannot be pictured`,
        );
      }
      return await saveMacosGuestScreenshot({
        alias,
        folder: note.folder,
        identifier: note.machineId,
        name,
        target,
      },);
    }
    return await saveWindowsGuestScreenshot({
      alias,
      folder: note.folder,
      name,
      target,
    },);
  }
  if (note.machineId === undefined) {
    throw new Error(`machine ${name} has no UTM identifier in its note, so its screen cannot be pictured`,);
  }
  /**
   Address UTM answers for the Linux machine.
   */
  const address = await utmIpAddress({
    alias,
    uuid: note.machineId,
  },);
  if (address === '')
    throw new Error(`UTM reports no address for Linux machine ${name} (UTM ${note.machineId}) on host ${alias}, so its screen cannot be pictured`,);
  return await saveLinuxGuestScreenshot({
    address,
    alias,
    identifier: note.machineId,
    name,
    target,
  },);
}

//endregion One machine

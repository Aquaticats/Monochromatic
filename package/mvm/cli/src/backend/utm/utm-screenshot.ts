/**
 Saves a picture of one UTM backend machine's screen on the Mac: a Windows for
 Arm machine's QEMU monitor gives a PPM picture without a window, which is
 refused when it is all black and encoded as PNG; a macOS or Linux machine is
 refused with what the framework and UTM's bundle offer.

 @module
 */

import { writeFile, } from 'node:fs/promises';
import { resolve, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { Backend, } from '../types.ts';
import { runOnHost, } from '../hosts/index.ts';
import {
  macGuestKindOfNote,
  isMacStarterNote,
} from './mac-guest-note-kind.ts';
import {
  utmAliasOf,
  notedMachine,
} from './utm-host-lookup.ts';
import { posixQuote, } from './utmctl.ts';
import {
  encodePng,
  isAllBlack,
  parsePpm,
} from './screen-ppm-to-png.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Characters of QEMU's monitor reply shown in the no-display-output refusal.
 */
const NO_OUTPUT_REPLY_CHARS = 200;

/**
 Characters of QEMU's monitor reply shown in the no-picture refusal.
 */
const NO_PICTURE_REPLY_CHARS = 300;

//region Refusals

/**
 Refuses a picture of a macOS machine: its screen is drawn only into a window
 the helper does not open and Virtualization.framework exposes no pixel readback.

 @param alias - SSH alias of the Mac

 @param name - machine name
 */
function macosScreenshotRefusal({
  alias,
  name,
}: {
  readonly alias: string;
  readonly name: string;
},): never {
  throw new Error(
    `the utm backend does not take a picture of macOS machine ${name} on host ${alias} yet: mvm's helper opens no window, and Apple's Virtualization framework shows a screen only in a VZVirtualMachineView (Virtualization.framework header VZVirtualMachineView.h says it shows the virtual machine framebuffer), with no call that reads pixels a view did not show; the trial's guest screencapture also answered "could not create image from display", so no file was written`,
  );
}

/**
 Refuses a picture of a Linux machine: its bundle has no display device and
 UTM's Apple backend has no monitor or screenshot command.

 @param alias - SSH alias of the Mac

 @param name - machine name
 */
function linuxScreenshotRefusal({
  alias,
  name,
}: {
  readonly alias: string;
  readonly name: string;
},): never {
  throw new Error(
    `the utm backend does not take a picture of Linux machine ${name} on host ${alias}: its bundle's Display array is empty, so UTM's Apple backend gives it no display device (Virtualization.framework header VZMacGraphicsDeviceConfiguration.h says a display is attached to be shown in a VZVirtualMachineView), the bundle holds no QEMU monitor socket, and utmctl has no screenshot subcommand (utmctl --help lists none); no file was written`,
  );
}

//endregion Refusals

//region Windows for Arm picture

/**
 Runs the Mac script that asks QEMU's monitor socket of one attempt folder for
 a PPM picture and prints the picture as base64, or what QEMU answered instead.

 @param alias - SSH alias of the Mac

 @param folder - attempt folder holding QEMU's monitor socket

 @returns script output: first line PICTURE with base64, NOSOCK, or NOPICTURE with the monitor reply
 */
async function capturePpmOnMac({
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
   Picture path QEMU writes.
   */
  const picture = `${folder}/screen.ppm`;
  /**
   File QEMU's monitor replies into.
   */
  const reply = `${folder}/monitor-reply.txt`;
  /**
   Script that empties the old picture, sends screendump and waits a bounded
   moment for the file, writing QEMU's reply aside.
   */
  const script = `sock=${posixQuote(socket,)}
picture=${posixQuote(picture,)}
reply=${posixQuote(reply,)}
if [ ! -e "$sock" ]; then printf 'NOSOCK\\n'; exit 0; fi
: > "$picture"
printf 'screendump %s\\n' "$picture" | nc -U -w 1 "$sock" > "$reply" 2>&1 || true
i=0
while [ ! -s "$picture" ] && [ "$i" -lt 50 ]; do sleep 0.1; i=$((i + 1)); done
if [ -s "$picture" ]; then
  printf 'PICTURE\\n'
  base64 < "$picture" | tr -d '\\n\\r'
else
  printf 'NOPICTURE\\n'
  head -c 600 "$reply" 2>/dev/null
fi`;
  /**
   What the Mac answered.
   */
  const answer = await runOnHost({
    alias,
    deadlineMs: 60_000,
    words: [
      'sh',
      '-c',
      posixQuote(script,),
    ],
  },);
  return answer.stdout;
}

/**
 Saves the picture of a Windows for Arm machine from its QEMU monitor socket
 as PNG, refusing a missing socket, a QEMU refusal and an all-black frame.

 @param alias - SSH alias of the Mac

 @param folder - attempt folder holding QEMU's monitor socket

 @param name - machine name for the messages

 @param target - local file to write

 @returns the picture's local absolute path

 @throws Error when the machine is not running, QEMU gives no picture, or the frame is all black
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
   Mac answer with the PPM in base64 or the monitor's refusal.
   */
  const answer = await capturePpmOnMac({
    alias,
    folder,
  },);
  /**
   First line of the answer naming its kind.
   */
  const newline = answer.indexOf('\n',);
  /**
   Word before the newline.
   */
  const kind = (newline === (-1)) ? answer.trim() : answer.slice(
    0,
    newline,
  )
    .trim();
  if (kind === 'NOSOCK') {
    throw new Error(`machine ${name} on host ${alias} is not running: its attempt folder ${folder} holds no QEMU monitor socket, so there is no screen to save`,);
  }
  if (kind !== 'PICTURE') {
    /**
     Text QEMU's monitor answered, when the answer carried one.
     */
    const reply = (newline === (-1))
      ? ''
      : answer.slice(newline + 1,)
        .trim();
    if (reply.includes('not active',) || reply.includes('Display output',)) {
      throw new Error(`machine ${name} on host ${alias} has no display output yet: QEMU's monitor answered "${reply.slice(
        0,
        NO_OUTPUT_REPLY_CHARS,
      )}", so the machine may still be starting or has no display, and no file was written`,);
    }
    throw new Error(`machine ${name} on host ${alias} gave no screen picture: QEMU's monitor answered "${reply.slice(
      0,
      NO_PICTURE_REPLY_CHARS,
    )}"`,);
  }
  /**
   Base64 picture text after the first line.
   */
  const encoded = answer.slice(newline + 1,);
  /**
   Decoded PPM bytes.
   */
  const ppm = Buffer.from(
    encoded,
    'base64',
  );
  /**
   Parsed picture.
   */
  const picture = parsePpm(ppm,);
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

//endregion Windows for Arm picture

//region One machine

/**
 Saves a picture of one UTM backend machine's screen to a local file.

 @param file - local path of the PNG to write

 @param name - machine name

 @returns the picture's local absolute path

 @throws Error when the machine is unknown, not running, has no display output, its screen is all black, or its kind cannot give a picture

 @example
 ```ts
 const saved = await screenshot({ file: 'win.png', name: 'win-1' });
 ```
 */
export async function screenshot({
  file,
  name,
}: Parameters<NonNullable<Backend['screenshot']>>[0],): Promise<string> {
  /**
   Alias of the Mac.
   */
  const alias = await utmAliasOf({},);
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
    if (kind === 'macos')
      macosScreenshotRefusal({
        alias,
        name,
      },);
    return await saveWindowsGuestScreenshot({
      alias,
      folder: note.folder,
      name,
      target,
    },);
  }
  return linuxScreenshotRefusal({
    alias,
    name,
  },);
}

//endregion One machine

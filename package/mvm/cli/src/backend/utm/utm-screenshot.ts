/**
 Saves a picture of one UTM backend machine's screen on the Mac: a Windows for
 Arm machine's QEMU monitor writes a PPM picture without a window, the Mac's
 `sips` turns it into PNG beside it, and mvm brings the PNG over after checking
 its signature and end chunk; a macOS or Linux machine is refused with what the
 framework and UTM's bundle offer.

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

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Characters of a monitor or sips reply shown in a refusal.
 */
const REPLY_EXCERPT_CHARS = 600;

/**
 Signature at the start of every PNG file.
 */
const PNG_SIGNATURE = Buffer.from(
  '89504e470d0a1a0a',
  'hex',
);

/**
 Final IEND chunk of every whole PNG file: zero length, `IEND` and its checksum.
 */
const PNG_IEND_CHUNK = Buffer.from(
  '0000000049454e44ae426082',
  'hex',
);

//endregion Constants

//region Refusals

/**
 Refuses a picture of a macOS machine: mvm's helper opens no window and Apple's
 framework shows a screen in a VZVirtualMachineView.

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
  const script = `if [ ! -e ${posixQuote(socket,)} ]; then printf 'NOSOCK\\n'; exit 0; fi
: > ${posixQuote(picture,)}
printf 'screendump %s\\n' ${posixQuote(picture,)} | nc -U -w 1 ${posixQuote(socket,)} > ${posixQuote(monitorReply,)} 2>&1 || true
i=0
while [ ! -s ${posixQuote(picture,)} ] && [ "$i" -lt 50 ]; do sleep 0.1; i=$((i + 1)); done
if [ ! -s ${posixQuote(picture,)} ]; then
  printf 'NOPICTURE\\n'
  head -c ${String(REPLY_EXCERPT_CHARS,)} ${posixQuote(monitorReply,)} 2>/dev/null
  rm -f -- ${posixQuote(picture,)} ${posixQuote(monitorReply,)}
  exit 0
fi
sips -s format png ${posixQuote(picture,)} --out ${posixQuote(png,)} > ${posixQuote(sipsReply,)} 2>&1
status=$?
if [ "$status" -ne 0 ] || [ ! -s ${posixQuote(png,)} ]; then
  printf 'SIPSFAILED\\n'
  head -c ${String(REPLY_EXCERPT_CHARS,)} ${posixQuote(sipsReply,)} 2>/dev/null
  rm -f -- ${posixQuote(picture,)} ${posixQuote(png,)} ${posixQuote(monitorReply,)} ${posixQuote(sipsReply,)}
  exit 0
fi
printf 'PICTURE\\n'
base64 < ${posixQuote(png,)} | tr -d '\\n\\r'
rm -f -- ${posixQuote(picture,)} ${posixQuote(png,)} ${posixQuote(monitorReply,)} ${posixQuote(sipsReply,)}`;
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
  /**
   Whether the file starts with the PNG signature.
   */
  const hasSignature = (pngBytes.length >= PNG_SIGNATURE.length)
    && pngBytes.subarray(
      0,
      PNG_SIGNATURE.length,
    )
      .equals(PNG_SIGNATURE);
  /**
   Whether the file ends with a whole IEND chunk.
   */
  const hasEnd = (pngBytes.length >= PNG_IEND_CHUNK.length)
    && pngBytes.subarray(pngBytes.length - PNG_IEND_CHUNK.length,)
      .equals(PNG_IEND_CHUNK);
  if ((!hasSignature) || (!hasEnd)) {
    throw new Error(`the picture of machine ${name} on host ${alias} is not a whole PNG (${(!hasSignature) ? 'signature missing' : 'end chunk missing'}), so no file was written`,);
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

 @throws Error when the machine is unknown, not running, has no display output, sips fails, the PNG is not whole, or its kind cannot give a picture yet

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
      return macosScreenshotRefusal({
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

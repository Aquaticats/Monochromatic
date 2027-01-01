/**
 Taking a picture of a Linux guest's screen on the Mac: the guest reads its
 framebuffer (`/dev/fb0`) into a PNG over SSH, and mvm brings the PNG over after
 checking its signature and end chunk. A machine whose bundle has no display
 device has no framebuffer, and the refusal names the serial console to use
 instead of writing an empty picture.

 @module
 */

import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { shellLineFromWords, } from '../../exec-shell.ts';
import { isWholePng, } from '../hosts/whole-png.ts';
import { GUEST_KEY_FILE, } from './utm-host-lookup.ts';
import {
  guestSshArgs,
  machineKeyDir,
} from './utm-ssh-keys.ts';
import { runGuestSsh, } from './utm-ssh.ts';

//region Constants

/**
 Characters of a guest answer shown in a refusal.
 */
const REPLY_EXCERPT_CHARS = 600;

/**
 Python program the guest runs as root to turn its framebuffer into a base64
 PNG: it prints NOFB when the guest has no `/dev/fb0`, and PICTURE followed by
 the base64 PNG otherwise. 32-bit BGRA, 24-bit BGR and 16-bit RGB565
 framebuffers are read row by row, honouring the framebuffer's stride.
 */
export const LINUX_GUEST_SCREENSHOT_PYTHON = `# MVM_GUEST_SCREENSHOT
import base64, os, struct, sys, zlib
if not os.path.exists('/dev/fb0'):
    print('NOFB')
    sys.exit(0)
def attr(name):
    try:
        return open('/sys/class/graphics/fb0/' + name).read().strip()
    except Exception:
        return ''
try:
    width, height = (int(part) for part in attr('virtual_size').split(',')[:2])
except Exception:
    print('NOFB')
    sys.exit(0)
bits = int(attr('bits_per_pixel') or '32')
stride = int(attr('stride') or str(width * bits // 8))
try:
    raw = open('/dev/fb0', 'rb').read(stride * height)
except Exception as error:
    print('FBFAIL ' + str(error))
    sys.exit(0)
rows = []
for y in range(height):
    line = raw[y * stride:y * stride + width * (bits // 8)]
    if bits == 32:
        packed = bytearray(width * 3)
        packed[0::3] = line[2::4]
        packed[1::3] = line[1::4]
        packed[2::3] = line[0::4]
    elif bits == 24:
        packed = bytearray(width * 3)
        packed[0::3] = line[2::3]
        packed[1::3] = line[1::3]
        packed[2::3] = line[0::3]
    elif bits == 16:
        packed = bytearray(width * 3)
        for x in range(width):
            value = line[x * 2] | (line[x * 2 + 1] << 8)
            packed[x * 3] = ((value >> 11) & 0x1f) * 255 // 31
            packed[x * 3 + 1] = ((value >> 5) & 0x3f) * 255 // 63
            packed[x * 3 + 2] = (value & 0x1f) * 255 // 31
    else:
        print('BADBPP ' + str(bits))
        sys.exit(0)
    rows.append(b'\\x00' + bytes(packed))
def chunk(kind, data):
    return struct.pack('>I', len(data)) + kind + data + struct.pack('>I', zlib.crc32(kind + data) & 0xffffffff)
header = struct.pack('>IIBBBBB', width, height, 8, 2, 0, 0, 0)
png = b'\\x89PNG\\r\\n\\x1a\\n' + chunk(b'IHDR', header) + chunk(b'IDAT', zlib.compress(b''.join(rows), 6)) + chunk(b'IEND', b'')
print('PICTURE')
print(base64.b64encode(png).decode('ascii'))
`;

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//endregion Constants

//region Saving

/**
 Saves the picture of a Linux machine's screen as PNG to a local file, read from
 the guest framebuffer over SSH; refuses a machine with no display framebuffer
 with one sentence naming the serial console to use instead.

 @param address - guest address UTM answers

 @param alias - SSH alias of the Mac

 @param identifier - UTM identifier of the machine

 @param name - machine name for the messages

 @param target - local file to write

 @returns the picture's local absolute path

 @throws Error when the machine is not running, its guest has no framebuffer, the guest command fails, or the PNG is not whole

 @example
 ```ts
 const saved = await saveLinuxGuestScreenshot({ address: '192.0.2.10', alias: 'm1', identifier, name: 'linux-1', target });
 ```
 */
export async function saveLinuxGuestScreenshot({
  address,
  alias,
  identifier,
  name,
  target,
}: {
  readonly address: string;
  readonly alias: string;
  readonly identifier: string;
  readonly name: string;
  readonly target: string;
},): Promise<string> {
  /**
   Logger scoped to this picture.
   */
  const rl = tagged({
    l,
    tag: saveLinuxGuestScreenshot.name,
  },);
  /**
   Answer of the guest command that turns the framebuffer into a PNG.
   */
  const result = await runGuestSsh({
    args: guestSshArgs({
      address,
      alias,
      command: shellLineFromWords({
        osFamily: 'linux',
        words: [
          'sudo',
          '--non-interactive',
          '--',
          'python3',
          '-c',
          LINUX_GUEST_SCREENSHOT_PYTHON,
        ],
      },),
      keyPath: join(
        machineKeyDir({ uuid: identifier, },),
        GUEST_KEY_FILE,
      ),
    },),
  },);
  /**
   Lines the guest printed.
   */
  const lines = result.stdout
    .split('\n',)
    .map(function trimLine(line,) {
      return line.trim();
    },);
  /**
   First line naming the answer's kind.
   */
  const kind = lines[0] ?? '';
  /**
   Trimmed standard error of the guest command.
   */
  const stderr = result.stderr
    .trim();
  /**
   Trimmed standard output of the guest command.
   */
  const stdout = result.stdout
    .trim();
  if (result.exitCode !== 0) {
    /**
     What the guest printed as its reason, or its absence named.
     */
    const reason = stderr
      || stdout
      || 'no output';
    throw new Error(`reading the screen of Linux machine ${name} (UTM ${identifier}) on host ${alias} failed with status ${String(result.exitCode,)}: ${reason}`,);
  }
  if (kind === 'NOFB') {
    throw new Error(`Linux machine ${name} (UTM ${identifier}) on host ${alias} has no display to picture, so use its serial console with mvm exec ${name} -- <command> instead; no file was written`,);
  }
  if (kind !== 'PICTURE') {
    /**
     First characters of the guest's unexpected answer.
     */
    const excerpt = stdout.slice(
      0,
      REPLY_EXCERPT_CHARS,
    );
    throw new Error(`Linux machine ${name} (UTM ${identifier}) on host ${alias} gave no screen picture: its guest answered "${excerpt}"`,);
  }
  /**
   Base64 text of the PNG on the lines after PICTURE.
   */
  const base64Text = lines
    .slice(1,)
    .join('',);
  /**
   Decoded PNG bytes.
   */
  const pngBytes = Buffer.from(
    base64Text,
    'base64',
  );
  if (!isWholePng(pngBytes,)) {
    throw new Error(`the picture of Linux machine ${name} (UTM ${identifier}) on host ${alias} is not a whole PNG, so no file was written`,);
  }
  await writeFile(
    target,
    pngBytes,
  );
  rl.info(`saved the screen of ${name} (${String(pngBytes.length,)} bytes) to ${target}`,);
  return target;
}

//endregion Saving

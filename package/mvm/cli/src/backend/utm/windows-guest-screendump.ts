/**
 Taking a picture of a Windows guest's screen through the QEMU monitor socket
 in its attempt folder, without a window, for the error a create prints when
 SSH does not answer in time.

 @module
 */

import {
  shellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import { runOnHost, } from '../hosts/index.ts';

//region Picture

/**
 Asks QEMU's monitor socket of one attempt folder for a screen picture and
 answers the picture's path on the Mac, whether or not QEMU could write it.

 @param alias - SSH alias of the Mac

 @param folder - attempt folder holding QEMU's monitor socket

 @param name - picture file name inside the attempt folder

 @returns picture path on the Mac

 @example
 ```ts
 const path = await captureWindowsGuestScreen({ alias: 'm1', folder });
 ```
 */
export async function captureWindowsGuestScreen({
  alias,
  folder,
  name = 'timeout-screen.ppm',
}: {
  readonly alias: string;
  readonly folder: string;
  readonly name?: string;
},): Promise<string> {
  /**
   Picture path inside the attempt folder.
   */
  const path = `${folder}/${name}`;
  /**
   Monitor socket path.
   */
  const socket = `${folder}/monitor.sock`;
  /**
   Script that asks the monitor for the picture only when the socket stands,
   waiting a bounded moment for the file to appear.
   */
  const script = `sock=${shellQuote(socket,)}
picture=${shellQuote(path,)}
if [ -S "$sock" ]; then
  printf 'screendump %s\\n' "$picture" | nc -U "$sock" >/dev/null 2>&1 || true
  i=0
  while [ ! -s "$picture" ] && [ "$i" -lt 20 ]; do sleep 0.1; i=$((i + 1)); done
fi`;
  await runOnHost({
    alias,
    words: [
      'sh',
      '-c',
      shellQuote(script,),
    ],
  },);
  return path;
}

//endregion Picture

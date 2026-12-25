/**
 Waits for a server a test started to say where it listens.

 @module
 */

import {
  createInterface,
} from 'node:readline';
import type {
  Readable,
} from 'node:stream';

/**
 Reads a started server's output until a line holds the words it prints before its address.

 The output keeps being read afterwards: a full pipe would stop the server in the middle of a request.
 It does not bound the wait; the caller's test timeout or the process's own does.

 @param output - piped standard output of the server

 @param words - what the server prints right before its address

 @returns address written after those words

 @throws Error holding everything printed, when the output ends before a line holds the words

 @example
 ```ts
 const { port } = await addressPrintedAfter({ output: server.stdout, words: 'Listening on ' });
 ```
 */
export async function addressPrintedAfter({
  output,
  words,
}: {
  readonly output: Readable;
  readonly words: string;
},): Promise<URL> {
  /**
   Lines read so far, shown when the address never comes.
   */
  const printed: string[] = [];
  /**
   The address, once a line has held it.
   */
  const found: URL[] = [];
  for await (const line of createInterface({ input: output, },)) {
    printed.push(line,);
    /**
     Where the words start in this line.
     */
    const at = line.indexOf(words,);
    if (at !== -1) {
      found.push(new URL(line.slice(at + words.length,).trim(),),);
      break;
    }
  }
  const [address,] = found;
  if (address === undefined)
    throw new Error(`the output ended before a line held "${words}":\n${printed.join('\n',)}`,);
  output.resume();
  return address;
}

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

 @throws Error holding everything printed when the output ends before a line holds the words,
 or naming the line when what follows the words is no address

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
   Lines of the output, one at a time.
   */
  const lines = createInterface({ input: output, },);
  /**
   Lines read so far, shown when the address never comes.
   */
  const printed: string[] = [];
  /**
   The address, once a line has held it.
   */
  const found: URL[] = [];
  for await (const line of lines) {
    printed.push(line,);
    /**
     What the line holds after the words, absent when it does not hold them.
     */
    const [, after,] = line.split(words,);
    if (after !== undefined) {
      try {
        /**
         The address those characters spell.
         */
        const spelled = new URL(after.trim(),);
        found.push(spelled,);
      }
      catch (error: unknown) {
        throw new Error(
          `the line holding "${words}" does not end with an address: ${line}`,
          { cause: error, },
        );
      }
      break;
    }
  }
  /**
   Absent when the output ended first.
   */
  const [address,] = found;
  if (address === undefined)
    throw new Error(`the output ended before a line held "${words}":\n${printed.join('\n',)}`,);
  // Stop splitting lines, which pauses the stream, and let the rest of the output flow away.
  lines.close();
  output.resume();
  return address;
}

/**
 Tests for the command as a person starts it. Importing `cli.ts` starts it too, so it is only ever run as a program.

 @module
 */

import { join, } from 'node:path';

import { runCommand, } from '@monochromatic-dev/music-player-desktop-e2e/ts/command.ts';
import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 The program itself.
 */
const CLI = join(
  import.meta.dirname,
  'cli.ts',
);

/**
 The first words the program takes, as its message must name them.
 */
const FIRST_WORDS = [
  'library',
  'capture',
  'capture-android',
  'avif',
].join(', ',);

await describe({
  name: 'cli',
  children: [
    it({
      name: 'without a first word it ends with a failing status and names the words it takes',
      fn: async ({ expect, }) => {
        const result = await runCommand({
          command: process.execPath,
          args: [CLI,],
        },);
        expect(result.status,).toBe(1,);
        expect(result.stderr,).toContain(`one of ${FIRST_WORDS}`,);
      },
    },),
    it({
      name: 'an unknown first word is named in the message',
      fn: async ({ expect, }) => {
        const unknown = 'no-such-word';
        const result = await runCommand({
          command: process.execPath,
          args: [
            CLI,
            unknown,
          ],
        },);
        expect(result.status,).toBe(1,);
        expect(result.stderr,).toContain(unknown,);
      },
    },),
  ],
},);

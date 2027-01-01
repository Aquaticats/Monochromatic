/**
 Tests for the command line: the app directory flag, and the program as a person starts it.
 
 @module
 */

import {
  join,
  resolve,
} from 'node:path';

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { parseCommandLine, } from './cli.ts';
import { runCommand, } from './command.ts';

/**
 The program itself, which an import does not start.
 */
const CLI = join(
  import.meta.dirname,
  'cli.ts',
);

/**
 A flag the program does not have.
 */
const UNKNOWN_FLAG = '--no-such-flag';

await describe({
  name: parseCommandLine.name,
  children: [
    it({
      name: 'the started program ends with a failing status and names the flag it does not know',
      fn: async ({ expect, }) => {
        const result = await runCommand({
          command: process.execPath,
          args: [CLI, UNKNOWN_FLAG,],
        },);
        expect(result.status,).toBe(1,);
        expect(result.stderr,).toContain(UNKNOWN_FLAG,);
      },
    },),
    it({
      name: 'defaults to the current directory',
      fn: async ({ expect, }) => {
        expect(parseCommandLine([],).appDir,).toBe(process.cwd(),);
      },
    },),
    it({
      name: 'resolves the --app-dir value to an absolute path',
      fn: async ({ expect, }) => {
        expect(parseCommandLine(['--app-dir', 'package/music-player/desktop-app',],).appDir,).toBe(
          resolve('package/music-player/desktop-app',),
        );
        expect(parseCommandLine(['--app-dir', '/abs/app',],).appDir,).toBe('/abs/app',);
      },
    },),
    it({
      name: 'keeps no program when --program is not given, and resolves the one it names to an absolute path',
      fn: async ({ expect, }) => {
        expect(parseCommandLine([],).program,).toBeUndefined();
        expect(parseCommandLine(['--program', 'dist/music-player',],).program,).toBe(resolve('dist/music-player',),);
        expect(parseCommandLine(['--program', '/abs/music-player',],).program,).toBe('/abs/music-player',);
        expect(parseCommandLine(['--program', '/abs/music-player', '--app-dir', '/abs/app',],),)
          .toEqual({
            appDir: '/abs/app',
            program: '/abs/music-player',
            visible: false,
          },);
      },
    },),
    it({
      name: 'asks for a visible window only with --visible',
      fn: async ({ expect, }) => {
        expect(parseCommandLine([],).visible,).toBe(false,);
        expect(parseCommandLine(['--app-dir', '/abs/app',],).visible,).toBe(false,);
        expect(parseCommandLine(['--visible',],).visible,).toBe(true,);
        expect(parseCommandLine(['--visible', '--app-dir', '/abs/app',],).appDir,).toBe('/abs/app',);
      },
    },),
    it({
      name: 'rejects flags it does not know',
      fn: async ({ expect, }) => {
        expect(() => parseCommandLine(['--unknown',],),).toThrow();
        expect(() => parseCommandLine(['positional',],),).toThrow();
      },
    },),
  ],
},);

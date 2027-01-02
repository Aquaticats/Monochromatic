/**
 Controls for the one quoting each script word of `mvm` goes through: a word
 holding a quote, a control name, a line break or a NUL byte is quoted for the
 shell the script runs in, and a NUL byte is refused for every shell.

 @module
 */

import { spawnSync, } from 'node:child_process';
import { mkdtempDisposable, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  shellLineFromWords,
  windowsMachineCommandBody,
  windowsPowerShellScriptFromWords,
} from '../dist/final/node/index.mjs';

/**
 One word a shell would read as commands, variables, globs, quotes and line breaks.
 */
const HOSTILE_WORD = `it's "two  words"; $(exit 3) \u2019 $HOME\nsecond line`;

/**
 Catch what one call throws.

 @param operation - call that must throw

 @returns the thrown value
 */
function thrownBy(operation: () => unknown,): unknown {
  try {
    operation();
  }
  catch (error: unknown) {
    return error;
  }
  return undefined;
}

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: shellLineFromWords.name,
      children: [
        it({
          name: 'refuses a word holding a NUL byte, which no shell argument can carry',
          fn: async () => {
            /**
             What quoting that word threw.
             */
            const caught = thrownBy(function quoteNulWord() {
              return shellLineFromWords({
                osFamily: 'linux',
                words: [
                  'printf',
                  '%s',
                  'a\0b',
                ],
              },);
            },);
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('NUL',);
          },
        },),
      ],
    },),
    describe({
      name: windowsPowerShellScriptFromWords.name,
      children: [
        it({
          name: 'doubles every PowerShell single quote, including the curly ones, and real pwsh prints the word back',
          fn: async () => {
            /**
             Script PowerShell runs with the hostile word as its one argument.
             */
            const script = windowsPowerShellScriptFromWords({
              words: [
                'Write-Output',
                HOSTILE_WORD,
              ],
            },);
            /**
             Disposable home PowerShell runs in.
             */
            await using home = await mkdtempDisposable(join(scratchRoot(), 'mvm-quoting-',),);
            /**
             What the real PowerShell wrote.
             */
            const ran = spawnSync(
              'pwsh',
              [
                '-NoLogo',
                '-NoProfile',
                '-NonInteractive',
                '-Command',
                script,
              ],
              {
                encoding: 'utf8',
                env: {
                  ...process.env,
                  HOME: home.path,
                  XDG_CACHE_HOME: join(home.path, 'cache',),
                  XDG_CONFIG_HOME: join(home.path, 'config',),
                  XDG_DATA_HOME: join(home.path, 'data',),
                  XDG_STATE_HOME: join(home.path, 'state',),
                },
                cwd: home.path,
                timeout: 30_000,
              },
            );
            expect(ran.status,).toBe(0,);
            expect(ran.stdout,).toBe(`${HOSTILE_WORD}\n`,);
          },
        },),
        it({
          name: 'refuses a word holding a NUL byte',
          fn: async () => {
            /**
             What quoting that word threw.
             */
            const caught = thrownBy(function quotePowerShellNulWord() {
              return windowsPowerShellScriptFromWords({
                words: [
                  'Write-Output',
                  'a\0b',
                ],
              },);
            },);
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('NUL',);
          },
        },),
      ],
    },),
    describe({
      name: windowsMachineCommandBody.name,
      children: [
        it({
          name: 'doubles a curly PowerShell single quote in the argument list',
          fn: async () => {
            /**
             PowerShell body that runs the hostile word.
             */
            const body = windowsMachineCommandBody({
              words: [
                'Write-Output',
                `it\u2019s`,
              ],
            },);
            expect(body,).toContain(`'it\u2019\u2019s'`,);
          },
        },),
        it({
          name: 'refuses a word holding a NUL byte',
          fn: async () => {
            /**
             What quoting that word threw.
             */
            const caught = thrownBy(function quoteWindowsMachineNulWord() {
              return windowsMachineCommandBody({
                words: [
                  'Write-Output',
                  'a\0b',
                ],
              },);
            },);
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('NUL',);
          },
        },),
      ],
    },),
  ],
},);

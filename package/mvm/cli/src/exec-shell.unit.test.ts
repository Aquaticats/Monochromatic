/**
 The line a guest's shell reads, built from the words a caller gave after `--`.

 One word is the whole shell line and is handed over unchanged; several words are
 the caller's words, each quoted so the shell reads it back as that one word.
 The last cases hand the composed line to a real POSIX shell and read what it
 printed, so the rule is held by a shell's own parsing rather than by a copy of it.

 @module
 */

import { execFile, } from 'node:child_process';
import { promisify, } from 'node:util';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { shellLineFromWords, } from '../dist/final/node/index.mjs';

/**
 Runs one composed line through a POSIX shell and answers what it printed.

 @param line - the line a guest's shell would read

 @returns the shell's standard output

 @example
 ```ts
 await printedByShell({ line: 'printf %s hi' }); // => 'hi'
 ```
 */
async function printedByShell({ line, }: { readonly line: string; },): Promise<string> {
  /**
   The shell's standard output, captured by `sh -c` reading the composed line.
   */
  const { stdout, } = await promisify(execFile,)(
    'sh',
    [
      '-c',
      line,
    ],
  );
  return stdout;
}

/**
 Fragments whose meaning depends on the shell that reads them: a list, a pipe, a
 redirection, a quoted word, a variable, and a quote inside a word.
 */
const SHELL_LINES = [
  'grep MemTotal /proc/meminfo; nproc',
  'printf %s one | wc -c',
  'printf %s two > /dev/null; printf %s three',
  'printf "%s" "four"',
  'printf %s "$HOME"',
  `printf '%s' 'five'`,
];

await describe({
  name: shellLineFromWords.name,
  concurrency: 1,
  children: [
    //region One word is the whole line

    ...SHELL_LINES.map(function mapShellLine(line,) {
      return it({
        name: `hands one word over unchanged, so the shell still reads ${line}`,
        fn: async () => {
          expect(shellLineFromWords({
            osFamily: 'linux',
            words: [line,],
          },),).toBe(line,);
        },
      },);
    },),

    it({
      name: 'runs both commands of a one-word line inside the shell that reads it',
      fn: async () => {
        // The positive control for the region above: the line is not merely equal,
        // a shell runs what it says.
        expect(await printedByShell({
          line: shellLineFromWords({
            osFamily: 'linux',
            words: ['printf %s one; printf %s two',],
          },),
        },),).toBe('onetwo',);
      },
    },),

    //endregion One word is the whole line

    //region Several words are words

    it({
      name: 'quotes each of several words, so a word of several words stays one word',
      fn: async () => {
        expect(shellLineFromWords({
          osFamily: 'linux',
          words: [
            'sh',
            '-c',
            'grep MemTotal /proc/meminfo; nproc',
          ],
        },),).toBe(`'sh' '-c' 'grep MemTotal /proc/meminfo; nproc'`,);
      },
    },),

    it({
      name: 'quotes the words of a plain command, which a shell reads to the same command',
      fn: async () => {
        expect(shellLineFromWords({
          osFamily: 'linux',
          words: [
            'uname',
            '-a',
          ],
        },),).toBe(`'uname' '-a'`,);
      },
    },),

    it({
      name: 'closes, escapes and reopens a quote inside a word',
      fn: async () => {
        expect(shellLineFromWords({
          osFamily: 'linux',
          words: [`it's`, 'here',],
        },),).toBe(`'it'\\''s' 'here'`,);
      },
    },),

    ...(
      [
        {
          expected: 'six seven',
          name: 'a word of several words reaches the shell as one word',
          words: [
            'sh',
            '-c',
            'printf %s "six seven"',
          ],
        },
        {
          expected: `it's; $HOME`,
          name: 'a word holding a quote, a semicolon and a variable reaches the shell untouched',
          words: [
            'printf',
            '%s',
            `it's; $HOME`,
          ],
        },
        {
          expected: ';',
          name: 'a separator the caller meant as a word stays a word',
          words: [
            'printf',
            '%s',
            ';',
          ],
        },
      ] as const
    ).map(function mapComposedWords(testCase,) {
      return it({
        name: `${testCase.name}`,
        fn: async () => {
          expect(await printedByShell({
            line: shellLineFromWords({
              osFamily: 'linux',
              words: testCase.words,
            },),
          },),).toBe(testCase.expected,);
        },
      },);
    },),

    //endregion Several words are words

    //region A Windows guest keeps the join

    it({
      name: 'joins every word for a windows guest, which parses the line itself',
      fn: async () => {
        expect(shellLineFromWords({
          osFamily: 'windows',
          words: [
            'Get-ChildItem',
            'C:\\',
          ],
        },),).toBe('Get-ChildItem C:\\',);
      },
    },),

    it({
      name: 'joins one word of a windows guest to itself',
      fn: async () => {
        expect(shellLineFromWords({
          osFamily: 'windows',
          words: ['Get-ComputerInfo',],
        },),).toBe('Get-ComputerInfo',);
      },
    },),

    //endregion A Windows guest keeps the join

    //region No words runs nothing

    it({
      name: 'refuses no words, naming the one-word form',
      fn: async () => {
        /**
         The refusal, or `undefined` when the call answered instead.
         */
        let caught: unknown;
        try {
          shellLineFromWords({
            osFamily: 'linux',
            words: [],
          },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('one word',);
        expect((caught as Error).message,).toContain('mvm exec',);
      },
    },),

    //endregion No words runs nothing
  ],
},);

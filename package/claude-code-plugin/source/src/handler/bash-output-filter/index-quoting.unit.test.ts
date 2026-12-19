/**
 Shell quoting for the rewritten Bash command.

 Each case feeds the quoted word to a real `sh` and reads back the one argument
 it parsed, so spaces, quotes, separators, substitutions, newlines and
 backslashes stay literal instead of splitting or executing.

 @module
 */

import { spawnSync, } from 'node:child_process';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { posixShellQuotedWord, } from './index.ts';

/**
 Shell words that break an unquoted interpolation in different ways.
 */
const SHELL_WORD_CASES: readonly { readonly name: string; readonly word: string }[] = [
  { name: 'a path with a space', word: '/fixture/My Name/.claude/filter.mjs', },
  { name: 'a path with a single quote', word: "/fixture/o'neill/.claude/filter.mjs", },
  { name: 'a path with a command separator', word: '/fixture/a;rm -rf x/filter.mjs', },
  { name: 'a path with command substitution', word: '/fixture/$(id)/filter.mjs', },
  { name: 'a path with a variable reference', word: '/fixture/$HOME/filter.mjs', },
  { name: 'a path with a newline', word: '/fixture/line\nbreak/filter.mjs', },
  { name: 'a path with a backslash', word: String.raw`/fixture/back\slash/filter.mjs`, },
];

await describe({
  name: posixShellQuotedWord.name,
  children: SHELL_WORD_CASES.map(function shellWordCase(testCase,) {
    return it({
      name: `keeps ${testCase.name} as one literal argument for sh`,
      fn: async function testShellRoundTrip(): Promise<void> {
        /**
         Quoted word handed to the shell.
         */
        const quoted = posixShellQuotedWord(testCase.word,);
        /**
         Shell run that prints the single argument it parsed.
         */
        const result = spawnSync(
          'sh',
          [
            '-c',
            `printf '%s' ${quoted}`,
          ],
          {
            encoding: 'utf8',
            input: '',
            timeout: 30_000,
          },
        );
        expect(result.status,).toBe(0,);
        expect(result.stdout,).toBe(testCase.word,);
      },
    },);
  },),
},);

/**
 Every spelling a zsh start-up file can write a credential in is held against the value real `zsh` exports for it. A spelling
 this reader reads gives exactly what zsh gives; one it cannot read stops the run unless the environment holds the name.

 @module
 */

import { spawnSync, } from 'node:child_process';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  SecretEnvironmentUnreadableError,
  valuesInShellStartFiles,
} from '../dist/final/node/index.mjs';
import {
  makeDisposableHome,
  writeFileInHome,
} from './a-home-of-a-test-with-shell-start-files-fixture.ts';

/** The variable every spelling assigns. */
const NAME = 'STAND_IN_ZSH_TOKEN';

/**
 The zsh spellings, each with what zsh does with it.
 */
const SPELLINGS: readonly {
  /**
   What the line is called in this table.
   */
  readonly called: string;

  /**
   The start file's line.
   */
  readonly line: string;
}[] = [
  { called: 'export with a plain word', line: `export ${NAME}=madeupsecretvalue`, },
  { called: 'export with a double-quoted value', line: `export ${NAME}="made up secret value"`, },
  { called: 'export with a single-quoted value', line: `export ${NAME}='made up secret value'`, },
  { called: 'typeset -x with a plain word', line: `typeset -x ${NAME}=madeupsecretvalue`, },
  { called: 'declare -x with a plain word', line: `declare -x ${NAME}=madeupsecretvalue`, },
  { called: 'an escaped space', line: `export ${NAME}=madeupsecret\\ value`, },
  { called: 'a double-quoted backslash and quote', line: `export ${NAME}="madeup\\"secretvalue"`, },
  { called: 'a double-quoted backslash', line: `export ${NAME}="madeup\\\\secretvalue"`, },
  { called: 'a double-quoted dollar sign', line: `export ${NAME}="madeup\\$secretvalue"`, },
  { called: 'an escaped character unquoted', line: `export ${NAME}=madeup\\nsecretvalue`, },
  { called: 'a backslash and letter inside double quotes', line: `export ${NAME}="madeup\\nsecretvalue"`, },
  { called: 'a value with a hash at its start', line: `export ${NAME}=#madeupsecretvalue`, },
  { called: 'a value with a comment after it', line: `export ${NAME}=madeupsecretvalue # a note`, },
  { called: 'a line continued with a backslash', line: `export ${NAME}=madeup\\\nsecretvalue`, },
];

/**
 What real zsh exports for one start file line.

 @param line - the line of the start file

 @param environment - the home folder zsh runs with

 @returns what zsh printed for the exported variable
 */
function whatZshExports({ line, environment, }: {
  readonly line: string;
  readonly environment: Readonly<Record<string, string>>;
},): string {
  /**
   A real zsh run with no configuration of its own, assigning the line and printing what it exported.
   */
  const shell = spawnSync('zsh', ['-f', '-c', `${line}\n\nprintf '%s' "$${NAME}"`,], {
    encoding: 'utf8',
    env: environment,
  },);
  if (shell.status !== 0) {
    throw new Error(`zsh refused ${JSON.stringify(line,)}: ${shell.stderr}`,);
  }
  return shell.stdout;
}

/**
 Makes a disposable home, writes the line into its `.zshrc` and returns the home's path.

 @param line - the line of the start file

 @returns the home's path and a disposer
 */
async function homeWithZshLine({ line, }: { readonly line: string },): Promise<{
  readonly home: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   The disposable home folder.
   */
  const disposable = await makeDisposableHome({ prefix: 'pi-zsh-value-', },);
  await writeFileInHome({
    home: disposable.path,
    relativePath: '.zshrc',
    text: `${line}\n`,
  },);
  return {
    home: disposable.path,
    async [Symbol.asyncDispose]() {
      await disposable[Symbol.asyncDispose]();
    },
  };
}

await describe({
  name: 'a zsh start file value is what zsh exports, or a stop',
  concurrency: 1,
  children: [
    ...SPELLINGS.map(function eachSpelling(spelling,) {
      return it({
        name: `${spelling.called} is read as zsh exports it`,
        fn: async () => {
          await using fixture = await homeWithZshLine({ line: spelling.line, },);
          /**
           What real zsh exported for the line.
           */
          const exported = whatZshExports({
            line: spelling.line,
            environment: {
              HOME: fixture.home,
              PATH: process.env.PATH ?? '',
            },
          },);
          /**
           What this reader armed from the same file.
           */
          const read = await valuesInShellStartFiles({
            home: fixture.home,
            environment: {},
          },);
          expect(read.values.map(function valueOf(value,) {
            return value.value;
          },),).toContain(exported,);
        },
      },);
    },),
    it({
      name: 'stops on a zsh value that computes, and takes the name from the environment when it holds it',
      fn: async () => {
        await using fixture = await homeWithZshLine({ line: `export ${NAME}=$(printf %s madeupsecretvalue)`, },);
        await expect(valuesInShellStartFiles({
          home: fixture.home,
          environment: {},
        },),).rejects.toBeInstanceOf(SecretEnvironmentUnreadableError,);
        /**
         What the reader arms when the driver's own environment holds the name.
         */
        const fromTheEnvironment = await valuesInShellStartFiles({
          home: fixture.home,
          environment: { [NAME]: 'madeupsecretvalue', },
        },);
        expect(fromTheEnvironment.values.map(function valueOf(value,) {
          return value.value;
        },),).toContain('madeupsecretvalue',);
      },
    },),
    it({
      name: 'reads a zsh file under ZDOTDIR and leaves the home folder file alone',
      fn: async () => {
        await using home = await makeDisposableHome({ prefix: 'pi-zsh-zdotdir-', },);
        await writeFileInHome({
          home: home.path,
          relativePath: '.zshenv',
          text: `export ${NAME}=home-value\n`,
        },);
        await writeFileInHome({
          home: home.path,
          relativePath: 'zdot/.zshenv',
          text: `export ${NAME}=zdot-value\n`,
        },);
        /**
         What the reader armed when ZDOTDIR names the other folder.
         */
        const read = await valuesInShellStartFiles({
          home: home.path,
          environment: { ZDOTDIR: join(home.path, 'zdot',), },
        },);
        expect(read.values.map(function valueOf(value,) {
          return value.value;
        },),).toContain('zdot-value',);
        expect(read.values.map(function valueOf(value,) {
          return value.value;
        },),).not.toContain('home-value',);
      },
    },),
  ],
},);

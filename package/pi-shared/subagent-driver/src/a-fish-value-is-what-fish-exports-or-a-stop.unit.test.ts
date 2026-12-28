/**
 Every spelling a fish start-up file can write a credential in is held against the value real `fish` exports for it. A
 spelling this reader reads gives exactly what fish gives; one it cannot read stops the run unless the environment the driver
 was started with holds the name.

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
const NAME = 'STAND_IN_FISH_TOKEN';

/**
 The fish spellings, each with what fish does with it.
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
  { called: 'set -gx with a plain word', line: `set -gx ${NAME} madeupsecretvalue`, },
  { called: 'set -gx with a double-quoted value', line: `set -gx ${NAME} "made up secret value"`, },
  { called: 'set -gx with a single-quoted value', line: `set -gx ${NAME} 'made up secret value'`, },
  { called: 'set --export with a double-quoted value', line: `set --export ${NAME} "made up secret value"`, },
  { called: 'set -Ux with a single-quoted value', line: `set -Ux ${NAME} 'made up secret value'`, },
  { called: 'export with a double-quoted value', line: `export ${NAME}="made up secret value"`, },
  { called: 'export with a single-quoted value', line: `export ${NAME}='made up secret value'`, },
  { called: 'a double-quoted backslash and quote', line: `set -gx ${NAME} "madeup\\"secretvalue"`, },
  { called: 'a single-quoted escaped quote', line: `set -gx ${NAME} 'madeup\\'secretvalue'`, },
  { called: 'a double-quoted backslash', line: `set -gx ${NAME} "madeup\\\\secretvalue"`, },
  { called: 'a double-quoted dollar sign', line: `set -gx ${NAME} "madeup\\$secretvalue"`, },
  { called: 'a space escaped with a backslash', line: `set -gx ${NAME} madeupsecret\\ value`, },
  { called: 'a tab escape', line: `set -gx ${NAME} madeup\\tsecretvalue`, },
  { called: 'a hex escape', line: `set -gx ${NAME} madeup\\x41secretvalue`, },
  { called: 'a unicode escape', line: `set -gx ${NAME} madeup\\u00e9secretvalue`, },
  { called: 'an octal escape', line: `set -gx ${NAME} madeup\\101secretvalue`, },
  { called: 'a line continued with a backslash', line: `set -gx ${NAME} madeup\\\nsecretvalue`, },
  { called: 'multiple values that fish joins with spaces', line: `set -gx ${NAME} madeup secret value`, },
  { called: 'a value with a comment after it', line: `set -gx ${NAME} madeupsecretvalue # a note`, },
];

/**
 What real fish exports for one start file line.

 @param line - the line of the start file

 @param environment - the home and configuration folder fish runs with

 @returns what fish printed for the exported variable
 */
function whatFishExports({ line, environment, }: {
  readonly line: string;
  readonly environment: Readonly<Record<string, string>>;
},): string {
  /**
   A real fish run with no configuration of its own, assigning the line and printing what it exported.
   */
  const shell = spawnSync('fish', ['--no-config', '-c', `${line}\n\nprintf '%s' "$${NAME}"`,], {
    encoding: 'utf8',
    env: environment,
  },);
  if (shell.status !== 0) {
    throw new Error(`fish refused ${JSON.stringify(line,)}: ${shell.stderr}`,);
  }
  return shell.stdout;
}

/**
 Makes a disposable home, writes the line into the fish configuration file and returns the environment fish runs with.

 @param line - the line of the start file

 @returns the home's path, the environment and a disposer
 */
async function homeWithFishLine({ line, }: { readonly line: string },): Promise<{
  readonly home: string;
  readonly environment: Readonly<Record<string, string>>;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   The disposable home folder.
   */
  const disposable = await makeDisposableHome({ prefix: 'pi-fish-value-', },);
  /**
   The folder the fish configuration folder sits in.
   */
  const xdg = join(disposable.path, 'xdg',);
  await writeFileInHome({
    home: disposable.path,
    relativePath: 'xdg/fish/config.fish',
    text: `${line}\n`,
  },);
  /**
   The environment both fish and the reader are given.
   */
  const environment = {
    HOME: disposable.path,
    XDG_CONFIG_HOME: xdg,
    PATH: process.env.PATH ?? '',
  };
  return {
    home: disposable.path,
    environment,
    async [Symbol.asyncDispose]() {
      await disposable[Symbol.asyncDispose]();
    },
  };
}

await describe({
  name: 'a fish start file value is what fish exports, or a stop',
  concurrency: 1,
  children: [
    ...SPELLINGS.map(function eachSpelling(spelling,) {
      return it({
        name: `${spelling.called} is read as fish exports it`,
        fn: async () => {
          await using fixture = await homeWithFishLine({ line: spelling.line, },);
          /**
           What real fish exported for the line.
           */
          const exported = whatFishExports({
            line: spelling.line,
            environment: {
              HOME: fixture.home,
              XDG_CONFIG_HOME: fixture.environment.XDG_CONFIG_HOME ?? '',
              PATH: fixture.environment.PATH ?? '',
            },
          },);
          /**
           What this reader armed from the same file.
           */
          const read = await valuesInShellStartFiles({
            home: fixture.home,
            environment: { XDG_CONFIG_HOME: fixture.environment.XDG_CONFIG_HOME ?? '', },
          },);
          expect(read.values.map(function valueOf(value,) {
            return value.value;
          },),).toContain(exported,);
        },
      },);
    },),
    it({
      name: 'reads a universal variable from the fish_variables file real fish wrote',
      fn: async () => {
        await using home = await makeDisposableHome({ prefix: 'pi-fish-universal-', },);
        /**
         The folder the fish configuration folder sits in.
         */
        const xdg = join(home.path, 'xdg',);
        /**
         Real fish writing one exported universal variable into its own fish_variables file.
         */
        const written = spawnSync('fish', ['-c', `set -Ux ${NAME} "universal value"`,], {
          encoding: 'utf8',
          env: {
            HOME: home.path,
            XDG_CONFIG_HOME: xdg,
            PATH: process.env.PATH ?? '',
          },
        },);
        expect(written.status,).toBe(0,);
        /**
         What this reader armed from the file.
         */
        const read = await valuesInShellStartFiles({
          home: home.path,
          environment: { XDG_CONFIG_HOME: xdg, },
        },);
        expect(read.values.map(function valueOf(value,) {
          return value.value;
        },),).toContain('universal value',);
      },
    },),
    it({
      name: 'stops on a fish value that computes, and takes the name from the environment when it holds it',
      fn: async () => {
        await using fixture = await homeWithFishLine({ line: `set -gx ${NAME} (printf %s madeupsecretvalue)`, },);
        await expect(valuesInShellStartFiles({
          home: fixture.home,
          environment: { XDG_CONFIG_HOME: fixture.environment.XDG_CONFIG_HOME ?? '', },
        },),).rejects.toBeInstanceOf(SecretEnvironmentUnreadableError,);
        /**
         What the reader arms when the driver's own environment holds the name.
         */
        const fromTheEnvironment = await valuesInShellStartFiles({
          home: fixture.home,
          environment: {
            XDG_CONFIG_HOME: fixture.environment.XDG_CONFIG_HOME ?? '',
            [NAME]: 'madeupsecretvalue',
          },
        },);
        expect(fromTheEnvironment.values.map(function valueOf(value,) {
          return value.value;
        },),).toContain('madeupsecretvalue',);
      },
    },),
  ],
},);

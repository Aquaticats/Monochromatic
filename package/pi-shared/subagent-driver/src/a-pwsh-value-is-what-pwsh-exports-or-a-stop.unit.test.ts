/**
 Every spelling a PowerShell 7 profile can write an environment variable in is held against the value real `pwsh` exports for
 it. A spelling this reader reads gives exactly what PowerShell gives; one it cannot read stops the run unless the
 environment holds the name.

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
const NAME = 'STAND_IN_PWSH_TOKEN';

/** The PowerShell program this test runs, found on the PATH the repository's tools are on. */
const PWSH = 'pwsh';

/** The character PowerShell uses to escape the next character inside a double-quoted string. */
const BACKTICK = String.fromCharCode(96,);

/**
 The PowerShell spellings, each with what PowerShell does with it.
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
  { called: 'a single-quoted value', line: `$env:${NAME} = 'madeupsecretvalue'`, },
  { called: 'a double-quoted value', line: `$env:${NAME} = "madeupsecretvalue"`, },
  { called: 'a single-quoted value with spaces and no spaces around equals', line: `$env:${NAME}='made up secret value'`, },
  { called: 'a doubled single quote', line: `$env:${NAME} = 'madeup''secretvalue'`, },
  { called: 'a doubled double quote', line: `$env:${NAME} = "madeup""secretvalue"`, },
  { called: 'a backtick-escaped quote', line: `$env:${NAME} = "madeup${BACKTICK}"secretvalue"`, },
  { called: 'a backtick-escaped backtick', line: `$env:${NAME} = "madeup${BACKTICK}${BACKTICK}secretvalue"`, },
  { called: 'a backtick-escaped dollar sign', line: `$env:${NAME} = "madeup${BACKTICK}$secretvalue"`, },
  { called: 'a newline escape', line: `$env:${NAME} = "madeup${BACKTICK}nsecretvalue"`, },
  { called: 'a tab escape', line: `$env:${NAME} = "madeup${BACKTICK}tsecretvalue"`, },
  { called: 'a unicode escape', line: `$env:${NAME} = "madeup${BACKTICK}u{00e9}secretvalue"`, },
  { called: 'a backtick that is literal inside single quotes', line: `$env:${NAME} = 'madeup${BACKTICK}nsecretvalue'`, },
  { called: 'a value with a comment after it', line: `$env:${NAME} = 'madeupsecretvalue' # a note`, },
  { called: 'a line continued with a backtick', line: `$env:${NAME} = ${BACKTICK}\n'madeupsecretvalue'`, },
];

/**
 What real PowerShell exports for one start file line.

 @param line - the line of the start file

 @param environment - the home and configuration folder pwsh runs with

 @returns what PowerShell printed for the exported variable
 */
function whatPwshExports({ line, environment, }: {
  readonly line: string;
  readonly environment: Readonly<Record<string, string>>;
},): string {
  /**
   A real PowerShell run with no profile, assigning the line and printing what it exported.
   */
  const shell = spawnSync(PWSH, ['-NoProfile', '-NonInteractive', '-Command', `${line}\n[Console]::Out.Write($env:${NAME})`,], {
    encoding: 'utf8',
    env: environment,
  },);
  if (shell.status !== 0) {
    throw new Error(`pwsh refused ${JSON.stringify(line,)}: ${shell.stderr}`,);
  }
  return shell.stdout;
}

/**
 Makes a disposable home, writes the line into the PowerShell profile and returns the home's path and environment.

 @param line - the line of the start file

 @returns the home's path, the environment and a disposer
 */
async function homeWithPwshLine({ line, }: { readonly line: string },): Promise<{
  readonly home: string;
  readonly environment: Readonly<Record<string, string>>;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   The disposable home folder.
   */
  const disposable = await makeDisposableHome({ prefix: 'pi-pwsh-value-', },);
  /**
   The folder the PowerShell configuration folder sits in.
   */
  const xdg = join(disposable.path, 'xdg',);
  await writeFileInHome({
    home: disposable.path,
    relativePath: 'xdg/powershell/Microsoft.PowerShell_profile.ps1',
    text: `${line}\n`,
  },);
  return {
    home: disposable.path,
    environment: {
      HOME: disposable.path,
      XDG_CONFIG_HOME: xdg,
      PATH: process.env.PATH ?? '',
    },
    async [Symbol.asyncDispose]() {
      await disposable[Symbol.asyncDispose]();
    },
  };
}

await describe({
  name: 'a PowerShell profile value is what pwsh exports, or a stop',
  concurrency: 1,
  children: [
    ...SPELLINGS.map(function eachSpelling(spelling,) {
      return it({
        name: `${spelling.called} is read as pwsh exports it`,
        fn: async () => {
          await using fixture = await homeWithPwshLine({ line: spelling.line, },);
          /**
           What real PowerShell exported for the line.
           */
          const exported = whatPwshExports({
            line: spelling.line,
            environment: fixture.environment,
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
      name: 'stops on a PowerShell value that is not a quoted string, and takes the name from the environment when it holds it',
      fn: async () => {
        await using fixture = await homeWithPwshLine({ line: `$env:${NAME} = Join-Path a b`, },);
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

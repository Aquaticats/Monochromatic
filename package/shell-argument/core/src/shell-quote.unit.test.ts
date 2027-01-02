import { spawnSync } from 'node:child_process';
import {
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { adversarialValues } from './adversarial-fixture.ts';
import { ShellArgumentError } from './error.ts';
import {
  powerShellQuote,
  shellQuote,
  shellQuoteForShell,
  type ShellName,
} from './shell-quote.ts';

/**
 Program each real shell starts to report the bytes of the one argument it received.
 A missing argument prints `<missing>`, which differs from the empty argument's empty hex text.
 */
const PRINT_ARGUMENT_HEX_SOURCE = "process.stdout.write(Buffer.from(process.argv[2] ?? '<missing>', 'utf8').toString('hex'));\n";

/**
 One real shell and the flags that make it read one command string without any start file.
 */
type ShellCase = {
  /**
   Name the shell is started by and the shell the word is quoted for.
   */
  readonly name: ShellName;

  /**
   Flags before the command string, so no profile or start file is read.
   */
  readonly arguments: readonly string[];
};

/**
 The four real shells the package quotes for.
 */
const SHELL_CASES: readonly ShellCase[] = [
  { name: 'bash', arguments: ['--noprofile', '--norc', '-c',], },
  { name: 'fish', arguments: ['--no-config', '-c',], },
  { name: 'pwsh', arguments: ['-NoProfile', '-Command',], },
  { name: 'zsh', arguments: ['--no-rcs', '-c',], },
];

/**
 Expand a quoted word with a real `sh` and return what the shell produced.

 @param word - shell word under test
 @returns the bytes `printf` wrote
 */
function expandWithShell(word: string): string {
  /**
   Shell run that prints its one argument unchanged.
   */
  const result = spawnSync('sh', ['-c', `printf %s ${word}`], { encoding: 'utf8' });
  return result.stdout;
}

/**
 Build an environment whose home and user folders are the disposable directory alone.

 @param home - disposable home directory
 @returns environment for one shell start
 */
function disposableShellEnvironment({ home, }: { readonly home: string; },): NodeJS.ProcessEnv {
  return {
    ...process.env,
    HOME: home,
    XDG_CACHE_HOME: join(home, 'cache',),
    XDG_CONFIG_HOME: join(home, 'config',),
    XDG_DATA_HOME: join(home, 'data',),
    XDG_STATE_HOME: join(home, 'state',),
    ZDOTDIR: home,
  };
}

/**
 A disposable home directory that removes itself when its scope ends.
 */
type DisposableHome = {
  /**
   Absolute path of the directory.
   */
  readonly path: string;

  /**
   Removes the directory.
   */
  [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Create a disposable home directory for one case.

 @returns the directory, disposed by `await using`
 */
async function disposableHome(): Promise<DisposableHome> {
  /**
   Absolute path of the new directory.
   */
  const path = await mkdtemp(join(scratchRoot(), 'shell-argument-',),);
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Hand one quoted argument to a real shell and return the hex of the bytes a real program received.

 @param shell - real shell that reads the command
 @param value - value the argument must equal
 @param home - disposable home directory for the shell
 @param script - program that prints its one argument as hex
 @returns hex of the bytes the program received, or the shell's failure text
 */
function argumentHexFromShell(
  {
    shell,
    value,
    home,
    script,
  }: {
    readonly shell: ShellCase;
    readonly value: string;
    readonly home: string;
    readonly script: string;
  },
): string {
  /**
   The node runtime quoted for that shell, so the started program is a real one rather than a builtin.
   */
  const program = shellQuoteForShell({ value: process.execPath, shell: shell.name, },);
  /**
   The program's path quoted for that shell.
   */
  const programScript = shellQuoteForShell({ value: script, shell: shell.name, },);
  /**
   The value under test as the shell's one argument.
   */
  const word = (shell.name === 'pwsh')
    ? powerShellQuote(value,)
    : shellQuoteForShell({ value, shell: shell.name, },);
  /**
   The command line each shell reads, with `&` before a quoted program path in PowerShell.
   */
  const command = shell.name === 'pwsh'
    ? `& ${program} ${programScript} ${word}`
    : `${program} ${programScript} ${word}`;
  /**
   What the shell did.
   */
  const result = spawnSync(shell.name, [...shell.arguments, command,], {
    encoding: 'utf8',
    env: disposableShellEnvironment({ home, },),
    cwd: home,
    timeout: 20_000,
  },);
  if (result.error !== undefined)
    return `could not start ${shell.name}: ${String(result.error,)}`;
  if (result.status !== 0)
    return `${shell.name} failed with status ${String(result.status,)}: ${result.stderr}`;
  return result.stdout.trim();
}

await describe({
  name: '',
  children: [
    describe({
      name: shellQuote.name,
      children: [
        ...adversarialValues.map(function roundTrip(value) {
          return it({
            name: `a real sh expands the quoted form of ${JSON.stringify(value)} to the value`,
            fn: async () => {
              expect(
                expandWithShell(shellQuote(value)),
              ).toBe(value);
            },
          });
        }),
        it({
          name: 'wraps a plain value in single quotes',
          fn: async () => {
            expect(shellQuote('plain')).toBe(`'plain'`);
          },
        }),
        it({
          name: 'spells each single quote as close, escaped quote, reopen',
          fn: async () => {
            expect(shellQuote(`a'b`)).toBe(String.raw`'a'\''b'`);
          },
        }),
        it({
          name: 'quotes the empty value as an empty word',
          fn: async () => {
            expect(shellQuote('')).toBe(`''`);
          },
        }),
        it({
          name: 'rejects a NUL character',
          fn: async () => {
            expect(() => shellQuote('a\0b')).toThrow(ShellArgumentError);
          },
        }),
      ],
    }),
    describe({
      name: shellQuoteForShell.name,
      children: [
        ...adversarialValues.map(function roundTripThroughEachShell(value) {
          return it({
            name: `each of the four real shells expands the quoted form of ${JSON.stringify(value)} to the same bytes`,
            fn: async () => {
              /**
               One disposable home for all four shell starts of this case.
               */
              await using home = await disposableHome();
              /**
               Program that prints the received argument as hex.
               */
              const script = join(home.path, 'print-argument-hex.mjs',);
              await writeFile(script, PRINT_ARGUMENT_HEX_SOURCE,);
              /**
               Hex of the bytes the value holds in UTF-8.
               */
              const expected = Buffer.from(value, 'utf8',).toString('hex',);
              for (const shell of SHELL_CASES) {
                expect({ shell: shell.name, hex: argumentHexFromShell({ shell, value, home: home.path, script, },), },)
                  .toEqual({ shell: shell.name, hex: expected, },);
              }
            },
          });
        }),
        ...SHELL_CASES.map(function rejectsNul(shell) {
          return it({
            name: `rejects a NUL character for ${shell.name}`,
            fn: async () => {
              expect(() => shellQuoteForShell({ value: 'a\0b', shell: shell.name, },),).toThrow(ShellArgumentError,);
            },
          });
        }),
        it({
          name: 'quotes bash and zsh with the POSIX close, escaped quote, reopen spelling',
          fn: async () => {
            expect(shellQuoteForShell({ value: `a'b`, shell: 'bash', },),).toBe(String.raw`'a'\''b'`);
            expect(shellQuoteForShell({ value: `a'b`, shell: 'zsh', },),).toBe(String.raw`'a'\''b'`);
          },
        }),
        it({
          name: 'escapes a backslash and a single quote inside fish single quotes, including a trailing backslash',
          fn: async () => {
            expect(shellQuoteForShell({ value: `a\\b'c`, shell: 'fish', },),).toBe(String.raw`'a\\b\'c'`);
            expect(shellQuoteForShell({ value: 'trailing\\', shell: 'fish', },),).toBe(String.raw`'trailing\\'`);
          },
        }),
        it({
          name: 'doubles every PowerShell single-quote character, including the curly ones, and keeps empty as two quotes',
          fn: async () => {
            expect(shellQuoteForShell({ value: `a'b`, shell: 'pwsh', },),).toBe(`'a''b'`);
            expect(shellQuoteForShell({ value: 'a\u2018b\u2019c\u201Ad\u201Be', shell: 'pwsh', },),)
              .toBe(`'a\u2018\u2018b\u2019\u2019c\u201A\u201Ad\u201B\u201Be'`);
            expect(shellQuoteForShell({ value: '', shell: 'pwsh', },),).toBe(`''`);
          },
        }),
      ],
    }),
  ],
});

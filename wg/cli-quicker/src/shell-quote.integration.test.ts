import {
  spawnSync,
} from 'node:child_process';
import {
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { shellQuote, } from '../dist/final/node/shell-quote.mjs';
import {
  endWithMissingPrograms,
  missingPrograms,
} from './fixture.required-programs.ts';
import { ADVERSARIAL, } from './fixture.shell-quote-adversarial.ts';

/**
 Shell the word is quoted for, taken from the parameter of the quoting function.
 */
type ShellName = Parameters<typeof shellQuote>[0]['shell'];

/**
 One real shell and the flags that make it read one command string without any start file.
 */
type ShellCase = {
  /**
   Program name looked up on PATH.
   */
  readonly program: string;

  /**
   Shell the word is quoted for.
   */
  readonly name: ShellName;

  /**
   Flags before the command string, so no profile or start file is read.
   */
  readonly arguments: readonly string[];
};

/**
 The four shells a printed command is written for.
 */
const SHELL_CASES: readonly ShellCase[] = [
  { program: 'bash', name: 'bash', arguments: ['--noprofile', '--norc', '-c',], },
  { program: 'fish', name: 'fish', arguments: ['--no-config', '-c',], },
  { program: 'pwsh', name: 'pwsh', arguments: ['-NoProfile', '-Command',], },
  { program: 'zsh', name: 'zsh', arguments: ['--no-rcs', '-c',], },
];

/**
 Shells the round trip is exercised with, including the POSIX `sh` the package is also used from.
 */
const NEEDED_SHELLS = ['bash', 'fish', 'pwsh', 'sh', 'zsh',] as const;

/**
 Program that prints the bytes of its one argument as hex, or `<missing>` when it received none.
 */
const PRINT_ARGUMENT_HEX_SOURCE = "process.stdout.write(Buffer.from(process.argv[2] ?? '<missing>', 'utf8').toString('hex'));\n";

/**
 Environment whose home and user folders are one disposable directory.

 @param home - disposable home directory

 @returns environment for one shell start
 */
function disposableEnvironment({ home, }: { readonly home: string; },): NodeJS.ProcessEnv {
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
 Longest a shell may take for one word, which only ends a shell that is stuck.
 Of 24 PowerShell starts with an empty home on 2026-12-31, at a load of 277,
 most took a quarter of a second and the slowest took 15.
 */
const SHELL_START_LIMIT_MILLISECONDS = 120_000;

/**
 Runs a shell that starts a real node program with one quoted argument,
 and returns the hex of the bytes the program received.

 @param shell - Shell program and its flags.

 @param shellName - Shell the word is quoted for.

 @param value - Value to quote and hand over.

 @param home - Disposable home directory.

 @param script - Program that prints its one argument as hex.

 @returns Hex of the received bytes, or the failure.

 @example
 ```ts
 await printedBy({ shell: shellCase, shellName: 'bash', value: 'a b', home, script });
 ```
 */
function printedBy(
  {
    shell,
    shellName,
    value,
    home,
    script,
  }: {
    readonly shell: ShellCase;
    readonly shellName: ShellName;
    readonly value: string;
    readonly home: string;
    readonly script: string;
  },
): string {
  /**
   The node runtime quoted for that shell, so a real program is started rather than a builtin.
   */
  const program = shellQuote({ value: process.execPath, shell: shellName, },);
  /**
   The program script path quoted for that shell.
   */
  const scriptWord = shellQuote({ value: script, shell: shellName, },);
  /**
   The value as the one argument handed over.
   */
  const word = shellQuote({ value, shell: shellName, },);
  /**
   The command line the shell reads; PowerShell needs `&` before a quoted program path.
   */
  const command = shellName === 'pwsh'
    ? `& ${program} ${scriptWord} ${word}`
    : `${program} ${scriptWord} ${word}`;
  /**
   What the shell did.
   */
  const result = spawnSync(shell.program, [...shell.arguments, command,], {
    encoding: 'utf8',
    env: disposableEnvironment({ home, },),
    cwd: home,
    timeout: SHELL_START_LIMIT_MILLISECONDS,
  },);
  if (result.error !== undefined)
    return `could not start ${shell.program}: ${String(result.error,)}`;
  if (result.status !== 0)
    return `${shell.program} failed with status ${String(result.status,)}: ${result.stderr}`;
  return result.stdout.trim();
}

/**
 Runs the cases with the shells this computer has.

 @example
 ```ts
 await runCases();
 ```
 */
async function runCases(): Promise<void> {
  /**
   One disposable home for every case and shell start of this run.
   */
  const created = await mkdtemp(join(scratchRoot(), 'wg-quicker-shell-quote-',),);
  await using cleanup = {
    path: created,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(created, { recursive: true, force: true, },);
    },
  };
  const home = cleanup.path;
  /**
   Program that prints its one argument as hex.
   */
  const script = join(home, 'print-argument-hex.mjs',);
  await writeFile(script, PRINT_ARGUMENT_HEX_SOURCE,);
  for (const shell of SHELL_CASES) {
    for (const value of ADVERSARIAL) {
      /**
       Hex of the bytes the value holds in UTF-8.
       */
      const expected = Buffer.from(value, 'utf8',).toString('hex',);
      const printed = printedBy({ shell, shellName: shell.name, value, home, script, },);
      if (printed !== expected)
        throw new Error(`wg-quicker shell-quote integration: ${shell.name} printed ${printed} for ${JSON.stringify(value,)}, expected ${expected}`,);
    }
  }
  for (const value of ADVERSARIAL.filter(function noControl(candidate,): boolean {
    return !Array.from(candidate,).some(function control(character,): boolean {
      const code = character.codePointAt(0,) ?? 0;
      return (code < 0x20) || ((code >= 0x7F) && (code <= 0x9F));
    },);
  },)) {
    const printed = printedBy({
      shell: { program: 'sh', name: 'bash', arguments: ['-c',], },
      shellName: 'bash',
      value,
      home,
      script,
    },);
    /**
     Hex of the bytes the value holds in UTF-8.
     */
    const expected = Buffer.from(value, 'utf8',).toString('hex',);
    if (printed !== expected)
      throw new Error(`wg-quicker shell-quote integration: sh printed ${printed} for ${JSON.stringify(value,)}, expected ${expected}`,);
  }
  console.log('wg-quicker shell-quote integration passed',);
}

/**
 Shells absent from this computer's search path.
 */
const missing = await missingPrograms({ names: NEEDED_SHELLS, },);
if (missing.length > 0)
  endWithMissingPrograms({
    what: 'shell quoting',
    needed: NEEDED_SHELLS,
    missing,
  },);
else
  await runCases();

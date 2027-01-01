import assert from 'node:assert/strict';
import { spawnSync, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { shellQuote, } from '../dist/final/node/shell-quote.mjs';
import {
  blockStatements,
  manualFinishSteps,
} from '../dist/final/node/tunnel-teardown-manual.mjs';
import {
  endWithMissingPrograms,
  missingPrograms,
} from './fixture.required-programs.ts';

/**
 Shell the commands are quoted for, taken from the facts type of the manual steps.
 */
type ShellName = NonNullable<Parameters<typeof manualFinishSteps>[0]['facts']['shell']>;

/**
 The four shells the printed commands are read back by.
 */
const NEEDED_SHELLS = ['bash', 'fish', 'pwsh', 'zsh',] as const;

/**
 One real shell and the flags that make it read one command string without any start file.
 */
type ShellCase = {
  /**
   Program name looked up on PATH and the shell the commands are quoted for.
   */
  readonly name: ShellName;

  /**
   Flags before the command string, so no profile or start file is read.
   */
  readonly arguments: readonly string[];
};

/**
 The four shells a person may read the printed commands in.
 */
const SHELL_CASES: readonly ShellCase[] = [
  { name: 'bash', arguments: ['--noprofile', '--norc', '-c',], },
  { name: 'fish', arguments: ['--no-config', '-c',], },
  { name: 'pwsh', arguments: ['-NoProfile', '-Command',], },
  { name: 'zsh', arguments: ['--no-rcs', '-c',], },
];

/**
 Source of the stand-in `sudo` and `ps` programs:
 each prints every word it received in angle brackets and ends the line.
 */
const STAND_IN_PROGRAM_SOURCE = '#!/bin/sh\nfor word in "$@"; do printf \'<%s>\' "$word"; done\nprintf \'\\n\'\n';

/**
 Program that asks the built shell resolution which shell started it and prints its name.
 */
const SHELL_PROBE_SOURCE = `const { shellOfPerson } = await import(${JSON.stringify(new URL('../dist/final/node/shell-of-the-person.mjs', import.meta.url,).href)});\nprocess.stdout.write(await shellOfPerson());\n`;

/**
 Interface the steps are written for.
 */
const INTERFACE_NAME = 'wgtest';

/**
 State file of that interface.
 */
const STATE_PATH = '/run/wg-quicker/interface-0123456789abcdef.json';

/**
 Path of the program that stops the application watcher.
 */
const COMPANION_PATH = '/opt/wg/target/release/wg-quicker-exempt';

/**
 Policy table of the interface.
 */
const POLICY_TABLE = 51_820;

/**
 State file path that a hostile or careless environment could produce:
 spaces, a quote, a semicolon, a command substitution, backticks and a newline.
 */
const HOSTILE_STATE_PATH = '/run/wg quicker/it\'s; $(touch injected) `touch injected`\nnext.json';

/**
 Program path with a space, a semicolon, a double quote and a substitution.
 */
const HOSTILE_COMPANION_PATH = '/opt/my tools/wg-quicker-exempt; touch injected $(touch injected) "quoted"';

/**
 The lines of the steps for hostile paths, quoted for one shell.

 @param shell - shell the printed commands are quoted for
 @returns the lines of the by-hand steps
 */
function hostileLines({ shell, }: { readonly shell: ShellName; },): readonly string[] {
  return manualFinishSteps({
    interfaceName: INTERFACE_NAME,
    facts: {
      statePath: HOSTILE_STATE_PATH,
      companionPath: HOSTILE_COMPANION_PATH,
      policyTable: POLICY_TABLE,
      shell,
    },
  },);
}

/**
 The commands among the lines:
 those that start with `sudo` or `ps`.

 @param lines - Lines of the steps.

 @returns The command lines in order.

 @example
 ```ts
 commandsOf({ lines: ['to look:', '  sudo cat x'] }); // ['  sudo cat x']
 ```
 */
function commandsOf({ lines, }: { readonly lines: readonly string[]; },): readonly string[] {
  return lines.filter((line,) => line.startsWith('  sudo ',) || line.startsWith('  ps ',),);
}

/**
 Runs a printed command in one shell with `sudo` and `ps` replaced by stand-in programs that print each word they
 were given in angle brackets, so what the shell made of the quoting can be read back.

 @param shell - shell that reads the command
 @param line - printed command line
 @param environment - environment with the stand-in programs first on PATH
 @returns what the stand-ins printed, or the shell's failure
 */
function wordsOf(
  {
    shell,
    line,
    environment,
  }: {
    readonly shell: ShellCase;
    readonly line: string;
    readonly environment: NodeJS.ProcessEnv;
  },
): string {
  /**
   What the shell ran.
   */
  const result = spawnSync(shell.name, [...shell.arguments, line,], {
    encoding: 'utf8',
    env: environment,
    cwd: environment.HOME,
    timeout: 20_000,
  },);
  if (result.error !== undefined)
    return `could not start ${shell.name}: ${String(result.error,)}`;
  if (result.status !== 0)
    return `${shell.name} failed with status ${String(result.status,)}: ${result.stderr}`;
  return result.stdout;
}

/**
 Runs the quoting cases with all four real shells.

 @example
 ```ts
 await runCases();
 ```
 */
async function runCases(): Promise<void> {
  /**
   One disposable folder holding the stand-in programs and the shell homes.
   */
  const created = await mkdtemp(join(scratchRoot(), 'wg-quicker-manual-steps-',),);
  await using cleanup = {
    path: created,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(created, { recursive: true, force: true, },);
    },
  };
  const folder = cleanup.path;
  /**
   Directory holding the stand-in `sudo` and `ps` programs.
   */
  const bin = join(folder, 'bin',);
  await mkdir(bin, { recursive: true, },);
  await writeFile(join(bin, 'sudo',), STAND_IN_PROGRAM_SOURCE,);
  await chmod(join(bin, 'sudo',), 0o755,);
  await writeFile(join(bin, 'ps',), STAND_IN_PROGRAM_SOURCE,);
  await chmod(join(bin, 'ps',), 0o755,);
  /**
   Home directory handed to every shell start, so no start file of the person is read.
   */
  const home = join(folder, 'home',);
  await mkdir(home, { recursive: true, },);
  /**
   Script that reports the shell that started its process.
   */
  const probe = join(folder, 'which-shell-started-me.mjs',);
  await writeFile(probe, SHELL_PROBE_SOURCE,);
  const baseEnvironment: NodeJS.ProcessEnv = {
    ...process.env,
    HOME: home,
    XDG_CACHE_HOME: join(home, 'cache',),
    XDG_CONFIG_HOME: join(home, 'config',),
    XDG_DATA_HOME: join(home, 'data',),
    XDG_STATE_HOME: join(home, 'state',),
    ZDOTDIR: home,
    PATH: `${bin}:${process.env.PATH ?? ''}`,
  };
  for (const shell of SHELL_CASES) {
    /**
     Node runtime quoted for this shell.
     */
    const nodeProgram = shellQuote({ value: process.execPath, shell: shell.name, },);
    /**
     Probe script path quoted for this shell.
     */
    const probePath = shellQuote({ value: probe, shell: shell.name, },);
    /**
     Command that asks the built program which shell started it,
     with a no-op command after it so the shell stays the program's parent instead of execing it.
     */
    const probeCommand = shell.name === 'pwsh'
      ? `& ${nodeProgram} ${probePath}; $null = $true`
      : shell.name === 'fish'
        ? `${nodeProgram} ${probePath}; true`
        : `${nodeProgram} ${probePath}; :`;
    assert.equal(
      wordsOf({ shell, line: probeCommand, environment: baseEnvironment, },),
      shell.name,
      `${shell.name}: shellOfPerson names the shell that started wg-quicker`,
    );
    assert.equal(
      wordsOf({ shell, line: '  sudo cat x', environment: baseEnvironment, },),
      '<cat><x>\n',
      `${shell.name}: a plain command keeps its words`,
    );
    /**
     The command lines for the hostile paths, quoted for this shell.
     */
    const commands = commandsOf({ lines: hostileLines({ shell: shell.name, },), },);
    for (const command of commands) {
      const printed = wordsOf({ shell, line: command, environment: baseEnvironment, },);
      assert.ok(printed.startsWith('<',), `${shell.name}: ${JSON.stringify(command,)} printed ${JSON.stringify(printed,)}`);
      assert.ok(printed.endsWith('>\n',), `${shell.name}: ${JSON.stringify(command,)} printed ${JSON.stringify(printed,)}`);
    }
    assert.equal(
      wordsOf({ shell, line: commands.find((line,) => line.startsWith('  sudo nft ',) && (!line.includes(' delete ',)),) ?? '', environment: baseEnvironment, },),
      `<nft><${blockStatements({ interfaceName: INTERFACE_NAME, },)}>\n`,
      `${shell.name}: the traffic block is one nft argument`,
    );
    assert.equal(
      wordsOf({ shell, line: commands.find((line,) => line.startsWith('  sudo mv ',),) ?? '', environment: baseEnvironment, },),
      `<mv><${HOSTILE_STATE_PATH}><${HOSTILE_STATE_PATH}.damaged>\n`,
      `${shell.name}: the state file and its damaged name are each one word`,
    );
    assert.equal(
      wordsOf({ shell, line: commands.find((line,) => line.includes(' watch-stop ',),) ?? '', environment: baseEnvironment, },),
      `<${HOSTILE_COMPANION_PATH}><watch-stop><${INTERFACE_NAME}>\n`,
      `${shell.name}: the companion path is one word`,
    );
    assert.equal(
      wordsOf({ shell, line: commands.find((line,) => line.startsWith('  sudo cat ',) && line.includes('watcher',),) ?? '', environment: baseEnvironment, },),
      `<cat><${HOSTILE_STATE_PATH}.watcher.json>\n`,
      `${shell.name}: the watcher record path is one word`,
    );
    assert.equal(
      wordsOf({ shell, line: commands.find((line,) => line.startsWith('  sudo rm ',),) ?? '', environment: baseEnvironment, },),
      `<rm><--force><${HOSTILE_STATE_PATH}><${HOSTILE_STATE_PATH}.watcher.json>\n`,
      `${shell.name}: the state file and its watcher record are one word each`,
    );
  }
  console.log('wg-quicker manual step quoting integration passed',);
}

/**
 Shells absent from this computer's search path.
 */
const missing = await missingPrograms({ names: NEEDED_SHELLS, },);
if (missing.length > 0)
  endWithMissingPrograms({
    what: 'manual step quoting',
    needed: NEEDED_SHELLS,
    missing,
  },);
else
  await runCases();

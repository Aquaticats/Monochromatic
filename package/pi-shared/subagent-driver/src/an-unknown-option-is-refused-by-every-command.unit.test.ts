/**
 Every command of this package that parses its own options refuses an option it does not know, a value option without its value and a
 half-given pair, in a sentence that names the option and its valid form, before it writes, publishes or removes anything.

 The commands are read from the package's own `bin` list, never from a typed list, so a command added to the package joins this test
 without an edit here. The two guards that stand in for a system program take another command's free-form words and parse no option
 of their own, so their sources name `theCallAStandInWasGiven`, which tells them apart from the package's option-parsing commands.

 @module
 */

import { spawn, } from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { dirname, join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 The package's source folder, which holds each command's source file.
 */
const SOURCE_FOLDER = import.meta.dirname;

/**
 The package's own manifest, whose `bin` list names every command.
 */
const PACKAGE_JSON = new URL('../package.json', import.meta.url,);

/**
 The word an unknown-option probe passes to a command.
 */
const UNKNOWN_OPTION = '--bogus-option=ignored';

/**
 Seconds one command may take to refuse its command line.
 */
const COMMAND_SECONDS = 30;

/**
 Runs one command source and answers its status and streams.

 @param request - the command name, its words, its folder and its environment

 @returns the status and both streams

 @example
 ```ts
 const ran = await runCommand({ command: 'send-a-note-to-each-run-named', words: [], folder: '/t', environment: {}, });
 ```
 */
async function runCommand({
  command,
  words,
  folder,
  environment,
}: {
  readonly command: string;
  readonly words: readonly string[];
  readonly folder: string;
  readonly environment: Readonly<Record<string, string>>;
},): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  return await new Promise(function run(resolve, reject,) {
    /**
     The command's child process.
     */
    const child = spawn(
      process.execPath,
      [
        join(SOURCE_FOLDER, `${command}.ts`,),
        ...words,
      ],
      {
        cwd: folder,
        env: environment,
        stdio: [
          'ignore',
          'pipe',
          'pipe',
        ],
      },
    );
    /**
     What standard output printed.
     */
    const stdout: string[] = [];
    /**
     What standard error printed.
     */
    const stderr: string[] = [];
    /**
     The bound that ends a command that never answers.
     */
    const timer = setTimeout(function stop() {
      child.kill('SIGKILL',);
      reject(new Error(`the command ${command} did not end within ${String(COMMAND_SECONDS,)} seconds`,),);
    }, COMMAND_SECONDS * 1_000,);
    child.stdout.on('data', function take(chunk: Buffer) {
      stdout.push(String(chunk,),);
    },);
    child.stderr.on('data', function take(chunk: Buffer) {
      stderr.push(String(chunk,),);
    },);
    child.on('error', function failed(error: Error) {
      clearTimeout(timer,);
      reject(error,);
    },);
    child.on('close', function ended(code,) {
      clearTimeout(timer,);
      resolve({
        status: ((typeof code) === 'number') ? code : 1,
        stdout: stdout.join('',),
        stderr: stderr.join('',),
      },);
    },);
  },);
}

/**
 Reads the package's own `bin` entries and the sources that parse their own options.

 @returns each command name with its source text

 @example
 ```ts
 const commands = await optionParsingCommands();
 ```
 */
async function optionParsingCommands(): Promise<readonly {
  readonly name: string;
  readonly source: string;
}[]> {
  /**
   The package manifest's text.
   */
  const manifest = JSON.parse(await readFile(PACKAGE_JSON, 'utf8',),) as {
    readonly bin: Readonly<Record<string, string>>;
  };
  /**
   Each command with its source text, keeping those that parse their own options.
   */
  const commands: {
    readonly name: string;
    readonly source: string;
  }[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- each source is read before the next so the list keeps the manifest's order
     and the file reads stay one at a time. See doc/lint/sequential-awaits.md. */
  for (const name of Object.keys(manifest.bin,)) {
    /**
     The command's source text.
     */
    const source = await readFile(
      join(SOURCE_FOLDER, `${name}.ts`,),
      'utf8',
    );
    if (source.includes('theCallAStandInWasGiven',)) {
      continue;
    }
    commands.push({
      name,
      source,
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return commands;
}

/**
 A throwaway environment, home and folder for one command's probe.

 @returns the folder, its environment and its disposer

 @example
 ```ts
 await using probe = await makeProbe();
 ```
 */
async function makeProbe(): Promise<{
  readonly folder: string;
  readonly environment: Readonly<Record<string, string>>;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   The throwaway folder.
   */
  const folder = await mkdtemp(join(scratchRoot(), 'pi-command-refusal-',),);
  /**
   Its own home folder.
   */
  const home = join(folder, 'home',);
  await mkdir(home, { recursive: true, },);
  return {
    folder,
    environment: {
      PATH: [dirname(process.execPath,), '/usr/bin', '/bin',].join(':',),
      HOME: home,
      TMPDIR: folder,
      DBUS_SESSION_BUS_ADDRESS: '',
    },
    async [Symbol.asyncDispose]() {
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

await describe({
  name: '',
  children: [
    it({
      name: 'every command from the package bin list refuses an unknown option with a sentence naming it and its valid form',
      fn: async () => {
        await using probe = await makeProbe();
        /**
         Every command that did not refuse the unknown option, naming what it printed.
         */
        const accepted: string[] = [];
        /* oxlint-disable eslint/no-await-in-loop -- one command runs at a time so its refusal is named in order and the
           test starts no more than one process of the package at once. See doc/lint/sequential-awaits.md. */
        for (const command of await optionParsingCommands()) {
          /**
           What the command answered to the unknown option.
           */
          const ran = await runCommand({
            command: command.name,
            words: [UNKNOWN_OPTION,],
            folder: probe.folder,
            environment: probe.environment,
          },);
          /**
           Both streams as one text.
           */
          const shown = `${ran.stdout}${ran.stderr}`;
          if ((ran.status === 0)
            || (!shown.includes('--bogus-option',))
            || (!shown.includes('Usage:',))) {
            accepted.push(`${command.name}: status ${String(ran.status,)}: ${shown.slice(0, 300,)}`,);
          }
        }
        /* oxlint-enable eslint/no-await-in-loop */
        expect(accepted,).toEqual([],);
      },
      timeout: 120_000,
    },),
    it({
      name: "a removed run's worktree is not touched by a half-given clean pair or a clean folder that leaves the worktree",
      fn: async () => {
        await using probe = await makeProbe();
        /**
         The words every removal probe gives.
         */
        const commonWords = [
          `--checkout-folder=${join(probe.folder, 'checkout',)}`,
          `--runs-folder=${join(probe.folder, 'runs',)}`,
          `--review-folder=${join(probe.folder, 'reviews',)}`,
          `--process-folder=${join(probe.folder, 'proc',)}`,
          '--apply',
        ];
        /**
         What the command answered to a clean folder without its clean word.
         */
        const half = await runCommand({
          command: 'remove-finished-worktrees',
          words: [...commonWords, '--clean-folder=target',],
          folder: probe.folder,
          environment: probe.environment,
        },);
        expect(half.status,).not.toBe(0,);
        expect(`${half.stdout}${half.stderr}`,).toContain('--clean-folder',);
        expect(`${half.stdout}${half.stderr}`,).toContain('--clean-word',);
        expect(`${half.stdout}${half.stderr}`,).toContain('--clean-folder=<path>',);
        /**
         What the command answered to a clean folder that climbs out of the worktree.
         */
        const escaping = await runCommand({
          command: 'remove-finished-worktrees',
          words: [...commonWords, '--clean-folder=../outside', '--clean-word=clean',],
          folder: probe.folder,
          environment: probe.environment,
        },);
        expect(escaping.status,).not.toBe(0,);
        expect(`${escaping.stdout}${escaping.stderr}`,).toContain('--clean-folder=../outside',);
        expect(`${escaping.stdout}${escaping.stderr}`,).toContain('leaves the worktree',);
        /**
         The entries the probe folder holds, which name no checkout, run or worktree the command made.
         */
        const entries = await readdir(probe.folder,);
        expect(entries,).toEqual(['home',],);
      },
    },),
    it({
      name: 'send-a-note-to-each-run-named refuses an unknown option and a value option without its value, leaving the inbox empty',
      fn: async () => {
        await using probe = await makeProbe();
        /**
         The run folder with a feed and an empty inbox.
         */
        const runFolder = join(probe.folder, 'runs', 'a-round-1',);
        await mkdir(join(runFolder, 'inbox',), { recursive: true, },);
        await writeFile(join(runFolder, 'feed.jsonl',), '\n',);
        /**
         The note file the command would publish.
         */
        const noteFile = join(probe.folder, 'note.txt',);
        await writeFile(noteFile, 'the note\n',);
        /**
         What the command answered to an unknown option alongside a complete request.
         */
        const unknown = await runCommand({
          command: 'send-a-note-to-each-run-named',
          words: [
            '--name=a-note.txt',
            `--text=${noteFile}`,
            `--run-folder=${runFolder}`,
            UNKNOWN_OPTION,
          ],
          folder: probe.folder,
          environment: probe.environment,
        },);
        expect(unknown.status,).not.toBe(0,);
        expect(`${unknown.stdout}${unknown.stderr}`,).toContain('--bogus-option',);
        expect(`${unknown.stdout}${unknown.stderr}`,).toContain('Usage:',);
        /**
         What the command answered to an option with no value after it.
         */
        const missing = await runCommand({
          command: 'send-a-note-to-each-run-named',
          words: [
            '--name',
            '--text',
            noteFile,
            '--run-folder',
            runFolder,
          ],
          folder: probe.folder,
          environment: probe.environment,
        },);
        expect(missing.status,).not.toBe(0,);
        expect(`${missing.stdout}${missing.stderr}`,).toContain('--name needs a value',);
        expect(`${missing.stdout}${missing.stderr}`,).toContain('--name=<value>',);
        /**
         Every entry of the inbox, which is none because neither refusal wrote a note.
         */
        const entries = await readdir(join(runFolder, 'inbox',),);
        expect(entries,).toEqual([],);
      },
    },),
  ],
},);

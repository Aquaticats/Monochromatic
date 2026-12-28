/**
 A folder of a test's own holding a runs folder, a queue of held batches, a folder of started batches, a `.git` folder so a command
 reads it as a checkout, and the stand-in programs a launcher and a pass run, thrown away when the test ends.

 The stand-in `systemd-run` is the program a batch's unit would be started by: it creates a run folder for every round of the batch
 list it is given, and appends its own words to a log the test reads, so a start is evidenced by files a test can name. `systemctl`
 answers that no unit is active and lists one other round as running, `ps` names no worktree add, `launcher` prints a `PATH`, and the gate
 answers `yes` with one line saying why.

 Nothing here starts a unit, a run or a container, and nothing here reads this workstation's own runs folder or queue: every path is
 under the folder this module made.

 @module
 */

import {
  chmod,
  mkdir,
  mkdtemp,
  readdir,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  dirname,
  join,
} from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  type CommandOutput,
  runCommandWithChildProcess,
} from '../dist/final/node/index.mjs';

/**
 The mode a stand-in program is written with, which lets its own account run it and no one else write it.
 */
const PROGRAM_MODE = 0o700;

/**
 The variable the stand-in `systemd-run` reads the folder a batch's rounds get run folders in from.
 */
export const STAND_IN_RUNS_VARIABLE = 'PI_TEST_STAND_IN_RUN_FOLDERS';

/**
 The variable the stand-in `systemd-run` appends its own words to.
 */
export const STAND_IN_LOG_VARIABLE = 'PI_TEST_STAND_IN_SYSTEMD_RUN_LOG';

/**
 A folder a test throws away: a runs folder, a queue of held batches, a folder of started batches, the stand-in programs, the gate
 and the log the stand-in `systemd-run` writes.
 */
export type LauncherFolder = {
  /**
   The folder everything else is in, which every command is run in.
   */
  readonly path: string;

  /**
   The folder the prompts and the batch lists are written in.
   */
  readonly runs: string;

  /**
   The queue of held batches.
   */
  readonly waiting: string;

  /**
   The folder a started batch's held file moves to.
   */
  readonly started: string;

  /**
   The folder of stand-in programs.
   */
  readonly bins: string;

  /**
   The gate a pass asks, which is a stand-in that allows every pass.
   */
  readonly gate: string;

  /**
   The log the stand-in `systemd-run` appends its own words to.
   */
  readonly systemdRunLog: string;

  /**
   Throws the folder away when the test ends.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Writes one stand-in program, which the caller's `PATH` finds by its name.

 @param folder - the folder it is written in

 @param name - the name the stand-in answers to

 @param body - the lines it runs

 @example
 ```ts
 await writeProgram({ folder: '/t/bin', name: 'ps', body: 'exit 0' },);
 ```
 */
async function writeProgram({
  folder,
  name,
  body,
}: {
  readonly folder: string;
  readonly name: string;
  readonly body: string;
},): Promise<void> {
  /**
   The program's file.
   */
  const file = join(
    folder,
    name,
  );
  await writeFile(
    file,
    `#!/usr/bin/env bash\n${body}\n`,
  );
  await chmod(
    file,
    PROGRAM_MODE,
  );
}

/**
 Reads the program the stand-in `systemd-run` runs: one run folder for every round of the batch list it is given.

 A run folder is `<the round's name>-<digits>`, the shape a round's own run folder has, and its digits are the clock's, so a round that
 already had a run folder gets one more rather than the same one again.

 The program reads its two arguments, which are the list's path and the folder the run folders go in, and holds no single quote, so it
 stands inside the stand-in's own single-quoted words.

 @returns the program

 @example
 ```ts
 const program = roundsOfTheListGiven();
 ```
 */
function roundsOfTheListGiven(): string {
  return [
    'const fs = require("node:fs");',
    'const path = require("node:path");',
    'const listed = JSON.parse(fs.readFileSync(process.argv[1], "utf8"));',
    'const now = String(Date.now());',
    'for (const [index, entry] of listed.entries()) {',
    '  fs.mkdirSync(path.join(process.argv[2], entry.name + "-" + now + String(index)), { recursive: true });',
    '}',
  ].join(' ',);
}

/**
 Makes a folder with a runs folder, a queue of held batches, a folder of started batches, a checkout marker and the stand-in programs.

 @returns the folder, and what throws it away

 @example
 ```ts
 await using folder = await makeLauncherFolder();
 ```
 */
export async function makeLauncherFolder(): Promise<LauncherFolder> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(
    scratchRoot(),
    'pi-a-launcher-finds-its-list-',
  ),);
  /**
   The runs folder, its prompts and its batch lists live in.
   */
  const runs = join(
    path,
    'runs',
  );
  /**
   The queue of held batches.
   */
  const waiting = join(
    path,
    'waiting',
  );
  /**
   The folder a started batch's held file moves to.
   */
  const started = join(
    path,
    'started',
  );
  /**
   The folder of stand-in programs.
   */
  const bins = join(
    path,
    'bin',
  );
  /* oxlint-disable eslint/no-await-in-loop -- four folders made in turn, so a failure names the one that failed. */
  for (const folder of [
    runs,
    waiting,
    started,
    bins,
  ]) {
    await mkdir(
      folder,
      { recursive: true, },
    );
  }
  /* oxlint-enable eslint/no-await-in-loop */
  await mkdir(
    join(
      path,
      '.git',
    ),
    { recursive: true, },
  );
  await mkdir(
    join(
      path,
      '.chromapm',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      path,
      '.chromapm',
      'environment.list',
    ),
    '',
  );
  /**
   The log the stand-in `systemd-run` writes.
   */
  const systemdRunLog = join(
    path,
    'systemd-run.log',
  );
  await writeFile(
    systemdRunLog,
    '',
  );
  /**
   The program the stand-in `systemd-run` runs, whose two arguments are the list and the folder of run folders.
   */
  const rounds = roundsOfTheListGiven();
  await writeProgram({
    folder: bins,
    name: 'systemd-run',
    body: `list=""
for word in "$@"; do
  case "$word" in
    --batch-file=*) list="\${word#--batch-file=}" ;;
  esac
done
printf '%s\\n' "$*" >> "${systemdRunLog}"
node -e '${rounds}' "$list" "\${${STAND_IN_RUNS_VARIABLE}}"
exit 0`,
  },);
  await writeProgram({
    folder: bins,
    name: 'ps',
    body: `printf '%s\\n' 'node    node a-command-that-adds-nothing'`,
  },);
  await writeProgram({
    folder: bins,
    name: 'systemctl',
    body: [
      // The words of a state question carry `is-active` whatever else is on the line, so every caller is answered by the same
      // stand-in: `systemctl --user is-active` and `systemctl --user --no-ask-password is-active`.
      'for word in "$@"; do',
      String.raw`  if [ "$word" = "is-active" ]; then printf '%s\n' 'inactive'; exit 3; fi`,
      'done',
      `printf '%s\\n' 'pi-a-round-that-was-running.service loaded active running a round'`,
    ].join('\n',),
  },);
  /**
   The gate a pass asks, which is a stand-in for the pools' own answer and never the gate of this package.
   */
  const gate = join(
    path,
    'a-gate-that-allows.ts',
  );
  await writeFile(
    gate,
    'process.stdout.write("yes\\nthe pool cut 1 run(s)\\n");\n',
  );
  return {
    path,
    runs,
    waiting,
    started,
    bins,
    gate,
    systemdRunLog,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        path,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

/**
 Reads the run folders one round has in a runs folder, which is every entry named `<the round's name>-<digits>`.

 @param folder - the folder the test made

 @param name - the round's name

 @returns the entries, in the runs folder's order

 @example
 ```ts
 const folders = await runFoldersOf({ folder, name: 'a-round' },);
 ```
 */
export async function runFoldersOf({
  folder,
  name,
}: {
  readonly folder: LauncherFolder;
  readonly name: string;
},): Promise<readonly string[]> {
  return (await readdir(folder.runs,)).filter(function isItsRunFolder(entry,) {
    return entry.startsWith(`${name}-`,) && isDigitsOnly({ text: entry.slice(name.length + 1,), });
  },);
}

/**
 Reads whether text is made of digits and nothing else.

 @param text - the text to read

 @returns whether every character of it is a digit, and there is at least one

 @example
 ```ts
 const isANumber = isDigitsOnly({ text: '42' },);
 ```
 */
function isDigitsOnly({ text, }: { readonly text: string },): boolean {
  if (text.length === 0) {
    return false;
  }
  for (let index = 0; index < text.length; index += 1) {
    /**
     The character at this position.
     */
    const character = text.charAt(index,);
    if ((character < '0') || (character > '9')) {
      return false;
    }
  }
  return true;
}

/**
 Runs one command of this package as a program, in the folder the test made.

 @param folder - the folder the test made

 @param command - the command's own file

 @param words - the words it is given

 @returns the status and both streams

 @example
 ```ts
 const ran = await runACommand({ folder, command: '/pkg/src/a.ts', words: ['--batch=a'] },);
 ```
 */
export async function runACommand({
  folder,
  command,
  words,
}: {
  readonly folder: LauncherFolder;
  readonly command: string;
  readonly words: readonly string[];
},): Promise<CommandOutput> {
  return await runCommandWithChildProcess({
    command: process.execPath,
    words: [
      command,
      ...words,
    ],
    folder: folder.path,
    timeoutMilliseconds: 120_000,
    // The stand-in programs come first on the `PATH`, the folder is the account's home, and the bus a command would ask is left
    // unset: no command of a test reaches a unit of this account.
    environment: {
      PATH: [
        folder.bins,
        dirname(process.execPath,),
        '/usr/bin',
      ].join(delimiter,),
      HOME: folder.path,
      DBUS_SESSION_BUS_ADDRESS: '',
      [STAND_IN_RUNS_VARIABLE]: folder.runs,
      [STAND_IN_LOG_VARIABLE]: folder.systemdRunLog,
    },
  },);
}

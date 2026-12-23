#!/usr/bin/env node
/**
 Labelled stand-ins for the README recordings of `@monochromatic-dev/pi-shared-subagent-driver`.

 Each symlink in the invented home's `bin` chooses one program by its own name.
 The stand-ins answer only the requests these recordings make, with sample text
 answers, and say `stand-in` on standard error when they run.

 @module
 */

import {
  spawn,
} from 'node:child_process';
import {
  once,
} from 'node:events';
import {
  access,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
} from 'node:path';
import {
  argv,
  env,
  exit,
  hrtime,
  stderr,
  stdout,
} from 'node:process';
import {
  setTimeout as wait,
} from 'node:timers/promises';

/**
 The name the program was started under.
 */
const NAME = basename(argv[1] ?? '',);

/**
 Arguments after the program name.
 */
const ARGS = argv.slice(2,);

/**
 Invented home folder of the recording.
 */
const HOME = env.HOME ?? '/home/recorder';

/**
 The request as one line.
 */
const REQUEST = ARGS.join(' ',);

/**
 The mark the stand-in unit writes when its command has ended.
 */
const DONE_MARK = `${HOME}/.standin-unit-done`;

/**
 Position `findIndex` answers when nothing matched.
 */
const NOT_FOUND = -1;

/**
 Nanoseconds in one microsecond.
 */
const NANOSECONDS_PER_MICROSECOND = 1_000n;

/**
 Microseconds the invented unit has been up.
 */
const UNIT_START_MICROSECONDS_AGO = 2_880_000_000;

/**
 The invented unit's start on the monotonic clock, in microseconds.
 */
const UNIT_START = String(
  Number(hrtime.bigint() / NANOSECONDS_PER_MICROSECOND,) - UNIT_START_MICROSECONDS_AGO,
);

/**
 The waits of the unit-state check, in milliseconds.
 */
const WAITS = {
  first: 1_000,
  second: 2_000,
  settle: 500,
} as const;

/**
 Reports an unexpected request and ends with status 2.

 @param detail - the request this stand-in does not answer
 */
function fail(detail: string,): never {
  stderr.write(`${NAME} (stand-in): unexpected request: ${detail}\n`,);
  exit(2,);
}

/**
 Reports whether a path is there.

 @param path - the path to look for

 @returns whether the path can be read
 */
async function pathIsThere(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    if (
      Error.isError(error,)
        && ('code' in error)
        && (error.code === 'ENOENT')
    ) {
      return false;
    }
    stderr.write(`${NAME} (stand-in): could not look at ${path}: ${String(error,)}\n`,);
    throw error;
  }
}

/**
 Runs one program with this terminal's streams and answers its exit status.

 @param program - the program to run

 @param words - its arguments

 @param environment - its environment, or this process's own when absent

 @returns the status the program exited with
 */
async function runProgram({
  program,
  words,
  environment,
}: {
  readonly program: string;
  readonly words: readonly string[];
  readonly environment?: NodeJS.ProcessEnv;
},): Promise<number> {
  /**
   What the process reported when it closed.
   */
  const closed: readonly unknown[] = await once(
    spawn(
      program,
      [...words,],
      {
        stdio: 'inherit',
        ...(environment === undefined ? {} : { env: environment, }),
      },
    ),
    'close',
  );
  /**
   The status it exited with.
   */
  const [status,] = closed;
  return ((typeof status) === 'number') ? status : 1;
}

/**
 Reads the unit invocation from `systemd-run` options and words.

 @param words - the arguments after `systemd-run`

 @returns the unit environment and the command words
 */
function unitInvocationOf(words: readonly string[],): {
  readonly environment: Record<string, string>;
  readonly command: readonly string[]
} {
  /**
   The environment variables the unit receives.
   */
  const environment: Record<string, string> = {};
  /**
   The position of the command word.
   */
  const commandAt = words.findIndex(function isACommandWord(word,) {
    return !word.startsWith('--',);
  },);
  if (commandAt === NOT_FOUND) fail(`systemd-run ${words.join(' ',)}`);
  for (const word of words.slice(
    0,
    commandAt,
  )) {
    if (word.startsWith('--setenv=PATH=')) {
      environment.PATH = word.slice('--setenv=PATH='.length,);
    }
    else if (word.startsWith('--setenv=HOME=')) {
      environment.HOME = word.slice('--setenv=HOME='.length,);
    }
  }
  return {
    environment,
    command: words.slice(commandAt,),
  };
}

if (NAME === 'launcher') {
  stderr.write(`${NAME} (stand-in): prints the PATH of this recording shell\n`,);
  if (REQUEST !== 'exec -- printenv PATH') fail(`launcher ${REQUEST}`);
  stdout.write(`${env.PATH ?? ''}\n`,);
}
else if (NAME === 'ps') {
  stderr.write(`${NAME} (stand-in): prints the invented process table of these recordings\n`,);
  if (!ARGS.includes('-e',)) fail(`ps ${REQUEST}`);
  if (!ARGS.includes('--no-headers',)) fail(`ps ${REQUEST}`);
  stdout.write(await readFile(`${HOME}/stand-ins/ps-table.txt`,),);
}
else if (NAME === 'git') {
  stderr.write(`${NAME} (stand-in): answers the wrapper preflight and passes rev-parse to real Git\n`,);
  if (
    (ARGS[0] === 'monochromatic-git-policy-cli')
      && (ARGS[1] === '--help')
  ) {
    stdout.write('Usage: git monochromatic-git-policy-cli <command> [options]\n',);
    exit(0,);
  }
  if (ARGS[0] === 'rev-parse') {
    process.exitCode = await runProgram({
      program: '/usr/bin/git',
      words: ARGS,
    },);
  }
  else {
    fail(`git ${REQUEST}`);
  }
}
else if (NAME === 'pi') {
  stderr.write(`${NAME} (stand-in): answers Pi help and runs the package's stand-in Pi\n`,);
  if (ARGS.includes('--help',)) {
    stdout.write('Usage: pi [options] (stand-in)\n',);
  }
  else {
    process.exitCode = await runProgram({
      program: process.execPath,
      words: [
        `${HOME}/node_modules/@monochromatic-dev/pi-shared-subagent-driver/dist/final/node/a-stand-in-pi-that-takes-a-turn.mjs`,
        ...ARGS,
      ],
      environment: env,
    },);
  }
}
else if (NAME === 'systemctl') {
  stderr.write(`${NAME} (stand-in): answers only the service-manager requests of these recordings\n`,);
  if (REQUEST.includes('--property=Id,ActiveState')) {
    /**
     The unit property template.
     */
    const template = await readFile(
      `${HOME}/stand-ins/systemctl-properties.txt`,
      'utf8',
    );
    stdout.write(template.replace(
      '@START@',
      UNIT_START,
    ),);
  }
  else if (REQUEST.includes('--property=LoadState')) {
    stdout.write('not-found\n',);
  }
  else if (REQUEST.includes('--property=ActiveState')) {
    await wait(WAITS.first,);
    if (!(await pathIsThere(DONE_MARK,))) await wait(WAITS.second,);
    if (!(await pathIsThere(DONE_MARK,))) fail(`unit of systemctl ${REQUEST} did not end in 3 s`);
    await wait(WAITS.settle,);
    stdout.write('inactive\n',);
  }
  else if (REQUEST.includes('is-active')) {
    stdout.write('inactive\n',);
    process.exitCode = 3;
  }
  else {
    fail(`systemctl ${REQUEST}`);
  }
}
else if (NAME === 'systemd-run') {
  stderr.write(`${NAME} (stand-in): runs the unit command in this recording container\n`,);
  if (ARGS.some(function isManagerCheck(word,) {
    return word.includes('-manager-check',);
  },)) {
    exit(0,);
  }
  /**
   The unit's environment, command word and arguments.
   */
  const {
    environment,
    command: [command, ...words],
  } = unitInvocationOf(ARGS,);
  if (command === undefined) fail(`systemd-run ${REQUEST}`);
  process.exitCode = await runProgram({
    program: command,
    words,
    environment,
  },);
  await writeFile(
    `${environment.HOME ?? HOME}/.standin-unit-done`,
    `${String(process.exitCode,)}\n`,
  );
}
else {
  fail(`unknown program name ${NAME}`);
}

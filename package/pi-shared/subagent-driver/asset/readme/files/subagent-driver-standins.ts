#!/usr/bin/env node
/**
 Labelled stand-ins for the README recordings of `@monochromatic-dev/pi-shared-subagent-driver`.

 Each symlink in the invented home's `bin` chooses one program by its own name.
 The stand-ins answer only the requests these recordings make, with sample data,
 and say `stand-in` on standard error when they run.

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
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  join,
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
 The name the program was started under, which is the symlink's name.
 */
const PROGRAM = basename(argv[1] ?? '',);

/**
 Arguments after the program name.
 */
const ARGS = argv.slice(2,);

/**
 Invented home folder of the recording.
 */
const HOME = env.HOME ?? '/home/recorder';

/**
 Nanoseconds in one microsecond.
 */
const NANOSECONDS_PER_MICROSECOND = 1_000n;

/**
 Microseconds in one minute.
 */
const MICROSECONDS_PER_MINUTE = 60_000_000;

/**
 The position `findIndex` answers when no element matches.
 */
const NOT_FOUND = -1;

/**
 Minutes the invented unit has been up in the recording.
 */
const INVENTED_UNIT_MINUTES = 48;

/**
 Milliseconds the state check waits before looking for the unit's end mark.
 */
const UNIT_END_FIRST_LOOK_MILLISECONDS = 1_000;

/**
 Milliseconds the state check waits again when the mark is not there yet.
 */
const UNIT_END_SECOND_LOOK_MILLISECONDS = 2_000;

/**
 Milliseconds the state check waits before answering after the mark appears.
 */
const UNIT_STATE_SETTLE_MILLISECONDS = 500;

/**
 Writes the line every stand-in prints when it runs.

 @param extra - what this stand-in answers
 */
function notice(extra: string,): void {
  stderr.write(`${PROGRAM} (stand-in): ${extra}\n`,);
}

/**
 Reports an unexpected request and ends with status 2.

 @param detail - the request this stand-in does not answer
 */
function fail(detail: string,): never {
  notice(`unexpected request: ${detail}`);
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
    stderr.write(`${PROGRAM} (stand-in): could not look at ${path}: ${String(error,)}\n`,);
    throw error;
  }
}

/**
 Runs one program with this terminal's streams and answers its exit status.

 @param program - the program to run

 @param words - its arguments

 @param environment - the environment it gets, or this process's own when absent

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
   The program's process.
   */
  const child = spawn(
    program,
    [...words,],
    {
      stdio: 'inherit',
      ...(environment === undefined ? {} : { env: environment, }),
    },
  );
  /**
   What the process reported when it closed.
   */
  const closed: readonly unknown[] = await once(
    child,
    'close',
  );
  /**
   The status the process exited with.
   */
  const [status,] = closed;
  return ((typeof status) === 'number') ? status : 1;
}

/**
 Answers the service-manager requests of the recordings.

 @example
 ```ts
 await systemctl();
 ```
 */
async function systemctl(): Promise<void> {
  notice('answers only the service-manager requests of these recordings');
  /**
   The request as one line.
   */
  const shown = ARGS.join(' ',);
  if (shown.includes('--property=Id,ActiveState,ActiveEnterTimestampMonotonic,MainPID')) {
    /**
     The monotonic clock's reading now, in microseconds.
     */
    const nowMicroseconds = Number(hrtime.bigint() / NANOSECONDS_PER_MICROSECOND,);
    /**
     The invented unit's start on that clock.
     */
    const started = nowMicroseconds - (INVENTED_UNIT_MINUTES * MICROSECONDS_PER_MINUTE);
    stdout.write([
      'Id=pi-copy-route.service',
      'ActiveState=active',
      `ActiveEnterTimestampMonotonic=${String(started,)}`,
      'MainPID=4001',
      '',
    ].join('\n',),);
    return;
  }
  if (shown.includes('--property=LoadState') && shown.includes('pi-hello-agent.service')) {
    stdout.write('not-found\n',);
    return;
  }
  if (shown.includes('--property=ActiveState') && shown.includes('pi-hello-agent.service')) {
    /**
     The mark the stand-in unit writes when its command has ended.
     */
    const doneFile = join(
      HOME,
      '.standin-unit-done',
    );
    await wait(UNIT_END_FIRST_LOOK_MILLISECONDS,);
    if (!(await pathIsThere(doneFile,))) {
      await wait(UNIT_END_SECOND_LOOK_MILLISECONDS,);
    }
    if (!(await pathIsThere(doneFile,))) {
      fail(`unit of systemctl ${shown} did not end in 3 s`);
    }
    await wait(UNIT_STATE_SETTLE_MILLISECONDS,);
    stdout.write('inactive\n',);
    return;
  }
  if (shown.includes('is-active') && shown.includes('pi-hello-agent.service')) {
    stdout.write('inactive\n',);
    process.exitCode = 3;
    return;
  }
  fail(`systemctl ${shown}`);
}

/**
 Prints the invented process table of the recordings.

 @example
 ```ts
 ps();
 ```
 */
function ps(): void {
  notice('prints the invented process table of these recordings');
  if (ARGS.includes('-e',) && ARGS.includes('--no-headers',)) {
    stdout.write([
      ' 4001     1    2880 S -                 node drive-pi-subagent.mjs --run-folder=pi-runs/copy-route-4',
      ' 4100  4001     420 S do_wait           bash -c node tools/lint.mjs',
      ' 4101  4100     360 R -                 node tools/lint.mjs',
      '',
    ].join('\n',),);
    return;
  }
  fail(`ps ${ARGS.join(' ',)}`);
}

/**
 Answers the environment launcher's question about the session `PATH`.

 @example
 ```ts
 launcher();
 ```
 */
function launcher(): void {
  notice('prints the PATH of this recording shell');
  if (ARGS.join(' ',) === 'exec -- printenv PATH') {
    stdout.write(`${env.PATH ?? ''}\n`,);
    return;
  }
  fail(`launcher ${ARGS.join(' ',)}`);
}

/**
 Answers the Git policy wrapper preflight and passes `rev-parse` to real Git.

 @example
 ```ts
 await git();
 ```
 */
async function git(): Promise<void> {
  notice('answers the wrapper preflight and passes rev-parse to real Git');
  if ((ARGS[0] === 'monochromatic-git-policy-cli') && (ARGS[1] === '--help')) {
    stdout.write('Usage: git monochromatic-git-policy-cli <command> [options]\n',);
    return;
  }
  if (ARGS[0] === 'rev-parse') {
    process.exitCode = await runProgram({
      program: '/usr/bin/git',
      words: ARGS,
    },);
    return;
  }
  fail(`git ${ARGS.join(' ',)}`);
}

/**
 Answers Pi's help request and runs this package's own stand-in Pi for RPC.

 @example
 ```ts
 await pi();
 ```
 */
async function pi(): Promise<void> {
  notice('answers Pi help and runs the package\'s stand-in Pi');
  if (ARGS.includes('--help',)) {
    stdout.write('Usage: pi [options] (stand-in)\n',);
    return;
  }
  /**
   The package's own stand-in Pi entry in the installed home.
   */
  const entry = join(
    HOME,
    'node_modules',
    '@monochromatic-dev',
    'pi-shared-subagent-driver',
    'dist',
    'final',
    'node',
    'a-stand-in-pi-that-takes-a-turn.mjs',
  );
  process.exitCode = await runProgram({
    program: process.execPath,
    words: [
      entry,
      ...ARGS,
    ],
    environment: env,
  },);
}

/**
 Reads the unit invocation from `systemd-run` options and words.

 @param words - the arguments after `systemd-run`

 @returns the unit environment and the command words

 @example
 ```ts
 const invocation = unitInvocationOf(['--setenv=HOME=/home/recorder', '/bin/true']);
 ```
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
   The position of the command word, or minus one when there is none.
   */
  const commandAt = words.findIndex(function isACommandWord(word,) {
    return !word.startsWith('--',);
  },);
  if (commandAt === NOT_FOUND) {
    fail(`systemd-run ${words.join(' ',)}`);
  }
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

/**
 Runs the unit command in this shell's place and marks the unit done.

 @example
 ```ts
 await systemdRun();
 ```
 */
async function systemdRun(): Promise<void> {
  notice('runs the unit command in this recording container');
  if (ARGS.some(function isManagerCheck(word,) {
    return word.includes('-manager-check',);
  },)) {
    return;
  }
  /**
   The environment and command words of the unit request.
   */
  const invocation = unitInvocationOf(ARGS,);
  /**
   The environment the unit's process gets.
   */
  const { environment, } = invocation;
  /**
   The command word and its arguments.
   */
  const [command, ...rest] = invocation.command;
  if (command === undefined) {
    fail(`systemd-run ${ARGS.join(' ',)}`);
  }
  /**
   The status the unit command exited with.
   */
  const status = await runProgram({
    program: command,
    words: rest,
    environment,
  },);
  /**
   The home folder the unit's environment names.
   */
  const unitHome = environment.HOME ?? HOME;
  await writeFile(
    join(
      unitHome,
      '.standin-unit-done',
    ),
    `${String(status,)}\n`,
  );
  process.exitCode = status;
}

if (PROGRAM === 'systemctl') await systemctl();
else if (PROGRAM === 'ps') ps();
else if (PROGRAM === 'launcher') launcher();
else if (PROGRAM === 'git') await git();
else if (PROGRAM === 'pi') await pi();
else if (PROGRAM === 'systemd-run') await systemdRun();
else fail(`unknown program name ${PROGRAM}`);

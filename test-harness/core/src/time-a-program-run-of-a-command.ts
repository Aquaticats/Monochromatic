/**
 What a built command takes of the processor to start and answer on small input, against Node doing nothing.

 Node's own start is the floor every Node command pays, so a fixed number of milliseconds would follow the machine and
 its load; the control follows those too. Processor time is compared and not time on the clock, which a busy computer
 stretches unevenly, and it holds no time the command spends waiting for a program it starts.

 The control is a Node that writes the same number of lines to the same stream and nothing else. A command that keeps
 running after its answer, as a watcher does, is given the same stop signal as the control.

 @module
 */

import type { TimeAgainstControl, } from '@monochromatic-dev/test-harness-core-expect/ts';
import { mkdir, } from 'node:fs/promises';
import { join, } from 'node:path';
import { expectWithinTimesOfControl, } from './time-against-control-with-report.ts';
import {
  timeAProgramRun,
  type TimedProgramRun,
} from './time-a-program-run.ts';

//region Errors

/**
 Thrown where the processor time of a run cannot be read, which is any system without
 `/proc/<pid>/task/<tid>/schedstat`.
 */
export class NoProcessorTimeForCommandError extends Error {
  /**
   Builds the error naming the command whose processor time could not be read.

   @param scriptPath - command whose run had no readable processor time
   */
  constructor({ scriptPath, }: { readonly scriptPath: string; },) {
    super(`no processor time can be read for a run of ${scriptPath} on this system, so it cannot be compared`,);
    this.name = 'NoProcessorTimeForCommandError';
  }
}

//endregion Errors

//region Fixture environment

/**
 Makes the throwaway home, temporary folder and XDG folders of one command start under a fixture folder, and answers the
 environment that names them and none of this process's credentials.

 @param folder - disposable fixture folder holding every folder the child may write to

 @param programPath - search path for programs the command starts, `/usr/bin:/bin` unless named

 @returns complete environment of the child, with the shared logger's file sink off

 @example
 ```ts
 const env = await commandStartEnvironment({ folder: folder.path, programPath: `${programs}:/usr/bin:/bin` });
 ```
 */
export async function commandStartEnvironment({
  folder,
  programPath = '/usr/bin:/bin',
}: {
  readonly folder: string;
  readonly programPath?: string;
},): Promise<NodeJS.ProcessEnv> {
  /**
   Home of the child, in which every per-user store it writes lands.
   */
  const home = join(
    folder,
    'home',
  );
  /**
   Temporary folder of the child.
   */
  const temporary = join(
    folder,
    'tmp',
  );
  /**
   Cache folder of the child, kept away from the account's own.
   */
  const cache = join(
    folder,
    'cache',
  );
  /**
   Configuration folder of the child, kept away from the account's own.
   */
  const config = join(
    folder,
    'config',
  );
  /**
   Data folder of the child.
   */
  const data = join(
    folder,
    'data',
  );
  /**
   Runtime folder of the child, so no session bus or runtime socket of the account is reachable.
   */
  const runtime = join(
    folder,
    'runtime',
  );
  /**
   State folder of the child.
   */
  const state = join(
    folder,
    'state',
  );
  await Promise.all([
    mkdir(
      home,
      { recursive: true, },
    ),
    mkdir(
      temporary,
      { recursive: true, },
    ),
    mkdir(
      cache,
      { recursive: true, },
    ),
    mkdir(
      config,
      { recursive: true, },
    ),
    mkdir(
      data,
      { recursive: true, },
    ),
    mkdir(
      runtime,
      { recursive: true, },
    ),
    mkdir(
      state,
      { recursive: true, },
    ),
  ],);
  return {
    HOME: home,
    TMPDIR: temporary,
    TMP: temporary,
    XDG_CACHE_HOME: cache,
    XDG_CONFIG_HOME: config,
    XDG_DATA_HOME: data,
    XDG_RUNTIME_DIR: runtime,
    XDG_STATE_HOME: state,
    PATH: programPath,
    // The logger's file sink belongs to logger-core, not to the command's own start; see the launcher speed test.
    MONOCHROMATIC_LOG_FILE: 'off',
  };
}

//endregion Fixture environment

//region Control program

/**
 The program Node runs as the control: it writes the awaited number of lines to the awaited stream and nothing else, and
 when the command is stopped after its answer it stays alive until that stop signal, as the command does.

 @param answerLines - lines the command answers with

 @param answerStream - stream the command answers on

 @param stopSignalAfterAnswer - signal sent to the command after its answer, absent when the command ends by itself

 @returns source of the control program

 @example
 ```ts
 controlScriptFor({ answerLines: 1, answerStream: 'stdout', stopSignalAfterAnswer: undefined });
 ```
 */
function controlScriptFor({
  answerLines,
  answerStream,
  stopSignalAfterAnswer,
}: {
  readonly answerLines: number;
  readonly answerStream: 'stdout' | 'stderr';
  readonly stopSignalAfterAnswer?: NodeJS.Signals;
},): string {
  /**
   Stream the control writes its lines to.
   */
  const stream = (answerStream === 'stderr') ? 'stderr' : 'stdout';
  /**
   The line writes of the control.
   */
  const writes = `process.${stream}.write(${JSON.stringify('\n'.repeat(answerLines,),)});`;
  if (stopSignalAfterAnswer === undefined)
    return writes;
  // The handler ends the control at the stop signal, as the command's own shutdown handler does. It stands before the
  // lines, because the signal comes as soon as they are read.
  return `process.on(${JSON.stringify(stopSignalAfterAnswer,)}, () => { process.exit(0); }); ${writes} setInterval(() => {}, 60_000); process.stdin.resume();`;
}

//endregion Control program

//region Timing

/**
 What one command run against Node doing nothing is told.
 */
export type CommandRunAgainstEmptyNodeRequest = {
  /**
   What is timed, in words that finish the sentence "<what> took 3 times the control".
   */
  readonly what: string;

  /**
   Most the command's fastest run may take, as a multiple of the control's fastest run;
   cite beside the value the ratios measured on unchanged code, and when
   */
  readonly mostTimes: number;

  /**
   Built command to start with Node, by its path.
   */
  readonly scriptPath: string;

  /**
   Arguments of the command.
   */
  readonly args?: readonly string[];

  /**
   Text written to standard input.
   */
  readonly input?: string;

  /**
   Whole environment of the command, from `commandStartEnvironment` or a test's own.
   */
  readonly env: Readonly<NodeJS.ProcessEnv>;

  /**
   Folder the command works in.
   */
  readonly cwd: string;

  /**
   Lines the command answers with, which stop the clock on both sides.
   */
  readonly answerLines: number;

  /**
   Stream the command answers on: standard output unless named here.
   */
  readonly answerStream?: 'stderr' | 'stdout';

  /**
   Signal sent to the command and the control after their answer, for a command that keeps running.
   */
  readonly stopSignalAfterAnswer?: NodeJS.Signals;

  /**
   Exit statuses a good run of the command may end with: `0` unless named here.
   */
  readonly acceptedStatuses?: readonly number[];

  /**
   Node options placed before the program on both sides, such as an import that refuses network access.
   */
  readonly nodeFlags?: readonly string[];

  /**
   Counted turns of each side before the first verdict.
   */
  readonly rounds?: number;

  /**
   Checks one finished run of the command before the timed turns, so a command that answered nothing proves its work.
   */
  readonly checkAnswer?: (run: TimedProgramRun,) => void;

  /**
   Runs before each turn of the command, to put its fixture back as the turn expects it.
   */
  readonly beforeSubject?: () => Promise<void>;
};

/**
 Starts a built command with Node, on small input, and fails when that takes more of the processor than the bound's
 multiple of what Node takes to write the same lines and do nothing else, timed in turns with it.

 @param what - what is timed, in words that finish "<what> took 3 times the control"

 @param mostTimes - most the command may take as a multiple of the control

 @param scriptPath - built command to start with Node

 @param args - arguments of the command

 @param input - text written to standard input

 @param env - whole environment of the command

 @param cwd - folder the command works in

 @param answerLines - lines the command answers with

 @param answerStream - stream the command answers on

 @param stopSignalAfterAnswer - signal sent after the answer to a command that keeps running

 @param acceptedStatuses - exit statuses a good run may end with

 @param nodeFlags - Node options placed before the program on both sides

 @param rounds - counted turns of each side before the first verdict

 @param checkAnswer - checks one finished run of the command before timed turns

 @param beforeSubject - runs before each turn of the command

 @returns what was measured, when the bound holds

 @throws TimeAgainstControlError when the command stays over the bound

 @throws NoProcessorTimeForCommandError when processor time cannot be read on this system

 @throws TimedProgramRunError when the command fails to start, ends with a status its run does not accept, hangs, or
 ends before its answer arrived

 @example
 ```ts
 await expectCommandWithinTimesOfAnEmptyNode({ what: 'the processor time of the command', mostTimes: 3, scriptPath, env, cwd, answerLines: 1 });
 ```
 */
export async function expectCommandWithinTimesOfAnEmptyNode({
  what,
  mostTimes,
  scriptPath,
  args = [],
  input,
  env,
  cwd,
  answerLines,
  answerStream = 'stdout',
  stopSignalAfterAnswer,
  acceptedStatuses,
  nodeFlags = [],
  rounds,
  checkAnswer,
  beforeSubject,
}: CommandRunAgainstEmptyNodeRequest,): Promise<TimeAgainstControl> {
  /**
   Whether the command's first run has been checked.
   */
  const checked = { yes: false, };
  /**
   Processor time of one run of the built command.

   @returns milliseconds of processor time at the answer

   @throws NoProcessorTimeForCommandError when processor time cannot be read

   @example
   ```ts
   await actuallyRunTheCommand();
   ```
   */
  async function actuallyRunTheCommand(): Promise<number> {
    if (beforeSubject !== undefined)
      await beforeSubject();
    /**
     The finished run.
     */
    const run = await timeAProgramRun({
      command: process.execPath,
      args: [
        ...nodeFlags,
        scriptPath,
        ...args,
      ],
      ...(input === undefined ? {} : { input, }),
      env,
      cwd,
      answerLines,
      answerStream,
      ...(stopSignalAfterAnswer === undefined ? {} : { stopSignalAfterAnswer, }),
      ...(acceptedStatuses === undefined ? {} : { acceptedStatuses, }),
    },);
    if (!checked.yes) {
      checked.yes = true;
      checkAnswer?.(run,);
    }
    if (run.processorMs === undefined)
      throw new NoProcessorTimeForCommandError({ scriptPath, },);
    return run.processorMs;
  }
  /**
   The control program's source.
   */
  const controlScript = controlScriptFor({
    answerLines,
    answerStream,
    ...(stopSignalAfterAnswer === undefined ? {} : { stopSignalAfterAnswer, }),
  },);
  /**
   Processor time of one run of the control.

   @returns milliseconds of processor time at the answer

   @throws NoProcessorTimeForCommandError when processor time cannot be read

   @example
   ```ts
   await doNothingButAnswer();
   ```
   */
  async function doNothingButAnswer(): Promise<number> {
    /**
     The finished control run.
     */
    const run = await timeAProgramRun({
      command: process.execPath,
      args: [
        ...nodeFlags,
        '--eval',
        controlScript,
      ],
      env,
      cwd,
      answerLines,
      answerStream,
      ...(stopSignalAfterAnswer === undefined ? {} : { stopSignalAfterAnswer, }),
    },);
    if (run.processorMs === undefined)
      throw new NoProcessorTimeForCommandError({ scriptPath: '--eval', },);
    return run.processorMs;
  }
  return await expectWithinTimesOfControl({
    what,
    mostTimes,
    ...(rounds === undefined ? {} : { rounds, }),
    subject: actuallyRunTheCommand,
    control: doNothingButAnswer,
  },);
}

//endregion Timing

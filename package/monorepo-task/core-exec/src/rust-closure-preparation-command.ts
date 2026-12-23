/**
 What a preparation command is asked to run, what it answered, and the error a failed command raises.

 The preparation program starts every external tool through {@link PreparationCommandRunner}, so a control test can
 answer commands without downloading a toolchain, running Cargo or writing to the machine's tool directories.

 @module
 */

import { runProgram, } from './github-actions-step-support-program.ts';

//region Describing a command

/**
 One program the preparation starts.

 @example
 ```ts
 const command: PreparationCommand = { file: 'cargo', args: ['fetch', '--locked'], cwd: '/repo', };
 ```
 */
export type PreparationCommand = {
  /**
   Program name on `PATH`, or an absolute program path.
   */
  readonly file: string;
  /**
   Arguments passed to the program without a shell in between.
   */
  readonly args: readonly string[];
  /**
   Directory the program runs in.
   */
  readonly cwd: string;
  /**
   Text written to the program's standard input, or nothing when its input stays closed.
   */
  readonly input?: string;
  /**
   Environment variables added to this process's own for the child.
   */
  readonly env?: Readonly<Record<string, string>>;
};

/**
 What a started program ended with.

 @example
 ```ts
 const answer: PreparationCommandAnswer = { status: 0, stdout: '0.17.1\n', stderr: '', };
 ```
 */
export type PreparationCommandAnswer = {
  /**
   Exit status, or the shell-style status for a signal or a program that did not start.
   */
  readonly status: number;
  /**
   Everything the program wrote to standard output.
   */
  readonly stdout: string;
  /**
   Everything the program wrote to standard error.
   */
  readonly stderr: string;
};

/**
 Runs one preparation command.

 A test receives this seam to record the commands a package folder gets and to choose their statuses.
 */
export type PreparationCommandRunner = (
  command: PreparationCommand,
) => Promise<PreparationCommandAnswer>;

//endregion Describing a command

//region Running a command and judging its status

/**
 Thrown when a preparation command ends with a status other than zero, ending the program with that status.

 @example
 ```ts
 const error = new PreparationCommandError({ folder: 'package/ide/app', command, answer: { status: 7, stdout: '', stderr: 'no cc', }, });
 ```
 */
export class PreparationCommandError extends Error {
  /**
   The status the program ends with, which is the failed command's own status.
   */
  readonly status: number;
  /**
   The package folder whose preparation the command belonged to.
   */
  readonly folder: string;
  /**
   The command that failed.
   */
  readonly command: PreparationCommand;
  /**
   What the failed command answered.
   */
  readonly answer: PreparationCommandAnswer;

  /**
   Creates the error with the command, its output and its exit status in the message.

   @param folder - The package folder whose preparation the command belonged to

   @param command - The command that failed

   @param answer - What the failed command answered
   */
  constructor({
    folder,
    command,
    answer,
  }: {
    readonly folder: string;
    readonly command: PreparationCommand;
    readonly answer: PreparationCommandAnswer;
  },) {
    /**
     The command line, keeping each argument separate.
     */
    const words = [
      command.file,
      ...command.args,
    ].join(' ',);
    /**
     The output the command left, trimmed so the message stays one line.
     */
    const {
      stdout,
      stderr,
    } = answer;
    /**
     The output the command left, trimmed so the message stays one line.
     */
    const output = `${stdout.trim()}${stderr.trim()}`
      .trim();
    super(
      `preparing ${folder} failed: \`${words}\` in ${command.cwd} ended with status ${String(answer.status,)}${output === '' ? '' : `: ${output}`}`,
    );
    this.name = 'PreparationCommandError';
    this.status = answer.status === 0 ? 1 : answer.status;
    this.folder = folder;
    this.command = command;
    this.answer = answer;
  }
}

/**
 Runs one preparation command with its output captured and its errors kept for the thrown message.

 @param command - Program, arguments, directory, input and added environment

 @returns The exit status and the two captured streams

 @example
 ```ts
 const answer = await runPreparationCommand({ file: 'zig', args: ['version',], cwd: '/repo', },);
 ```
 */
export async function runPreparationCommand(
  command: PreparationCommand,
): Promise<PreparationCommandAnswer> {
  /**
   What the shared action-step program runner left.
   */
  const result = await runProgram({
    file: command.file,
    args: command.args,
    cwd: command.cwd,
    ...(command.input === undefined ? {} : { input: command.input, }),
    ...(command.env === undefined ? {} : { env: command.env, }),
    captureStdout: true,
    captureStderr: true,
    reportStartFailure: false,
  },);
  return {
    status: result.status,
    stdout: result.stdout,
    stderr: result.stderr,
  };
}

/**
 Runs one preparation command and throws {@link PreparationCommandError} when its status is not zero.

 @param folder - The package folder whose preparation the command belongs to

 @param command - The command to run

 @param run - The command runner

 @returns The command's answer when its status is zero

 @throws {@link PreparationCommandError} When the command exits with a status other than zero

 @example
 ```ts
 await requirePreparationCommand({ folder: 'package/ide/app', command, run: runPreparationCommand, });
 ```
 */
export async function requirePreparationCommand({
  folder,
  command,
  run,
}: {
  readonly folder: string;
  readonly command: PreparationCommand;
  readonly run: PreparationCommandRunner;
},): Promise<PreparationCommandAnswer> {
  /**
   What the command answered.
   */
  const answer = await run(command,);
  if (answer.status !== 0) {
    throw new PreparationCommandError({
      folder,
      command,
      answer,
    },);
  }
  return answer;
}

//endregion Running a command and judging its status

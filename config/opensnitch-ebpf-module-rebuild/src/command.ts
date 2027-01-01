// Running one command without a shell, collecting both output streams for the log.

import {
  spawn,
} from 'node:child_process';

import {
  MAX_OUTPUT_BYTES,
  NO_EXIT_STATUS,
  STANDARD_PATH,
} from './limit.ts';

/**
 One command to run, its arguments and the environment it sees.
 */
export type Command = Readonly<{
  program: string;
  args: readonly string[];
  cwd?: string;
  env?: Readonly<Record<string, string>>;
  input?: string;
}>;

/**
 What running one command gave, whether it answered and what it printed.
 */
export type CommandResult = Readonly<{
  ok: boolean;
  status: number;
  output: string;
}>;

/**
 The seam a test replaces to stand in for every command the program runs.
 */
export type RunCommand = (command: Command,) => Promise<CommandResult>;

/**
 Runs one command, captures both streams into one text, and ends its input when one is given.

 @param program - the program to run

 @param args - its arguments

 @param cwd - the working folder, when one is named

 @param env - variables added to the fixed environment

 @param input - text written to standard input, when one is given

 @returns its status and its combined output

 @example
 ```ts
 await runCommand({ program: '/usr/bin/true', args: [], },);
 ```
 */
export async function runCommand({
  program,
  args,
  cwd,
  env,
  input,
}: Command,): Promise<CommandResult> {
  /**
   The command's environment, with the program names this machine always has.
   */
  const environment: Record<string, string> = {
    PATH: STANDARD_PATH,
    LC_ALL: 'C',
  };
  if (env !== undefined) {
    for (const [key, value,] of Object.entries(env,)) environment[key] = value;
  }
  /**
   The command's process.
   */
  const child = spawn(
    program,
    args,
    {
      cwd,
      env: environment,
      stdio: [
        input === undefined ? 'ignore' : 'pipe',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   The output collected so far, capped so a runaway command cannot fill memory or the log.
   */
  const printed = {
    text: '',
  };
  /**
   Appends one chunk of output up to the cap.

   @param chunk - bytes the command wrote
   */
  function collect(chunk: Buffer,): void {
    if (printed.text
      .length
      >= MAX_OUTPUT_BYTES) return;
    printed.text += chunk.toString('utf8',)
      .slice(
      0,
      MAX_OUTPUT_BYTES
        - printed.text
          .length,
      );
  }
  if ((input !== undefined) && (child.stdin !== null)) {
    child.stdin
      .end(input,);
  }
  if ((child.stdout === null) || (child.stderr === null)) {
    throw new Error('the command was started without pipes for its output',);
  }
  child.stdout
    .on(
    'data',
    collect,
    );
  child.stderr
    .on(
    'data',
    collect,
    );
  // a child process reports its end through events, and this bridge settles once, which AGENTS.md PP1 allows
  // at a callback-API boundary
  // oxlint-disable-next-line promise/avoid-new
  return await new Promise<CommandResult>(function settles(resolve,) {
    child.once(
      'error',
      function couldNotStart(error,) {
        resolve({
          ok: false,
          status: NO_EXIT_STATUS,
          output: `${printed.text}${String(error,)}`,
        },);
      },
    );
    child.once(
      'close',
      function ended(status,) {
        resolve({
          ok: status === 0,
          status: status ?? NO_EXIT_STATUS,
          output: printed.text,
        },);
      },
    );
  },);
}

/**
 Runs one program for the macOS job user scripts, keeping both streams and
 handing standard input over without printing it.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { text as readStreamText, } from 'node:stream/consumers';

//region Types

/**
 One command's answer.
 */
export type CommandAnswer = {
  /**
   Exit code the program ended with.
   */
  readonly code: number;
  /**
   Standard output the program wrote.
   */
  readonly stdout: string;
  /**
   Standard error the program wrote.
   */
  readonly stderr: string;
};

/**
 What one command run asks: the program, its words and optional standard input.
 */
export type CommandRequest = {
  /**
   Program to run.
   */
  readonly command: string;
  /**
   Words handed to the program.
   */
  readonly args: readonly string[];
  /**
   Text handed to standard input, absent for none.
   */
  readonly input?: string;
};

/**
 Runs one program with its words and optional standard input, never printing
 the input.
 */
export type CommandRunner = (request: Readonly<CommandRequest>,) => Promise<CommandAnswer>;

//endregion Types

//region Default runner

/**
 Runs a program with its words and optional standard input, keeping both
 streams.

 @param args - its words

 @param command - program to run

 @param input - text handed to standard input, absent for none

 @returns exit code and both streams

 @example
 ```ts
 await defaultRunner({ args: ['/Local/Default', '-read', '/Users/mvm'], command: 'dscl' });
 ```
 */
export async function defaultRunner({
  args,
  command,
  input,
}: CommandRequest,): Promise<CommandAnswer> {
  /**
   Program started for this call.
   */
  const child = spawn(
    command,
    [...args,],
    {
      stdio: [
        'pipe',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Close of the program, taken before its input so a fast exit is not missed.
   */
  const closed = once(
    child,
    'close',
  );
  child.stdin
    .end(input ?? '',);
  try {
    /**
     Both streams and the close event read together, so filled pipes cannot wait
     for each other.
     */
    const [stdout, stderr, closedArgs,] = await Promise.all([
      readStreamText(child.stdout,),
      readStreamText(child.stderr,),
      closed,
    ],);
    /**
     Exit status the close event carries, read as an unknown value.
     */
    const code: unknown = closedArgs.at(0,);
    return {
      code: (typeof code) === 'number' ? code : 1,
      stderr,
      stdout,
    };
  }
  catch (error: unknown) {
    if (Error.isError(error,)) {
      return {
        code: 127,
        stderr: error.message,
        stdout: '',
      };
    }
    return {
      code: 127,
      stderr: 'the program could not be started',
      stdout: '',
    };
  }
}

//endregion Default runner

//region Failed steps

/**
 Builds the error of a command step that did not exit zero, naming the step and
 the program's own error text.

 @param answer - command answer

 @param what - step name for the message

 @returns error describing the failed step

 @example
 ```ts
 commandFailure({ answer: { code: 1, stdout: '', stderr: 'no group' }, what: 'create group' });
 ```
 */
export function commandFailure({
  answer,
  what,
}: {
  readonly answer: CommandAnswer;
  readonly what: string;
},): Error {
  /**
   Standard error without surrounding whitespace.
   */
  const stderr = answer.stderr
    .trim();
  return new Error(`${what} failed with status ${String(answer.code,)}: ${stderr}`,);
}

/**
 Throws when a command did not exit zero.

 @param answer - command answer

 @param what - step name for the message

 @throws Error when the exit code is not zero

 @example
 ```ts
 requireOk({ answer: { code: 0, stdout: '', stderr: '' }, what: 'create group' });
 ```
 */
export function requireOk({
  answer,
  what,
}: {
  readonly answer: CommandAnswer;
  readonly what: string;
},): void {
  if (answer.code !== 0) {
    throw commandFailure({
      answer,
      what,
    },);
  }
}

//endregion Failed steps

/**
 One bounded call to `utmctl` on the Mac, over the kept SSH connection.

 Every call has a time limit. When it passes, UTM may be showing a question at
 the Mac's screen; the call says so, is never retried in a loop, and UTM is
 never closed or restarted.

 @module
 */

import {
  HostNoAnswerError,
  runOnHost,
} from '../hosts/index.ts';
import {
  utmctlCommand,
  utmctlTimeoutMs,
} from './config.ts';

//region Errors

/**
 Raised when `utmctl` did not answer within its time: UTM does not answer, and a
 question may stand at the Mac's screen.
 */
export class UtmNoAnswerError extends Error {
  /**
   SSH alias of the Mac whose `utmctl` call stayed unanswered, so the
   message and callers can name the host.
   */
  readonly alias: string;

  /**
   @param alias - SSH alias of the Mac

   @param timeoutMs - how long the call was given
   */
  constructor({
    alias,
    timeoutMs,
  }: {
    readonly alias: string;
    readonly timeoutMs: number;
  },) {
    super(`UTM does not answer; a question may stand at the Mac's screen (host ${alias} gave no answer within ${String(timeoutMs,)} ms)`,);
    this.name = 'UtmNoAnswerError';
    this.alias = alias;
  }
}

/**
 Raised when `utmctl` answered with a nonzero status.
 */
export class UtmCommandFailedError extends Error {
  /**
   @param args - what ran and what it printed
   */
  constructor({
    args,
    stderr,
    status,
    stdout,
  }: {
    readonly args: readonly string[];
    readonly status: number;
    readonly stderr: string;
    readonly stdout: string;
  },) {
    super(`utmctl ${args.join(' ',)} failed with status ${String(status,)}: ${(stderr.trim() || stdout.trim()
      || 'no output')}`,);
    this.name = 'UtmCommandFailedError';
  }
}

//endregion Errors

//region Quoting

/**
 Quotes text as one single-quoted POSIX shell word.

 @param text - text to quote

 @returns the quoted word

 @example
 ```ts
 posixQuote("a b"); // "'a b'"
 ```
 */
export function posixQuote(text: string,): string {
  return `'${text.replaceAll(
    "'",
    String.raw`'\''`,
  )}'`;
}

//endregion Quoting

//region One call

/**
 What one `utmctl` call answered.
 */
export type UtmctlAnswer = {
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
};

/**
 Runs one bounded `utmctl` call over the kept SSH connection.

 Never retried on timeout and never closes UTM.

 @param alias - SSH alias of the Mac

 @param args - words after `utmctl`

 @param deadlineMs - milliseconds the call may take, default the configured bound

 @returns what the call answered

 @throws {@link UtmNoAnswerError} when the call did not answer within its time

 @example
 ```ts
 const rows = await runUtmctl({ alias: 'm1', args: ['list'] });
 ```
 */
export async function runUtmctl({
  alias,
  args,
  deadlineMs = utmctlTimeoutMs(),
}: {
  readonly alias: string;
  readonly args: readonly string[];
  readonly deadlineMs?: number;
},): Promise<UtmctlAnswer> {
  /**
   Shell line the Mac runs.
   */
  const script = [
    ...utmctlCommand(),
    ...args,
  ].map(function quote(word,) {
    return posixQuote(word,);
  },)
    .join(' ',);
  try {
    /**
     Answer of the host call.
     */
    const answer = await runOnHost({
      alias,
      deadlineMs,
      words: [
        'sh',
        '-c',
        posixQuote(script,),
      ],
    },);
    return {
      status: answer.status,
      stderr: answer.stderr,
      stdout: answer.stdout,
    };
  }
  catch (error: unknown) {
    if (error instanceof HostNoAnswerError) {
      try {
        await runOnHost({
          alias,
          deadlineMs,
          words: [
            'sh',
            '-c',
            posixQuote(`${[...utmctlCommand(), 'quit'].map(function quote(word,) {
              return posixQuote(word,);
            },).join(' ')}`,),
          ],
        },);
      }
      catch (quitError: unknown) {
        if (!Error.isError(quitError,))
          throw quitError;
      }
      throw new UtmNoAnswerError({
        alias,
        timeoutMs: deadlineMs,
      },);
    }
    throw error;
  }
}

/**
 Runs one `utmctl` call and refuses a nonzero answer.

 @param alias - SSH alias of the Mac

 @param args - words after `utmctl`

 @returns what the call printed on standard output

 @throws {@link UtmNoAnswerError} when the call did not answer within its time

 @throws {@link UtmCommandFailedError} when it answered nonzero

 @example
 ```ts
 const list = await utmctlOrThrow({ alias: 'm1', args: ['list'] });
 ```
 */
export async function utmctlOrThrow({
  alias,
  args,
}: {
  readonly alias: string;
  readonly args: readonly string[];
},): Promise<string> {
  /**
   What the call answered.
   */
  const answer = await runUtmctl({
    alias,
    args,
  },);
  if (answer.status !== 0) {
    throw new UtmCommandFailedError({
      args,
      status: answer.status,
      stderr: answer.stderr,
      stdout: answer.stdout,
    },);
  }
  return answer.stdout;
}

//endregion One call

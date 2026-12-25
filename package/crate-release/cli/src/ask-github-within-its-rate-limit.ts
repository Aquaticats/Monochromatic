/**
 The requests the wait commands make of GitHub. An account gets a fixed number of requests an hour, shared by
 everything that works under it, and a wait asks the same few things every time it looks. So each read carries the
 `ETag` of its last answer: GitHub answers `304 Not Modified` when nothing changed, and does not count that request. A
 request refused for a rate limit is waited out and made again, so a spent hour delays a wait and fails nothing.

 Only the headers of an answer are trusted for this: they are those of the request that was refused.

 @module
 */

import {
  ghProgram,
  millisecondsPerSecond,
} from './constants.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from './lookup.ts';
import { describeDuration } from './publish-results.ts';
import type {
  ProgramCall,
  ProgramResult,
} from './run-program.ts';

/**
 Argument of `gh api` that prints the status line and headers of the answer before its body.
 */
const includeHeaders = '--include';

/**
 Start of the argument of a request that changes something, which GitHub is not asked conditionally.
 */
const methodArgument = '--method=';

/**
 Status of an answer that nothing changed, and the range of the statuses of a success.
 */
const notModified = 304;
const firstSuccess = 200;
const firstRedirect = 300;

/**
 Statuses GitHub refuses a request with when a rate limit is reached.
 */
const limitStatuses: ReadonlySet<number> = new Set([
  403,
  429,
]);

/**
 Seconds GitHub asks a caller to wait when it names no time, and the margin kept past a time it names.
 */
const unnamedPauseSeconds = 60;
const resetMarginSeconds = 1;

/**
 What `gh api --include` printed: the status, the headers by lower-case name, and the body.
 */
export type IncludedAnswer = {
  readonly status: number;
  readonly headers: ReadonlyMap<string, string>;
  readonly body: string;
};

/**
 Read the output of `gh api --include`.

 @param output - standard output of the call

 @returns the answer, or a miss when the output does not start with an HTTP status line, as when `gh` got no answer

 @example
 ```ts
 parseIncludedAnswer('HTTP/2.0 200 OK\nEtag: "a"\n\n{}');
 ```
 */
export function parseIncludedAnswer(output: string): Lookup<IncludedAnswer> {
  /**
   Where the empty line that ends the headers starts, with either line ending.
   */
  const blank = /\r?\n\r?\n/u.exec(output);
  if ((!output.startsWith('HTTP/')) || (blank === null))
    return missingValue('The output holds no HTTP answer.');
  /**
   The status line and the header lines.
   */
  const [statusLine = '', ...headerLines] = output.slice(
    0,
    blank.index,
  )
    .split('\n');
  /**
   The number after the protocol.
   */
  const status = Number(statusLine.split(' ')[1]);
  return foundValue({
    status,
    headers: new Map(headerLines.map(function headerOf(line): [string, string] {
      /**
       Where the name ends.
       */
      const colon = line.indexOf(':');
      return [
        line.slice(
          0,
          colon,
        )
          .toLowerCase(),
        line.slice(colon + 1)
          .trim(),
      ];
    })),
    body: output.slice(blank.index + blank[0].length),
  });
}

/**
 Say how long a refusal for a rate limit asks the caller to wait.

 @param answer - the refused request's answer

 @returns the milliseconds, or a miss when the answer is no refusal for a rate limit

 @example
 ```ts
 pauseForRateLimit({ status: 403, headers: new Map([['retry-after', '60']]), body: '' });
 ```
 */
function pauseForRateLimit({
  status,
  headers,
}: IncludedAnswer): Lookup<number> {
  if (!limitStatuses.has(status))
    return missingValue('Not a status of a rate limit.');
  if (headers.get('x-ratelimit-remaining') === '0') {
    /**
     Seconds from the time of the answer to the time the requests are given back, by GitHub's own clock in both.
     */
    const untilReset = Number(headers.get('x-ratelimit-reset'))
      - (Date.parse(headers.get('date') ?? '') / millisecondsPerSecond);
    return foundValue((untilReset > 0 ? untilReset + resetMarginSeconds : unnamedPauseSeconds) * millisecondsPerSecond);
  }
  /**
   Seconds GitHub names, when it names any.
   */
  const retryAfter = Number(headers.get('retry-after'));
  return Number.isFinite(retryAfter)
    ? foundValue(retryAfter * millisecondsPerSecond)
    : missingValue('A refusal that names no rate limit.');
}

/**
 Wrap a program runner so that its requests of GitHub spend as few of the account's requests as they can and outlast
 a refusal for a rate limit. A call that is not `gh api` passes through unchanged.

 @param run - runs a program call and reports its status and output

 @param sleep - waits the given milliseconds

 @param print - writes one line

 @returns a runner whose `gh api` calls answer with the body alone: status 0 for a success and for an answer that did
 not change, and the program's own status and error text otherwise

 @example
 ```ts
 const asker = askGithubWithinItsRateLimit({ run, sleep, print });
 await asker({ program: 'gh', args: ['api', 'repos/{owner}/{repo}'], cwd: '/repo' });
 ```
 */
export function askGithubWithinItsRateLimit({
  run,
  sleep,
  print,
}: {
  readonly run: (call: ProgramCall) => Promise<ProgramResult>;
  readonly sleep: (milliseconds: number) => Promise<void>;
  readonly print: (line: string) => void;
}): (call: ProgramCall) => Promise<ProgramResult> {
  /**
   The last answer of each read that carried an `ETag`, by its arguments.
   */
  const known = new Map<string, {
    readonly etag: string;
    readonly body: string;
  }>();
  return async function ask(call: ProgramCall): Promise<ProgramResult> {
    if ((call.program !== ghProgram) || (call.args[0] !== 'api'))
      return await run(call);
    /**
     Whether the request only reads.
     */
    const reads = !call.args
      .some(function namesAMethod(argument) {
        return argument.startsWith(methodArgument);
      });
    /**
     The request, told apart by its arguments.
     */
    const key = call.args
      .join('\0');
    /**
     The last answer to this request, when it can be asked about.
     */
    const last = reads ? known.get(key) : undefined;
    /**
     How the call ended.
     */
    const result = await run({
      ...call,
      args: [
        ...call.args,
        includeHeaders,
        ...(last === undefined ? [] : [`--header=If-None-Match: ${last.etag}`]),
      ],
    });
    /**
     What GitHub answered.
     */
    const answer = parseIncludedAnswer(result.stdout);
    if (!answer.found)
      return result;
    const {
      status,
      headers,
      body,
    } = answer.value;
    if ((status === notModified) && (last !== undefined))
      return {
        status: 0,
        stdout: last.body,
        stderr: '',
      };
    if ((status >= firstSuccess) && (status < firstRedirect)) {
      /**
       The tag of this answer.
       */
      const etag = headers.get('etag');
      if (reads && (etag !== undefined))
        known.set(
          key,
          {
            etag,
            body,
          },
        );
      return {
        status: 0,
        stdout: body,
        stderr: result.stderr,
      };
    }
    /**
     How long the refusal asks to wait, when it is one for a rate limit.
     */
    const pause = pauseForRateLimit(answer.value);
    if (!pause.found)
      return {
        status: result.status,
        stdout: body,
        stderr: result.stderr,
      };
    print(
      `GitHub refused a request for a rate limit (HTTP ${String(status)}); asking again in ${describeDuration(Math.ceil(pause.value / millisecondsPerSecond))}`,
    );
    await sleep(pause.value);
    return await ask(call);
  };
}

/**
 The requests the wait commands make of GitHub. An account gets a fixed number of requests an hour, shared by
 everything that works under it, and a wait asks the same few things every time it looks. So each read carries the
 `ETag` of its last answer: GitHub answers `304 Not Modified` when nothing changed, and does not count that request. A
 request refused for a rate limit is waited out and made again, so a spent hour delays a wait and fails nothing.

 Only a read, a `gh api` call with no `--method=` argument, is asked again when it got no HTTP answer. A write whose
 answer was lost comes back to its caller as it is, because GitHub may have done the work.

 Only the headers of an answer are trusted for this: they are those of the request that was refused.

 @module
 */

import { retryWithGrowingWaits, } from '@monochromatic-dev/download-retry-core/ts';

import {
  ghProgram,
  githubReadRetryBoundSeconds,
  githubReadRetryFirstPauseSeconds,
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
 Status of an answer that nothing changed.
 */
const notModified = 304;

/**
 Lowest status of a success.
 */
const firstSuccess = 200;

/**
 Lowest status past the successes.
 */
const firstRedirect = 300;

/**
 Status GitHub refuses a request with that has no right or is past a rate limit.
 */
const forbidden = 403;

/**
 Status GitHub refuses a request with that is past a rate limit.
 */
const tooManyRequests = 429;

/**
 Statuses GitHub refuses a request with when a rate limit is reached.
 */
const limitStatuses: ReadonlySet<number> = new Set([
  forbidden,
  tooManyRequests,
]);

/**
 Seconds GitHub asks a caller to wait when it names no time.
 */
const unnamedPauseSeconds = 60;

/**
 Seconds waited past a time GitHub names, so the request is not made a moment before it.
 */
const resetMarginSeconds = 1;

/**
 The empty line that ends the headers, with either line ending.
 */
const blankLines = [
  '\r\n\r\n',
  '\n\n',
] as const;

/**
 Where an empty line stands in an output and how many characters it takes.
 */
type Place = {
  readonly at: number;
  readonly length: number;
};

/**
 What `gh api --include` printed: the status, the headers by lower-case name, and the body.
 */
export type IncludedAnswer = {
  readonly status: number;
  readonly headers: ReadonlyMap<string, string>;
  readonly body: string;
};

/**
 A read whose call ended before GitHub sent an HTTP answer, kept so the growing-wait retry can return its failure at the
 bound.
 */
class NoHttpAnswerError extends Error {
  /**
   How the failed call ended.
   */
  readonly result: ProgramResult;

  /**
   Keeps the failed call's result for the caller's miss.

   @param result - how the failed call ended
   */
  public constructor(result: ProgramResult) {
    super('The read got no HTTP answer.');
    this.name = 'NoHttpAnswerError';
    this.result = result;
  }
}

/**
 Words in `gh`'s error text that say GitHub or the caller's login answered no, which is a refusal and not a read that got
 no answer.
 */
const refusalAnswerWords: readonly string[] = [
  'not logged in',
  'gh auth login',
  'authentication',
  'bad credentials',
  'gh_token',
  'resource not accessible',
  'could not find any workflows',
  'forbidden',
  'not found',
];

/**
 Whether a failed call's error text names an HTTP answer or another clear refusal.

 @param stderr - error text of the failed call

 @returns true when the failure is an answer that says no, not a request that got no answer
 */
function answeredNo(stderr: string): boolean {
  /**
   Lower-case error text.
   */
  const text = stderr.toLowerCase();
  if (text.includes('http '))
    return true;
  return refusalAnswerWords.some(function saysNo(words) {
    return text.includes(words);
  });
}

/**
 Whether a call got no HTTP answer.

 @param result - finished call

 @returns true when the output has no HTTP status line and the error text is no refusal

 @example
 ```ts
 gotNoAnswer({ status: 1, stdout: '', stderr: 'i/o timeout' });
 ```
 */
export function gotNoAnswer(result: ProgramResult): boolean {
  if (result.status === 0)
    return false;
  /**
   The answer parsed out of the call's standard output.
   */
  const answer = parseIncludedAnswer(result.stdout);
  if (answer.found)
    return false;
  return !answeredNo(result.stderr);
}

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
   The empty lines of the output, the first one first.
   */
  const blanks = blankLines
    .flatMap(function placeOf(blank) {
      /**
       Where this kind of empty line first stands.
       */
      const at = output.indexOf(blank);
      return at === (-1) ? [] : [{
        at,
        length: blank.length,
      }];
    })
    .toSorted(function firstOne(
      one: Readonly<Place>,
      other: Readonly<Place>,
    ) {
      return one.at - other.at;
    });
  /**
   The empty line that ends the headers.
   */
  const [end] = blanks;
  if ((!output.startsWith('HTTP/')) || (end === undefined))
    return missingValue('The output holds no HTTP answer.');
  /**
   The status line and the header lines.
   */
  const [statusLine = '', ...headerLines] = output.slice(
    0,
    end.at,
  )
    .split('\n');
  /**
   The number after the protocol.
   */
  const status = Number(statusLine.split(' ')[1]);
  return foundValue({
    status,
    headers: new Map(headerLines.map(function headerOf(line): [
      string,
      string,
    ] {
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
    body: output.slice(end.at + end.length),
  });
}

/**
 Say how long a refusal for a rate limit asks the caller to wait.

 @param status - status of the refused request's answer

 @param headers - its headers, which are those of the refusal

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
 a refusal for a rate limit. A call that is not `gh api` passes through unchanged. Only a read, a call with no
 `--method=` argument, is asked again when it got no HTTP answer; a write whose answer was lost comes back to its caller
 as it is.

 @param run - runs a program call and reports its status and output

 @param sleep - waits the given milliseconds

 @param print - writes one line

 @param retryNoAnswer - ask a read again with growing pauses when it got no HTTP answer; false leaves it for a caller that must not wait on GitHub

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
  retryNoAnswer = true,
}: {
  readonly run: (call: ProgramCall) => Promise<ProgramResult>;
  readonly sleep: (milliseconds: number) => Promise<void>;
  readonly print: (line: string) => void;
  readonly retryNoAnswer?: boolean;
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
     Runs one ask of the request, throwing when it got no HTTP answer so the growing-wait schedule asks again.

     @returns how the request answered
     */
    async function askOnce(): Promise<ProgramResult> {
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
      if (gotNoAnswer(result)) {
        if (reads)
          throw new NoHttpAnswerError(result);
        return result;
      }
      /**
       What GitHub answered.
       */
      const answer = parseIncludedAnswer(result.stdout);
      if (!answer.found)
        return result;
      /**
       The answer's parts.
       */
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
    }
    try {
      return await retryWithGrowingWaits({
        operation: askOnce,
        firstWaitMilliseconds: githubReadRetryFirstPauseSeconds * millisecondsPerSecond,
        maximumTotalWaitMilliseconds: retryNoAnswer
          ? githubReadRetryBoundSeconds * millisecondsPerSecond
          : 0,
        waitImpl: sleep,
      });
    }
    catch (error) {
      if (error instanceof NoHttpAnswerError)
        return error.result;
      throw error;
    }
  };
}

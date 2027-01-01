/**
 Asking a `gcloud` call again, with pauses, when it ended without an answer:
 its own deadline ended it, a signal ended it, or its JSON stopped in the
 middle. A `gcloud` that is not installed is an answer and is said at once. An
 unanswered call says nothing about the
 machine it was asked about, so only a bounded wait may turn it into a failure.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { GcloudAnswerNotWholeError, } from './gcloud-answer-json.ts';

//region Constants

/**
 Environment variable overriding {@link GCLOUD_ANSWER_WAIT_MS}, in
 milliseconds, for a test that cannot wait for the real bound; invalid or
 non-positive values keep the default.
 */
export const GCLOUD_ANSWER_WAIT_ENV = 'MVM_GCLOUD_ANSWER_WAIT_MS';

/**
 Environment variable overriding {@link GCLOUD_ANSWER_PAUSE_MS}, in
 milliseconds, for a test; invalid or non-positive values keep the default.
 */
export const GCLOUD_ANSWER_PAUSE_ENV = 'MVM_GCLOUD_ANSWER_PAUSE_MS';

/**
 Longest the tries of one unanswered `gcloud` call take together, in
 milliseconds.

 The detached command stream already waits 120 seconds without a record
 (`run-commit-detached-settings.ts`), and the SSH readiness wait 120 seconds
 (`run-commit-ssh-ready.ts`): one listing try is bounded at 60 seconds
 (`LIST_TIMEOUT_MS`), so 120 seconds lets a second try run after the first
 deadline ended during the about one-minute standstill this computer had on
 2026-12-25. A machine that is really gone is named by the first listing that
 answers, so the retries end at once with that answer.
 */
const GCLOUD_ANSWER_WAIT_MS = 120_000;

/**
 Pause between two tries of one unanswered `gcloud` call, in milliseconds: the
 same two seconds the SSH readiness wait polls with.
 */
const GCLOUD_ANSWER_PAUSE_MS = 2_000;

/**
 Longest pause between two tries of one unanswered `gcloud` call, in
 milliseconds.

 Four doublings from two seconds reach fifteen seconds, which leaves about ten
 tries inside the 120-second bound while still noticing a recovered API within
 fifteen seconds instead of spending the whole bound in one pause.
 */
const GCLOUD_ANSWER_MAX_PAUSE_MS = 15_000;

//endregion Constants

//region Shapes

/**
 Sentinel a write answer callback returns when the call answered rather than
 staying unanswered.
 */
export const GCLOUD_CALL_ANSWERED: unique symbol = Symbol('GCLOUD_CALL_ANSWERED: the call answered',);

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Every try of one `gcloud` call stayed without an answer until the bound passed.
 */
export class GcloudNoAnswerError extends Error {
  /**
   Name a log prints beside the words.
   */
  override readonly name = 'GcloudNoAnswerError';

  /**
   Operation whose call stayed unanswered, as the message names it.
   */
  readonly what: string;

  /**
   Milliseconds the tries were given together.
   */
  readonly waitMs: number;

  /**
   @param what - operation whose call stayed unanswered

   @param waitMs - milliseconds the tries were given together

   @param cause - last failure that kept the call from answering
   */
  constructor({
    cause,
    waitMs,
    what,
  }: {
    readonly cause: unknown;
    readonly waitMs: number;
    readonly what: string;
  },) {
    super(
      `this computer got no answer from gcloud for ${what} within ${String(waitMs,)}ms (the last try failed with: ${caughtValueText(cause,)})`,
      { cause, },
    );
    this.what = what;
    this.waitMs = waitMs;
  }
}

//endregion Shapes

//region Reading the bounds

/**
 Reads the bounded wait for an answer from {@link GCLOUD_ANSWER_WAIT_ENV} or
 the default.

 @returns milliseconds

 @example
 ```ts
 gcloudAnswerWaitMs(); // 120_000 without the variable
 ```
 */
export function gcloudAnswerWaitMs(): number {
  /**
   Milliseconds the variable holds, or NaN when it holds anything else.
   */
  const configured = Math.trunc(Number(process.env[GCLOUD_ANSWER_WAIT_ENV] ?? '',),);
  return ((Number.isFinite(configured,)) && (configured > 0))
    ? configured
    : GCLOUD_ANSWER_WAIT_MS;
}

/**
 Reads the pause between two tries from {@link GCLOUD_ANSWER_PAUSE_ENV} or the
 default.

 @returns milliseconds

 @example
 ```ts
 gcloudAnswerPauseMs(); // 2_000 without the variable
 ```
 */
export function gcloudAnswerPauseMs(): number {
  /**
   Milliseconds the variable holds, or NaN when it holds anything else.
   */
  const configured = Math.trunc(Number(process.env[GCLOUD_ANSWER_PAUSE_ENV] ?? '',),);
  return ((Number.isFinite(configured,)) && (configured > 0))
    ? configured
    : GCLOUD_ANSWER_PAUSE_MS;
}

//endregion Reading the bounds

//region Asking again

/**
 Whether one failed `gcloud` call got no answer that could speak about a
 machine: its deadline or a signal ended it, or its JSON stopped in the middle.
 A program that is not there is no such call: asking again finds none either, and
 the person waits for nothing.

 @param error - caught value of one try

 @returns whether asking again may bring an answer

 @example
 ```ts
 isGcloudCallThatGotNoAnswer(new GcloudAnswerNotWholeError('ended at its deadline')); // true
 ```
 */
export function isGcloudCallThatGotNoAnswer(error: unknown,): boolean {
  return error instanceof GcloudAnswerNotWholeError;
}

/**
 Resolves after a delay, or at once when an abort signal fires, clearing its
 timer so an interrupted wait holds no handle.

 @param delayMs - longest the wait may last in milliseconds

 @param signal - abort signal that ends the wait at once, when any

 @example
 ```ts
 await pauseForAnAnswer({ delayMs: 1_000 });
 ```
 */
async function pauseForAnAnswer({
  delayMs,
  signal,
}: {
  readonly delayMs: number;
  readonly signal?: AbortSignal;
},): Promise<void> {
  if ((delayMs <= 0) || (signal?.aborted === true))
    return;
  /**
   Promise and resolver that end this wait once.
   */
  const {
    promise,
    resolve,
  } = Promise.withResolvers<void>();
  /**
   Timer that ends the delay, kept so abort can clear it.
   */
  const timer: { handle?: ReturnType<typeof setTimeout>; } = {};
  /**
   Ends this wait once, clearing the timer and removing the abort listener.
   */
  function finish(): void {
    if (timer.handle !== undefined)
      clearTimeout(timer.handle,);
    signal?.removeEventListener(
      'abort',
      finish,
    );
    resolve();
  }
  timer.handle = setTimeout(
    finish,
    delayMs,
  );
  signal?.addEventListener(
    'abort',
    finish,
    { once: true, },
  );
  await promise;
}

/**
 Asks one `gcloud` call until it answers or the bounded wait passes, pausing
 between two tries with pauses that double up to a named limit, and throws
 {@link GcloudNoAnswerError} when every try stayed without an answer. A try that
 throws an error asking again cannot mend ends the call at once.

 @param ask - one try of the call, given the zero-based try number

 @param signal - abort signal that ends the wait at once, returning the last
 answer when one was seen, when any

 @param unanswered - why a returned answer is one that got no answer, or
 {@link GCLOUD_CALL_ANSWERED} when it answered, for a write that answers
 instead of throwing

 @param what - operation named in the failure and in the debug line

 @returns what the first answering try answered

 @throws {@link GcloudNoAnswerError} when every try stayed without an answer

 @throws Error when a try fails in a way asking again cannot mend

 @example
 ```ts
 const machines = await askGcloudUntilItAnswers({
   ask: async () => await readOneListing(),
   what: 'the instances list',
 });
 ```
 */
export async function askGcloudUntilItAnswers<Answer,>({
  ask,
  signal,
  unanswered,
  what,
}: {
  readonly ask: (attempt: number,) => Promise<Answer>;
  readonly signal?: AbortSignal;
  readonly unanswered?: (answer: Answer,) => string | typeof GCLOUD_CALL_ANSWERED;
  readonly what: string;
},): Promise<Answer> {
  /**
   Milliseconds the tries are given together.
   */
  const waitMs = gcloudAnswerWaitMs();
  /**
   When this wait gives up.
   */
  const deadline = Date.now() + waitMs;
  /**
   Pause between two tries, doubled after each one up to the named limit.
   */
  const pause = { ms: gcloudAnswerPauseMs(), };
  /**
   Failures that kept the call from answering, oldest first.
   */
  const failures: unknown[] = [];
  /**
   Last answer seen, when the call returns answers rather than throwing.
   */
  const last: { answer?: Answer; } = {};
  for (let attempt = 0; ; attempt += 1) {
    if ((attempt > 0) && ((signal?.aborted === true) || (Date.now() >= deadline)))
      break;
    try {
      /**
       What this try answered.
       */
      // oxlint-disable-next-line no-await-in-loop -- one try of the call at a time, so a late answer is awaited before the next
      const answer = await ask(attempt,);
      last.answer = answer;
      /**
       Why this answer got no answer, or the answered sentinel when it answered.
       */
      const noAnswer = unanswered?.(answer,) ?? GCLOUD_CALL_ANSWERED;
      if (noAnswer === GCLOUD_CALL_ANSWERED)
        return answer;
      if (signal?.aborted === true)
        return answer;
      /**
       Failure this unanswered answer stands for.
       */
      const failure = new GcloudAnswerNotWholeError(noAnswer,);
      failures.push(failure,);
      l.debug(`the gcloud call for ${what} got no answer (${noAnswer}); asking again`,);
    }
    catch (error: unknown) {
      if (!isGcloudCallThatGotNoAnswer(error,))
        throw error;
      failures.push(error,);
      l.debug(`the gcloud call for ${what} got no answer (${caughtValueText(error,)}); asking again`,);
    }
    if ((signal?.aborted === true) || (Date.now() >= deadline))
      break;
    /**
     Milliseconds left before the bound, for the pause about to begin.
     */
    const remainingMs = deadline - Date.now();
    /**
     Pause this wait takes, never longer than what the bound leaves.
     */
    const delayMs = Math.min(
      pause.ms,
      remainingMs,
    );
    // oxlint-disable-next-line no-await-in-loop -- pause between two tries of the same call
    await pauseForAnAnswer({
      delayMs,
      ...((signal === undefined) ? {} : { signal, }),
    },);
    pause.ms = Math.min(
      pause.ms * 2,
      GCLOUD_ANSWER_MAX_PAUSE_MS,
    );
  }
  if ((signal?.aborted === true) && (last.answer !== undefined))
    return last.answer;
  throw new GcloudNoAnswerError({
    cause: failures.at(-1,),
    waitMs,
    what,
  },);
}

//endregion Asking again

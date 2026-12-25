/**
 Asking a `gcloud` call again, with pauses, when it ended without an answer:
 its own deadline ended it, a signal ended it, or its JSON stopped in the
 middle. A `gcloud` that is not installed is an answer and is said at once. An
 unanswered call says nothing about the
 machine it was asked about, so only a bounded wait may turn it into a failure.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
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

//endregion Constants

//region Shapes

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
 Asks one `gcloud` call until it answers or the bounded wait passes, pausing
 between two tries, and throws {@link GcloudNoAnswerError} when every try stayed
 without an answer.

 @param ask - one try of the call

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
  what,
}: {
  readonly ask: () => Promise<Answer>;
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
   Pause between two tries.
   */
  const pauseMs = gcloudAnswerPauseMs();
  /**
   Failures that kept the call from answering, oldest first.
   */
  const failures: unknown[] = [];
  for (let attempt = 0; ; attempt += 1) {
    if ((attempt > 0) && (Date.now() >= deadline))
      break;
    try {
      // oxlint-disable-next-line no-await-in-loop -- one try of the call at a time, so a late answer is awaited before the next
      return await ask();
    }
    catch (error: unknown) {
      if (!isGcloudCallThatGotNoAnswer(error,))
        throw error;
      failures.push(error,);
      l.debug(`the gcloud call for ${what} got no answer (${caughtValueText(error,)}); asking again`,);
    }
    if (Date.now() >= deadline)
      break;
    // oxlint-disable-next-line no-await-in-loop -- pause between two tries of the same call
    await wait(pauseMs,);
  }
  throw new GcloudNoAnswerError({
    cause: failures.at(-1,),
    waitMs,
    what,
  },);
}

//endregion Asking again

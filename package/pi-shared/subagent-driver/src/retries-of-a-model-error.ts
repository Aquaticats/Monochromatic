/**
 What kind of failure a model error is, whether another attempt can fix it, and how long the driver waits before one.

 The shapes read here come from the feeds of the runs in `${HOME}/temp/agent/pi-runs` on 2026-11-09: of 556 run folders, six
 summaries ended `model-error`, and every assistant message that ended in an error carried one of four texts:

 - a Cloudflare `520` body, twice, which names `"retryable":true`, `"retry_after":60` and says "**Wait and retry.** Back off for
   at least 60 seconds." (`cargo-pnpm-search-shadow-open-issues-1`, `policy-and-candidate-route-findings-on-main-1`);
 - `Request timed out.`, once (`repo-read-and-index-route-findings-on-main-1`);
 - `Provider is not configured: neuralwatt`, three times, which names a provider this machine has no key for, so another attempt
   reaches the same answer (`toml-edit-wrapped-values-validated-1` and two others);
 - `This operation was aborted`, five times, which is the abort a coordinator asks for, so answering it again would fight the
   coordinator (`btrfs-ladder-host-run-1` and others).

 A shape no list here recognises counts as a failure another attempt cannot fix, which is how such a run ends today: only a
 shape that is known to pass is waited out.

 A refusal for size is a kind of its own, because the text alone no longer decides what the driver does with it. The provider
 would not take a request of the size it was handed, and an attempt at the same request earns the same answer; Pi compacts the
 transcript after such a refusal and, for a wording its own overflow list does not know, never asks the turn again
 (`doc/troubleshooting/pi-virtual-writer-run-ends-on-a-members-context-limit-exceeded-refusal-that-is-neither-handed-on-nor-retried.md`).
 So the kind says what the text says, and `askToGoOnAfterARefusal` reads the run's own events beside it.

 A 429 in any form is not the driver's to answer: Pi's own automatic retry makes its attempts at a rate limit, a concurrency
 limit and a quota, so the driver neither re-prompts one nor waits one out. Which layer owns which errors is in `README.md`.

 Every text is folded to lower case once, and each shape is then a plain substring of it, so a failure of a few kilobytes is
 read in one pass and nothing here can backtrack. A 429 is read wherever its digits stand whole, because Pi's own composer
 writes a provider prefix in front of the status (`"<prefix> (<status>): <body>"` in
 `@earendil-works/pi-ai/dist/utils/error-body.js:139-146`); every other status is read only where the text starts with one,
 which is where a response writes it, so the same digits inside a body name a token count or a limit the provider states, and
 neither is transient.

 @module
 */

import {
  FEED_PREVIEW_CHARACTERS,
  MILLISECONDS_PER_SECOND,
  MODEL_ERROR_RETRY_MAX_DELAY_MILLISECONDS,
} from './driver-constants.ts';
import { preview, } from './previews-of-pi-messages.ts';
import { isDigit, } from './model-error-kinds.ts';

export {
  driverRetries,
  isRateLimit,
  kindOfModelError,
  type ModelErrorKind,
} from './model-error-kinds.ts';


/**
 The ways a failure writes the wait it asks for: the Cloudflare body above carries `"retry_after":60`, and an HTTP header carries
 `Retry-After: 60`.
 */
const WAIT_KEYS: readonly string[] = [
  'retry_after',
  'retry-after',
  'retry after',
];

/**
 What may stand between a wait's key and its number: whitespace of any kind, quotes, a colon and an equals sign. A body
 pretty-printed over several lines puts a line break between the key and its number, which is still the wait it asks for.
 */
const WAIT_SEPARATORS: ReadonlySet<string> = new Set([
  '"',
  '\'',
  ' ',
  '\t',
  '\n',
  '\r',
  ':',
  '=',
]);

/**
 The wait a provider asked for, when its failure names one, or that it named none.
 */
export type WaitAskedByProvider =
  | { readonly asked: false }
    | {
      readonly asked: true;
      readonly milliseconds: number
    };

/**
 Finds where the separators between a wait's key and its number end.

 @param text - text folded to lower case

 @param from - where to start looking

 @returns the first index holding anything else, or the end of the text
 */
function firstIndexOutside({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number
},): number {
  for (let at = from; at < text.length; at += 1) {
    if (!WAIT_SEPARATORS.has(text.charAt(at,),)) {
      return at;
    }
  }
  return text.length;
}

/**
 Finds where a run of digits ends.

 @param text - text folded to lower case

 @param from - where to start looking

 @returns the first index that is no digit, or the end of the text
 */
function firstIndexNotDigit({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number
},): number {
  for (let at = from; at < text.length; at += 1) {
    if (!isDigit(text.charAt(at,),)) {
      return at;
    }
  }
  return text.length;
}

/**
 Reads the wait a provider asked for, when its failure names one, in seconds.

 @param problem - what the model said when its message ended in an error

 @returns the milliseconds to wait, or that the failure named none

 @example
 ```ts
 const asked = waitAskedByProvider('{"retry_after":60}',);
 ```
 */
export function waitAskedByProvider(problem: string,): WaitAskedByProvider {
  /**
   The failure, folded once so every key below is a plain substring.
   */
  const text = problem.toLowerCase();
  /**
   Where the earliest key ends, and nothing until one is found.
   */
  const afterKey = WAIT_KEYS.reduce(
    function earlierKeyEnd(
      earliest,
      key,
    ) {
    /**
     Where this key starts, when the text holds it.
     */
      const found = text.indexOf(key,);
      if (found === (-1)) {
        return earliest;
      }
    /**
     Where this key ends.
     */
      const end = found + key.length;
      return ((earliest === (-1)) || (end < earliest)) ? end : earliest;
    },
    -1,
  );
  if (afterKey === (-1)) {
    return { asked: false, };
  }
  /**
   Where the number starts, once every separator between it and its key is passed.
   */
  const start = firstIndexOutside({
    text,
    from: afterKey,
  },);
  /**
   Where the number ends.
   */
  const end = firstIndexNotDigit({
    text,
    from: start,
  },);
  if (end === start) {
    return { asked: false, };
  }
  /**
   The seconds the failure names.
   */
  const seconds = Number(text.slice(
    start,
    end,
  ),);
  return Number.isFinite(seconds,)
    ? {
      asked: true,
      milliseconds: seconds * MILLISECONDS_PER_SECOND,
    }
    : { asked: false, };
}

/**
 How long the driver waits before the next attempt: a delay that doubles with each attempt, raised to the wait the provider
 asked for when it named one, and never longer than the largest delay.

 The cap is what keeps the wait from growing without end: a failure naming no wait doubles from the first delay, and a provider
 asking for an hour is still waited out within the cap.

 @param problem - what the model said when its message ended in an error

 @param retryNumber - which attempt this delay comes before, counting from one

 @param baseSeconds - the first delay, in seconds

 @returns the milliseconds to wait

 @example
 ```ts
 const delay = retryDelayMilliseconds({ problem: 'Request timed out.', retryNumber: 2, baseSeconds: 2, },);
 ```
 */
export function retryDelayMilliseconds({
  problem,
  retryNumber,
  baseSeconds,
}: {
  readonly problem: string;
  readonly retryNumber: number;
  readonly baseSeconds: number
},): number {
  /**
   The delay the growth alone asks for, which a large attempt count pushes past every cap.
   */
  const grown = (baseSeconds * MILLISECONDS_PER_SECOND) * (2 ** (retryNumber - 1));
  /**
   The wait the provider asked for.
   */
  const asked = waitAskedByProvider(problem,);
  return Math.min(
    MODEL_ERROR_RETRY_MAX_DELAY_MILLISECONDS,
    Math.max(
      grown,
      asked.asked ? asked.milliseconds : 0,
    ),
  );
}

/**
 Writes the message that answers a model error with another attempt.

 Pi drops an assistant message that ended in an error when it builds the request for the model
 (`packages/ai/src/api/transform-messages.ts` in `earendil-works/pi`), so the attempt after this message reads the last state the
 model produced successfully, which is what resuming the session by hand reads too.

 @param problem - what the model said when its message ended in an error

 @returns the prompt for the next attempt

 @example
 ```ts
 const prompt = continuationPromptOf({ problem: 'Request timed out.', },);
 ```
 */
export function continuationPromptOf({ problem, }: { readonly problem: string },): string {
  return [
    'The previous attempt ended before it finished, on a failure of the model provider rather than on anything you did.',
    `The provider said: ${preview({
      value: problem,
      length: FEED_PREVIEW_CHARACTERS.modelError,
    },)}`,
    'Continue the task from where you left off, and do not repeat work that already succeeded.',
  ].join('\n\n',);
}

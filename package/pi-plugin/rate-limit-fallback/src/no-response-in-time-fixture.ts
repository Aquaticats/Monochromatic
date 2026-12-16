/**
 A member's answer that it did not begin responding in time, built through the installed adapter.
 @module
 */

import type {
  Api,
  AssistantMessageEventStream,
  Model,
  SimpleStreamOptions,
  TranscriptContext,
} from '@earendil-works/pi-ai';
import {
  failedAfterOutputStream,
  type Exposed,
} from './completion-failure-fixture.ts';

//region The recorded answer

/**
 What two runs recorded, quoted, in 57 characters.

 Capture: `doc/captures.md` under "A member's answer that it did not begin responding in time, quoted
 form". Both runs report it as `summary.json`'s `modelError` and on the assistant record that failed,
 and neither records a retry or a rate-limit error.

 The text carries no status in front of it and no quotation marks around it, which is the shape the
 `openai` SDK prints for a body whose `error` is an object with a `message` (`openai` 7.59.0
 `core/error.mjs`, `makeMessage`), not the shape of a body whose `error` is a bare JSON string: that
 one is stringified, so the recorded completion failure and backend failure keep their marks.
 */
export const NO_RESPONSE_IN_TIME_TEXT = 'The model did not begin responding in time. Please retry.';

//endregion The recorded answer

//region A member that streams it

/**
 Facts of one member's stream: the member, the transcript, the forwarded options and what it exposed.
 */
export type NoResponseInTimeFacts = {
  readonly model: Model<Api>;
  readonly context: TranscriptContext;
  readonly options?: SimpleStreamOptions;
  readonly exposed?: Exposed
};

/**
 Build the recorded answer through the installed Completions adapter, over an in-memory body.

 Both runs' failing record holds no text, no thinking and no tool call, so `none` is the arm the
 capture settles; the other arms are here because a provider can raise this sentence on a stream that
 has already carried something, and what the pool does with it then is a branch of its own.

 Made up: the frames that carry the sentence are this fixture's own construction, and no run on this
 machine kept the stream that produced it. Only the sentence is the capture.

 @param model - physical model whose adapter reads the body

 @param context - transcript the member is asked about

 @param options - request options the pool forwarded to the member

 @param exposed - output the member exposes before it answers this sentence

 @returns physical stream that answers the recorded sentence

 @example
 ```ts
 noResponseInTimeStream({ model: SYNTHETIC, context: TRANSCRIPT });
 ```
 */
export function noResponseInTimeStream({
  model,
  context,
  options,
  exposed = 'none',
}: NoResponseInTimeFacts,): AssistantMessageEventStream {
  return failedAfterOutputStream({
    sentence: NO_RESPONSE_IN_TIME_TEXT,
    model,
    context,
    ...(options === undefined ? {} : { options, }),
    exposed,
    errorFrame: 'an object naming its message',
  },);
}

//endregion A member that streams it

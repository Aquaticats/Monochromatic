/**
 The backend failure one member reported after it had begun answering, built through the installed
 adapter.
 @module
 */

import type { AssistantMessageEventStream, } from '@earendil-works/pi-ai';
import {
  failedAfterOutputStream,
  type FailedStreamFacts,
} from './completion-failure-fixture.ts';

//region The recorded frame

/**
 What two rounds of 2026-12-03 recorded, quoted, in 85 characters.

 Capture: `doc/captures.md` under "A member's own backend failure, quoted form". Both runs report it in
 `summary.json`'s `modelError` and on the one assistant record that failed, both from
 `synthetic/hf:deepseek-ai/DeepSeek-V4.1-Flash-1017`, and no other error text appears with it.

 The two quotation marks and the missing status are the shape the installed Completions adapter gives a
 mid-stream `error` frame whose payload is a bare JSON string: `APIError.makeMessage` prints
 `${status} ${JSON.stringify(error)}` and this frame carried no status to print, so the marks stay and
 no status opens the text (`openai` 7.59.0 `core/error.mjs`, `makeMessage`; the frame is thrown by
 `core/streaming.mjs`, the `data.error` branch). Pi's `normalizeProviderError` finds no object to unwrap
 and keeps that message (`@earendil-works/pi-ai` dist/utils/error-body.js).

 The sentence is the provider's own: "Error from inference backend:" is the prefix the 500 of
 2026-11-30 carries as well (`doc/captures.md`, "A member's server error, quoted form"), and here the
 backend it names reported a fatal failure of its own core.
 */
export const BACKEND_FAILURE_TEXT = '"Error from inference backend: engine-core error: engine core reported fatal failure"';

/**
 The recorded sentence without the two quotation marks the SDK printed around it.

 Made up: the stream frame's shape is this fixture's own construction, and the sentence inside it is
 the capture above.
 */
const RECORDED_SENTENCE = BACKEND_FAILURE_TEXT.slice(
  1,
  -1,
);

//endregion The recorded frame

/**
 Build the recorded failure through the installed Completions adapter, over an in-memory body.

 @param facts - member, transcript, options and the output the member exposed before it failed

 @returns physical stream that fails with the recorded sentence

 @example
 ```ts
 backendFailureStream({ model: SYNTHETIC, context: TRANSCRIPT_TOOL, exposed: 'toolCall' });
 ```
 */
export function backendFailureStream(facts: FailedStreamFacts,): AssistantMessageEventStream {
  return failedAfterOutputStream({
    ...facts,
    sentence: RECORDED_SENTENCE,
  },);
}

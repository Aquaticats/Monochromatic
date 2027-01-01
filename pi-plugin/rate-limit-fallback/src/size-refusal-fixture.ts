/**
 The refusal texts the size arm replays, and where each comes from.
 @module
 */

//region Refusals a member gives for the size of a request

/**
 HTTP status the recorded refusal opens with, which the two runs' own records state.

 Capture: `doc/captures.md`, "Synthetic's size refusal, quoted form", where every run's assistant
 record carries `400 "Context limit exceeded"` and its `summary.json` carries the same string in
 `modelError`.
 */
export const SIZE_REFUSAL_STATUS = 400;

/**
 Text one body carrying the recorded refusal puts in its `error` field.

 The recorded runs kept the composed text and not the body. This is the body shape that composes
 that text through the installed Completions adapter, measured rather than assumed: the `openai` SDK
 prints an `error` string through `JSON.stringify` when it carries no `message`, which is where the
 quotes around the recorded text come from (`openai` `core/error.mjs`, `APIError.makeMessage`).
 Measured against `@earendil-works/pi-ai` 1.7.0 over a loopback origin: a 400 whose body is
 `{"error":"Context limit exceeded"}` composes exactly `SIZE_REFUSAL`, while a body that is the bare
 JSON string yields `400 status code (no body)` (`doc/captures.md`, "Synthetic's size refusal, quoted
 form").
 */
export const SIZE_REFUSAL_BODY_ERROR: string = 'Context limit exceeded';

/**
 The text of the matching body for a 400 whose words no reading knows.

 Made up: no provider on this machine answers this text. Boundary: the same status and body shape as
 the recorded refusal, with no wording either Pi's overflow list or this pool reads as size, so the
 turn ends at the member that answered (`doc/captures.md`, "Made-up texts").
 */
export const UNRECOGNIZED_REFUSAL_BODY_ERROR: string = 'Request rejected';

/**
 The refusal Synthetic's member gave when a request outgrew what it holds, verbatim: 28 characters.

 Capture: four runs that ended on it on 2026-11-29, recorded in `doc/captures.md` under "Synthetic's
 size refusal, quoted form". The quoted shape is the `openai` SDK's `APIError.makeMessage`
 (`openai` `core/error.mjs`) printing a body that is a JSON string, not Pi's own
 `formatProviderError` form, and the text names no counts of its own.

 Pi 1.7.0's overflow list reads none of its words, which is why the pool reads the wording itself and
 why this arm exists.
 */
export const SIZE_REFUSAL: string = '400 "Context limit exceeded"';

/**
 A 400 in the same quoted shape whose text names no size.

 Made up: no provider on this machine answers this text. Boundary: a failure neither Pi's overflow
 list nor this pool reads as a refusal for size, so a turn that meets it ends on the member's own
 error (`doc/captures.md`, "Made-up texts").
 */
export const UNRECOGNIZED_REFUSAL: string = '400 "Request rejected"';

//endregion Refusals a member gives for the size of a request

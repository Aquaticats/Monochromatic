/**
 The refusal texts the size arm replays, and where each comes from.
 @module
 */

//region Refusals a member gives for the size of a request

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

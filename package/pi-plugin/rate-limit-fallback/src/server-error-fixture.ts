/**
 The server errors a member answered before any output, in the forms Pi's adapters report.
 @module
 */

/**
 The 500 one member answered 404 times in three rounds that ended on it, in the quoted form.

 Capture: 61 characters, `doc/captures.md` under "A member's server error, quoted form". The three
 sessions of 2026-11-30 record it 101, 144 and 159 times, every one from
 `synthetic/hf:deepseek-ai/DeepSeek-V4.1-Flash-1017`, and no other error text appears with it.

 The quoted shape is the `openai` SDK's `APIError.makeMessage` printing a JSON-string body
 (`openai` `core/error.mjs`, `makeMessage`), the same shape the recorded size refusal carries; the
 provider's own sentence names its inference backend and repeats the status inside the body.
 */
export const SERVER_ERROR_500_QUOTED = '500 "Error from inference backend: 500 Internal server error"';

/**
 The same 500 as a Completions adapter composes it when the body is a JSON object.

 Made up: no capture of a 500 with a JSON-object body exists on this machine, and the wording is this
 fixture's own. Boundary: the leading status is the only part the pool reads, in the shape
 `formatProviderError` builds (`@earendil-works/pi-ai` dist/utils/error-body.js).
 */
export const SERVER_ERROR_500_COMPOSED = '500: {"error":{"message":"Internal server error","type":"server_error"}}';

/**
 The two gateway failures in the same Completions form.

 Made up: no capture of a 502 or a 504 exists on this machine, and the wording is this fixture's own.
 Boundary: the leading status alone, for the two gateway failures a repeat elsewhere may clear.
 */
export const GATEWAY_ERRORS_COMPOSED = {
  502: '502: {"error":{"message":"Bad gateway","type":"server_error"}}',
  504: '504: {"error":{"message":"Gateway timeout","type":"server_error"}}',
} as const;

/**
 A 500 whose body names a transport code, so only the status can decide what it is.

 Made up: boundary is that a member which answered with an HTTP status is not a member that could not
 be reached, whatever its body names (`doc/captures.md`, "Made-up texts").
 */
export const SERVER_ERROR_NAMING_A_TRANSPORT_CODE = '500: upstream closed the connection (ECONNRESET)';

/**
 A 400 a provider documents as the request's own fault, so it must not move on.

 Made up: boundary is that only a server error moves on, so a status the request caused ends the
 request at the member that answered it (`doc/captures.md`, "Made-up texts").
 */
export const REQUEST_FAULT_400 = '400 The request was malformed';

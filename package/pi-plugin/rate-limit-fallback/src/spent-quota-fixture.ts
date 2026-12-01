/**
 The answer a member gave when its quota was spent, in the form the two runs' records hold it.
 @module
 */

/**
 HTTP status the two runs recorded, read from the leading token of the answer they hold.

 The `openai` SDK names a 402 with no subclass of its own, so it prints the status and the body
 rather than a typed quota error (`openai` 7.59.0 `core/error.mjs`, `APIError.generate`: no branch
 for 402 falls through to `APIError`).
 */
export const SPENT_QUOTA_STATUS = 402;

/**
 The 402 one member answered, in the quoted form the two runs of 2026-12-01 hold: 113 characters.

 Capture: `doc/captures.md` under "Synthetic's spent-balance answer, quoted form", from the
 `modelError` field of both runs' `summary.json` and the one failed assistant record in each run's Pi
 session file. The quoted shape is the `openai` SDK's `APIError.makeMessage` printing a body whose
 `error` field is a JSON string (`openai` `core/error.mjs`, `makeMessage`), the shape the recorded
 size refusal and the recorded server error carry as well.

 Both runs end on it: `${HOME}/temp/agent/pi-runs/mpm-shadow-cli-two-more-source-files-come-under-the-linters-line-bound-each-split-by-what-its-parts-do-1`
 and
 `${HOME}/temp/agent/pi-runs/git-policy-cli-a-rented-machines-preparation-builds-openssh-and-the-machine-still-answers-ssh-after-it-1`.
 */
export const SPENT_QUOTA = '402 "Insufficient quota and token balance: consider upgrading your subscription on https://synthetic.new/billing"';

/**
 The body's `error` field the recorded answer was composed from: the sentence inside the quotes.

 The runs record the composed text and not the body, so this round measured which body composes it:
 driving the installed `@earendil-works/pi-ai` 1.7.0 Completions adapter over a stubbed transport, an
 object whose `error` is this string, at status 402, composes the recorded 113 characters byte for
 byte, while an object-form `error`, a bare JSON string and the unquoted sentence each compose
 something else (`doc/captures.md`, "Synthetic's spent-balance answer, quoted form").
 */
export const SPENT_QUOTA_BODY_ERROR = 'Insufficient quota and token balance: consider upgrading your subscription on https://synthetic.new/billing';

/**
 A refusal that merely mentions the spent status, so only the status a refusal opens with decides.

 Made up: no provider is known to answer this text. Boundary: the status is read from the answer's
 leading token or from the response the adapter exposed, so a 400 whose body names 402 ends the
 request at that member (`doc/captures.md`, "Made-up texts").
 */
export const STATUS_MENTIONED_NOT_STATED = '400 The request named 402 in a field';

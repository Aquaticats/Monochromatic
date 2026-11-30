/**
 The failure a pool raises when no member can hold the request, worded so Pi recovers from it.
 @module
 */

//region The failure Pi answers with a compact-and-retry

/**
 No pool member could hold the request, or every member that was asked refused it for its size.

 Pi answers a failure by compacting the transcript and asking the turn again only when its own
 overflow detector reads the message text (`@earendil-works/pi-coding-agent` dist/core/agent-session.js,
 `explicitOverflow`, which calls `isContextOverflow`). So this failure's message states the overflow in
 a wording that detector reads, and a control asserts it through Pi's installed function rather than a
 copy of its pattern list (`src/size-refusal.unit.test.ts`): a Pi release that drops the wording turns
 that control red.

 The class is separate from {@link PoolDispatchError} so a reader can tell a request the pool could not
 size-serve from one it could not route at all.
 */
export class RequestTooLargeError extends Error {
  /**
   Distinguishes a request no member could hold from any other dispatch failure.
   */
  override readonly name = 'RequestTooLargeError';
}

/**
 What one request learned about sizes before it failed.

 One field per kind of evidence, because the message must say which of them the pool actually has: a
 member's refusal is a different fact from an unasked member's published window, and neither may be
 claimed when only the other holds.
 */
export type TooLargeFacts = Readonly<{
  /**
   Estimated input tokens the request carried, the size every member was measured against.
   */
  requestTokens: number;
  /**
   Pool whose members were asked, so the message names the selection the caller made.
   */
  poolId: string;
  /**
   Named reasons each member was not admitted, or the reasons it was passed over.
   */
  admissionStops: readonly string[];
  /**
   Member that refused the request for its size, with the window it publishes.
   */
  sizeRefusal?: {
    readonly label: string;
    readonly window: number
  };
}>;

/**
 The sentence telling the reader what Pi does next, which is the recovery this failure exists to reach.
 */
const RECOVERY_SENTENCE = 'Pi compacts the transcript and asks this turn again.';

/**
 The phrase both message shapes carry, which is the one Pi's installed overflow detector reads.

 A test removes exactly this phrase to show the control moves with it, so the wording lives in one
 place rather than being restated in the test.
 */
export const OVERFLOW_WORDING = 'exceeds the context window';

/**
 Word the failure so Pi's own overflow detector reads it, saying which evidence the pool holds.

 Two shapes, because the evidence differs: no member's window held the request at all, or a member
 refused it for its size. The second names the window that member publishes and says the request
 exceeds the window it holds it in, because the recorded refusals came below the published window and
 claiming otherwise would misstate what was measured.

 @param requestTokens - input tokens this request was estimated to carry

 @param poolId - selected pool, so the message names the selection the caller made

 @param admissionStops - named reasons each member was not admitted, or was passed over

 @param sizeRefusal - member that refused the request for its size, with the window it publishes, or
 absent when none did

 @returns message text Pi's overflow detector reads as a context overflow

 @example
 ```ts
 requestTooLargeMessage({ requestTokens: 519_384, poolId: 'writer-pool', admissionStops: [stop] });
 ```
 */
export function requestTooLargeMessage({
  requestTokens,
  poolId,
  admissionStops,
  sizeRefusal,
}: TooLargeFacts,): string {
  /**
   Every member's state, as one parenthetical a reader can follow member by member.
   */
  const states = admissionStops.length === 0
    ? ''
    : ` (${admissionStops.join('; ',)})`;
  if (sizeRefusal === undefined) {
    return `No ${poolId} member's window holds this request: it is estimated at ${String(requestTokens,)} tokens, which ${OVERFLOW_WORDING} of every member${states}. ${RECOVERY_SENTENCE}`;
  }
  return `A ${poolId} member refused this request for its size: it is estimated at ${String(requestTokens,)} tokens and ${sizeRefusal.label} refused a request of that size instead of answering it, so the request ${OVERFLOW_WORDING} that member holds it in, below the ${String(sizeRefusal.window,)} tokens it publishes${states}. ${RECOVERY_SENTENCE}`;
}

//endregion The failure Pi answers with a compact-and-retry

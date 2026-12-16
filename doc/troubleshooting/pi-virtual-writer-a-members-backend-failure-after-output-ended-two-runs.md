# Pi's virtual writer ended two runs on a member's `"Error from inference backend: engine-core error: engine core reported fatal failure"` after part of an answer, because that frame names no status, so Pi's own retry read nothing it may repeat and the pool handed the frame up

Unapproved and non-final.
Written 2026-12-04 by the round that mended it,
from the two run folders,
each one's `summary.json`,
`feed.jsonl` and the session file its summary names,
the installed `@earendil-works/pi-ai` 1.7.0 and `@earendil-works/pi-coding-agent` 1.7.0,
and a search of every run folder under `${HOME}/temp/agent/pi-runs`,
read only by scripts that print a run's name,
a member,
a stop reason,
an error's length and shape,
token counts and times,
never a message's text.
The owner has not declared it complete.

## Symptom

Two writer rounds ended `model-error` on 2026-12-03,
each on this model error,
which is the `modelError` field of its `summary.json`,
85 characters long,
with no status in front of it:

```json
{"endReason":"model-error","modelError":"\"Error from inference backend: engine-core error: engine core reported fatal failure\"","modelErrorAttempts":1}
```

The two runs,
and what their one failed record holds:

- `ssg-aquati-cat-design-corrections-folded-into-its-text-2026-12-03`:
  39 turns,
  38 output tokens,
  88 characters of thinking and one tool call on the failed record,
  and no other failed record.
  This is the run issue 6906 records.
- `ssg-aquati-cat-updated-date-counts-content-with-a-skip-list-2026-12-03`:
  128 turns,
  328 output tokens and 1,358 characters of thinking on the failed record,
  and no other failed record.
  The search below found this one,
  which had not been reported.

Both failed records name `synthetic/hf:deepseek-ai/DeepSeek-V4.1-Flash-1017` over `api: openai-completions`,
`retries` is 0 and `rateLimitErrors` is 0 in both summaries,
and no other error text appears in either session.

Searching every reachable summary for what ended a run:
223 `summary.json` files were read,
46 of them record a `modelError`,
7 of those texts match a reading the pool had,
and the 39 left over are 38 distinct texts.
37 of those 39 runs ended on the pool's own composed failure,
`There is no eligible writer-pool member: ...`,
which is the pool saying no member could be asked at all,
not a member's frame.
The two runs left are these,
so no other member's frame in the record matched no reading of the pool's.

## What the answer is on the wire

The text is the `openai` SDK's printing of a mid-stream frame whose payload was a bare JSON string,
the same shape the completion failure has
(`doc/troubleshooting/pi-virtual-writer-a-members-completion-failure-ended-five-rounds.md`):

```text
"Error from inference backend: engine-core error: engine core reported fatal failure"
```

`APIError.makeMessage` prints `${status} ${JSON.stringify(error)}`,
so a string body keeps its two quotation marks,
and a frame that carried no status prints none
(`openai` 7.59.0 `core/error.mjs`,
`makeMessage`;
the frame is thrown by `core/streaming.mjs`,
in the `data.error` branch).
Pi's `normalizeProviderError` finds no object to unwrap and keeps that message,
and `formatProviderError` adds no prefix
(`@earendil-works/pi-ai` dist/utils/error-body.js).

Measured,
not inferred:
`package/pi-plugin/rate-limit-fallback/src/backend-failure-fixture.ts` drives the installed Completions adapter over an in-memory body whose `error` is that sentence,
and the terminal `errorMessage` is the recorded 85 characters byte for byte,
with no status;
a body whose `error` is an object reports the same sentence without the marks.
`Error from inference backend:` is the provider's own prefix:
the 500 of 2026-11-30 carries it behind a status
(`package/pi-plugin/rate-limit-fallback/doc/captures.md`,
under the capture of a member's server error),
and that frame was read by its status.

## Root cause

Three facts in a row,
at `6be71ee0eb`,
the commit this round started from.

### The pool had no reading for this frame, so the request ended at that member

`package/pi-plugin/rate-limit-fallback/src/member-failure-decision.ts:392` read a completion failure after a policy stop,
a 429,
a transient status,
a transport code and a refusal for size,
and everything else fell to `package/pi-plugin/rate-limit-fallback/src/member-failure-decision.ts:436`:

```ts
  // A terminal failure Pi may not re-ask elsewhere: the request ends at this member.
  return event;
```

This frame is none of the readings in section `The pool had no reading for this frame, so the request ended at that member`:
`leadingStatus` finds no status at its start,
it names no transport code,
it is no size refusal and no policy stop,
and the completion reading held one wording alone
(`COMPLETION_FAILURE_WORDINGS`,
`package/pi-plugin/rate-limit-fallback/src/rate-limit-evidence.ts:228`),
which these words do not contain.
So the member's own event went up to Pi unchanged,
and the member was not held.

### Pi's own retry read nothing it may repeat, so the turn ended there

Pi repeats a failed assistant message only when a phrase of its own list is in the text
(`@earendil-works/pi-ai` dist/utils/retry.js,
`isRetryableAssistantError`).
Measured on the installed release:
it answers false for the recorded frame and true for the wording the pool now builds from it.
So `retries` is 0 in both summaries and the driver ended each run on its first error.

### The driver read it as permanent too, which this round decided to leave alone

`kindOfModelError` in `package/pi-shared/subagent-driver/src/retries-of-a-model-error.ts` answers `permanent` for the recorded frame,
at 85 characters,
and `transient` for the pool's wording built from it,
at 446 characters,
which a script of this round measured by calling that function and `completionFailureAfterOutput` from the plugin's sources.
That is the wanted pair after the mend:
the pool's own wording is the shape a writer run's driver sees,
and the driver waits it out if Pi's retry budget is spent.
Teaching the driver the raw frame as well would make it the second owner of a provider's sentence,
in a package that reads only Pi's own classifier and generic transport,
quota and rate-limit phrases,
and it would retry a run that never went through the pool,
where nothing holds the member and a fresh attempt reaches the same answer.
The issue left this decision to the round;
this record states it and changes no file of the driver.

## The mend

Commits `faa546bd9d` (the red control),
`284cde9bb2` (the reading and the decision),
`b25dbc8c8e` (the command-line arm) and `4fc8aca61b` (a line-cap split).

### One reading names the member's own backend

`package/pi-plugin/rate-limit-fallback/src/rate-limit-evidence.ts:276` gains `BACKEND_FAILURE_WORDINGS = ['error from inference backend:',]`,
and `package/pi-plugin/rate-limit-fallback/src/rate-limit-evidence.ts:301` gains `isBackendFailure`,
which reads it after every reading in section `One reading names the member's own backend` and only when no refusal status was exposed and no status opens the text.
The prefix is the provider's declaration that its serving failed rather than the request,
and a status a provider answers about the request itself outranks it:
a 400,
a 401,
a 403,
a 404,
a 413 or a 422 is read where it was,
a refused login is a 401,
and the recorded 500 is read by its status.

### Both readings share one arm, so the two arms cannot drift apart

`package/pi-plugin/rate-limit-fallback/src/member-failure-decision.ts:199` holds `couldNotComplete`,
the two arms the completion failure already had:
before any output the request moves on with the same transcript and the member is held for a minute,
and after output the request ends at that member in the wording Pi's retry repeats,
with the member's own sentence kept,
and the hold makes the repeated request start at the next member.
`package/pi-plugin/rate-limit-fallback/src/member-failure-decision.ts:524` calls it for the completion sentence,
and `:536` for this frame.

### The README states the whole rule, one class at a time

`package/pi-plugin/rate-limit-fallback/README.md` gains the section "Which failures are the member's own and which are the request's",
which names every class and the capture it was read from,
the paragraph in "Order and refusal policy" that reads this frame,
and the reason the sentences about a status and a transport failure arriving after output still hold.

## The control

`package/pi-plugin/rate-limit-fallback/src/member-backend-failure.unit.test.ts` was written before the mend,
built on a stand-in member that answers through the installed adapter over an in-memory body,
and run against the built plugin at `6be71ee0eb`.
Its run before the mend held these two lines:

```text
[info] [2026-12-04T02:41:49.890Z] [a member whose own inference backend failed] [PASS] hands Pi the recorded frame unchanged, which nothing retries
[error] [2026-12-04T02:41:49.889Z] [a member whose own inference backend failed] [ends at the member in a wording Pi retries, and the retried request is answered by the next member] [FAIL] (3.9ms) AssertionError: expected false to equal true  @member-backend-failure.unit.test.ts:100 expect(isRetryableAssistantError(result,),).toBe(true,);
```

so the pool's answer to Pi was the recorded text,
and the case that asks for the wording and the retry failed.
After the mend the same file passes:

```text
[info] [2026-12-04T02:46:14.008Z] [a member whose own inference backend failed] [PASS] isBackendFailure, moves on before any output, as a server error does, moves the reviewer pool on before any output, warns about the move in words of its own, naming the member and the hold, ends at the member in a wording Pi retries, and the retried request is answered by the next member, ends the reviewer pool the same way after thinking, still ends at the member after output for a 400 a provider documents as the request's own fault, still ends at the member after a refused login, still ends at the member after the recorded refusal for the size of the request, still ends at the member before any output for a 400 and for a refused login, names each member and what it answered when every member fails this way, holds the member whose backend failed so the next request starts after it (507ms)
```

### Pi's own retry path was reached, not imitated

The pool's wording only matters because Pi re-asks the request itself,
so the command-line check gained an arm for it:
a head stand-in writes part of an answer and then reports this frame,
Pi's `auto_retry_start` fires,
the retried request reaches the member after the failing one,
and nothing is compacted.
`mise run //package/pi-plugin/rate-limit-fallback:verify:extension` passes it:

```text
PASS hybrid session: retries a member’s backend failure after output and the next member answers
```

The arm asserts what a log line cannot:
the failed attempt is recorded with the member's own sentence kept inside the pool's wording,
the turn ends in a `stop` from the member after the failing one,
and no compaction record is written.

## The request's own fault still ends the request

A failure the request itself earned must not be re-asked,
and the new reading is narrower than those.
`package/pi-plugin/rate-limit-fallback/src/member-backend-failure.unit.test.ts` holds a 400 a provider documents as the request's own fault and a refused login (401) before and after output,
and the recorded `400 "Context limit exceeded"` after output,
each of which asks the one member and hands its wording up unchanged,
with `isRetryableAssistantError` false so Pi repeats none of it.
The before-output handoff the size refusal already had is untouched by the new reading,
and `package/pi-plugin/rate-limit-fallback/src/size-refusal.unit.test.ts` still passes it.

## What this record leaves undecided

- The provider's own meaning of "engine core reported fatal failure" is undocumented,
  and the frame carried no status,
  so this record treats it as "this member could not serve this request now",
  which is what a repeat at another member can clear.
- Synthetic documents no table of backend failures
  ([its API overview](https://dev.synthetic.new/docs/api/overview),
  read 2026-11-30),
  so a change in its wording would silently stop the reading,
  which rests on the provider's own prefix alone.
- The pool's hold on that member is a minute,
  the hold a server error gets;
  no measurement of this provider's recovery time exists.
- The two run folders were read through a kept copy of their `summary.json` and `feed.jsonl`,
  so what the wire carried beyond the terminal text is not known:
  the frame's shape is what the installed adapter composes from a body this round measured,
  not a recorded frame.

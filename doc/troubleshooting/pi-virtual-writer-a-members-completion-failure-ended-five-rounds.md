# Pi's virtual writer ends five runs on a member's `"Completion request failed. Please try again."`, because that answer names no status, so Pi's own retry reads nothing it may repeat and the pool ended the request at that member

> Moved 2026-12-20 by the advisor package move into `package/advisor`
> (`doc/planning/claude-code-mcp-advisor.md`);
> paths in this record are updated to their current location,
> and historical package names below keep their original text:
> `@monochromatic-dev/agent-harness-shared-advisor` is now `@monochromatic-dev/advisor-core`;
> `@monochromatic-dev/pi-plugin-advisor` is now `@monochromatic-dev/advisor-pi-plugin`;
> `@monochromatic-dev/dsh-plugin-advisor` is now `@monochromatic-dev/advisor-dsh-plugin`.

Unapproved and non-final.
Written 2026-12-01T05:20:00-05:00 by the round that mended it,
from the five run folders,
each one's `summary.json`,
`feed.jsonl` and `stderr.log`,
each run's Pi session file,
and the installed `@earendil-works/pi-ai` 1.7.0
and `@earendil-works/pi-coding-agent` 1.7.0,
read only by scripts that print a member,
a stop reason,
an error's text,
token counts and times,
never a message's text.
The owner has not declared it complete.

## Symptom

Five writer rounds of this repository ended `model-error` on 2026-12-01 at 12:11:22,
13:34:10,
19:02:50,
19:05:48 and 20:00:47 (-05:00),
each with this model error
(`summary.json`,
`modelError`):

```json
{"endReason":"model-error","modelError":"\"Completion request failed. Please try again.\"","modelErrorAttempts":1}
```

A script of this round read every run folder under `${HOME}/temp/agent/pi-runs`
and counted the ones whose `modelError` holds those words:
five of 3,529,
and `modelErrorAttempts` was one in all five,
so Pi made one attempt at that turn and repeated nothing
(`keep/runs-that-ended-on-the-completion-failure.jsonl` in the round's scratch folder;
scratch,
which expires a day after its last change).

Each of the five runs had written something before the answer arrived:

- `agent-harness-shared-advisor-keeps-no-typed-framing-margin-and-a-refusal-for-size-shortens-the-evidence-and-asks-again-1`:
  316 turns,
  13 characters of thinking.
- `search-shadow-link-keeps-the-bytes-of-its-directory-argument-1`:
  67 turns,
  113 characters of thinking.
- `mpm-shadow-cli-the-readme-says-what-0-2-7-alpha-30-does-with-a-shadow-a-shadow-started-and-with-prune-toolchain-1`:
  240 turns,
  a tool call whose arguments reached 121 characters.
- `git-policy-cli-the-packages-typescript-unit-tests-and-oxlint-are-clean-on-main-again-1`:
  270 turns,
  a tool call with its arguments still empty.
- `pi-shared-subagent-driver-the-rebuild-unit-task-finds-the-main-checkout-whatever-folder-it-is-started-in-1`:
  139 turns,
  649 characters of thinking.

Every failed record names `synthetic/hf:deepseek-ai/DeepSeek-V4.1-Flash-1017`
as its member on `api: openai-completions`,
and no other error text appears in those sessions.
The same sessions hold answers from `opencode-go/deepseek-v4.1-flash`
(76,
75,
77,
47 and 14 records),
so an able member stood after the failing one in the pool's order every time,
and from `neuralwatt/deepseek-v4.1-flash-flex` in three of the five
(27,
5 and 5 records).

## Where the evidence is

The run folders are under `${HOME}/temp/agent/pi-runs`,
which expires a day after its last change;
`package/pi-plugin/rate-limit-fallback/doc/captures.md`,
"A member's completion failure,
quoted form",
keeps the run folder names,
their times,
their turn counts and the 46-character text,
so this record stands when those folders are gone.
Every count in section `Where the evidence is` comes from a command this record names.

## What the answer is on the wire

The text is not a provider's own sentence and not Pi's.
It is the `openai` SDK's printing of a failed response whose body's `error` was a bare JSON string:

```text
"Completion request failed. Please try again."
```

`APIError.makeMessage` prints `${status} ${JSON.stringify(error)}` when the body's `error` is a string,
so the body keeps its quotation marks,
and it prints `${status} status code (no body)` or the body alone when there is no status
(`openai` 7.59.0 `core/error.mjs:16`,
`makeMessage`).
A mid-stream frame whose `data.error` is a string is thrown as `APIError` with no status
(`openai` 7.59.0 `core/streaming.mjs:123`),
where an `error` object's `message` would print bare.
Pi's `normalizeProviderError` finds no plain object to unwrap and keeps that message,
and `formatProviderError` adds no prefix because the response carried no status
(`@earendil-works/pi-ai` dist/utils/error-body.js).

Measured,
not inferred:
driving the installed Completions adapter over an in-memory body,
both an `event: error` SSE frame and a plain `data:` frame carrying that string as the payload
report `"Completion request failed. Please try again."` byte for byte,
with `events: [start, error]`,
`content: []`,
and `isRetryableAssistantError: false`;
a body whose `error` was `{"message": "..."}` reported the same sentence with no quotation marks.
The same body with thinking and a tool call before the failure reported
`events: [start, thinking_start, thinking_delta, toolcall_start, toolcall_delta, toolcall_delta, error]`,
so a member that reached these runs' shape had given Pi output before it failed.

## Root cause

Three facts in a row.

### The pool read no rule for this answer, so the request ended at that member

At `dded6f09e2`,
the commit this round started from,
`src/member-attempt.ts` decided one member's terminal failure by reading,
in order,
a policy stop,
a 429,
a transient status (500,
502,
503,
504 and Cloudflare's 520 to 526),
one of six transport codes,
a refusal for the size of the request,
and then nothing:

```ts
      // A terminal failure Pi may not re-ask elsewhere: the request ends at this member.
      lease.release();
      yield event;
      return true;
```

This answer is none of those:
it opens with no status (`leadingStatus` reads the text and finds none),
carries no transport code,
is no size refusal,
and is no policy stop.
So the member's own event went up to Pi unchanged.

### Pi's own retry read nothing it may repeat, so the turn ended there

Pi repeats a failed assistant message only when its classifier finds a phrase it knows
(`@earendil-works/pi-ai` dist/utils/retry.js,
`isRetryableAssistantError` reading `RETRYABLE_PROVIDER_ERROR_PATTERN`),
and it decides that before anything else
(`@earendil-works/pi-coding-agent` dist/core/agent-session.js:1613,
`_handlePostAgentRun`).
What the member answered is `Completion request failed. Please try again.`
and no phrase of Pi's list is in it:
its nearest retry hints are `try your request again` and `please retry your request`
(`dist/utils/retry.js:144` and `:145`),
and neither is a substring of this sentence.
Measured on the installed release:
`isRetryableAssistantError` answers false for the recorded record.
So `_retryAttempt` stayed zero,
`retries` is 0 in all five summaries,
and the driver ended the run with `endReason: model-error`.

### Nothing held the member, so a repeated turn would have asked it again anyway

The pool sets its own hold only for a request that never reached a member
and for a member's server error before output
(`FAILED_REQUEST_HOLD_MS` in `src/rate-limit-evidence.ts`,
`noteFailedRequest`).
This answer set no hold,
so had Pi repeated the turn the pool would have started at its head and asked the same member first.

## The mend

One reading is added for this answer,
and one policy decides every member's terminal failure in one place.

### The answer is read as a member that could not complete the request

`src/rate-limit-evidence.ts` gains `isCompletionFailure`,
which reads `completion request failed. please try again.` from the folded text,
after every reading in section `The answer is read as a member that could not complete the request` it,
so a 429,
a server error,
a transport failure or a refusal for size still decides first.
`doc/captures.md` keeps the capture,
and `src/member-completion-failure.unit.test.ts` drives the shipped reading,
including a request fault it must not read and a successful message it must not read.

### Every member's terminal failure is decided in one place

`src/member-failure-decision.ts` holds the order the README states,
in the one function `failureDecision`,
so the reading for a member's answer is written once for both pools
(`src/member-attempt.ts` calls it for every terminal event).
It took that order out of `src/member-attempt.ts`,
which is how that file stayed under the lint's 300 lines while gaining a branch.

### Before any output the request moves on, as after a server error

The same transcript goes to the next member,
the member is held for a minute,
the move is logged in words of its own,
and the answer is recorded so that a request nobody completed can name it.

### After output the pool leaves the turn to Pi's own retry, which is the only recovery that discards the attempt

Handing the request to another member after output is not available:
Pi pushes an assistant message on a stream `start` and replaces it on each content event after that
(`@earendil-works/pi-agent-core` dist/agent-loop.js:288 to 291,
`streamAssistantResponse`),
so a second member's `start` would leave the part-written message in the transcript,
and the request Pi asked next would carry that message beside the second member's answer.
What Pi does offer is its own retry,
which appends a context edit that leaves the failed attempt out of the model projection
(`@earendil-works/pi-coding-agent` dist/core/agent-session.js:3199 and `:3219`,
`_prepareRetry` calling `_omitRecoveryAttempt`),
sleeps its backoff and asks the request again.
So the pool words that terminal event for that retry,
`its stream was interrupted`,
which is a phrase Pi's list carries (`dist/utils/retry.js:70`),
and holds the member so the repeated request starts at the member after it.
The answer's own sentence is kept in the failure,
and the partial content the member wrote stays on the record,
which Pi's omission then takes out of the next request.

### A request every member answered this way is told in one failure

`src/completion-failure-message.ts` words it,
naming each asked member and what it answered,
because the member's own sentence gives nobody anything to act on;
it carries no retry phrase,
since every member able to hold the request has just said it could not complete it.

### What the mend gives up

- The part of an answer the reader already saw,
  after output:
  it is replaced by another member's answer on the repeated request,
  and the record of it stays in the session.
- Pi's retry budget:
  three attempts and a two-second first delay by Pi's defaults
  (`@earendil-works/pi-coding-agent` dist/core/settings-defaults.js,
  `retry.maxRetries: 3` and `retry.baseDelayMs: 2000`).
  A turn that spends them ends on the pool's wording naming the member and what it answered.
- The partial answer when retry is turned off:
  a run whose `settings.retry.enabled` is false ends at that member,
  because no other recovery can leave the part-written attempt behind.

## The reviewer pool had the same hole, and the one decision mends both

`reviewer` is a native virtual model whose router dispatches through `reviewer-pool`
(`src/virtual-models.ts`),
and both pools name the same members (`BOTH_POOLS_MEMBERS` in `src/model-pools.ts`)
and go through `dispatchRequest` and `attemptOf`,
so a reviewer member's answer ended a reviewer run the same way.
`src/member-completion-failure.unit.test.ts` pins the reviewer pool for both arms:
the move on before output and the end at the member after thinking.
No second code path needed a mend.

## The control

`src/member-completion-failure.unit.test.ts` was written before the mend,
built on a stand-in member that answers through the installed adapter over an in-memory body,
and run against the built plugin at `dded6f09e2`.
Its log opens with these lines,
quoted byte for byte,
one per failing case
(the file's cases were renamed and regrouped while the mend was written,
so the line numbers in them are the red run's own):

```text
[error] [2026-12-01T09:53:10.416Z] [a member that could not complete the request] [moves on after a tool call alone, as two rounds recorded] [FAIL] (17ms) AssertionError: expected [ Array(1) ] to deeply equal [ …(2) ]  @member-completion-failure.unit.test.ts:94 expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,), labelOf(SECOND,),],);
[error] [2026-12-01T09:53:10.419Z] [a member that could not complete the request] [moves on after thinking alone, as the third round recorded] [FAIL] (2.0ms) AssertionError: expected [ Array(1) ] to deeply equal [ …(2) ]  @member-completion-failure.unit.test.ts:94 expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(HEAD,), labelOf(SECOND,),],);
[error] [2026-12-01T09:53:10.435Z] [a member that could not complete the request] [warns about the move in words of its own, naming the member and what it answered] [FAIL] (3.9ms) AssertionError: expected [] to have a length of 1 but got +0  @member-completion-failure.unit.test.ts:180 expect(moves,).toHaveLength(1,);
```

and nine of its cases failed in all,
with the first member asked once and the request ending at its answer;
`Finished in 5.35s` and the task ending 1 are the run's own last lines.
After the mend the same file's cases pass,
and the whole package's unit run lists every suite's `PASS`.

## A second answer of the same kind ended two runs at 2026-12-04T05:37:13-05:00

Two runs on the virtual writer ended within a second of each other,
at 05:37:13 and 05:37:14 on 2026-12-04,
each with the end reason `model-error`.
The error text of both,
whole,
is `The model did not begin responding in time. Please retry.`;
one run had made 17 turns and the other 57.
Neither summary records a rate-limit error or a retry.
Of the run summaries kept on this machine that morning,
these two alone hold the sentence.

Not established:
which member answered,
what the answer is on the wire,
whether it arrived before or after output,
and whether the rule of this record's mend,
which landed as `295a4a94c3`,
saw the answer at all.
Who writes the sentence is not established either.
It is in no file of Pi's own installed packages:
a search of the package store's folder of `@earendil-works` packages,
every version,
found none,
and the same search found a sentence Pi is known to hold.
The libraries Pi loads were not searched then.
They were searched on 2026-12-04,
and the sentence is in none of them either.
The sentence was first seen a few hours after Pi moved from 1.7.0 to 1.8.0 on this machine,
which the queued round's first step takes up.

What the session did.
It started both runs again with a note.
It queued a round on the branch
`fix/pi-plugin-rate-limit-fallback-a-members-answer-that-the-model-did-not-begin-responding-in-time-does-not-end-a-run`,
whose first step is to reproduce the end with the package's fixture seam,
and then to read the answer's shape from the two runs;
its controls are a member that answers so once,
a member that answers so every time,
and a longer error that only contains the words.
The session's loop that starts provider-ended runs again knew four error texts and not this one.
It is a scratch tool until issue 6893 moves it into the driver package,
and the sentence was added to it at 2026-12-04T06:03:58-05:00,
once both runs were going again,
so that neither was started twice.

### What the round of 2026-12-04 settled, unapproved and non-final

The libraries Pi loads were searched,
and the sentence is in none of them either.
A search of the whole pnpm store,
48 GB,
for `did not begin responding` found no file,
while the same search found 7,874 files holding Pi's own `stream was interrupted`
and 4 holding `Server did not respond in time`,
so the empty answer is a search that reaches.
The store folder the driver's `@earendil-works/pi-coding-agent` link resolves into,
its seven sibling packages of 1.8.0,
their own `node_modules`
and every other installed version were read.
So the sentence is a member's answer and no setting here decides the time it names;
the pool sets no deadline before a member's first token.

Both runs' failing record holds no text,
no thinking and no tool call,
so the answer arrived before any output,
as a terminal assistant message whose `errorMessage` is the 57 characters alone:
no status in front of them and no quotation marks around them,
which is the shape the `openai` SDK prints for a body whose `error` is an object with a `message`.

The plugin reads it now,
in `src/transient-provider-sentences.ts`'s `NO_RESPONSE_IN_TIME_SENTENCE`,
as the whole answer and not as a text that merely quotes it,
and the capture and both runs' counts are in that package's `doc/captures.md`.
The round's own report says what it ran and what it left open.

## What this record leaves undecided

- No run on this machine was watched through Pi's own retry taking that repeated request to another member,
  because the mend is new.
  What is measured is the classifier's answer on the wording
  (`isRetryableAssistantError` true for the pool's text and false for the member's),
  and Pi's code path that omits the attempt and re-asks.
- The provider's own meaning of the sentence is undocumented,
  and the adapter reports no status for it,
  so this record treats it as "this member could not serve this request",
  which is what a repeat at another member can clear.

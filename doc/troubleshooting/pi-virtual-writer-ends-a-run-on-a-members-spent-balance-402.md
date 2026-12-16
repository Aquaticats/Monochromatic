# Pi's virtual writer ends a run on a member's `402 "Insufficient quota and token balance: …"`

Unapproved and non-final.
Written 2026-12-01T12:20:00-05:00 by the round that fixed it,
from the two run folders,
each one's `summary.json` and `feed.jsonl`,
each run's Pi session file,
and each run's own plugin log.
Those records were read only by scripts that print a member,
a stop reason,
an error's text,
token counts and lengths,
never a message's text.
The owner has not declared it complete.

## Symptom

Two Pi rounds of 2026-12-01 ended `model-error` with the same text,
the member having produced nothing at all.
These five lines are contiguous in the first run's `summary.json`,
and `"endReason": "model-error",` stands at its top in both:

```json
  "retries": 0,
  "rateLimitErrors": 0,
  "piStartAttempts": 1,
  "modelError": "402 \"Insufficient quota and token balance: consider upgrading your subscription on https://synthetic.new/billing\"",
  "modelErrorAttempts": 1
```

The two run folders under `${HOME}/temp/agent/pi-runs`:

- `mpm-shadow-cli-two-more-source-files-come-under-the-linters-line-bound-each-split-by-what-its-parts-do-1`,
  238 turns,
  its `summary.json` last written 2026-12-01T05:14:58-05:00.
- `git-policy-cli-a-rented-machines-preparation-builds-openssh-and-the-machine-still-answers-ssh-after-it-1`,
  358 turns,
  its `summary.json` last written 2026-12-01T05:45:11-05:00.
  That round had rented a machine,
  which stood with nothing running once the run ended.

Of the 351 run folders under `${HOME}/temp/agent/pi-runs` on 2026-12-01,
these two are the only ones whose `summary.json` holds this `modelError`,
by `grep -l '"modelError": "402 ' */summary.json`.

## Where the evidence is

Both runs are under `${HOME}/temp/agent/pi-runs`,
which expires a day after its last change,
and what a reader of this record needs from them is copied here.

- Each run's `summary.json` holds the `modelError` and the counts in section `Where the evidence is`.
- Each run's `feed.jsonl` ends with one `assistant` entry whose `stop` is `error`,
  whose text and thinking lengths and whose tool-call count are all 0,
  the error text in section `Where the evidence is`,
  and then `settled` and `exit`.
- Each run's Pi session file,
  named by `sessionStats.sessionFile` in its `summary.json`,
  holds one failed assistant record with `content` of length 0,
  `usage` in and out of 0,
  `stopReason` `error`,
  `provider` `synthetic`,
  `model` `hf:deepseek-ai/DeepSeek-V4.1-Flash-1017`,
  and that `errorMessage`.
  The same two sessions hold 163 and 252 answers from that member with `stopReason` `toolUse`,
  so it had served the runs until that moment.
- Each run's own plugin log is the `[rate-limit-fallback]` set of lines in the run's worktree,
  under `node_modules/.monochromatic/2026-12-01/`.
  The first run's worktree is gone.
  The second run's session log is still there and holds 351 dispatches to that member,
  357 lines saying the head member is inside a provider-reported retry window,
  and no line naming `HTTP 402` and no line about a hold,
  each by `grep -c` over that one file.
  The pool wrote nothing for the answer,
  where a 429 or a server error logs its move.

## Root cause

### What the router did with the answer

The one place that reads a terminal failure is `failureDecision`,
in `package/pi-plugin/rate-limit-fallback/src/member-failure-decision.ts`.
It asks,
in order:
a policy stop,
a transient refusal,
a 429,
an undelivered request,
a refusal for the request's size,
and a completion failure.
A spent balance was none of them:

- `isPolicyStop` reads OpenAI's own opening,
  the policy labels and the possible-risk phrase,
  and the answer carries none of them.
- `refusalOf` reads the status from the response the adapter exposed,
  or else from the status the answer opens with,
  through `leadingStatus` in `src/provider-wire-text.ts`.
  A 402 is not a 429 (`isRateLimit`),
  and `isTransientStatus` holds 500,
  502,
  503,
  504 and Cloudflare's 520 to 526,
  which 402 is not.
- `unreachableCode` returns no code for any status at or above 400,
  so a member that answered is never one that could not be reached.
- `isSizeRefusal` reads Pi's own overflow list and the recorded size wording,
  and neither is in this text.
- `isCompletionFailure` reads the recorded completion sentence,
  which this is not.

So the answer reached the last rule,
the one for a terminal failure Pi may not re-ask elsewhere,
at `src/member-failure-decision.ts:436`,
and that event went up unchanged.

### Why the run ended rather than Pi retrying

Pi's own retry classifier refuses to repeat it.
`isRetryableAssistantError` returns false as soon as its non-retryable pattern matches,
at `@earendil-works/pi-ai` 1.7.0 `dist/utils/retry.js:254-259`:

```js
export function isRetryableAssistantError(message) {
    if (message.stopReason !== "error" || !message.errorMessage)
        return false;
    const errorMessage = message.errorMessage;
    if (NON_RETRYABLE_PROVIDER_LIMIT_ERROR_PATTERN.test(errorMessage))
        return false;
    return RETRYABLE_PROVIDER_ERROR_PATTERN.test(errorMessage);
}
```

That pattern lists `insufficient_quota` and `billing` among the account's own limits,
in the same file at `dist/utils/retry.js:4-30`:

```js
    "insufficient_quota",
    "out of budget",
    "quota exceeded",
    "billing",
```

The recorded text carries `billing`,
so `retries` is 0 in both summaries,
and one attempt was the whole of what Pi made.

### What the answer is

`402` is HTTP's own "Payment Required".
The quoted shape is the `openai` SDK's `APIError.makeMessage`,
printing a body whose `error` field is a JSON string
(`openai` 7.59.0,
`core/error.mjs`,
`makeMessage`).
`APIError.generate` has no branch for 402,
so the plain `APIError` was thrown.
This round measured which body composes the recorded text,
by driving the installed `@earendil-works/pi-ai` 1.7.0 Completions adapter over a stubbed transport:
`{"error":"<the sentence>"}` at status 402 composes the recorded 113 characters byte for byte,
an object-form `error` composes `402: {"message":…}`,
a bare JSON string composes `402 status code (no body)`,
and one added character composes 114.
The full record is in `package/pi-plugin/rate-limit-fallback/doc/captures.md`,
under "Synthetic's spent-balance answer,
quoted form".

The answer is the member's own state and not a failure of the request:
nothing was shown,
and the other three members of the pool could still serve the same transcript.
That is the case the pool's 429 rule was written for,
and the pool had no rule for it.

## Verification

### Version under test

- `@earendil-works/pi-ai` and `@earendil-works/pi-coding-agent` 1.7.0,
  as installed in this worktree's `node_modules`,
  which is what composed and classified the answer in section `Version under test`.
- `@monochromatic-dev/pi-plugin-rate-limit-fallback`,
  built from this branch,
  which was made from `main` at `aa7611f8c7`.
- The two runs' own Pi release is not recorded in their folders.

### The suite that reproduces it, red before the mend

The suite is `src/member-spent-quota.unit.test.ts`,
and it drives the built extension through stand-in members.
Red first,
with the mend not yet in:

```sh
# in this round's worktree
mise run //package/pi-plugin/rate-limit-fallback:test:unit -- src/member-spent-quota.unit.test.ts
```

```text
[error] [2026-12-01T11:38:44.317Z] [a member whose quota is spent] [moves on from the recorded answer before any output, as a rate limit does] [FAIL] (4.5ms) AssertionError: expected [ Array(1) ] to deeply equal [ …(2) ]
[error] [2026-12-01T11:38:44.320Z] [a member whose quota is spent] [moves the reviewer pool on from the same answer] [FAIL] (1.0ms) AssertionError: expected [ Array(1) ] to deeply equal [ …(2) ]
[error] [2026-12-01T11:38:44.330Z] [a member whose quota is spent] [moves on from the answer the installed adapter composes from the recorded status and body] [FAIL] (9.6ms) AssertionError: expected [ Array(1) ] to deeply equal [ …(2) ]
[error] [2026-12-01T11:38:44.351Z] [a member whose quota is spent] [FAIL] (49ms) AggregateError: 11 children failed in suite "a member whose quota is spent"
```

Each of those lines is cut where its own assertion text ends,
because the harness prints the case's file and line after it.
Eleven of the thirteen cases failed there,
and the two that must not move on passed,
which is the shape a control for this rule has.
All thirteen pass with the mend:

```text
[info] [2026-12-01T11:54:40.613Z] [a member whose quota is spent] [PASS] isSpentQuotaStatus, moves on from the recorded answer before any output, as a rate limit does, moves the reviewer pool on from the same answer, moves on from the answer the installed adapter composes from the recorded status and body, moves on from a status its adapter exposed without the text naming it, moves on from the recorded answer of a member that stands second in the pool, ends at the member when the same status arrives after output was exposed, does not move on from a refusal that only mentions the spent status inside its body, holds the spending member so the next request starts after it, and asks it again once the hold passes, takes the hold from the time the answer names, when it names one, warns about the move in words of its own, naming the member, the status and the hold, names each member and what it answered when every member answers that its quota is spent, asks nobody on the next request while every member is held, and says so, asks the members again once their holds have passed (708ms)
```

### The arm that reproduces the route through real Pi

`src/verify-single-prompt-arms.ts` gained one arm,
`moves on from a member’s spent balance and still answers`,
whose head member answers the recorded 402 and whose second member answers.
Shown red before the mend by holding the reading false for one run,
with `isSpentQuotaStatus` answering false,
it stands fourth in the list,
the three arms before it pass,
and it is the one that fails:

```text
PASS hybrid session: moves on from a member’s 500 and still answers
AssertionError [ERR_ASSERTION]: Expected values to be strictly equal:
'error' !== 'stop'
    at runSinglePromptArms (…/src/verify-single-prompt-arms.ts:194:12)
```

And green with the reading restored:

```text
PASS hybrid session: moves on from a member’s spent balance and still answers
```

### Patterns that work cleanly

- The recorded 402 on the head,
  answered by the second member in one turn,
  with no `auto_retry_start` and one assistant record.
- The same answer from the reviewer pool.
- The answer the installed Completions adapter composes from `{"error":"<sentence>"}` at 402,
  which is the run's own 113 characters.
- A 402 the response hook exposed while the text names no status.
- A member standing second in the order,
  whose refusal is handed to the third.
- A request every member answers that way,
  which ends in one failure naming each member,
  what it answered and when it will be asked again,
  with nobody asked on the next request inside the holds.
- The members asked again once their holds have passed.

### Patterns that fail, and are meant to

- A 402 after output was exposed ends the request at that member,
  because Pi already holds part of an answer.
- `400 The request named 402 in a field` does not move on,
  because the status a refusal opens with decides,
  and a number inside a body is not one.
- `isSpentQuotaStatus` answers false for 200,
  400,
  401,
  403,
  404,
  413,
  422,
  429,
  500,
  502,
  503,
  504,
  520,
  523 and 526.

## The fix, and what it rests on

- `HTTP_PAYMENT_REQUIRED_STATUS` and `isSpentQuotaStatus` in `src/provider-wire-text.ts:87` and `:227`,
  so the reading is the status alone,
  as a 429's and a server error's are.
- `AttemptRefusal.spentQuota` in `src/attempt-refusal.ts:60` and `:137` reports the status,
  from the response the adapter exposed or from the status the answer opens with,
  and only when the answer is not a 429.
- One branch in `src/member-failure-decision.ts:319` moves the request on with the same transcript,
  after the 429 branch and before the undelivered-request one,
  so nothing after output was exposed can reach it.
- The member is recorded by `noteSpentQuota` in `src/member-capacity.ts:703`,
  and named for the request by `noteSpentQuotaAnswer` in `src/pool-observations.ts:210`,
  whose sentence is `spentQuotaStop` in the same file at `:169`;
  `member-admission.ts:158` reads the record for every later request.
- The hold is the pool's own for a failure that names no time,
  `FAILED_REQUEST_HOLD_MS` in `src/rate-limit-evidence.ts:691`,
  one minute,
  which the README's "Changing limits" states and the three rounds of 2026-11-30 measured.
  The recorded answer names no time:
  its body names a billing page and carries no `retry_strategy`.
  A time the answer names is taken instead,
  which is the `Retry-After` the adapter exposed,
  as a 429's own timing is.
- The hold is a stop rather than a deferral,
  because a spent account cannot serve the request until a person or a plan change ends it.
  A request that finds every member spent or held therefore ends in `noEligibleMemberMessage`,
  naming each member,
  what it answered and when it will be asked again,
  as a request that finds every member held already ends.
- The answer's text keeps the member's own sentence,
  with the spans Pi's retry classifier reads replaced,
  so that failure cannot restart the request at the members that just gave it.

## Verified workarounds

Each cost something,
and each is what a round could do before the fix.

### Start the round again from its own session

A run restarted from its session folder carries on with the transcript intact.
Tradeoff:
the turn that ended is re-asked,
and the round pays for it again.

### Give the plan a balance

The answer names the billing page,
and paying it ends the state.
Tradeoff:
it is the owner's account and the owner's decision,
and the pool itself can do nothing about it.

### Put another member ahead of the spending one

An edit to `BOTH_POOLS_MEMBERS` would ask a working member first.
Tradeoff:
the order is the owner's,
per `doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md`,
and `src/writer-order.unit.test.ts` fails on any change to it,
so this is the owner's decision and not a repair.

## What does not work

- Raising Pi's retry budget.
  The text carries `billing`,
  which Pi's non-retryable pattern matches before its retryable one,
  so Pi makes one attempt however many are configured.
- Adding 402 to Pi's retryable statuses.
  Pi would then repeat the request at the same member,
  which is the state the answer describes.
- Waiting for the plan's reset inside the request.
  The recorded answer names no reset,
  and a renewal is hours or a month away,
  far past the longest wait Pi's own retry takes.
- Reading the member's quota endpoint at the refusal,
  as a 429 does.
  The answer already says the account cannot pay for the request,
  so the reading would describe a plan the next request still cannot use,
  and the fix reads nothing.

## Upstream filing decision

Nothing is filed.
The answer is the provider's own statement about an account and not a defect in a tool,
since Synthetic answered a 402 for a spent balance,
and Pi's classifier is deliberately conservative about account limits.
The defect was this pool's reading,
and it is fixed here.

### `.out-of-scope/` was checked

Read on 2026-12-01.
The directory holds no entry for Synthetic,
for Pi's retry classifier,
or for a provider's payment statuses,
so no exemption applies.

### The six constraints

1. Is it really upstream's fault?
   No,
   because both tools did what their own source says they do.
2. Can upstream fix it?
   Not applicable:
   there is nothing to fix upstream.
3. Are they supporting this use case?
   Not applicable.
4. Would the repo welcome our contribution?
   Not applicable.
5. Will they likely fix it?
   Not applicable.
6. Have we prototyped a minimal fix?
   The fix is in this branch,
   because the code that had to change is ours.

## What this record leaves open

- No run since the fix has met a spent balance on a real provider,
  so the move is proved by the built extension against stand-in members,
  and by one real `pi` process whose stand-in head member answers the recorded text,
  not by a live 402.
- Whether the owner wants a spent balance to end the request when every member is spent,
  rather than waiting for the nearest plan renewal,
  is not decided here.
  The fix ends it with words naming each member,
  which is the choice the pool already makes for a request that finds every member held.
- The two runs' own Pi release is not recorded,
  so how their Pi classified the text is inferred from the counts in their summaries,
  and from 1.7.0's source.

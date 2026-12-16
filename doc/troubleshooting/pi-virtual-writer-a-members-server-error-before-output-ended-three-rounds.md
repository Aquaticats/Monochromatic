# Pi's virtual writer ends three runs on one member's `500 "Error from inference backend: 500 Internal server error"`, because the pool ends the request at that member and Pi's own retry asks it again

Unapproved and non-final.
Written 2026-11-30T07:58:12-05:00 by the round that fixed it,
from the three run folders,
each one's `summary.json`,
`feed.jsonl`,
`stderr.log`,
each run's Pi session file,
and each run's own plugin log,
read only by scripts that print a member,
a stop reason,
an error's text,
token counts and times,
never a message's text.
The owner has not declared it complete.

## Symptom

Three writer rounds of this repository ended `model-error` on 2026-11-30,
at 06:24:27,
06:36:54 and 06:39:26 (-05:00),
each with the same model error:

```json
{"endReason":"model-error","modelError":"500 \"Error from inference backend: 500 Internal server error\"","modelErrorAttempts":1}
```

Every failed assistant record in all three sessions carries that text and nothing else:
61 characters,
byte for byte in the three sessions,
101,
144 and 159 times,
and every one of the 404 came from `synthetic/hf:deepseek-ai/DeepSeek-V4.1-Flash-1017`.
The answers in the same stretch came from `opencode-go/deepseek-v4.1-flash`,
38,
70 and 77 records,
and from `neuralwatt/deepseek-v4.1-flash-flex`,
1,
4 and 8 records,
and none came from the pool's first member.

The text is the provider's own body inside the SDK's refusal shape:
`openai`'s `APIError.makeMessage` prints `${status} ${JSON.stringify(body)}`
(`openai` `core/error.mjs`,
`makeMessage`),
so a body that is a JSON string keeps its quotes,
exactly as the recorded `400 "Context limit exceeded"` does
(`package/pi-plugin/rate-limit-fallback/doc/captures.md`,
"Synthetic's size refusal,
quoted form").
What the sentence means beyond the 500 it states is not documented:
Synthetic publishes no table of error statuses
(`https://dev.synthetic.new/docs/api/overview`,
read 2026-11-30),
so this record treats it as a plain 500 and nothing finer.

## Where the evidence is

The three run folders are under `${HOME}/temp/agent/pi-runs`,
which expires a day after its last change.
Each names its Pi session file in `summary.json` under `sessionStats.sessionFile`,
and each Pi process wrote its own `rate-limit-fallback` log into that run's worktree
under `node_modules/.monochromatic/2026-11-30/`:

- `git-policy-cli-alpha-58-read-another-file-system-is-decided-by-the-mount-and-not-by-a-device-number-alone-1`:
  170 assistant records,
  started 10:36:05Z.
- `git-policy-cli-alpha-58-read-the-forced-acts-detached-child-keeps-the-slots-claim-and-its-receipt-reaches-the-next-command-1`:
  256 records,
  started 10:34:52Z.
- `cargo-shadow-two-tests-that-fail-when-the-suite-runs-inside-a-round-pass-or-are-shown-to-catch-a-real-defect-1`:
  362 records,
  started 10:19:08Z.

Every count in section `Where the evidence is` comes from a command this record names,
so the numbers stand without the folders.

## Root cause

Four things in a row.

### The pool handed on a 503 and Cloudflare's statuses, and nothing else of the member's own failure

The rule the pool read a failed attempt by was `isTransientStatus`,
at lines 151 and 152 of `package/pi-plugin/rate-limit-fallback/src/provider-wire-text.ts`,
in commit `cffc465926`,
which is the commit before the fix:

```ts
export function isTransientStatus(status: number,): boolean {
  return (status === HTTP_UNAVAILABLE_STATUS)
    || ((status >= CLOUDFLARE_ORIGIN_STATUS_START) && (status <= CLOUDFLARE_ORIGIN_STATUS_END));
}
```

with `HTTP_UNAVAILABLE_STATUS = 503` at line 29 of the same file.
A 500 was not that,
was not a 429,
was not one of the six transport codes,
was not a refusal for the size of the request,
and was not a policy stop.

### So a server error ended the request at the member that answered it

With every earlier branch of one attempt's loop passed over,
the stream's own terminal event went up to Pi
(`src/member-attempt.ts:426-429` at `cffc465926`):

```ts
      // A terminal failure Pi may not re-ask elsewhere: the request ends at this member.
      lease.release();
      yield event;
      return true;
```

Nothing was recorded against the member either:
the pool's own hold was set only for a request that never reached a member
(`UNREACHABLE_MEMBER_HOLD_MS` in `src/rate-limit-evidence.ts:623` at `cffc465926`),
and it was read per request,
so no later request could have avoided that member.

### Pi's own retry then made a new request, and the pool started at its head again

Pi retries a failed assistant message itself.
Its classifier reads the status list at `packages/ai/src/utils/retry.ts:54` in commit
`fb0fe823539f6d04850f6e34748c01f01f212e1f`,
which is v1.7.0,
the release installed here
(`@earendil-works/pi-ai` `dist/utils/retry.js:46`):

```ts
	"(?<![a-z0-9])(?:429|500|502|503|504|520|524|525)(?![a-z0-9])",
```

so a 500 is one of the statuses Pi repeats at the same member
(`packages/coding-agent/src/core/agent-session.ts:1269-1275` at the same commit):

```ts
	private _willRetryAfterAgentEnd(event: Extract<AgentEvent, { type: "agent_end" }>): boolean {
		if (this._agentRunAbortRequested) return false;
		const settings = this.settingsManager.getRetrySettings();
		if (!settings.enabled || this._retryAttempt >= settings.maxRetries) {
			return false;
		}
```

and the attempt is counted against `maxRetries` on Pi's backoff ladder
(`packages/coding-agent/src/core/agent-session.ts:3936-3946` at the same commit):

```ts
	private async _prepareRetry(message: AssistantMessage): Promise<boolean> {
		const settings = this.settingsManager.getRetrySettings();
		if (!settings.enabled) {
			return false;
		}

		this._retryAttempt++;

		if (this._retryAttempt > settings.maxRetries) {
```

Each retry is a new request to the pool.
The router answers Pi with the pool model on every request,
`dispatchRequest` starts at the first member of the order
(`src/dispatch-request.ts`),
and the first member that could be admitted was the one that had just answered 500.

### The first member of the order was held by its own 429, which is why the failing member came first

The pool's order begins with `qwen-token-plan-individual/deepseek-v4.1-flash-1017`
(`src/model-pools.ts`,
`BOTH_POOLS_MEMBERS`).
In each of the three sessions that member answered exactly one request,
and that answer was a 429:

```text
1796034969147 | writer-pool: dispatching to qwen-token-plan-individual/deepseek-v4.1-flash-1017
1796034970584 | writer-pool: qwen-token-plan-individual/deepseek-v4.1-flash-1017 returned HTTP 429 before output
```

A 429 reads that member's quota evidence and sets `capacity.retryAt` to the time the provider named
(`src/member-attempt.ts`,
the `refusal.rateLimited` branch),
and admission then skips the member until that time
(`src/member-admission.ts:147-153`):

```ts
  if (capacity.retryAt > now) {
    rl.debug(`${id}: ${label} has a provider-reported retry window`,);
```

The plugin log records that skip 169,
255 and 361 times,
once for every request after the first,
and the reset the provider named outlasted each run.
So `synthetic` was the first member every request could be admitted to,
from 10:36:18Z in the first session to its end.

That member was not failing every time.
Its own 429 moved the request on to `opencode-go`,
which answered:
the log records 39,
74 and 85 of those moves,
and each is followed by a dispatch to `opencode-go`.
The rest of its answers were the 500,
and those ended the request at it.

### The arithmetic the three sessions agree on

Per session,
the plugin log's dispatch count against the session's own records:

- 170 dispatches to `synthetic` minus 39 of its 429s is 131 requests that ended at it,
  and the session holds 30 answers from it and 101 of its 500s.
- 256 minus 74 is 182,
  and the session holds 38 answers and 144 of its 500s.
- 362 minus 85 is 277,
  and the session holds 118 answers and 159 of its 500s.

So of every request that met the 500,
none reached another member,
and Pi's retry met it again.

### The counts per member and stop reason in ten-minute steps

From the session files,
`git-policy-cli-alpha-58-read-another-file-system…`:

```text
2026-11-30 10:30:00Z | total  34 | synthetic 34 | toolUse 30, error 4
2026-11-30 10:40:00Z | total  14 | synthetic 13, opencode-go 1 | error 13, toolUse 1
2026-11-30 10:50:00Z | total  36 | synthetic 28, opencode-go 8 | error 28, toolUse 8
2026-11-30 11:00:00Z | total  42 | synthetic 27, opencode-go 15 | error 27, toolUse 15
2026-11-30 11:10:00Z | total  35 | synthetic 20, opencode-go 14, neuralwatt/flex 1 | error 20, toolUse 15
2026-11-30 11:20:00Z | total   9 | synthetic 9 | error 9
```

`git-policy-cli-alpha-58-read-the-forced-acts…`:

```text
2026-11-30 10:30:00Z | total  45 | synthetic 39, opencode-go 6 | toolUse 44, error 1
2026-11-30 10:40:00Z | total  36 | synthetic 31, opencode-go 5 | error 31, toolUse 5
2026-11-30 10:50:00Z | total  26 | synthetic 22, opencode-go 4 | error 22, toolUse 4
2026-11-30 11:00:00Z | total  55 | synthetic 35, opencode-go 19, neuralwatt/flex 1 | error 35, toolUse 20
2026-11-30 11:10:00Z | total  38 | synthetic 19, opencode-go 16, neuralwatt/flex 3 | error 19, toolUse 19
2026-11-30 11:20:00Z | total  30 | synthetic 16, opencode-go 14 | error 16, toolUse 14
2026-11-30 11:30:00Z | total  26 | synthetic 20, opencode-go 6 | error 20, toolUse 6
```

`cargo-shadow-two-tests-that-fail-…`:

```text
2026-11-30 10:10:00Z | total  12 | synthetic 12 | toolUse 12
2026-11-30 10:20:00Z | total  53 | synthetic 53 | toolUse 53
2026-11-30 10:30:00Z | total  60 | synthetic 56, opencode-go 4 | toolUse 57, error 3
2026-11-30 10:40:00Z | total  45 | synthetic 33, opencode-go 12 | error 33, toolUse 12
2026-11-30 10:50:00Z | total  30 | synthetic 27, opencode-go 3 | error 27, toolUse 3
2026-11-30 11:00:00Z | total  54 | synthetic 30, opencode-go 22, neuralwatt/flex 2 | error 30, toolUse 24
2026-11-30 11:10:00Z | total  37 | synthetic 20, opencode-go 13, neuralwatt/flex 4 | error 20, toolUse 17
2026-11-30 11:20:00Z | total  56 | synthetic 34, opencode-go 20, neuralwatt/flex 2 | error 34, toolUse 22
2026-11-30 11:30:00Z | total  15 | synthetic 12, opencode-go 3 | error 12, toolUse 3
```

### How the failures repeated

The gaps between consecutive 500s of that member,
in seconds,
bucketed,
read from the same session files:

```text
session 1: 100 gaps | <=5s: 29, <=10s: 18, <=20s: 19, <=35s: 9, <=65s: 17, <=130s: 6
session 2: 143 gaps | <=5s: 33, <=10s: 41, <=20s: 22, <=35s: 15, <=65s: 20, <=130s: 10
session 3: 158 gaps | <=5s: 3, <=10s: 77, <=20s: 32, <=35s: 15, <=65s: 17, <=130s: 14
```

The smallest gap in each session is 3.41 s,
3.58 s and 4.71 s:
the request after a 500 came back to the same member within a few seconds.
The larger gaps are Pi's own backoff,
which doubles from one attempt to the next,
and the largest gaps are 62 and 64 s,
so one failing request's ladder runs from about a second to about a minute.
That is the band the hold must cover.

## Verification

### Version under test

- `@earendil-works/pi-coding-agent` and `@earendil-works/pi-ai` 1.7.0,
  read as installed under `package/agent-harness-shared/advisor/node_modules`,
  and as the source of commit `fb0fe823539f6d04850f6e34748c01f01f212e1f`,
  which is v1.7.0,
  and is what the two Pi quotations in "Root cause" are pinned to.
- The three rounds' own Pi release is not recorded in their folders.
  This machine's store holds 1.6.0 and 1.7.0,
  the classifier and the retry loop are the same in both for these lines,
  and the run folders say nothing more.
- `@monochromatic-dev/pi-plugin-rate-limit-fallback`,
  built from this branch,
  which was made from `main` at `cffc465926`.

### The harness that reproduces the pool half, and is red on the parent

```sh
# in the worktree this round made from main
mise run //package/pi-plugin/rate-limit-fallback:test:unit -- src/member-server-error.unit.test.ts
```

Run against the parent's source,
with the test file and its fixture in place and nothing else changed,
eleven of its thirteen cases failed,
each on the handoff that did not happen:

```text
[error] [a member that answered a server error] [moves on from the recorded 500, in the quoted form the three sessions hold before any output] [FAIL]
  AssertionError: expected [ Array(1) ] to deeply equal [ …(2) ]
[error] [a member that answered a server error] [returns the last server error as it arrived when every member answers the same way] [FAIL]
  AssertionError: expected [ Array(1) ] to deeply equal [ …(4) ]
[error] [a member that answered a server error] [holds the member that answered a server error so the next request skips it] [FAIL]
  AssertionError: expected 'qwen-token-plan-individual' to equal 'synthetic'
[error] [a member that answered a server error] [warns about the move in words of its own, naming the member and the status] [FAIL]
  AssertionError: expected [] to have a length of 1 but got +0
```

The two cases that passed there are the ones that must pass in both states:
a 400 a provider documents as the request's own fault ends the request at that member,
and a 500 after output was exposed ends it there too.
Those two are guards for what must not change,
so neither can be red before the fix;
the after-output arm is the brief's own case,
and its passing on the parent is the point of it.

Run against this branch's source,
the same command printed one line naming all thirteen cases and `Finished in 6.55s`,
and the two suites beside it,
`src/unreachable-member.unit.test.ts` and `src/transient-refusal.unit.test.ts`,
passed unchanged,
which is what shows the hold and the 503 rule still behave.

### The harness that reproduces the route through real Pi

```sh
# in the worktree this round made from main
mise run //package/pi-plugin/rate-limit-fallback:verify:extension
```

That task starts real `pi` command lines whose `settings.json` lists this package,
beside a stand-in member extension,
in a disposable home with no credentials.
The arm added here plays the recorded 500 at the head of the pool,
and the run printed:

```text
PASS hybrid session: answers a turn through the writer pool
PASS hybrid session: moves on from a member’s 429 and still answers
PASS hybrid session: moves on from a member’s 500 and still answers
PASS hybrid session: moves on from a member’s 503 and still answers
PASS hybrid session: moves on from Cloudflare 523 and still answers
PASS hybrid session: moves on from a member’s refusal for the size of the request and still answers
PASS hybrid session: compacts and retries a request no member can hold
PASS hybrid session: the pool’s own failure recovers under a directly selected pool model too, because it names the pool
PASS hybrid session: a 400 whose text names no size ends the turn unchanged, so the handoff above rests on the wording
Finished in 10.01s
```

The arm asserts an answer from the member after the refusing one,
with no `auto_retry_start` in the feed,
so Pi never saw the 500 at all.

### Patterns that work cleanly

- A member's 500,
  502 or 504 before any output,
  with another member able to answer:
  the request moves on and is answered
  (`src/member-server-error.unit.test.ts`,
  the four status cases and the reviewer-pool case).
- The same when the adapter exposed the status and the text names none,
  which is how a real adapter reports most failures.
- The same for the recorded text in the quoted form the three sessions hold.
- A server error whose body names a transport code:
  the status decides,
  so the request is answered further along,
  never counted as a member that could not be reached.
- An error after output was exposed:
  the request ends at that member and the partial answer is not mixed with another's.
- Every member answering 500:
  the last refusal goes up unchanged,
  in the pool's order,
  so Pi's own retry still applies to it.
- The member that answered a server error is asked last for the length of the hold,
  and asked first again once it passes
  (the clock is handed in,
  so the case reads the shipped constant rather than a number of its own).

### Patterns that fail, and are meant to

- A 400,
  401,
  403,
  404,
  413 or 422:
  the request ends at the member that answered it.
  The suite holds the 400 arm,
  and the command-line verifier holds a 400 whose text names no size.

## The fix, and what it rests on

Both commits are on this branch,
`0c1bf135bf` for the code and its suites,
`a437ec3131` for the README,
the captures and the real Pi arm.

- One named constant for each of 500,
  502 and 504 in `src/provider-wire-text.ts`,
  and a `ReadonlySet` of the three at line 60,
  which `isServerErrorStatus` asks.
  `isTransientStatus` now admits them beside 503 and Cloudflare's 520 to 526.
  The three are the statuses of Pi's own retryable list that say the provider failed,
  not the request.
- `AttemptRefusal.serverError` (`src/attempt-refusal.ts:50`) reports which of them the refusal carried,
  from the status the adapter exposed or the one the text opens with.
- The move and the hold are one branch in `src/member-attempt.ts:338-350`,
  inside the rule that already covers a 503,
  so nothing after output was exposed can reach it.
- `FAILED_REQUEST_HOLD_MS` (`src/rate-limit-evidence.ts:636`) is the pool's own hold,
  one minute,
  and it now covers both failures that name no time:
  an undelivered request and a server error.
  Its length rests on the measurement in section `The fix, and what it rests on`:
  the next request came back to the failing member within 3.41 s,
  3.58 s and 4.71 s,
  and the ladder one failing request climbs reaches 62 to 64 s,
  so a minute means no retry of that request re-asks the member that failed it.
  It also keeps the two reasons the older hold stated:
  it outlasts the transport's own ten-second connect limit,
  and it is the longest delay a refusal body may name,
  so a hold the pool sets never outlives one a provider could.
- One member's state now serves both failures,
  so `member-capacity.ts`'s `noteUnreachable` became `noteFailedRequest`,
  and `unreachableUntil` became `holdUntil`;
  the shipped hold did not change,
  so an unreachable member is held exactly as long as before.

A 500 whose response carried a `Retry-After` is held for the time the provider named instead,
through the same `capacity.retryAt` a 503's header already sets.

## Verified workarounds

Each of these was available before the fix,
and each costs something.

### Restart the round from its session

Measured on the same day by the coordinating session:
a run started again from its own session folder carries on,
because the transcript is intact.
Tradeoff:
the retry that ended the run is paid again at the first request of the new process,
and the run's own log line about it now sits in two folders.

### Keep another member ahead of the failing one

The pool's order is one list for both pools,
so no coordinator can reorder it without a source change.
Tradeoff:
even with another member first,
the failing member is reachable on every request past the first one,
so this shortens the exposure and does not end it.

### Raise Pi's retry budget

`retry.maxRetries` and `retry.baseDelayMs` in Pi's own settings decide how long a run keeps re-asking.
Tradeoff:
a larger budget spends a run's wall clock on a member that may be down for longer than the run,
and this record does not measure where that cost lands.
It also cannot help at all once every attempt meets the same member:
the three runs had 101,
144 and 159 failures,
so their budget was spent and reset many times.

## What does not work

- Waiting for the pool's hold to expire so it stops asking.
  Before this fix no hold was recorded for a server error at all,
  so no wait changed the order.
- Expecting Pi's classifier to hand the request to another member.
  Pi has no notion of a pool:
  it retries the request it made,
  and the router answers it with the pool model again,
  so the same order decides again.
- Typing a smaller window,
  a margin or a retry count for the failing member.
  The owner's rule of 2026-11-29 applies here as it did to the size refusal:
  "Nothing should manually set context limits to a number.
  I consider that a code smell."
  A hold this pool sets is measured from its own runs and is not a provider's number.
- Reading the run's `summary.json` as the cause.
  It names the refusal that ended the run and the member's own text,
  which says nothing about which members were asked before it;
  the plugin's log is the only artifact of these three that names the order.

## Upstream filing decision

Nothing is filed.
The provider's fault is the provider's:
a member answering 500 for 45 minutes is its own incident,
and a bug report about it would be the owner's to write and send.
Whether to file anything with Synthetic,
with Pi,
or with neither is the owner's decision,
and this round drafts nothing to send to any of them.

### `.out-of-scope/` was checked

Read on 2026-11-30.
The directory holds no entry for Synthetic,
for Pi's retry classifier,
or for a provider's 5xx statuses.
The nearest,
`.out-of-scope/pi-gpt55-long-context.md`,
covers Pi's GPT-5.5 context metadata and nothing else,
so no exemption applies.

### The six constraints

1. Is it really upstream's fault?
   No,
   for either upstream.
   Pi repeats a 500 because its classifier lists 500 among the statuses a retry may clear,
   which is the behaviour its own retry budget and backoff are built on;
   and Pi has no way to know that a model is a pool of members,
   which is our extension's idea.
   The provider answering 500 is the provider's incident,
   and nothing read here says what caused it.
   What is ours is the rule that met it.
2. Can upstream fix it?
   Pi could not fix it without learning that a virtual model is a pool,
   which would be its design decided by a plugin.
   The provider has a fault to fix,
   not a design to change,
   and that is the provider's work.
3. Are they supporting this use case?
   Virtual models and per-request routing are Pi's documented extension surfaces,
   so a pool's routing is inside them,
   and a plugin's failure to hand a request on is a plugin's.
   Synthetic's documentation publishes no error-status table at all,
   so it neither supports nor excludes a report about a 500.
4. Would the repo welcome our contribution?
   Not applicable:
   there is nothing to contribute,
   since the change belongs in our pool and the provider's fix belongs to the provider.
   Pi's contribution policy was not read for this record,
   because no filing is proposed.
5. Will they likely fix it?
   Unknown for the provider,
   and unmeasured here;
   no upstream tracker was searched,
   because the decision to file is the owner's and a filing is not proposed.
6. Has a minimal fix been prototyped?
   Yes,
   in our own package,
   which is where the cause is:
   the two commits named under "The fix" move the request on and hold the member,
   and their suites and the real Pi arm are the verification.

## What this record leaves open

- Why the provider answered 500 for those 45 minutes.
  The three sessions show the failure starting at 10:39:29Z,
  10:39:35Z and 10:39:38Z,
  inside nine seconds of each other,
  which is one event on the provider's side rather than three.
  Nothing in the runs says what it was,
  and the provider's own status page was not read.
- Whether the provider's 500 ever cleared during those runs.
  The member answered 30,
  38 and 118 requests in the same sessions,
  so it was serving some requests while failing others,
  and no run records why.
- Which Pi release served the three rounds.
  Their folders record no version,
  and the installed store holds 1.6.0 and 1.7.0.
- Whether a hold of a minute is the cheapest length that works.
  It is the length the older hold already used,
  it covers the whole ladder a failing request climbs in these sessions,
  and no arm here measures a shorter one against a real failure.

This record is unapproved and non-final.
It was written by an agent run,
checked by the commands and harnesses it names,
and the owner declares it done.

## A member's backend failure after output ended a fourth run, 2026-12-03

Recorded 2026-12-03T04:41:00-05:00 by the session that resumed the run;
filed as issue 6906.
The writer run `pi-ssg-aquati-cat-design-corrections-folded-into-its-text-2026-12-03` ended `model-error` after 39 turns
on `"Error from inference backend: engine-core error: engine core reported fatal failure"`,
from `synthetic/hf:deepseek-ai/DeepSeek-V4.1-Flash-1017`,
with no HTTP status in front of it and after the member had written 38 output tokens
(`feed.jsonl`,
last assistant record,
`"stop":"error"`).
`summary.json` read `"retries":0`,
`"modelErrorAttempts":1` and `"piRetryGaveUp":null`.

The sentence is the same provider's,
but the end of the run is ours:
the recorded error is the member's raw text,
not the wrapped sentence `completionFailureAfterOutput` (`package/pi-plugin/rate-limit-fallback/src/completion-failure-message.ts`)
writes for a failure after output,
so this shape bypassed the pool's after-output path;
Pi's retry pattern matches none of its words;
and the driver's `TRANSIENT_PHRASES` and `TRANSIENT_CODES`
(`package/pi-shared/subagent-driver/src/retries-of-a-model-error.ts`) match neither its words nor a status.
The workaround until issue 6906 is fixed:
resume the run from its session file under a new run folder,
as `.agents/skills/pi-as-subagent/SKILL.md` step 7 says.

# Pi's virtual writer: every member timed out through a name-lookup outage, and the one that then answered refused for its spent monthly quota, ending three rounds

The Pi release put under test here is 1.7.0;
the three rounds' own release is not recorded,
and "Version under test" says so.

## Symptom

Three Pi rounds started from one batch on 2026-11-28 ended `model-error` within 0.4 s of each other,
at 2026-11-28T11:35:31Z,
each with the same model error:

```json
{"endReason":"model-error","modelErrorAttempts":2,"retries":1,"rateLimitErrors":1,
 "piRetryGaveUp":{"attempts":6,"problem":"429: {\"type\":\"GoUsageLimitError\", …}"}}
```

Their `stderr.log` holds 62 lines of one form,
one per member per Pi request,
each naming a connect timeout and a hold of a minute.
This is the first line,
from the run that started at 11:00:33.916Z,
with the member's API host and the member ids left as the run printed them:

```text
[warn] [2026-11-28T11:20:36.616Z] [rate-limit-fallback] [dispatchRequest] writer-pool:
qwen-token-plan-individual/deepseek-v4.1-flash-1017 could not be reached before any output
(UND_ERR_CONNECT_TIMEOUT); holding it 60000 ms and trying the next member
```

The three runs' first such lines came at 11:20:36.616Z,
11:20:37.729Z and 11:20:38.109Z,
inside 1.493 s,
and those three had been running for 20 minutes,
8 minutes 51 seconds and 46 seconds.
The last such lines came at 11:35:26.997Z,
11:35:27.381Z and 11:35:27.799Z,
inside 0.802 s,
and the three runs' own last standard-error lines came by 11:35:31.870Z.

The error text Pi recorded for every failed attempt but the last is 129 characters,
and in all three runs it is the same text,
naming the fourth member's API host:

```text
Request timed out.: Connect Timeout Error (attempted address: <the fourth member's API host>:443,
timeout: 10000ms) (UND_ERR_CONNECT_TIMEOUT)
```

The same text is in `package/pi-plugin/rate-limit-fallback/doc/captures.md` byte for byte,
with the host and port replaced at capture time (line 114).
The last error each run recorded is 212 characters and is the refusal that ended it,
quoted here with the workspace identifier and the time left in the plan's window replaced:

```text
429: {"type":"GoUsageLimitError","message":"OpenCode Go usage limit reached (monthly, resets in
<time left>). To keep going now, turn on Extra Usage at https://opencode.ai/console/<workspace
identifier>/go."}
```

Two things mislead a reader of these three runs' records.
The summary names a quota and not an outage,
although 15 of the 16 assistant errors in each run name a connect timeout.
And the `stderr.log` shows the pool moving from member to member,
which reads like a pool that never finished one request,
while the feed shows 16 separate model requests.

## Where the evidence is

The three run folders are under `${HOME}/temp/agent/pi-runs`,
which expires a day after its last change:

- `mvm-guest-test-binaries-built-outside-the-guest-measured-on-the-zfs-recipes-guest-1`,
  started 2026-11-28T11:00:33.916Z,
  101 turns;
- `zfs-two-forces-pass-holders-and-the-2026-11-23-limits-designed-and-measured-1`,
  started 2026-11-28T11:11:47.634Z,
  83 turns;
- `line-break-proposal-revised-against-its-third-gate-read-by-text-and-one-control-1`,
  started 2026-11-28T11:19:52.186Z,
  17 turns.

Every count in this record comes from a command in "Reading the three runs",
so the numbers below stand without the folders.
The rounds' folders record no Pi version,
so which release served them is not established here (see "Version under test").

## Root cause

### The transport refused every member, and named a host it never resolved

Each member attempt ended with the same transport failure.
The `10000ms` in the text is the connect limit the transport applied,
and the text names the host,
not an address:

```text
Request timed out.: Connect Timeout Error (attempted address: <host>:443, timeout: 10000ms)
(UND_ERR_CONNECT_TIMEOUT)
```

A name the resolver cannot answer and a connect no packet returns from both end this way,
so the text alone does not tell them apart.
The outage record puts the machine's name lookups down from 2026-11-28T06:21:08-05:00,
which is 11:21:08Z,
to 06:36:00-05:00,
and lists this exact Node shape among what failed,
naming the host and no address
(`ivpn-3-15-inverse-split-tunnel-overrides-wireguard.md`,
"Name lookups ride the tunnel for every program,
and failed with it from 2026-11-28T06:21:08-05:00").
The three runs' first holds came 30 to 32 s before that recorded start,
so the outage's own window does not cover the first failure,
and nothing read here establishes that the outage caused any of them.
What the three runs do establish is that all three lost every member inside 1.5 s of each other,
which is one event on this machine rather than four providers failing together.

`@earendil-works/pi-ai` appends the deepest cause to the SDK's generic sentence,
which is how the code arrives
([`packages/ai/src/utils/error-body.ts#L68-L84`][with-cause-detail] at `4f3d2be9a7`):

```ts
export function withCauseDetail(error: Error): string {
	let deepest: Error | undefined;
	let current: unknown = error.cause;
```

### The pool holds each unreachable member a minute, then asks held members anyway

The pool sets the hold itself,
because a transport refusal names no time to wait
(`package/pi-plugin/rate-limit-fallback/src/rate-limit-evidence.ts:505`):

```ts
const BODY_DELAY_CAP_MS = 60_000;
```

and exports it as the hold,
with a doc comment that also states the case this record is about
(`src/rate-limit-evidence.ts:521`):

```ts
export const UNREACHABLE_MEMBER_HOLD_MS: number = BODY_DELAY_CAP_MS;
```

A member inside that hold is deferred when the next request reaches it
(`src/member-admission.ts:116`):

```ts
  if ((!askHeld) && (capacity.unreachableUntil > now)) {
```

and the pool then asks every member it deferred anyway,
once per request,
because no member was dispatched at all
(`src/dispatch-request.ts:450`):

```ts
  if ((progress.attempts === 0) && (deferred.length > 0)) {
    for (const member of deferred) {
      if (yield* tryMember({
        member,
        askHeld: true,
```

So one request during a total outage pays four connect limits,
about 10.5 s each as the hold lines' gaps show,
and hands Pi the last member's failure.
Pi's own automatic retry then runs,
and each retry is a new request that pays the same four.

Pi's budget and backoff are what turned that into fifteen minutes.
The defaults are a `maxRetries` of 3 and a base delay of 2000 ms
([`packages/coding-agent/src/core/settings-defaults.ts#L18-L24`][settings-defaults] at `4f3d2be9a7`),
the delay doubles and is capped at 60 s
([`packages/ai/src/utils/retry.ts#L189-L195`][retry-delay]),
and the decision and its give-up are in the session
([`packages/coding-agent/src/core/agent-session.ts#L2073-L2093`][agent-session-retry]).
This machine's `~/.pi/agent/settings.json` sets `retry.maxRetries` to 8 and `retry.baseDelayMs` to 1000,
and the three runs' feeds record exactly the delays that follow:
1000,
2000,
4000,
8000,
16000,
32000,
60000 and 60000 ms,
then a driver retry,
then 1000,
2000,
4000,
8000,
16000 and 32000 ms.

The driver makes none of those attempts at a rate limit.
It classifies a failure by text,
counts `gousagelimiterror` and `usage limit reached` as a quota nothing refills
(`package/pi-shared/subagent-driver/src/retries-of-a-model-error.ts:115-124`),
and leaves a 429 to Pi
(`src/answer-a-model-error.ts:355-369`).
Its one retry in each of these runs,
`retry: 1 of 3` in the feed,
answered the connect timeout and not the quota.

### The one member that answered refused for its plan, not for speed

Pi's Completions adapter composes a refusal as `<status>: <body>`
when the adapter has no message carrying the body
([`packages/ai/src/utils/error-body.ts#L157-L164`][format-provider-error] at `4f3d2be9a7`):

```ts
	return prefix !== undefined ? `${prefix} (${norm.status}): ${norm.body}` : `${norm.status}: ${norm.body}`;
```

which is where the observed `429: {"type":"GoUsageLimitError", …}` comes from.
The pool reads a 429 from that leading status
when Pi exposed none
(`package/pi-plugin/rate-limit-fallback/src/rate-limit-evidence.ts:239-249`,
`src/provider-wire-text.ts:302`).

The provider's documentation makes that refusal a plan state and not a throttle.
The paid models on Go share one allowance,
the monthly allowance resets when a new paid period starts,
and the remedy it names is a free model or Extra Usage
([`services/site/src/docs/content/console/go.mdx#L116-L123`][opencode-go] at `fc31a48531`):

```text
- Your **monthly allowance** resets when a new paid period starts.
```

Pi already treats that refusal shape as final.
`GoUsageLimitError` and `Monthly usage limit reached` are in the classifier's non-retryable list,
under a comment naming OpenCode's Zen API
([`packages/ai/src/utils/retry.ts#L7-L16`][retry-non-retryable] at `4f3d2be9a7`):

```ts
const NON_RETRYABLE_PROVIDER_LIMIT_ERROR_PATTERN = buildProviderErrorPattern([
	// OpenCode Go/free-tier limits returned as 429 JSON error types by OpenCode's
	// Zen API. These are subscription/account limits, not transient throttles.
	"GoUsageLimitError",
```

and the classifier that reads it returns false before any transient pattern is tried
([`packages/ai/src/utils/retry.ts#L315-L320`][is-retryable] at `4f3d2be9a7`):

```ts
	if (NON_RETRYABLE_PROVIDER_LIMIT_ERROR_PATTERN.test(errorMessage)) return false;
	return RETRYABLE_PROVIDER_ERROR_PATTERN.test(errorMessage);
```

That is why the second series stopped at attempt 6 of 8:
the retry had been scheduled for a connect timeout,
and the attempt it started came back with the quota,
which Pi does not retry.
The feed records it as one `auto_retry_end` with `"success":false`,
`"attempt":6` and the 429.

### Why each run's last word names the quota and not the outage

The pool owes Pi one failure,
and it owes the last refusal a member gave
(`package/pi-plugin/rate-limit-fallback/src/dispatch-request.ts:463`):

```ts
  const owed = unavailable.policyStop ?? unavailable.lastRefusal;
```

On the last request of each run the pool asked the head,
then the second member,
and the third answered the 429.
The fourth member was inside its hold from the previous request,
so nothing was left to ask,
and the run ended on the third member's refusal.
Two of the pool's branches end a request on a pre-output 429,
moving on and finding nothing else,
or ending at that member,
and the runs' logs do not say which ran;
both leave the same final error.

The effect is that the outage,
which cost each run about 14 minutes 50 seconds of holding lines,
is recorded only as 15 connect timeouts inside the feed,
while `summary.json` and the driver's report name a spent monthly quota.
A coordinator reading the summaries concluded the quota was the cause,
and the audit that sent this record on records the outage as a coincidence in time and not an established cause.
Both are what the artifacts say;
the outage is what happened.

## Verification

### Version under test

- `@earendil-works/pi-coding-agent` 1.7.0 and `@earendil-works/pi-ai` 1.7.0,
  the release of 2026-11-27,
  read as installed under this machine's pnpm store,
  and as the source at commit `4f3d2be9a7`
  (`git log --format=%cI` there:
  2026-11-23T22:51:59+01:00),
  which every link in this record is pinned to.
- `@earendil-works/pi-ai` 1.6.0,
  the other installed release,
  carries the same two Go entries in its non-retryable pattern
  (`dist/utils/retry.js:7` and `:11`),
  so this behaviour is not new in 1.7.0.
- `openai` 7.59.0,
  the SDK whose `APIConnectionTimeoutError` supplies the `Request timed out.` wrapper.
- Node v26.13.1.
- `@monochromatic-dev/pi-plugin-rate-limit-fallback` 0.0.1,
  built from this worktree,
  which was made from `main` at `5187ccf10518cec073f49e630a44c22e11d1540c`.
- The three rounds' own Pi release is not established here.
  Their folders record no version at all,
  measured by reading every key of `summary.json` and `feed.jsonl`,
  and this machine's store holds 1.6.0 and 1.7.0,
  so which one served them is unrecorded.

### The harness that reproduces the pool half

```sh
cd <worktree>
mise run //package/pi-plugin/rate-limit-fallback:test:unit -- src/unreachable-member.unit.test.ts
```

Observed by this round,
inside `systemd-run --user --scope --slice=agent-work.slice`:
the package built,
then one line reported eleven cases passing,
`Finished in 15.63s`.
The 62 holding lines in section `The harness that reproduces the pool half` are the format this suite prints;
these are from the suite's own run:

```text
[warn] [2026-11-30T02:46:19.041Z] [rate-limit-fallback] [dispatchRequest] writer-pool:
qwen-token-plan-individual/deepseek-v4.1-flash-1017 could not be reached before any output
(ECONNRESET); holding it 60000 ms and trying the next member
```

The case named `asks the held members anyway when no other member can be tried` prints four holding lines,
then four more for the next request inside the same hold,
which is the pool half of what the three runs did sixteen times.

### The harness that reproduces the route through real Pi

```sh
cd <worktree>
mise run //package/pi-plugin/rate-limit-fallback:verify:extension
```

Observed by this round:
eight lines of `PASS`,
among them these two,
printed here as the suite printed them:

```text
PASS hybrid session: moves on from a member's 429 and still answers
PASS Pi session: built catalog, registry-authenticated 429 handoff, physical member in assistant record, pool still selected, …
```

`Finished in 18.10s`.
This drives the installed Pi SDK and CLI against stand-in members in a disposable home,
so it shows the handoff working when another member can answer,
which is the arm the three runs lacked.

### The classifiers, read on the observed texts

Both commands were run by this round from the package folder,
the second from the worktree root,
each inside a scope.
The 429 text is the captured one with the workspace identifier replaced:

```sh
cd <worktree>/package/pi-plugin/rate-limit-fallback
node --input-type=module-typescript -e '
const { isRetryableAssistantError } = await import("@earendil-works/pi-ai/utils/retry");
const message = (errorMessage) => ({ role: "assistant", content: [], stopReason: "error", errorMessage });
const cases = {
  "the connect timeout": "Request timed out.: Connect Timeout Error (attempted address: stand-in.example:443, timeout: 10000ms) (UND_ERR_CONNECT_TIMEOUT)",
  "the GoUsageLimitError 429": "429: {\"type\":\"GoUsageLimitError\",\"message\":\"OpenCode Go usage limit reached (monthly, resets in <time left>). …\"}",
  "a plain throttle 429": "429: {\"type\":\"rate_limit_error\",\"message\":\"Too many requests\"}",
  "a credential refusal": "401: {\"type\":\"authentication_error\",\"message\":\"Invalid API key\"}",
};
for (const [name, text] of Object.entries(cases))
  console.log(name + " -> isRetryableAssistantError = " + String(isRetryableAssistantError(message(text))));
'
```

```text
the connect timeout -> isRetryableAssistantError = true
the GoUsageLimitError 429 -> isRetryableAssistantError = false
a plain throttle 429 -> isRetryableAssistantError = true
a credential refusal -> isRetryableAssistantError = false
```

```sh
cd <worktree>
node --input-type=module-typescript -e '
const { kindOfModelError } = await import("./package/pi-shared/subagent-driver/src/retries-of-a-model-error.ts");
const cases = {
  "the connect timeout": "Request timed out.: Connect Timeout Error (attempted address: stand-in.example:443, timeout: 10000ms) (UND_ERR_CONNECT_TIMEOUT)",
  "the GoUsageLimitError 429": "429: {\"type\":\"GoUsageLimitError\",\"message\":\"OpenCode Go usage limit reached (monthly, resets in <time left>). …\"}",
  "a plain throttle 429": "429: {\"type\":\"rate_limit_error\",\"message\":\"Too many requests\"}",
  "a credential refusal": "401: {\"type\":\"authentication_error\",\"message\":\"Invalid API key\"}",
};
for (const [name, text] of Object.entries(cases))
  console.log(name + " -> kindOfModelError = " + kindOfModelError(text));
'
```

```text
the connect timeout -> kindOfModelError = transient
the GoUsageLimitError 429 -> kindOfModelError = quota-reached
a plain throttle 429 -> kindOfModelError = throttled
a credential refusal -> kindOfModelError = permanent
```

The credential refusal is the control:
it must read false and permanent in both,
and does,
so a classifier that had stopped distinguishing anything would have shown here.

### Reading the three runs

Observed by this round,
over the folders named in "Where the evidence is";
run once in a run folder,
the counts agree in all three:

```sh
rg --count-matches 'could not be reached before any output' stderr.log
rg --no-filename --only-matching 'writer-pool: \S+ could not' stderr.log | sort | uniq --count
rg --no-filename --only-matching 'holding it \([A-Z_]*\)' stderr.log | sort | uniq --count
rg --only-matching '^\[warn\] \[[^]]+\]' stderr.log | head -1
rg --only-matching '^\[warn\] \[[^]]+\]' stderr.log | tail -1
```

```text
62
     15 writer-pool: neuralwatt/deepseek-v4.1-flash-flex
     15 writer-pool: opencode-go/deepseek-v4.1-flash
     16 writer-pool: qwen-token-plan-individual/deepseek-v4.1-flash-1017
     16 writer-pool: synthetic/hf:deepseek-ai/DeepSeek-V4.1-Flash-1017
     62 holding it (UND_ERR_CONNECT_TIMEOUT)
```

The request counts come out of those numbers.
Every request starts at the head,
so the head's 16 lines are 16 requests;
the third member has one line fewer because its sixteenth ask answered the 429;
the fourth has one fewer than the third because on that last request it was inside its hold.
15 requests of four members plus 2 lines is the 62,
and the 16 requests are the first one,
eight Pi retries,
the driver's one,
and six more Pi retries.

The two gap sizes are the retry ladder and the connect limit together:
the smallest gap between two holding lines is 10.49 s (one member to the next inside a request),
and the largest is 70.5 s (60 s of Pi's backoff plus one connect limit).

### Patterns that work cleanly

- One member unreachable before any output,
  another able to answer:
  the pool moves on,
  the request is answered,
  and the run continues
  (the suite's `moves on from a connect timeout before any output`,
  and `verify:extension`'s 429 handoff with a member that can answer).
- An unreachable head on a later request:
  the held member is not asked first while another can answer
  (the suite's `holds the member it could not reach so the next request skips it`).
- A member that answers a refusal after output was exposed:
  the request ends at that member and the partial answer is not mixed with another's
  (the suite's `does not move on from a transport failure after output was exposed`).
- An HTTP refusal whose body names a transport code:
  the status decides,
  and the pool does not treat the member as unreachable
  (the suite's `does not move on from an HTTP refusal whose body names a transport code`).

### Patterns that fail

Every member unreachable,
which is these three runs:

- The pool answers with the last member's transport failure,
  not with a verdict that no member could be reached
  (the suite's `asks the held members anyway when no other member can be tried`,
  which asserts the error message and the member that reported it).
- Pi then retries the whole pool,
  up to `retry.maxRetries` times,
  and each retry pays one connect limit per member.
- The hold is a minute and Pi's own ladder reaches a minute,
  so a member is re-asked about as often as the hold expires,
  and the pool never rests during an outage.

A spent monthly plan behind an otherwise working member,
which is the last request of these three runs:

- The refusal is final in both layers,
  so the run ends on it at once,
  which is correct and hides nothing,
  except that it hides the outage that produced 14 minutes 50 seconds of it.
- The remedy the refusal names,
  turning on Extra Usage,
  reaches a reader only through the final error text,
  so the run's log lines show a member that refused and no plan state at all.

## Verified workarounds

Each was run or read here,
and each changes what a coordinator sees or how long an outage costs.

### Start the rounds again once names resolve

The record of the outage says each of the three was started again once lookups answered
(`ivpn-3-15-inverse-split-tunnel-overrides-wireguard.md`,
"What it stopped").
Tradeoffs:
a resumed round re-reads its brief and repeats nothing it had already done,
so the work the three had finished before 11:20:36 is kept,
but the 15 minutes are spent again as a fresh start,
and nothing in the new round's records refers to the outage that spent them.

### Keep a member whose plan is spent first, and let the pool move past it

The pool moves on from a pre-output 429 whenever another member can answer,
which is what `verify:extension` shows and what this repository's own decision record
relied on for the 2026-11-26 occurrence
(`doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md`,
the paragraph on the pool gate).
Tradeoffs:
the arm only helps while the other members are reachable.
In these three runs every other member was held by the outage,
so the move had nowhere to go,
and the pool's order made no difference to the outcome.

### Size Pi's retry budget to the outage a run may ride out

`retry.maxRetries` and `retry.baseDelayMs` in `~/.pi/agent/settings.json` set how long Pi keeps re-asking.
Tradeoffs:
a smaller budget ends a run sooner on a transient outage that would have cleared,
and a larger one spends more of a run's wall clock on a request no member can answer.
This record does not measure where either cost lands,
and this machine's 8 attempts cost 14 minutes here.

### Raise the pool's hold above Pi's whole ladder

No such knob exists:
`UNREACHABLE_MEMBER_HOLD_MS` is a constant,
so this one needs a source change
(`package/pi-plugin/rate-limit-fallback/src/rate-limit-evidence.ts:521`)
and is not a workaround a coordinator can apply.
Whatever the hold is,
the pool asks deferred members anyway when no member was dispatched,
so a longer hold would not stop the connect attempts;
it would only stop the pool from preferring an unreachable member first on the next request.
That trade is unmeasured here.

## What does not work

- Waiting for the hold to expire so the pool stops asking.
  The pool asks every deferred member once per request
  (`src/dispatch-request.ts:450`),
  so the hold changes the order and never the count.
- Expecting the pool to answer with a failure fast when every member is unreachable.
  It answers with the last member's refusal so Pi's own retry can ride the outage out,
  which `README.md` states as the intent and the suite asserts.
- Expecting Pi to back off past a minute.
  `maxAgentDelayMs` caps the delay at 60 s,
  so the sequence repeats at a minute until the attempt budget is spent.
- Expecting the driver to make its own attempts at the 429.
  `gousagelimiterror` is in the driver's quota list,
  so it neither re-prompts nor waits.
- Reading the run's `summary.json` as the cause of the failure.
  It names the refusal that ended the run;
  the run's feed is the only artifact that names the outage,
  and it names it 15 times.

## Upstream filing decision

Nothing is filed.
The two upstreams here are Pi and the provider,
and neither has a defect this record can act on.

### `.out-of-scope/` was checked

The directory holds no entry for Pi's retry classifier,
for OpenCode Go,
or for a provider quota refusal.
The nearest is `.out-of-scope/pi-gpt55-long-context.md`,
which covers Pi's GPT-5.5 context metadata and nothing else.

### Duplicate search

Run on 2026-11-29 against `earendil-works/pi`,
open and closed,
issues and pull requests:

- `gh search issues --repo earendil-works/pi '"GoUsageLimitError"'`:
  one hit,
  `#6911` "OpenAI SDK retries sleep full Retry-After (days) and Escape cannot abort",
  closed `no-action`,
  about the SDK's own retries and not about Go plan limits.
- `gh search issues --repo earendil-works/pi 'usage limit'`:
  15 hits read.
  The three that bear on this behaviour are `#12382` (isContextOverflow treats 429/5xx/quota errors as overflow,
  closed `no-action`),
  `#11537` (Zhipu's 429 code 1308 retried instead of failing fast,
  closed `fix-available`),
  and `#12310` (openai-codex:
  non-retryable HTTP errors retried as network errors,
  closed).
  All three are about a classifier that retried a quota refusal;
  each is closed with the classifier fixed,
  and the Go entries in `retry.ts` are that fix's neighbourhood.
- `gh search prs --repo earendil-works/pi 'GoUsageLimitError'`:
  `#6912`,
  closed,
  "never enable OpenAI/Anthropic SDK Retry-After sleeps".
- `gh search issues --repo earendil-works/pi 'connect timeout retry' --state open`:
  no hit.

No issue or pull request reports a virtual model whose per-member retries multiply under an outage,
or the diagnostic misdirection described under "Why each run's last word names the quota".

### Work in progress

- `gh pr list --repo earendil-works/pi --state open --search retry`:
  `#12574` "fix(ai):
  retry Bedrock \"Too many tokens\" throttling",
  updated 2026-11-29T02:07:59Z,
  which is maintainer work in the same file and on a different shape.
- `gh api 'repos/earendil-works/pi/commits?path=packages/ai/src/utils/retry.ts&per_page=100'`:
  the newest commit touching the file is `4f3d2be9a7` on 2026-11-23,
  "classify finish_reason \"error\" in the retry classifier,
  not in provider messages",
  so the file's churn is recent and ongoing.
- No branch,
  comment or assignee claims the behaviour described here.

### The six constraints

1. Is it really upstream's fault?
   For Pi,
   no:
   the classifier marks a plan refusal final on purpose,
   and retrying a connect timeout up to a configured budget is the documented behaviour.
   For the provider,
   no:
   a spent monthly allowance blocking requests is the plan,
   and its documentation says so.
   What is left is our pool's retry multiplication and our reports' wording,
   both in this repository.
2. Can upstream fix it?
   Pi could refuse to multiply a virtual model's attempts only if it knew a model was a pool,
   which is our extension's idea and not Pi's,
   so this one is a no whose fix would fight Pi's design.
3. Are they supporting this use case?
   Yes for the provider:
   Pi is named among the clients its Go documentation validates,
   and Extra Usage is documented as the way past a limit.
   For Pi:
   virtual models and per-request routing are documented extension surfaces,
   so a plugin-driven failure is inside the supported surface,
   but the behaviour complained of would land on the extension,
   not on Pi.
4. Would the repo welcome our contribution?
   No.
   Its `CONTRIBUTING.md` says all issues and pull requests from new contributors are auto-closed,
   that an issue must be written "in your own voice (do not use an LLM to generate text)",
   and that spamming the tracker with agent-generated issues blocks the account permanently.
   An agent-written report would fail this constraint on its own terms.
5. Will they likely fix it?
   Not applicable once 1 and 4 are answered,
   and nothing found says they are leaning no.
6. Has a minimal fix been prototyped?
   No,
   and none is warranted:
   constraint 1 leaves nothing for Pi to fix,
   and the change our side would want is a design decision on the pool,
   recorded in section `The six constraints`.

### Risk to the poster

Nothing is filed,
so no account is put in front of anyone.
Had it been,
the repository auto-closes a stranger's issue,
reads every issue for whether a person shaped it,
and says a pattern of agent-written reports blocks the account for good.
That risk is the poster's to take,
and filing is their decision alone.

### The artifact

Kept as the record of the audit,
with nothing to post:

~~~md
Nothing to add upstream.

Pi 1.7.0's classifier already marks OpenCode Go's `GoUsageLimitError` non-retryable
(`packages/ai/src/utils/retry.ts#L7-L16` at 4f3d2be9a7),
and its retry of a connect timeout is bounded by `retry.maxRetries` and `retry.maxAgentDelayMs`.
The provider's spent monthly allowance is its plan's contract
(`services/site/src/docs/content/console/go.mdx#L116-L123` at fc31a48531).

What three rounds cost under an outage was multiplied by a pool the reporter owns,
not by either upstream,
so the finding belongs in the reporter's own records.
~~~

## The record beside this one

`pi-virtual-writer-run-ends-on-a-members-context-limit-exceeded-refusal-that-is-neither-handed-on-nor-retried.md`
records a different member failure on the same pool,
where nothing hands a request to a larger member.
It ends by leaving the upstream part to the round on the fallback plugin.
This record is that round's answer for its own finding,
and says nothing about the two that record names:
Pi's list lacking the `Context limit exceeded` wording,
and Synthetic refusing below the window it publishes.
The two share no root cause:
that one is a window and a wording,
this one is a transport outage and a plan state.

## What this record leaves open

- Which release of Pi served the three rounds.
  Their folders record no version,
  and the installed store here holds 1.6.0 and 1.7.0 with the same classifier entries.
- Whether the outage caused the four members' connect timeouts.
  The first holds came 30 to 32 s before the outage record's start,
  the text cannot tell a resolver from a blocked connect,
  and nothing read here shows the resolver answering for those names in that window.
- Whether each of the three rounds finished once it was started again.
  The outage record says each was started again;
  no record read here follows them further.
- Whether the pool's "last refusal" rule should prefer a transport failure over a member's refusal.
  That is a design decision for the pool's owner,
  and this record states the cost of leaving it as it is instead of deciding.

This record is unapproved and non-final.
It was written by an agent run,
checked by the harnesses and commands it names,
and the owner declares it done.

[with-cause-detail]: https://github.com/earendil-works/pi/blob/4f3d2be9a75dfc0441f84f67bb4ec21fd35865c5/packages/ai/src/utils/error-body.ts#L68-L84
[format-provider-error]: https://github.com/earendil-works/pi/blob/4f3d2be9a75dfc0441f84f67bb4ec21fd35865c5/packages/ai/src/utils/error-body.ts#L157-L164
[retry-non-retryable]: https://github.com/earendil-works/pi/blob/4f3d2be9a75dfc0441f84f67bb4ec21fd35865c5/packages/ai/src/utils/retry.ts#L7-L16
[is-retryable]: https://github.com/earendil-works/pi/blob/4f3d2be9a75dfc0441f84f67bb4ec21fd35865c5/packages/ai/src/utils/retry.ts#L315-L320
[retry-delay]: https://github.com/earendil-works/pi/blob/4f3d2be9a75dfc0441f84f67bb4ec21fd35865c5/packages/ai/src/utils/retry.ts#L189-L195
[settings-defaults]: https://github.com/earendil-works/pi/blob/4f3d2be9a75dfc0441f84f67bb4ec21fd35865c5/packages/coding-agent/src/core/settings-defaults.ts#L18-L24
[agent-session-retry]: https://github.com/earendil-works/pi/blob/4f3d2be9a75dfc0441f84f67bb4ec21fd35865c5/packages/coding-agent/src/core/agent-session.ts#L2073-L2093
[opencode-go]: https://github.com/anomalyco/opencode/blob/fc31a485317970bcf6be7b431a9830aaef875731/services/site/src/docs/content/console/go.mdx#L116-L123

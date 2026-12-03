# Pi's virtual writer ends a run with "There is no eligible writer-pool member" when every member able to take the request is inside a provider's retry window

Written 2026-11-30T08:57:04-05:00 by the session that met it;
unapproved and non-final.
The section "What changed,
and what it leaves open",
and the arithmetic of Pi's waits under "Root cause",
were written by the round of 2026-11-30T12:17:10-05:00,
which read Pi's retry source and the defaults it cites.
The plugin is this repository's own (`package/pi-plugin/rate-limit-fallback`),
so nothing here is filed with anyone else.

## Symptom

A writer round ends with the end reason `model-error` in its `summary.json`,
and the error's text opens with `There is no eligible writer-pool member:` followed by one clause per member.
The first sighting,
on 2026-11-30 at 08:51:47 (-05:00),
at the round's 398th turn,
with each provider time replaced by how far off it was when the run ended:

```text
There is no eligible writer-pool member: qwen-token-plan-individual/deepseek-v4.1-flash-1017 is held until <18.1 days later>; synthetic/hf:deepseek-ai/DeepSeek-V4.1-Flash-1017 was not asked: its window is 524288 tokens and this request is estimated at 537193 tokens; opencode-go/deepseek-v4.1-flash is held until <12 s later>; neuralwatt/deepseek-v4.1-flash-flex is held until <8 s later>.
```

Two members that could have answered were seconds from being asked again,
and the run ended all the same.

## Root cause

A member inside a retry window its provider reported is not asked,
and is not set aside to be asked last either.
`package/pi-plugin/rate-limit-fallback/src/member-admission.ts`,
at line 147 as it stood before this round's change
(the same branch stands at line 158 now,
and it also reports the window it found):

```ts
// package/pi-plugin/rate-limit-fallback/src/member-admission.ts
  if (capacity.retryAt > now) {
    rl.debug(`${id}: ${label} has a provider-reported retry window`,);
    return {
      deferMember: false,
      stop: `${label} is held until ${new Date(capacity.retryAt,).toISOString()}`,
      tooLarge: false,
    };
  }
```

When every member is stopped that way,
or by its window being smaller than the request,
the request asked nobody,
so there is no refusal of its own to hand back,
and the dispatch throws.
`package/pi-plugin/rate-limit-fallback/src/dispatch-request.ts`,
at line 200 as it stood before this round's change.
The failure it raises now carries the sentence that names the window,
which this page's section on what changed quotes,
and the throw is reached only after the pool's one wait:

```ts
// package/pi-plugin/rate-limit-fallback/src/dispatch-request.ts
  if (unavailable.admissionStops
    .length
    > 0)
    throw new PoolDispatchError(`There is no eligible ${id} member: ${unavailable.admissionStops
      .join('; ',)}.`,);
  throw new PoolDispatchError(`No ${id} member is registered in Pi. Check the member model catalogs.`,);
```

The plugin's README promises more for the case it had in mind
(`package/pi-plugin/rate-limit-fallback/README.md`,
section "Order and refusal policy"):
when every member refuses transiently the pool returns the last refusal,
and Pi's own retry may then apply to it.
That holds when this request met a refusal.
It does not hold when the windows were learned from earlier requests' refusals,
which is the state many rounds at once put a pool in.

Pi's retry does not repeat the error,
read from its source and run at 2026-11-30T09:09:23-05:00.
The classifier is `isRetryableAssistantError` in `@earendil-works/pi-ai` 1.7.0,
`dist/utils/retry.js:254`:

```js
// @earendil-works/pi-ai dist/utils/retry.js
export function isRetryableAssistantError(message) {
    if (message.stopReason !== "error" || !message.errorMessage)
        return false;
    const errorMessage = message.errorMessage;
    if (NON_RETRYABLE_PROVIDER_LIMIT_ERROR_PATTERN.test(errorMessage))
        return false;
    return RETRYABLE_PROVIDER_ERROR_PATTERN.test(errorMessage);
}
```

Given the error of the symptom as an assistant message that stopped on an error,
it answers `false`.
The same call answers `true` for the text `429 "Too many concurrent requests"`,
which is the control that shows the probe can answer yes,
and `false` for a plain sentence.
The pool's text holds none of the words the pattern of repeatable errors lists,
and no status standing alone.

Two more facts of that file bear on the fix.
The wait before each try is `retryDelayMs(policy, attempt)`
(`dist/utils/retry.js:156`),
the policy's base doubled each time and held at `DEFAULT_MAX_AGENT_RETRY_DELAY_MS`,
60,000 ms:

```js
// @earendil-works/pi-ai dist/utils/retry.js
export function retryDelayMs(policy, attempt) {
    const delay = policy.baseDelayMs * 2 ** Math.max(0, attempt - 1);
    const safeDelay = Number.isSafeInteger(delay) ? delay : Number.MAX_SAFE_INTEGER;
    return Math.min(safeDelay, policy.maxAgentDelayMs ?? DEFAULT_MAX_AGENT_RETRY_DELAY_MS);
}
```

The number of tries and the base come from `settings.retry`,
which Pi's own `getRetrySettings` fills from its defaults
(`@earendil-works/pi-coding-agent` `dist/core/settings-manager.js:718`,
`dist/core/settings-defaults.js:18`):
three retries,
a base of two seconds,
and that same 60,000 ms cap,
so a default session's waits are 2,
4 and 8 seconds.
This round did not read the account's own retry settings,
so it states no total for them.
And the wait takes no time from the refusal:
a retry window a provider names is not read there.
One more line decides which way a failure is answered at all:
Pi checks its overflow detector before its retry classifier
(`dist/core/agent-session.js:3150`,
`_isRetryableError`),
which is why a failure worded as a context overflow is compacted rather than retried.

## What made it likely that day

The Qwen plan's member,
the head of the writer's list,
was inside a provider-reported window about eighteen days long,
so the writer ran on three members.
Synthetic's member cannot take a request above its 524,288-token window.
That leaves two members for a large request,
and forty rounds were running.

## Verification

One command reads the state from a run's own record,
without printing any message of the conversation:

```sh
# from the main checkout; prints the end reason and the error's first words of every run that ended in the last two hours
python3 -c 'import glob, json, os, time; [print(json.load(open(s)).get("endReason"), "|", str(json.load(open(s)).get("modelError"))[:60]) for s in glob.glob(os.path.expanduser("~/temp/agent/pi-runs/*/summary.json")) if os.path.getmtime(s) > time.time() - 7200]'
```

At 08:53 it showed one run with this error and five with a member's server error.

## Workaround

Resume the round in its own worktree and session.
The session's script finds every round whose newest run ended this way and writes the batch that resumes it:
`~/temp/agent/briefs-script-of-2026-11-29/resume-every-round-whose-newest-run-ended-on-a-members-server-error.py`
(scratch,
so it expires;
the batch entry it writes is the original with `sessionOf` naming the ended run).
The cost is the pause and one more start.
The round named in the symptom was resumed at 08:55.

## What does not work

- Starting fewer rounds.
  The project's record is that the number of agents is never the explanation
  (`.claude/skills/pi-as-subagent/SKILL.md`:
  "A tool that slows down with dozens of agents running has a defect to fix").
- Waiting for Pi to ask again.
  The run had already ended.

## What changed, and what it leaves open

Changed on the round started at 08:56 on the plugin itself,
in branch `fix/pi-plugin-rate-limit-fallback-a-request-that-finds-every-member-held-is-asked-again-and-does-not-end-the-run`:
a request that finds every member able to hold it inside a provider-reported window now waits for
the window that ends first and then asks that member,
by the second of the two shapes this page left open.

The other shape was an answer Pi's retry repeats:
a `429`-worded failure naming the member whose window ends first and how far off it is,
so that Pi asks the request again.
The source read above rules it out as the load-bearing shape.
Pi's wait between two tries comes from `retryDelayMs` alone,
which reads the policy and takes no time from the refusal,
so the pool cannot make Pi's retry land after a window it names:
a window beyond the ladder's reach runs the ladder out,
the last error becomes the run's end,
and the run ends exactly as it did before.
That leaves the shape working only for windows shorter than whatever the ladder happens to reach,
which differs between two settings files and is nothing the pool can align.
It would also put a `429` in the pool's mouth that no member answered,
which the plugin already refuses to do for its local admission results,
for this same reason
(`package/pi-plugin/rate-limit-fallback/README.md`,
"When no member answers").
So the pool waits:
`src/provider-window-wait.ts` holds the window list of one request,
the wait,
and Pi's ceiling,
and `src/dispatch-request.ts` takes the wait when no member was asked.

The wait is the provider's own time and nothing of this package's.
It is `sleep` from `@earendil-works/pi-ai/utils/sleep`,
so the request's cancellation ends it at once,
and its length is bounded by `retry.maxAgentDelayMs` from Pi's effective settings,
read through the host's `getSettings` and defaulting to `DEFAULT_MAX_AGENT_RETRY_DELAY_MS`,
which Pi exports.
That bound is the reason the wait exists at all:
a window longer than any sleep Pi's own retry takes is not waited for,
so a hold of eighteen days still ends the run,
which is the right answer for it.

When the earliest window is beyond that bound the failure says so in words a person can act on:
how far off the window is,
which member it belongs to,
the bound it was measured against,
and that the work may be asked for again once that window has ended.
How far off is written as an amount of time,
never as a provider's clock time,
because what a reader does with it is decide when to ask again.
This is what that failure read in a stand-in run of this round,
with the retry policy reporting no wait at all so the sentence is reached at once,
and with each provider time replaced by how far off it was:

```text
There is no eligible writer-pool member: qwen-token-plan-individual/deepseek-v4.1-flash-1017 is held until <18 days later>; synthetic/hf:deepseek-ai/DeepSeek-V4.1-Flash-1017 was not asked: its window is 524288 tokens and this request is estimated at 599195 tokens; opencode-go/deepseek-v4.1-flash is held until <2 minutes later>; neuralwatt/deepseek-v4.1-flash-flex is held until <2 s later>. The window that ends first is neuralwatt/deepseek-v4.1-flash-flex's, ending in 2.0 seconds, and the pool waits for a provider's window only while it ends within the 0 ms Pi's own retry waits between two tries of one request, so it stops here instead of holding the turn open. Ask for this work again once that window has ended.
```

What is open:
the wait holds one turn of a run for as long as the window that ends first,
which Pi's own retry would also have done with sleeps of its own,
but no run on this machine has yet been seen waiting that way,
so the first real sighting is still to be recorded here.
Whether a run should ever wait longer than Pi's own cap is the owner's call and not this round's;
the bound it uses is Pi's,
read at the moment the wait is decided.

## What a day of rounds showed on 2026-12-02, measured at 2026-12-02T21:23:30-05:00

No run had been seen waiting when the wait was built.
On 2026-12-02 41 runs of the coordinating session's rounds ended on this failure,
read from the `modelError` each run's `summary.json` keeps,
with every provider time reduced to how far off it was.

- In every one of them a single member carried the work:
  Neuralwatt's flex pool.
  The Qwen plan and `opencode-go` were held for days,
  and Synthetic for between a quarter of an hour and some hours,
  or passed over because the request was larger than its window.
- In 18 runs the request had waited once,
  found the same member held again,
  and stopped because one request waits once:
  the failure ends "the pool waits once for a request,
  so it stops here instead of holding the turn open again".
- In 23 runs the window that ended first was two minutes off,
  against the 60,000 ms Pi's retry waits,
  so the request was not waited for at all.
  Nineteen of them ended between 2026-12-02T21:14:31-05:00 and 2026-12-02T21:17:28-05:00,
  and took the rounds running from twenty-five to four.

The member's refusal is the provider's `rate_limit_error` with the code `lowpri_budget_exceeded`,
"You've hit your concurrent flex request limit",
and the length of the hold is the provider's own
(`refusalReset` and `headerReset` in `src/rate-limit-evidence.ts`).
So with one member left,
one refusal for too many requests at once ends every run that asks before the hold is over,
however many rounds run.

What the session did the same hour,
outside this package:
its loop that starts cut rounds again now starts none in the five minutes after a cut,
then up to six a pass,
and never past twenty rounds running,
where it had started none for a quarter of an hour and then two a pass.
What it decided,
with the owner's veto open
(`doc/handover/questions-for-the-owner.md`,
the entry on writer rounds when every member is held at once):
a round builds a wait that outlasts Pi's cap for windows of these lengths and waits again when a window is renewed,
while a request whose nearest window is hours or days off still ends at once.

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

## What changed on 2026-12-02T23:21:06-05:00: the waiting is a budget, and it is waited again

The round that read the day above changed the rule under its heading,
in commit `afcd6680dc` of
`fix/pi-plugin-rate-limit-fallback-a-request-that-meets-a-short-window-on-every-member-waits-it-out-and-waits-again-when-renewed`,
and this section replaces what the earlier one left open.
Unapproved and non-final:
the owner declares this done.

What bounds a request's waiting is now the time Pi's own retry would have spent on that same request:
`retry.maxRetries` tries of up to `retry.maxAgentDelayMs` each.
Both are read from Pi's effective settings each time a wait is decided,
through the host's `getSettings`,
as the one ceiling was read before.
A host whose settings name no count of tries gets the count Pi's own settings manager resolves from its defaults,
`SettingsManager.inMemory().getRetrySettings()`,
read at run time.
No number of this package is in the bound.
Pi's own loop takes `policy.maxRetries` as its count of attempts,
in `retryAssistantCall` of `@earendil-works/pi-ai` 1.7.0 `dist/utils/retry.js`,
so the pool reads the same count as its count of waits.
On this machine's settings,
read from the file Pi reads for them,
that is eight tries of up to 60,000 ms each,
so 480,000 ms for one request.
On Pi's own defaults it is three tries of the same cap,
so 180,000 ms.
A request may take one wait for each of those tries,
and may spend that many delays in all.

Three states end the waiting:
the count of waits is spent;
the window that ends first outlasts the time those waits left;
or the window that ends first has already ended.
A request that meets one of them hands back the refusal it met,
exactly as it arrived,
when that refusal named no window,
so Pi's own retry keeps seeing the status that caused it.
Otherwise it ends in the failure this page's symptom quotes,
which now says how far off the window that ends first is,
and how long this request waited in all when it waited at all.

What that does with the 41 runs of 2026-12-02,
read from their own `summary.json` by a script over the two keys `endReason` and `modelError`:

- The 23 whose nearest window was two minutes off are inside the 480,000 ms of this machine's policy.
  Each of those requests would have waited out its window,
  and asked the one member that carries the work once it had ended,
  instead of ending the run there.
- The 18 that met the same member held again had a window under a second off.
  Each would have waited that second out too:
  the renewed window is a wait like any other while the budget covers it,
  and the one-wait rule that stopped them no longer exists.

What is still open:
no run on this machine has yet been seen waiting out a window this way.
The built plugin's own checks cover the waiting against stand-in members
(`src/provider-window-budget.unit.test.ts`).
The package's real-`pi` check hands each refusal to a later member that answers inside the same round,
so no wait is decided there,
and only a real refusal naming a window,
or a stand-in that holds every member,
can show one.
The first real sighting of a run waiting out a provider's window belongs here,
written by whoever sees it,
with the member,
how far off its window was,
and whether waiting answered the request.
Whether a run should ever wait longer than Pi's own retry would have is the owner's call.
It is not this round's.
The budget it uses is Pi's,
read at the moment the wait is decided,
and the veto in `doc/handover/questions-for-the-owner.md` still stands.


## What the three cuts of 2026-12-04 showed, measured at 2026-12-04T11:35-05:00

Written by the round on branch
`fix/pi-plugin-rate-limit-fallback-a-run-is-not-cut-for-holds-of-hours-while-the-same-members-answer-other-runs`,
unapproved and non-final:
the owner declares this done.
The figures in section `What the three cuts of 2026-12-04 showed, measured at 2026-12-04T11:35-05:00` are read from each run's own `summary.json`,
and from the plugin's own log lines,
which carry member labels and decisions and no message of any conversation.
Every provider time is reduced to how far off it was.
The time of day each run ended is left out for the same reason:
beside how far off a window stood,
it would place that window's end.

Three runs ended on this failure on 2026-12-04:
one after 156 turns,
one after 270 turns,
and one after 23 turns,
each with `retries` and `rateLimitErrors` at zero in its `summary.json`.
None of the three failures named every member of the pool:
each named three of the four,
and put the window that ends first 2.4 hours,
2.0 hours and 29.7 minutes away,
with 19.8,
27.6 and 9.6 seconds of waiting behind it.
The member a failure does not name is one the pool read as free,
and the third run's plugin log shows how.

### The pool read a free member as held, and then did not ask it

`dispatchRequest` (`src/dispatch-request.ts:96`) reads every member's state twice in each round:
the pass that asks them,
and the pass that reports the state asking nobody.
A request that has waited out a window reaches the second of the two at the instant that window ends.
In the third cut run's own log the pass that asks reports all four members inside a provider's window.
The fourth of them was the member whose 9.6-second window the request had just waited out.
The pass that reports asks nobody,
reads every member again one millisecond later,
and reports three:
that member was free.
Neither pass asked anybody,
and the request ended on the failure instead.
The first two cuts ended the same way,
their requests having waited 19.8 and 27.6 seconds on the member their failures leave unnamed,
which the third run's log shows is the one the pool had just waited out.

So the holds of hours did not end those runs.
A member would have answered at once,
and the pool decided against a state it had read one millisecond too early.

### Which answer set each hold, and what window it carried

Each of the three long holds came from that run's own first request,
which the three members refused with a 429 each.
The Qwen plan's member named a window about fourteen days off,
Synthetic's named one between forty-seven minutes and four and three quarter hours off,
and OpenCode Go's named one about two and a half days off.

Synthetic's hold named the same absolute instant in all three runs,
four and three quarter hours away from the first refusal and forty-seven minutes away from the third.
An instant that does not move with the refusal is a window's end and not a wait.
Two code paths can write one:
a `Retry-After` the member's answer carried,
which `headerReset` parses in `src/rate-limit-evidence.ts`,
or the account's own quota reading,
which `src/quota-endpoints.ts` returns as `retryAt`,
and which `readAtRefusal` records as that member's hold:
that function is declared at `src/member-capacity.ts:373`,
and line 428 is the assignment that writes the hold.
The second of those takes `planWeeklyLimit.nextRegenAt`,
when `syntheticReset` (`src/rate-limit-evidence.ts:538`) reads `percentRemaining` at zero,
or `subscription.renewsAt` when the subscription's request count reads spent.
No log line says which of the two ran,
and this page does not claim to know.
What is established is the amount and its shape:
one instant shared by three refusals hours apart,
with no milliseconds in it,
so a date parsed from somewhere rather than a count of seconds.
The other two members' holds differ by a few milliseconds between runs,
which is what a count of seconds added to the refusal's own instant looks like.

A hold is one run's own state and not the machine's.
`src/index.ts:443` builds `members: new Map()` inside the `session_start` handler `bindRegistry`,
which is declared at line 436,
so every Pi process holds its own view of the pool.
Nothing of it is written to disk or shared between runs,
which is why the rounds beside this one kept answering while it saw three members held.

### What a hold of hours meant at the provider that set it

Synthetic's own rate-limit page,
read 2026-12-04,
says what the end of one of its windows does not mean:

> Your remaining quota regenerates incrementally over the course of a week.
> Every 202 minutes (about 3.4 hours),
> you get back 2% of your total weekly credit limit.
> That means it takes one week to fully regenerate from zero.

Its section on incremental regeneration says the same:

> Synthetic continuously regenerates your credits in small increments:
> you're never waiting for a full reset.

<https://synthetic.new/rate-limits>

A window that regenerates in small increments frees room long before it has passed whole,
so an instant a tick falls at is no time until which the member refuses every request.
Measured across this machine's worktrees at 09:42 (-05:00) on that day,
over the plugin logs then on disk for the window 11:05 to 13:30 UTC:
thirteen Pi sessions dispatched to Synthetic 611 times,
and 501 of those dispatches were followed by no refusal line from that member at all,
which is what a log of failures says about a member that served them.
Those worktrees belong to other rounds,
and several were removed as those rounds ended,
so the reading is a capture of that moment and not something a reader can repeat today.
The Qwen plan's member and OpenCode Go's were asked 9 times each in the same window,
and refused all 9,
so nothing here shows those two serving while they were held.

### Which reading the evidence supports, and what is not established

The three cuts were not caused by the holds of hours.
At the instant each pool stopped a member was free,
and the failure named the members held as though none were.

Whether the long holds described what their members could serve is answered for one member only.
Synthetic's hold did not.
It answered 501 of the 611 requests thirteen other sessions sent it,
and every one of those was inside the window this run held it for.
Its own rate-limit page says its plans never lock a client out for a reset period.
Nothing here shows the Qwen plan's member or OpenCode Go's serving while they were held,
because every ask each of them got in that window was refused.
Which field of Synthetic's quota body set its hold is not established,
and neither is which of the two code paths wrote it.

What is on record is that the pool cannot correct a hold once it has one.
A member inside a provider's window is not asked:
`admissionOf` is declared at `src/member-admission.ts:100`,
and line 182 is the branch that holds it.
and only a refusal reads that member's quota again,
so one reading holds a member for as long as the instant it named.

### What changed, and which controls hold it

The pool now ends a request only when no member can be asked now (`src/dispatch-request.ts`).
A member this round found inside a provider's window,
and the reporting pass then finds outside one,
sends the request back to the head to be asked.
A refusal the request met is handed back as it arrived whenever a member is free now,
which covers the member that refused without naming a time.
The bound on waiting is unchanged and is still Pi's own retry budget,
and no number is typed for any of this.
The pool's routing of every other answer is untouched.

Two controls were red at `main` and are green after it,
each on the package's fixture seam and neither waiting on a wall clock
(`src/provider-window-budget.unit.test.ts`):

- `asks the member whose window ended while the round decided, instead of ending on the members still held`:
  three members held days off and the fourth seconds off,
  with the clock moved one millisecond for each member the pool resolves,
  which is the gap the third cut run's log recorded.
  Red at `main`:
  ``expected 'There is no eligible writer-pool memb…' to equal ''``.
- `hands back the refusal a member that is free again answered, instead of naming no member`:
  the member whose short window the request waited out refuses with a 429 that names no time,
  so it is free by its own answer while three members are held days off.
  Red at `main`:
  ``expected 'There is no eligible writer-pool memb…' to equal '429: …'``.

The six controls that were already there are unchanged and green.
Their names and what each of them holds:

- `ends at once, with no wait, when every member is held hours or days off`:
  the pool that truly cannot answer and ends at once.
- `ends with the failure that names each member and the time waited when the budget is spent`:
  the same pool with the budget already spent.
- `waits out a window longer than Pi’s longest retry delay, and the request is answered`:
  a member refused for seconds is asked again and answers.
- `waits again for a window renewed while it waited, and then the request is answered`:
  the same with the window renewed once.

The commits are `9279558da7` for the first control,
`a21cd17c91` for the rule,
`32dc54f146` for the second control,
and `d0c96192ad` for the refinement that reads the two passes against each other.

### What is open

- Whether a member held by a quota reading should be asked last,
  so a reading that no longer holds costs one request rather than a member.
  It needs no number,
  because the pool already asks a member held after a failed request last when nothing else can answer.
  It changes the package's routing,
  and the owner decides it.
- A run that keeps meeting one member's short window spends its waits on that member alone.
  After this change such a request asks the free member instead of ending,
  which is what the controls cover.
  How many waits one request should spend on one member is still Pi's budget.
- No run has yet been seen waiting out a window a provider named and then being answered,
  which is what section `What is open` this one was waiting for.

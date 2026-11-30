# A run on Pi's virtual writer ends on one member's `400 "Context limit exceeded"`, because nothing hands the request to a larger member and Pi 1.7.0 does not read that wording as an overflow

Unapproved and non-final.
Written 2026-11-29T22:22:56-05:00 by the coordinating session from the runs' own files and the installed sources.
The owner has not declared it complete.
Open:
which three rounds are started for;
links to the selections in Pi's repository;
and the upstream decision.
The driver's own part landed in commit `41e87033c7`
(2026-11-29T23:42:30-05:00),
and the section "The driver ends the run" says what it does now.

## Symptom

A round stops in the middle of its work with nothing wrong in its worktree.
Its `summary.json` says:

```text
"endReason":"model-error", "modelError":"400 \"Context limit exceeded\"", "modelErrorAttempts":1
```

and its feed ends:

```text
assistant        400 "Context limit exceeded"
compaction_start {"type":"compaction_start","reason":"threshold"}
compaction_end   {"type":"compaction_end","reason":"threshold", ...}
settled
exit
```

Three rounds ended so on 2026-11-29,
at 20:54,
21:18 and 22:00 (-05:00),
after 273,
260 and 338 turns.

## Root cause

Four things in a row,
each in a different layer.

### The member refuses below the window it is registered with

The refusing member was `synthetic / hf:deepseek-ai/DeepSeek-V4.1-Flash-1017` both times read,
registered with a window of 524,288 tokens.
It refused requests the router had counted at 513,994 and 519,384 input tokens.
In one session it answered a request it reported as 514,915 prompt tokens two minutes before it refused the next.
So what it can take as input is less than the window it publishes,
most likely because the answer's room counts against the same window;
that reading is an inference and is not measured.

### The router admits by input alone and does not hand a size refusal on

`package/pi-plugin/rate-limit-fallback/README.md`,
section "What the router knows of a request's size":
"No margin sits between that estimate and a member's window."
and
"A member's window holds the request's input and its answer together,
and the router compares only the input:".
The router hands a request to the next member for a 429,
for a 503 or Cloudflare's 520 to 526,
and for a member it could not reach
(`src/rate-limit-evidence.ts`);
a 400 for size is none of those,
so it goes up to Pi as the turn's error,
although `opencode-go` had answered a request of 518,872 tokens in the same minute
and the head member's window is 1,000,000.

### Pi 1.7.0 does not know this wording

The same README says a wrong estimate
"ends in the member's own rejection,
which Pi recovers from under a virtual selection by compacting and retrying the turn once."
Pi does that only for an error text on its list,
`@earendil-works/pi-ai` 1.7.0,
`dist/utils/overflow.js`.
The nearest entries:

```js
// @earendil-works/pi-ai 1.7.0, dist/utils/overflow.js
/context window exceeded/i, // LiteLLM pre-call check (ContextWindowExceededError)
/context[_ ]length[_ ]exceeded/i, // Generic fallback
/too many tokens/i, // Generic fallback
/token limit exceeded/i, // Generic fallback
```

`Context limit exceeded` matches none of them.
So in `@earendil-works/pi-coding-agent` 1.7.0,
`dist/core/agent-session.js`,
`explicitOverflow` is false:

```js
// @earendil-works/pi-coding-agent 1.7.0, dist/core/agent-session.js
const explicitOverflow = assistantMessage.stopReason === "error" && isContextOverflow(assistantMessage);
const contextOverflow = sameModel &&
    ((explicitOverflow && assistantRetainedForExplicitRecovery) ||
        (assistantUsageMatchesProjection && isContextOverflow(assistantMessage, contextWindow)));
```

and Pi falls through to

```js
// the same file
// Case 3: threshold compaction without retry.
// For error messages or all-zero usage messages, estimate from the last valid response.
```

It measures the transcript against the window of the member that answered,
finds it over that member's threshold,
compacts,
and does not ask the turn again.

### The driver ends the run

What stood when this was written,
2026-11-29T22:22:56-05:00:
`package/pi-shared/subagent-driver/src/retries-of-a-model-error.ts` filed this under the kind another attempt cannot fix,
"Everything else,
such as a missing key,
an unknown provider or model,
a context overflow,
or an abort the coordinator asked for:
another attempt cannot fix it."
Pi had just compacted,
so another attempt would have been asked with a small transcript.

What the driver does now,
since commits `41e87033c7` and `01ac83e2dc`:
a refusal for size is the kind `refused-for-size`,
read before the status the text starts with,
and the driver reads the run's own events beside it.
An assistant message that ended in an error,
a compaction that started after it and finished with a result,
and nothing asked since,
is a refusal for size Pi compacted the transcript after,
and the driver asks the session to go on once with a prompt that says what happened and asks for nothing new
(`askToGoOnAfterARefusal` and `promptThatSendsTheSessionOn` in
`package/pi-shared/subagent-driver/src/asking-a-session-to-go-on-after-a-refusal.ts`,
and `package/pi-shared/subagent-driver/README.md`,
"The driver's ask after a refusal for size").
A compaction that failed,
was aborted,
or never came keeps the ending above,
because the request a new attempt builds is the one that was refused.
A session that meets the same refusal again ends the run,
and its `summary.json` names the refusal and the compaction in `asksToGoOn` and `askToGoOnProblem`.
The router's part and Pi's own overflow list are untouched by those commits.

## Verification

Versions:
`@earendil-works/pi-coding-agent` and `@earendil-works/pi-ai` 1.7.0,
as installed under `package/agent-harness-shared/advisor/node_modules`.

Each run's `summary.json` names its Pi session file.
Read for the member,
the stop reason and the token counts only,
never a message's text,
the last answers of the two sessions were:

```text
round ended 22:00 (times in UTC)
02:58:51 | opencode-go / deepseek-v4.1-flash                   | toolUse | prompt tokens reported 518040
02:59:42 | opencode-go / deepseek-v4.1-flash                   | toolUse | prompt tokens reported 518872
02:59:51 | synthetic / hf:deepseek-ai/DeepSeek-V4.1-Flash-1017 | error   | 400 "Context limit exceeded"
03:00:22 | compaction, tokens before 519384
answers by member: synthetic 199, opencode-go 125, neuralwatt flex 14

round ended 21:18 (times in UTC)
02:15:39 | synthetic / hf:deepseek-ai/DeepSeek-V4.1-Flash-1017 | toolUse | prompt tokens reported 514915
02:16:14 | opencode-go / deepseek-v4.1-flash                   | toolUse | prompt tokens reported 513619
02:17:26 | synthetic / hf:deepseek-ai/DeepSeek-V4.1-Flash-1017 | error   | 400 "Context limit exceeded"
02:18:14 | compaction, tokens before 513994
answers by member: synthetic 146, opencode-go 106, neuralwatt flex 8
```

What works:
every request below about 514,000 tokens,
on every member;
requests of 518,000 tokens on `opencode-go`.
What fails:
a request of 514,000 to 519,000 tokens that the router gives to Synthetic's member.

## Workarounds

Not verified yet:
starting the round again from its session
(the batch field `sessionOf`).
The transcript is already compacted,
so the first request is small.
The first try at it,
at 22:12:45,
did not start:
the batch gave `sessionOf` a whole path where the launcher wants the run folder's name,
so the launcher looked for the summary under a path made of both and stopped with `SessionFileUnreadableError`.
With the name alone the same round was started again at 22:35:00.
It costs what the compaction's summary lost.

## What does not work

- Waiting for Pi's own recovery.
  It runs only for the wordings on Pi's list.
- Typing a smaller window for Synthetic's member,
  or a margin.
  The owner,
  2026-11-29:
  "Nothing should manually set context limits to a number.
  I consider that a code smell."
  A typed number is also wrong the day the provider changes its limit.
- The virtual writer as it stands.
  The owner asked:
  "Shouldn't the virtual model deal with it automatically?"
  It should,
  and its own README says it does;
  the route it relies on does not run for this member.

## Upstream filing decision

Not made.
Two things would be upstream's:
Pi's list has no entry for `Context limit exceeded`,
and Synthetic's member refuses below the window it publishes.
No tracker was searched,
no constraint walked,
nothing filed.
The round on the fallback plugin takes this part;
filing anything is the owner's decision.

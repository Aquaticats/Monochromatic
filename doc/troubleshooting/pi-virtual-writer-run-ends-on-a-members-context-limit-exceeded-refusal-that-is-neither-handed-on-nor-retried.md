# A run on Pi's virtual writer ends on one member's `400 "Context limit exceeded"`, because nothing hands the request to a larger member and Pi 1.7.0 does not read that wording as an overflow

Unapproved and non-final.
Written 2026-11-29T22:22:56-05:00 by the coordinating session from the runs' own files and the installed sources,
extended 2026-11-30T00:52:11-05:00 with the source citations,
the upstream searches,
the constraint audit and a prototype,
and extended again with the driver's own part,
which landed in commit `41e87033c7`
(2026-11-29T23:42:30-05:00).
The owner has not declared it complete.
Open:
the upstream decision,
which is the owner's.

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

Four rounds ended so on 2026-11-29 and 2026-11-30,
at 20:54,
21:18,
22:00 and a fourth,
after 273,
260 and 338 turns in the three read in full.
Every one of them was mid-work,
and each had another registered member that could have held the request:
in the rounds read in full,
`opencode-go` answered a request the router counted at 518,872 tokens in the minute the refusing
member refused one counted at 519,384.

The wording's shape is the provider's,
not Pi's:
a body that is a JSON string rather than an object
survives the `openai` SDK's `${status} ${JSON.stringify(error)}` and reaches the assistant record with
its quotes intact
(`doc/captures.md`,
"Synthetic's size refusal,
quoted form").

## Root cause

Four things in a row,
each in a different layer.

### The member refuses below the window it is registered with

The refusing member was `synthetic / hf:deepseek-ai/DeepSeek-V4.1-Flash-1017`,
registered with a window of 524,288 tokens.
It refused requests the router had counted at 513,994,
519,384 and 523,810 input tokens.
In one session it answered a request it reported as 514,915 prompt tokens two minutes before it refused the next,
and in the same sessions `opencode-go` and `neuralwatt` members answered requests above 500,000 prompt tokens.
So what it can take as input is less than the window it publishes.

What the published number counts is the provider's statement,
and the provider does not state it for input alone.
Synthetic's model listing publishes two fields per model,
`context_length` and `max_output_length`,
and its prose describes neither as excluding the other
(`https://dev.synthetic.new/docs/openai/models`;
that page is a single-page app that rewrites the fragment before scrolling,
so there is no stable text fragment to cite,
and the fields are quoted here instead):

```text
"context_length": 524288,
"max_output_length": 65536,
```

The reading that the answer's room counts against the same window is an inference,
consistent with Pi's own `clampMaxTokensToContext` reserving output room out of `contextWindow`,
and it is not measured:
the four refusals carry no usage figure of their own,
and no request was sent to that member at a size between the largest it answered and the smallest it refused.

### The router admits by input alone and does not hand a size refusal on

`package/pi-plugin/rate-limit-fallback/README.md`,
section "What the router knows of a request's size",
said at the time:
"No margin sits between that estimate and a member's window."
and "A member's window holds the request's input and its answer together,
and the router compares only the input:".
The router handed a request to the next member for a 429,
for a 503 or Cloudflare's 520 to 526,
and for a member it could not reach
(`src/rate-limit-evidence.ts`);
a 400 for size was none of those,
so it went up to Pi as the turn's error.

### Pi 1.7.0 does not know this wording

The same README said a wrong estimate "ends in the member's own rejection,
which Pi recovers from under a virtual selection by compacting and retrying the turn once."
Pi does that only for an error text its own detector reads,
`isContextOverflow` in `packages/ai/src/utils/overflow.ts`
(`https://github.com/earendil-works/pi/blob/fb0fe823539f6d04850f6e34748c01f01f212e1f/packages/ai/src/utils/overflow.ts#L63`,
the generic fallbacks).
The three nearest entries,
and the OpenAI wording beside them:

```js
// packages/ai/src/utils/overflow.ts, v1.7.0, L44 and L63-L65
/exceeds the context window/i, // OpenAI (Completions & Responses API)
/context[_ ]length[_ ]exceeded/i, // Generic fallback
/too many tokens/i, // Generic fallback
/token limit exceeded/i, // Generic fallback
```

`Context limit exceeded` matches none of them,
and nothing in `NON_OVERFLOW_PATTERNS` excludes it either,
so the detector answers false.
Measured against the installed release rather than read:

```text
$ node probe.mjs   # installed @earendil-works/pi-ai 1.7.0, isContextOverflow
400 "Context limit exceeded"      -> false
400 Context window exceeded       -> true
400 The request was malformed     -> false
429 Too many requests             -> false
```

So in `packages/coding-agent/src/core/agent-session.ts`
(`https://github.com/earendil-works/pi/blob/fb0fe823539f6d04850f6e34748c01f01f212e1f/packages/coding-agent/src/core/agent-session.ts#L3173-L3180`),
`explicitOverflow` is false:

```js
// packages/coding-agent/src/core/agent-session.ts, v1.7.0, L3173-L3177
const explicitOverflow = assistantMessage.stopReason === "error" && isContextOverflow(assistantMessage);
const contextOverflow = sameModel &&
    ((explicitOverflow && assistantRetainedForExplicitRecovery) ||
        (assistantUsageMatchesProjection && isContextOverflow(assistantMessage, contextWindow)));
```

and Pi falls through to threshold compaction without a retry,
which the run's own feed shows as `compaction_start {"reason":"threshold"}` and no further attempt.
The same file's `sameModel` comparison is where the virtual-model route mattered:
under the pool alias Pi resolves the member's recorded model back to the selection and reaches the recovery branch,
and under a directly selected `writer-pool` it does not.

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
The driver runs from its source rather than from a built file,
so no build stands between that landing and the next run started:
the `node` a launcher starts is `src/drive-pi-subagent.ts` itself.
Those commits left the router alone,
and the router's own part landed in `d4d72a0c5a`
(the section "The plugin hands the refusal on and remembers the size (landed)").

## Verification

Versions:
`@earendil-works/pi-coding-agent` and `@earendil-works/pi-ai` 1.7.0,
as installed under `package/agent-harness-shared/advisor/node_modules`,
from tag `v1.7.0` = commit `fb0fe823539f6d04850f6e34748c01f01f212e1f` of `earendil-works/pi`.

Harnesses:

- `package/pi-plugin/rate-limit-fallback/src/size-refusal.unit.test.ts` drives the pool with the recorded text,
  with a wording Pi knows,
  with a wording neither source knows,
  and with the pool's own
  failure held against the installed `isContextOverflow` plus a variant with the phrase removed.
- `package/pi-plugin/rate-limit-fallback/src/verify-size-refusal-arms.ts` runs two real Pi SDK sessions
  over stand-in members:
  one whose member plays this refusal at the head,
  and one whose every member refuses for size.
- `package/pi-plugin/rate-limit-fallback/src/verify-stand-in-members.ts` and
  `src/verify-stand-in-member-extension.ts` hold the four writer members as stand-ins,
  so a member that answers,
  a member that refuses with a 429 and a member that refuses for size are all reachable.
- `~/temp/agent/pi-plugin-rate-limit-fallback-…-scratch/probe-overflow-readings.mjs` and
  `measure-the-output-cap-at-the-refusal-size.mjs` are the probes behind the readings quoted here;
  `keep/` holds their numbers.

Each run's `summary.json` names its Pi session file.
Read for the member,
the stop reason and the token counts only,
never a message's text,
the last answers of the two sessions read in full were:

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

### What works cleanly

- Every request below about 514,000 tokens,
  on every member.
- Requests of 518,000 tokens on `opencode-go` and above 500,000 on `neuralwatt`,
  in the same sessions.
- The recorded refusal read as a size refusal,
  after the change:
  `isSizeRefusal` returns true for it through `SIZE_REFUSAL_WORDINGS`,
  so the pool hands the request to the member after it instead of ending the turn.
- A request the pool cannot size-serve at all:
  the pool raises `RequestTooLargeError`,
  whose message the installed `isContextOverflow` answers true
  for,
  and Pi compacts and asks the turn again.

### What fails

- The same refusal on an unchanged Pi 1.7.0:
  the detector answers false,
  so a member's `400` for size is not a size refusal to Pi,
  and the turn ends on the member's error with no retry.
- A `400` whose text names no size
  (`400 The request was malformed` in the suite),
  which is control and not a failure of the reading:
  the pool ends the turn on it,
  and that arm is what shows the handoff above rests on the wording
  rather than on parsing anything that starts with 400.

### What each control shows

- Pi's own detector answered for the pool's failure text,
  and answered false once only the phrase was removed.
- The recorded wording was handed on,
  and the pool asked the member after the refusing one.
- The size the member refused was not asked of it again,
  while a smaller request still was.
- Every member refusing for size raised a failure Pi's detector reads,
  and the turn was asked again after compaction.
- A wording neither source knows ended the turn unchanged.

The `verify:extension` task prints one `PASS` line per arm;
the whole run is green on 2026-11-30T00:52-05:00.

## Verified workarounds

### The plugin hands the refusal on and remembers the size (landed)

`package/pi-plugin/rate-limit-fallback` now reads a pre-output refusal as a size refusal when the
installed `isContextOverflow` answers true for it or when its text carries a capture-backed wording
(`isSizeRefusal` in `src/rate-limit-evidence.ts`),
hands the request to the next member that can hold it,
and remembers the size the member refused,
so that size and larger are not asked of it again in the session.
When no member can hold the request,
the pool raises a failure whose text Pi reads as an overflow,
so Pi compacts and asks the turn again.
It did not take effect when it merged,
because Pi loads a plugin from a built file in the main checkout that a merge does not rebuild:
two rounds resumed at 02:14 on 2026-11-30 ended at their first request as before,
and after that built file was rebuilt at 02:16:39 the same two rounds,
resumed at 02:18,
went on,
standing at 33 and 12 turns with no error by 02:25
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Every outdated Pi plugin is rebuilt in the main checkout").

Tradeoffs:

- A wording no source knows still ends the turn.
  That is deliberate:
  the alternatives are guessing,
  or holding a copy of Pi's own list that drifts from it.
  Adding one costs a capture and one entry in `SIZE_REFUSAL_WORDINGS`.
- The learned size is per session and never widens while the session lives.
  A provider that raises its limit costs that member the requests at or above the old bound until a
  new session reads its window again,
  and nothing demotes it.
- The bound is the request's own estimate at the moment of the refusal,
  so it inherits the estimator's error.
  It is never a window,
  a margin or a number this package sets.

This fix was not in effect until the built file it is loaded from was rebuilt at 02:16:39 on 2026-11-30,
three of its own commits after it merged at 02:10:41:
see [`a-merged-change-to-a-pi-plugin-is-not-loaded-because-pi-loads-a-built-file-nothing-rebuilds.md`](a-merged-change-to-a-pi-plugin-is-not-loaded-because-pi-loads-a-built-file-nothing-rebuilds.md).

### Restarting the round from its compacted session

Measured:
the transcript is already compacted,
so the first request is small and the run proceeds.
At 22:35:00 the same round was started again from its session folder name and carried on;
the first try,
at 22:12:45,
did not start:
the batch gave `sessionOf` a whole path where the launcher wants the run folder's name,
and it stopped with `SessionFileUnreadableError` instead.

Tradeoffs:

- It costs what the compaction's summary lost.
- It does not stop the next request above the member's real bound from ending the same way,
  which is why it is a workaround and not the fix.

## What does not work

- Waiting for Pi's own recovery.
  It runs only for the wordings on Pi's list,
  and this one is not on it.
- Typing a smaller window for Synthetic's member,
  a margin,
  or a reserve.
  The owner,
  2026-11-29:
  "Nothing should manually set context limits to a number.
  I consider that a code smell."
  A typed number is also wrong the day the provider changes its limit.
  The package's own `PROVISIONAL_LIMITS` pair is Pi's fallback for a model that declares nothing,
  not a claim about any member,
  and `src/verify-provisional-limits.ts` holds it to the installed release rather than to a comment.
- Adding Pi's output cap to the admission comparison.
  Measured on 2026-11-30 through the installed `clampMaxTokensToContext`,
  at the three sizes the refusals carried:
  at 513,994 input tokens the cap is 6,198,
  at 519,384 it is 808,
  at 523,810 it is 1,
  so input plus cap is 520,192,
  520,192 and 523,811 against a 524,288-token window,
  inside it every time.
  The comparison would admit exactly what input alone admits,
  and would leave a request above the window with a cap of 1 anyway.
  It was designed,
  measured and not built.
- Keeping a copy of Pi's overflow pattern list in the plugin.
  It would have to be re-read from Pi on every release,
  and a copy that drifts from Pi's answers `true` where Pi answers `false`,
  which is the failure this record is about.
  The plugin asks the installed detector instead and adds only what a capture shows it missing.
- Raising the members' windows in the catalog.
  The other three members already publish more than this request needed,
  and Pi's window for a member is the provider's statement,
  so raising it would misreport the provider rather than fix the route.
- The virtual writer as it stood.
  The owner asked:
  "Shouldn't the virtual model deal with it automatically?"
  It should,
  and its own README said it did;
  the route it relied on does not run for this member.

## Upstream filing decision

Nothing is filed.
The draft in section `Upstream filing decision` is kept as the audit trail and must not be posted as it stands.

### The 6-constraint check

1.  Is it really upstream's fault?
   Partly,
    and the parts differ.
   The missing wording is upstream's:
   `isContextOverflow` is Pi's own knowledge of provider wording,
   and its file says a custom provider's wording belongs there
   (`packages/ai/src/utils/overflow.ts`,
    the "Custom Providers" doc block).
   The member refusing below its published window is the provider's behavior;
   Pi reports the window the provider declares,
   and only the provider can say what its `context_length` counts.
2.  Can upstream fix it?
   Yes,
    for the wording part:
   one pattern line,
    prototyped below,
    with every existing behavior unchanged.
   Nothing architectural blocks it.
   The provider part cannot be fixed upstream,
   because Pi has no reading to fix.
3.  Are they supporting this use case?
   Yes.
   The same file tells a caller whose provider returns an unrecognized wording to add a pattern or to
   check the message itself,
   which is the use case this record is about,
   and Pi carries one entry per provider wording it has been taught.
4.  Would the repo welcome our contribution?
   The policy files do not ban it;
   the tracker does not take it.
   Read on 2026-11-29:
   `CONTRIBUTING.md`,
   `.github/ISSUE_TEMPLATE/bug.yml`,
   `.github/ISSUE_TEMPLATE/contribution.yml`,
   `.github/ISSUE_TEMPLATE/package-report.yml`.
   No AI-assistance ban was found in them.
   What stands in the way is the repository's own contribution gate:
   a new issue from an account outside `APPROVED_CONTRIBUTORS` is closed automatically,
   which is what happened to issue #12625
   (`opencode-go` 400 byte-size overflow not recovered),
   and the account this project files from is not on that list
   (`gh api user --jq .login` gives `Aquaticat`;
   `grep -ci aquaticat` over the 284-line list gives 0).
   So a filing from here would be closed by a bot,
    not by a maintainer;
   that is a soft no,
    and the reason the draft stays a draft.
5.  Will they likely fix it?
   Plausible,
    not certain.
   The pattern list is actively maintained:
   its last change before this reading was 2026-11-24,
    PR #12438,
    merged.
   and comparable wordings were added the same way.
   No maintainer has declined a comparable request in the searches below,
   and there is no documented won't-fix for provider wording.
6.  Have we prototyped a minimal fix?
   Yes,
    in a disposable clone,
    at the cited commit,
    verified red before and green after.

### The prototype

Clone:
`mktemp --directory` under `${HOME}/temp/agent/`,
`gh repo clone earendil-works/pi clone -- --depth 1 --branch v1.7.0`,
`origin` left pointing at upstream with its push URL disabled,
`HEAD` at `fb0fe823539f6d04850f6e34748c01f01f212e1f`.

The change:

```diff
--- a/packages/ai/src/utils/overflow.ts
+++ b/packages/ai/src/utils/overflow.ts
@@ -61,6 +61,7 @@ const OVERFLOW_PATTERNS = [
 	/prompt too long; exceeded (?:max )?context length/i, // Ollama explicit overflow error
 	/range of input length should be/i, // DashScope / Qwen Token Plan
 	/context[_ ]length[_ ]exceeded/i, // Generic fallback
+	/context limit exceeded/i, // Synthetic: `400 "Context limit exceeded"`
 	/too many tokens/i, // Generic fallback
 	/token limit exceeded/i, // Generic fallback
 	// HTTP 413 means request-size overflow regardless of provider or body text.
```

The harness runs in the clone:
`node --experimental-strip-types probe.mjs`,
against the clone's own `packages/ai/src/utils/overflow.ts`,
with four messages and no network.

Before the change:

```text
BAD recorded Synthetic refusal: isContextOverflow=false want=true
ok  a 400 that names no size (control): isContextOverflow=false want=false
ok  a wording Pi already reads (positive control): isContextOverflow=true want=true
ok  a 429 body (control): isContextOverflow=false want=false
1 CASE(S) MOVED
```

After it:

```text
ok  recorded Synthetic refusal: isContextOverflow=true want=true
ok  a 400 that names no size (control): isContextOverflow=false want=false
ok  a wording Pi already reads (positive control): isContextOverflow=true want=true
ok  a 429 body (control): isContextOverflow=false want=false
ALL AS EXPECTED
```

The prototype adds one pattern and changes no other reading.
It is not proposed as sufficient for this project's own runs:
the plugin's handoff and learned bound answer the same request without waiting for a release.

### The searches behind the audit

`gh api search/issues`,
2026-11-29T23:10 to 23:13-05:00,
against `earendil-works/pi`:

- `"Context limit exceeded"`:
  7 results,
  none about this wording reaching Pi.
  Nearest:
  open #10885 (llama.cpp context size not detected),
  closed #12382 (`isContextOverflow` treats 429 and 5xx as overflow),
  #9602,
  #7867,
  #550,
  #7870,
  #6879.
- `"Context limit exceeded" in:body`:
  5 results,
  none matching.
- `context overflow pattern`:
  52 results,
  the closest being the pattern additions themselves.
- Issue #12625 is the same class of report from another provider
  (`opencode-go` returned a 400 byte-size overflow Pi did not recover from);
  it was closed without a fix by the new-contributor gate.
- Open pull requests matching overflow:
  #12574 (Bedrock throttling),
  which is a different failure.

### Risk to the poster

- The filing would be machine-closed on arrival,
  so the work would produce no upstream signal and a public closed issue under the project's name.
- A report whose reproducer shows a `400` at 519,384 tokens against a member published at 524,288 can
  be read as our own misconfiguration,
  since the provider's own docs do not say which part of the window input may use.
- Naming the members and their windows discloses which providers and plans this project runs,
  which is the reason the draft keeps to one provider's public wording and no model ids.
- Disclosing AI assistance is required by the skill,
  not by the repo,
  and a disclosure that the whole analysis was machine-written invites a reading of the report that
  the single-line prototype does not deserve.

### The draft, not to be filed

```markdown
Title: `isContextOverflow` does not read a provider wording that states the context limit is exceeded

Pi 1.7.0, `packages/ai/src/utils/overflow.ts`.

An OpenAI-compatible provider returns, with HTTP 400, a body that is a JSON string, and the `openai` SDK
surfaces it as `400 "Context limit exceeded"`. None of `OVERFLOW_PATTERNS` matches it, so
`isContextOverflow` answers false and `agent-session.ts` takes the threshold-compaction branch: the turn
ends on the member's error after a compaction and is not asked again.

Relevant entries today:

    /context[_ ]length[_ ]exceeded/i, // Generic fallback
    /too many tokens/i, // Generic fallback
    /token limit exceeded/i, // Generic fallback

A one-line addition reads it:

    +	/context limit exceeded/i, // <provider>: `400 "Context limit exceeded"`

Verified against v1.7.0 (`fb0fe82`) in a clone, with `isContextOverflow` called on four messages:
the recorded wording goes false to true, and three controls (`400 Context window exceeded` stays true,
a 400 naming no size stays false, a 429 body stays false) do not move.

The provider also refuses requests below the window it publishes (its model listing gives
`context_length` and `max_output_length` as separate fields), which is the provider's statement to
correct, not Pi's.
```

## Read again on 2026-12-01: the refusal is handed on, and what Pi needs in order to compact

Two rounds ended on this refusal on 2026-11-29,
at 20:54:52 and 21:18:15 local time,
and the router changed five times after them.
So a round on 2026-12-01 asked again,
from the runs' own records and the installed sources,
whether such a refusal can still end a run.
It cannot,
and the answer rests on a control rather than on reading the code.

### The body the text comes from

The runs kept the composed text and not the body,
so the body was measured against the installed `@earendil-works/pi-ai` 1.7.0 Completions adapter,
over a loopback origin,
with four candidate bodies.
`doc/captures.md`,
"Synthetic's size refusal,
quoted form",
records all four:
only a status 400 whose body is `{"error":"Context limit exceeded"}` composes the recorded text,
and a body that is the bare JSON string composes `400 status code (no body)`.
The quotes come from `JSON.stringify` of the body's `error` string
(`openai` `core/error.mjs`,
`APIError.makeMessage`).

### The control

`package/pi-plugin/rate-limit-fallback/src/size-refusal.unit.test.ts`,
"The answer as the recorded member gave it",
answers the pool through that adapter,
with the status and the body above,
so the member's answer is what Pi's adapter composed and not a text the suite typed.
The case then holds:

- the composed text is exactly the recorded 28 characters,
  so the case states the answer it replays.
- Pi's own `isContextOverflow` answers false for it,
  so the handoff is the router's work.
- the pool asks the member after the refusing one,
  and that member answers.
- the reviewer pool does the same,
  because its router is this code.
- a refusing member standing second in the order is asked past,
  which is where the runs' member stood.
- an answer in the same status and body shape whose words no reading knows ends the request at the
  member that answered,
  so the cases in section `The control` rest on the wording rather than on the status.

The suite was shown red before green for this round:
with `isSizeRefusal` returning false,
which switches off the router's reading,
eight children of that suite fail,
including both cases that answer through the adapter.
The switch was reverted before the commit and the file's own hash checked back.

### Why one run compacted and the other did not

Both runs refused at a request the member's own answer carried no usage for,
so the size is the transcript's:
506,303 prompt tokens reported by the last answer before the refusal in the 20:54 run,
and 513,994 recorded as the compaction's `tokensBefore` in the 21:18 run.
The member publishes 524,288,
and Pi's threshold for a message that names it is `contextWindow - reserveTokens`
(`shouldCompact` in `@earendil-works/pi-coding-agent` dist/core/compaction/compaction.js,
`reserveTokens` 16,384 in dist/core/settings-defaults.js),
so 506,303 does not reach it and 513,994 does.
That is why the 21:18 run's session file ends with one compaction and the other's holds none.

Neither run asked its turn again,
and the source says why:
the threshold branch compacts with `willRetry` false
(dist/core/agent-session.js,
the `_runAutoCompaction("threshold", false)` call),
while a retry comes only from the overflow branch above it.

### What Pi needs in order to compact and ask the turn again

Read from the installed source,
not inferred:

- the failure must be one Pi's detector reads:
  `stopReason` `"error"` and an `errorMessage` matching `OVERFLOW_PATTERNS`
  (`isContextOverflow` in `@earendil-works/pi-ai` dist/utils/overflow.js).
  `Context limit exceeded` matches none of them,
  which is the whole of this record's root cause.
- the message must not be older than the latest compaction entry,
  and a model that names the pool must resolve to the physical member
  (`_modelForMessage` in dist/core/agent-session.js).
- the one overflow recovery must not have been used already:
  `_overflowRecoveryAttempted` allows one compact-and-retry per session.
- `prepareCompaction` must find a cut point and at least one message to summarize
  (dist/core/compaction/compaction.js).
- the summarization request must have a model and credentials
  (`_getSummarizationRequestAuth` in dist/core/agent-session.js).

The pool's own failure states the first of those in a phrase Pi reads,
which is what `RequestTooLargeError` exists for and what `src/size-refusal.unit.test.ts` holds
against the installed detector.

### What this round changed

No behaviour:
the handoff,
the learned size and the pool's own overflow failure were already on `main`,
and the cases that hold them answer through the adapter as the runs did.
What changed is one control that replays the runs' own answer for both pools,
the measured body shape in `doc/captures.md`,
and the package's README saying what that control holds.

## Reader's summary

The pool's own reading,
the learned bound and the failure Pi recovers from are all in one package,
`package/pi-plugin/rate-limit-fallback`,
and the wording that ends a turn is now one constant beside one captured refusal.
Nothing in this record waits on upstream:
the pattern is upstream's to add,
the number is the provider's to state,
and both are recorded here so the next reader does not re-derive them.

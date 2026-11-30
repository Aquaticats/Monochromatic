# A fourth gate read of the typed-limits planning page after its third revision

This is a second-pass read,
unapproved and not final.
It was made by a Claude Sonnet 5.5 session that did not write the page.
It is the same vendor as the first three gate reads,
and nothing I read names the vendor behind the Pi runs that wrote the page,
so it is a second pass and not shown to be an independent review in the project's sense (rule `IRW`).
It changes nothing in the repository or on this machine.
It ran no test and no build,
made no request to any provider,
and read the account's Pi models file by counts of matching lines only.
It opened no `feed.jsonl` and no Pi session file.
Where I read Pi's source or docs and did not run anything,
I say "a reading" and not "a measurement".

Page under read:
`doc/planning/every-typed-limit-someone-else-owns-in-the-pi-packages-and-how-each-would-be-read-from-its-owner.md`,
5,205 lines,
its last revision merged as `2028f91a69` (2026-11-30T06:41:09-05:00).
`main` moved while I read:
I first read it at `e5082d47a9` (2026-11-30T07:15:33-05:00) and rechecked at `21b7a11d62` (2026-11-30T07:27:53-05:00).
`git log --since='2026-11-30T06:41:10-05:00' main` over `package/pi-shared/subagent-driver/src/pool-limits.ts`,
`package/pi-plugin/rate-limit-fallback`,
`neuralwatt`,
`qwen-token-plan-individual`,
`goal`,
`package/agent-harness-shared` and `AGENTS.md` printed only commits to the driver's system-manager guard and its README (a merge and its revert),
none to a file a question cites,
and the same `git log` over `doc/decision`,
`doc/planning`,
`doc/troubleshooting` and `doc/audit` touched only two troubleshooting files no question cites.
So every source-line and record-line citation that held at the merge holds on `main` today,
except the driver README's line numbers (finding 17).

What I read:
the page's opening (lines 1 to 316),
its Qwen,
Neuralwatt,
Pi-defaults,
driver-table,
budgets,
image-limit,
wait and Qwen-owner sections,
the whole of its answer to the third read (lines 3369 to 3925),
the withdrawn-questions and waits sections (3926 to 4180),
the eight questions (4450 to 5205),
the third read's summary,
its six blocking findings and its proposed question wording,
the owner's record section "Context limits are never typed as a number" with its rule-text subsection (lines 1701 to 1811),
and every record,
source file and installed Pi file named below at the lines I give.

## Summary

Twenty-two findings:
five block asking the owner,
eleven should be fixed before asking,
six are minor.

The six blocking findings of the third read are mended on the page,
five outright and its finding 1 in part
(section "The third read's six blocking findings,
one by one").
The rewritten Question 2b carries new errors (findings 1,
2 and 3 below,
with 9),
and Question 6,
whose two findings are mended,
has new ones elsewhere (findings 4 and 11).

Verdicts on the eight questions:

- Question 1:
  can go with the wording I give (finding 13:
  the page's reason for keeping the writer's entry is not supported by Pi 1.7.0's code,
  as a reading;
  ask it before Question 7).
- Question 2a:
  can go with the wording I give (findings 7 and 8).
- Question 2b:
  cannot go as it stands (findings 1,
  2,
  3,
  9);
  it can go with the wording I give.
- Question 3:
  can go with the wording I give (finding 12).
- Question 4:
  can go as it stands;
  two optional clauses in finding 14.
- Question 5:
  can go with the wording I give (finding 10).
- Question 6:
  cannot go as it stands (finding 4,
  with 11);
  it can go with the wording I give.
- Question 7:
  cannot go as it stands (findings 5 and 6);
  it can go with the wording I give,
  with its image-block entry moved to Question 3.

Order to ask them in is at the end of "The questions as I would put them".

The five that block:

1. Finding 1 (Question 2b).
   The ranking and Option B's "gives up" say a lower count buys no fewer refusals,
   but the driver comment they cite counts endings in 2 of 297 minutes at five or fewer runs going against 8 of 67 at six or more,
   about eighteen times the rate.
   "Five does not prevent the answer" is what the comment says,
   and "buys nothing" is not.
2. Finding 2 (Question 2b).
   Option A's two mechanisms,
   the router's handoff and a per-refusal report with the runs going,
   do not reach the `qwen4-max-preview` row:
   that model is no member of the writer or reviewer,
   so a refusal ends its run,
   and nothing in the driver reports counts (a session counted them by hand).
3. Finding 3 (Question 2b).
   The page leaves out `doc/decision/pi-driver-closed-pools-and-the-worktree-launchers-default.md`,
   where on 2026-11-23 the project chose "Keep 5" for the Qwen DeepSeek row and did not choose "Measure first" or "Lower to 3",
   and so asks the owner whether a session may lower a number the project chose,
   without showing him that it did.
4. Finding 4 (Question 6).
   Option C's cost,
   that a start naming a Neuralwatt model resolves it before a live read can answer,
   is contradicted by the installed Pi's docs and startup code (a reading):
   an async factory is awaited before the command-line model is resolved,
   and C's "stores nothing for good" is wrong because C keeps the recording checked in.
   The "B beats C" reason rests on both.
5. Finding 5 (Question 7).
   The question says these numbers have "no value a program can read",
   but Pi's installed Qwen catalog carries the image-input block as data on all seven image rows,
   the Neuralwatt delay cap's number is a field of the refusal body it guards,
   and the README says the poll interval's endpoint is rate-limited,
   which may leave an answer to learn from;
   Option B's "no source was found" is false for the image block.

## How this read was made

Controls and checks,
each read-only:

- Commits:
  `git log -1 --format='%h %cI'` for `d4d72a0c5a`,
  `e0dbf4d325`,
  `41e87033c7`,
  `c3bab4715d`,
  `b0dcc80a57`,
  `059db1f982`,
  `58ab0afea3`,
  `6d998b589a`,
  `2b9dea7609`,
  `2028f91a69`:
  every date and every ancestor claim in the questions holds.
- The installed Pi is 1.7.0 for both `@earendil-works/pi-ai` and `@earendil-works/pi-coding-agent`
  (`package/pi-plugin/rate-limit-fallback/node_modules/@earendil-works/`,
  read with `node -e` over `package.json`).
  `provider-composer.js` lines 84 to 111,
  133 to 150,
  181 and 355 to 370 are as the page cites.
- The Qwen table against the installed catalog:
  a read-only `node -e` over `dist/providers/data/qwen-token-plan-individual.json` and `src/model-facts.data.ts`.
  First control:
  13 catalog rows and 13 table rows parsed,
  and the table's `kind: 'chat'` count and `contextWindow` count are both 13 by `rg --count`.
  Result:
  12 rows equal in both numbers,
  `qwen4-max-preview` absent from the catalog,
  and one catalog row (`qwen4-max`,
  1,000,000 and 262,144) absent from the table.
  This reproduces the page and the third read and adds the last clause.
- The Neuralwatt snapshot:
  27 `id:` entries,
  27 `max_model_len`,
  27 `max_context_length`,
  15 `max_output_tokens: <number>`,
  0 with `null`:
  27 + 27 + 15 = 69,
  so the page's 69 reproduces;
  it counts each window twice,
  so there are 27 windows and 15 caps,
  42 values once each window is counted once.
  The six ids the page says are gone are all in the snapshot,
  and the three it says arrived are not.
- The account's Pi models file,
  counts of matching lines only,
  no content shown.
  Every pattern I counted,
  with its count of matching lines:
  the empty pattern 36 (35 by `wc -l`),
  `contextWindow` 5,
  `modelOverrides` 2,
  `maxTokens` 0,
  `"models"` 1,
  `"providers"` 1,
  `deepseek` 0,
  `qwen` 0,
  `neuralwatt` 0,
  `synthetic` 0,
  `opencode` 0,
  `rate-limit-fallback` 0,
  `750000` 5,
  `750_000` 0,
  `gpt-6-luna` 1,
  `gpt-6.1-sol` 0,
  `gpt-6-astra` 0,
  `openai-fast` 1,
  `"openai"` 1,
  `llmgateway` 2.
  So the five `750000` lines match the five `contextWindow` lines in number,
  not shown to be the same lines,
  and of the three model names the 2026-10-17 audit gives only `gpt-6-luna` matches a line today.
  One command went beyond a line count:
  `stat --format=%y` on the file,
  which printed its modification time,
  2026-11-17,
  earlier than the 2026-11-29 record that calls the configuration free of typed windows.
- Pi's own files,
  read in place:
  `docs/virtual-models.md`,
  `docs/extensions.md`,
  `docs/custom-provider.md`,
  `dist/core/virtual-models.js`,
  `dist/core/agent-session.js`,
  `dist/core/agent-session-services.js`,
  `dist/core/extensions/loader.js`,
  `dist/main.js`,
  `dist/core/compaction/compaction.js`.

## The third read's six blocking findings, one by one

Each entry:
the third read's claim,
the record or code line I opened today,
what the page says now,
and the status.

### Third finding 1: Question 2 attached a withdrawn rule to the wrong row and called six rows "your numbers"

Status:
mended in part.
The three parts of the finding are mended,
and the rewrite carries new errors (my findings 1,
2,
3,
9).

- The withdrawn "lower by one at each such ending" rule is now quoted as the `qwen4-max-preview` row's own comment,
  in its own terms
  (`package/pi-shared/subagent-driver/src/pool-limits.ts` lines 248 to 250:
  I opened them,
  the sentence stands there).
- The origins are now told apart.
  Flex 20 is "Change flex concurrency to 22-2=20 per model" (line 151,
  owner's words of 2026-11-11T17:0x),
  the Kimi flex 20 is the number the closed pool returns to (line 200),
  the `qwen4-max-preview` row is the owner's 18 (line 225) lowered to 5 by a session on 2026-11-13 under the delegation quoted at line 235,
  and the DeepSeek row's 5 is "taken from {@link QWEN_PLAN_QWEN4_MAX_PREVIEW} ... rather than measured on this model" (line 78).
  The 2026-11-26 record repeats it (`doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md` lines 47 to 49).
- The voiding is no longer a standing bar:
  "The 2026-11-11 voiding you gave was of the Neuralwatt overage episode's 429s and named no other provider" matches `pool-limits.ts` lines 126 to 128,
  and the 2026-11-19 decision is stated "for the router only" (`package/pi-plugin/rate-limit-fallback/README.md` lines 819 to 831:
  "The owner decided this on 2026-11-19 ('Refusal's number (Recommended)')").

### Third finding 2: known numbers called unknown, and two owner statements omitted

Status:
mended.

- Question 2a quotes the reading of 2026-11-09T06:19:41Z as the record has it
  (`doc/planning/pi-agent-concurrency-limit-and-the-2026-11-09-trial.md` lines 10 to 16:
  `effective_concurrency` 20,
  `floor` 15,
  `flex_floor` 22,
  `burst_ceiling` 20,
  `burst_active` true,
  tier `max`) and the measured open calls (lines 26 to 29:
  "a median of 7,
  a 99th percentile of 13 and a highest of 15").
- It quotes both 2026-11-18 sentences (`doc/decision/pi-virtual-provider-fallback-owner-answers-2026-11-18.md` lines 51 to 54 and 69 to 71).
  The page cites "51 to 55";
  line 55 starts the next sentence,
  a one-line overshoot,
  not worth a finding.
- The 22's origin now names the owner's 2026-11-10 words (`pool-limits.ts` line 147) and the 429 that "was that race" (lines 153 to 154).
- "Waits on a reading" says a dated reading exists.
- Leftover in the body,
  not in a question:
  finding 18.

### Third finding 3: "you settled" what the Qwen plan's author ruled

Status:
mended.
Question 3 now says the design record "rules" it and that "no answer on file says the ruling is yours".
I opened `doc/planning/qwen-token-plan-individual-provider.md`:
lines 251 to 267 are the rule (the quotes are exact),
lines 142 to 162 list two owner answers (`dsh-model-list`,
`unknown-facts`),
neither about a catalog row,
lines 563 to 580 attribute only "the owner's chosen freshness-over-accuracy trade" (line 568) and say the discrepancy "resolves to the catalog row" (line 579).
`rg` over `doc/decision` and `doc/handover` for "catalog row",
"facts priority" and "byte for byte" beside "qwen" finds no owner words on the ruling
(one handover item,
`doc/handover/what-the-merge-owners-of-2026-11-29-and-30-left-to-hand-on.md` line 606,
lists an earlier heading of this question).

### Third finding 4: Question 6 cited a weaker record and left out the owner's answer on the snapshot

Status:
mended.
Question 6 now cites the `parity` entry as the plan's record of the answer (`doc/planning/neuralwatt-pi-plugin.md` lines 107 to 112),
the acceptance (line 8,
2026-11-07T22:33:58-05:00),
the offline rule (lines 277 to 280),
the accepted risk (lines 456 to 458) and "no hard freshness limit" (lines 231 to 234).
All six are as quoted.
One citation slip is finding 20.

### Third finding 5: Question 6 said the `refresh-snapshot` task fetched the snapshot

Status:
mended.
The question no longer says the task fetched it.
`git log -S'refresh-snapshot' -- package/agent-harness-shared/neuralwatt-listing/mise.toml` shows the task first in `6d998b589a` (2026-11-07T22:52:44-05:00),
`git log -- package/agent-harness-shared/neuralwatt-listing/src/snapshot-chunk-1.ts` shows one commit,
`6d998b589a`,
the DSH plugin's `mise.toml` has no such task,
and the task's last line (`mise.toml` line 127) asks a person to update the fetch date.
The sixteen days and the 2026-10-22 commit `2b9dea7609` (2026-10-22T04:43:22-04:00) hold.

### Third finding 6: Question 5 narrowed the owner's sentence to "code"

Status:
mended.
Question 5 quotes both sentences (record lines 1722 to 1724 and 1756 onward),
drops "was about code",
and says the overrides' author is unconfirmed.
A record that names the overrides was missed (finding 10).

## Findings that block asking the owner

### Finding 1: Question 2b says a lower count buys no fewer refusals, and the comment it cites counts the opposite

Seriousness:
blocks asking the owner.

Page:
Question 2b,
Option B "Gives up" ("so a lower row spends room without buying fewer refusals") and the ranking
("so lowering spends capacity and buys nothing the router's handoff does not already buy").

Wrong.
The comment says "five does not prevent the answer" (`pool-limits.ts` line 238).
That is a different claim from "buys nothing".
The same paragraph counts endings by minute against runs going:
on the first day none in the 278 minutes at five or fewer going and eight in the 67 minutes at six to nine (lines 232 to 233),
and after the correction "two of the 297 minutes at five or fewer held an ending,
against eight of the 67 at six or more" (lines 239 to 240).
That is 2/297 = 0.67% of minutes against 8/67 = 11.9%,
a ratio of 17.7.
So the lower count went with about an eighteenth of the endings per minute.
What the correction showed is that endings still came at two and three runs going,
so five prevents none and reduces many.
The comment's other finding,
that neither a run count nor a context size tells which request is refused (lines 240 to 241),
is about which request,
not how many.
Two caveats stay:
two minutes is a small sample,
and the comment says six to nine runs on the plan's DeepSeek model ran beside the ending each time and "whether the plan counts those against the same limit is not shown" (lines 233 to 235).
The ranking's central reason is therefore the opposite of what the record's own counts show,
and the owner is asked to rank on it.

Mend:
state the counts as the comment gives them;
say lowering was followed by far fewer endings per minute and did not remove them;
say what lowering below five would buy is unmeasured (no data below two runs going beyond three endings);
rank by what each option delivers (A:
the number the project chose and a table only the owner moves;
B:
a row that can follow the endings).

### Finding 2: Question 2b's Option A promises a handoff and a report that do not reach the row whose number was measured

Seriousness:
blocks asking the owner (an option that cannot do what its text promises).

Page:
Question 2b,
Option A "How" and "Example".

Wrong,
in two parts.

First.
"The router hands a refused request to the next member,
which is what it does today" and the example "the writer's request goes on to Synthetic".
The row whose 5 was measured is `qwen-token-plan` (`qwen4-max-preview`).
That model is no member of the virtual writer or reviewer:
`BOTH_POOLS_MEMBERS` (line 36) lists `qwen-token-plan-individual/deepseek-v4.1-flash-1017`,
`synthetic/hf:deepseek-ai/DeepSeek-V4.1-Flash-1017`,
`opencode-go/deepseek-v4.1-flash` and `neuralwatt/deepseek-v4.1-flash-flex`
(`package/pi-plugin/rate-limit-fallback/src/model-pools.ts` lines 36 to ),
and the row has `takesDefaultRuns: false` (`pool-limits.ts` line 258),
so only a run that names it goes there.
Such a run reaches the plan with no router,
and Pi 1.5.2 never retries the plan's quota answer (`pool-limits.ts` lines 229 to 231),
so each ending ends that run (Pi 1.7.0's `dist/utils/retry.js` still lists `insufficient_quota` and `quota exceeded` as not retryable,
lines 4 to 17 and 258).
The handoff covers the DeepSeek row only.

Second.
"A refusal is reported with its counts and the runs going at the time."
I found nothing in the driver that reports that:
`rg -i 'insufficient_quota|allocated quota|runs on this model going'` over `package/pi-shared/subagent-driver/src` outside tests finds only the comment in `pool-limits.ts`.
The counts of 2026-11-13 were made "from every run's feed and summary of that day" (line 231),
by a session reading them by hand.
A report with counts is a session's act,
not a mechanism of the option.

Mend:
say which row the handoff covers and which it does not;
say that for `qwen4-max-preview` a quota ending ends the run;
say the counts are a session's hand count from the feeds,
or drop the promise.

### Finding 3: Question 2b leaves out the project's answer of 2026-11-23 on the same row

Seriousness:
blocks asking the owner (a record on the question's subject,
not cited,
whose words bear on both options).

Page:
Question 2b,
the paragraph on the DeepSeek row's 5 and Option A/B.

Wrong by omission.
`doc/decision/pi-driver-closed-pools-and-the-worktree-launchers-default.md` is headed "Answered by the project in the question tool on 2026-11-23" (line 5)
and under "The Qwen token plan's DeepSeek pool" (lines 15 to 26) says:
"The project chose 'Keep 5 (Recommended)':
'As landed.
Cost:
the two pools of 5 on one plan may together pass the provider's advice of six to eight.'
...
Not chosen:
'Measure first',
and 'Lower to 3'."
`rg` over the page for that record's name finds nothing.
The page tells the owner the DeepSeek row's 5 is "that measurement carried across,
not a measurement of its own" and quotes the 2026-11-26 sentence "until a run measures this model's",
but not the answer given between the two:
measuring first and lowering were both put,
and neither was chosen,
with the cost of two pools of 5 on one plan stated.
Option B (a session lowers a row from refusals) reopens "Lower to 3 not chosen" on a session's reading,
and Option A overturns the 2026-11-26 line "until a run measures this model's".
The question must show both.
Attribution:
the record says "the project" answered in the question tool and gives only the option label as words,
so the question should say "the project's answer in the question tool",
and not "your words".

One part of that paragraph is superseded:
"Only a run that names that pool goes there" was true on 2026-11-23,
and `takesDefaultRuns` has been true since the 2026-11-26 order that puts the pool first (`pool-limits.ts` lines 83 to 89).
The answer about the number is not superseded:
the 2026-11-26 record repeats the 5.
Quote the answer about the number and leave out the routing sentence.

Mend:
quote the record's answer about the number in the question;
say Option A keeps what was chosen and Option B reopens it;
say that the 2026-11-26 line is overturned by A.

### Finding 4: Question 6's Option C is costed on a startup order the installed Pi does not have, and its "stores" line is wrong

Seriousness:
blocks asking the owner (an option's cost stated against its source,
and a ranking resting on it).

Page:
Question 6,
Option C "Gives up" and "Stores",
and the ranking sentence "B beats C because B's start still resolves a model before any read,
and C's does not".

Wrong,
in two parts.

First.
The page says a start naming a Neuralwatt model "resolves the model before an extension's live read can answer,
which is the mechanism shown for the writer (`verify-held-model.ts` line 37) ... so such a launch would resolve nothing at that moment".
That is true of the plugin's present `session_start` refresh (`package/pi-plugin/neuralwatt/src/index.ts` lines 106 to 126).
It is not true of a live read done in an async extension factory,
which is what C describes ("a normal start takes every window from the provider").
Installed Pi 1.7.0,
a reading and not a run:

- `docs/extensions.md` line 213:
  "If the factory returns a `Promise`,
  Pi awaits it before continuing startup."
  Lines 217 to 245 give an async factory that fetches a model list and registers it as the example.
- `docs/custom-provider.md` line 21:
  "Pi waits for asynchronous factories before startup continues,
  so providers registered there are available to startup model selection and `pi --list-models`."
- `dist/core/extensions/loader.js` line 540:
  `await factory(load.api);`
- `dist/main.js` line 673 builds the services (extensions loaded,
  queued provider registrations flushed into the model runtime in `dist/core/agent-session-services.js` lines 72 to 97),
  and line 743 resolves the command-line model afterwards (`buildSessionOptions`,
  `resolveCliModel`).

The writer's case (`verify-held-model.ts` line 37) is the virtual writer re-registering inside `session_start`,
which is a different mechanism.
The page's own "not measured for Neuralwatt" is fair,
but the sentence after it states the consequence as fact.
The model-retirement plan's "Startup model resolution precedes extension registration" (`doc/planning/pi-model-retirement.md` line 154) was written against Pi 1.0.0.

What C does cost,
in the installed code:
the listing fetch carries a bound of 10,000 ms (`NEURALWATT_LISTING_TIMEOUT_MS`,
`package/agent-harness-shared/neuralwatt-listing/src/constants.ts` line 46),
so a start with no network would wait up to that before it serves the recording;
the number of listing requests per start does not change,
because the session-start refresh already makes one.

Second.
C's "Stores:
nothing for good" is wrong.
C serves "the snapshot ... only when the read fails",
so the recording,
27 entries and 69 literals,
stays checked in and a person still refreshes it.

Mend:
restate C's cost as the wait up to the bound with no network and its "stores" as the recording kept;
label the startup order a reading of Pi 1.7.0's source and docs;
re-rank (my ranking is in the question below).
A measurement is cheap and would settle the one open fact:
start the installed Pi in a disposable home with `--model` naming an id that arrived after the snapshot (`kimi-k3.1-pro-flex`,
which the driver's Kimi pool names) and see whether it resolves before the session-start refresh.

### Finding 5: Question 7 says these numbers have no value a program can read, and three of its six entries do

Seriousness:
blocks asking the owner (a claim of absence contradicted by files Pi ships and by a recorded refusal,
and an option whose "gives up" is false for an entry).

Page:
Question 7 "As put to the owner",
Option B "Gives up",
and the entry "The Qwen image input limits" (page lines 1299 to 1316:
"neither document exports a value a program can read").

Wrong.

- The Qwen image block is data in Pi's catalog.
  I read `dist/providers/data/qwen-token-plan-individual.json` of the installed pi-ai 1.7.0 with a read-only `node -e`:
  7 rows take image input and all 7 carry `inputLimits.images.resize` = `{"maxWidth":2000,"maxHeight":2000,"maxBytes":4718592,"jpegQuality":80}`;
  the sibling `qwen-token-plan.json` has 11 image rows,
  all 11 carrying one shape.
  The constant's own docstring says so (`package/pi-plugin/qwen-token-plan-individual/src/projection.ts` lines 47 to 55:
  every image-input row of the builtin catalog "carries exactly this block,
  so the projection copies it").
  It is a copy of a number Pi publishes,
  the same kind as the twelve window rows in Question 3,
  and it can be read at build time with them.
  Option B's "for Ghostty's buffer,
  Node's timer and the image block no run-time source to read and no refusal to learn from was found" is false for it.
  Whether the number is Pi's choice or Alibaba's behind it stays unknown,
  as the page says,
  and does not change that a program can read it.
- Neuralwatt's `max_delay_s`.
  A refusal body carries the field itself:
  the recorded concurrency refusal in `package/pi-plugin/rate-limit-fallback/doc/captures.md` line 74 holds `"max_delay_s":30`.
  So the number the cap (`BODY_DELAY_CAP_MS = 60_000`,
  `rate-limit-evidence.ts` line 607) is written from is a field of the response it guards.
  The cap is also our guard against a wrong or hostile number (its own comment,
  lines 600 to 606),
  and the pool's hold on an unreachable member is defined as the same value (line 623).
- Neuralwatt's poll interval.
  The README says the endpoint is itself rate-limited (line 799:
  "rate-limited to 2 requests per second per customer"),
  so an answer to an over-rate poll may exist to learn from;
  no capture of one is on record,
  so this is weaker than the other two.

Mend:
move the image block into Question 3's read and drop it from Question 7;
say which of the remaining entries have a field or a refusal (the cap,
the poll interval) and which have neither (Ghostty's buffer,
Node's timer ceiling,
Alibaba's one-minute fallback);
my wording is below.

## Findings to fix before asking

### Finding 6: Question 7's recommended option answers Question 1's question the other way, and the question bundles unlike entries

Seriousness:
should be fixed before asking.

Page:
Question 7 Option A "How" ("where the producer exports the value (the truncate ceilings,
the third retry constant) a check holds the copy to that export instead").
The truncate ceilings and the third retry constant are not among the entries the question lists,
and they do have a machine form,
so they are not Question 7's subject.
The picks section says those two follow Question 1's answer and are void if the owner chooses a build-time read
("What this page picked for itself,
with the veto open",
the Pi-exports bullet),
and Question 1 ranks the build-time read first and the comparison last.
So Question 7's recommended option adopts "compare,
do not read" for them unasked,
and a recommended answer of one question presupposes the opposite of the other's.
The six entries also differ in what could replace them (a catalog field,
a refusal field,
a refusal,
nothing),
so one yes or no cannot be answered per entry unless the question says a mixed answer is reachable.

Mend:
delete the clause from Option A;
say a mixed answer is reachable,
entry by entry;
ask Question 1 first.

### Finding 7: Question 2a leaves out words of the owner's own that bear on its choice

Seriousness:
should be fixed before asking.

Page:
Question 2a.

- The owner's rule option,
  as the owner saw it,
  said "the driver's pool table of how many runs each provider takes at once becomes a finding too,
  and that table holds numbers you gave or that a refusal measured"
  (`doc/decision/owner-answers-of-2026-11-29-...md` lines 1781 to 1782).
  The page quotes it near its top (page lines 157 to 160) and not in the question.
  Option B ("keep 20 as your number") is the case that sentence names.
- `pool-limits.ts` lines 126 to 127 hold the owner's 2026-11-09 words about the account's own limit:
  "Try 20,
  and if it doesn't blow up (in terms of api rate limits),
  we're permanently raising the practical limit to 20."
  Lines 203 to 204 hold "Neuralwatt rate limits are per model."
  and "Use 22 against Kimi K3.1 Pro flex from neuralwatt for now,
  until upstream clarifies or we hit something."
- The 2026-11-18 sentences were said about the virtual provider's members (the router),
  and the question applies them to the driver's run rows without saying so.
- The 2026-11-09 reading is of `deepseek-ai/DeepSeek-V4.1-Flash` only (record line 12).
  The Kimi flex row has no reading on record,
  and the question covers both rows.
- The margin quote "Neuralwatt said to keep 1 to 2 below the limit" is at line 152,
  not 151.

Mend:
add the option-text sentence and the 2026-11-09 words,
say the 2026-11-18 sentences were about the router,
say the Kimi row has no reading.

### Finding 8: Question 2a's credential cost is understated, and its recommended option keeps a typed margin that another question decides

Seriousness:
should be fixed before asking.

Page:
Question 2a Option A "Gives up" ("a credential in the driver,
which holds none today") and "Stores".

- The driver reads Pi's `auth.json` and credential-named environment variables,
  to mask them and to strip them from a run's environment
  (`package/pi-shared/subagent-driver/src/pi-credential-values.ts` lines 1 to 37,
  `environment-of-a-run.ts` lines 45 to 89).
  It uses none,
  so "holds none" overstates and "would use one for the first time" is accurate.
- The key is not one place.
  The plugin resolves it through a chain,
  Pi credential first,
  then a sops/age-encrypted store,
  then the environment
  (`package/pi-plugin/neuralwatt/src/credential.ts` lines 1 to 16),
  with a first read in a fresh process of 1.1 s and each sops call bounded at 15 s
  (`package/pi-plugin/neuralwatt/src/constants.ts` lines 80 to 91).
  The option does not say where the driver would get the key or what a start does while it waits.
- The plugin already reads this endpoint and enforces the lane's `flex_floor` inside one Pi session (README lines 803 to 813),
  and cannot count other processes' calls.
  That is why the driver's cross-process row exists:
  I designed "drop the row and let the router's cap do it" and it fails on that sentence.
  The owner has decided a rule on this endpoint's numbers only "for the router" (README lines 828 to 829),
  so a second reader in the driver is a choice of his,
  not a consequence of anything decided.
- Option A keeps "the margin of two" typed and says whether to read it "is a separate decision,
  which I would put after this one".
  The session's working reading in the owner's record is "no fix types a window,
  a margin or a reserve" (line 1728),
  and Question 4 is the question that decides whether margins and reserves count.
  So Question 2a's recommended answer presupposes Question 4's answer.

Mend:
say where the key comes from and what a failed read does;
ask Question 4 before Question 2a,
and say in 2a that the two stays typed until Question 4 is answered.

### Finding 9: Question 2b misquotes the plan's tiers

Seriousness:
should be fixed before asking.

Page:
Question 2b ("its FAQ recommends '6-8 Agents' on the largest personal tier and '3-4 Agents' on the smallest").
The driver comment says "'1-2 Agents' on its smallest tier and '6-8 Agents' on its largest" (`pool-limits.ts` lines 245 to 247),
and the page's own "Qwen Token Plan individual" entry lists four tiers:
Lite 1-2,
Essential 2-3,
Standard 3-4,
Pro 6-8 (page lines 1726 to 1729).
"3-4" is the third of four.
No decision turns on it,
since 5 is above 3-4 either way,
but it is a misquote of a document the question cites.

Mend:
"from 1-2 Agents on the smallest personal tier to 6-8 on the largest".

### Finding 10: Question 5 says which models the five lines name was not read, and a dated record names them

Seriousness:
should be fixed before asking.

Page:
Question 5 ("Which models those five lines name was not read ... They look like model overrides").
`doc/audit/dsh-setup-gaps-2026-10-17.md` lines 967 to 971 records of this account's Pi models file:
"`modelOverrides` adjusting `contextWindow` to 750000 for `gpt-6-luna`,
`gpt-6.1-sol`,
and `gpt-6-astra` under `providers/openai`,
with two further overrides under `providers/openai-fast`."
That is five,
and five lines of the file today contain `750000` (a count).
The file changed on 2026-11-17,
after the audit,
so I cite the record as dated and do not claim today's names.
Two more records bear on the answer:
`doc/decision/pi-model-retirement.md` lines 187 to 191 (the project's plugin was built and verified so that these overrides survive:
"`models.json` overrides cannot be lost by re-registration"),
and `doc/planning/pi-model-retirement.md` lines 150 to 155 (the probe used an override of 750000 against a bundled 272000).
The question's recommendation,
"it is also the only way to correct a catalog Pi ships wrong without waiting for a release",
is too wide:
a custom model row in the same file sets a window by hand too,
and the five recorded overrides are not shown to correct a wrong catalog.
The record of 2026-11-29 says "no model rows" (line 1747) and does not mention overrides,
so whether its count meant to include them is not stated,
and I read the five lines neither as a contradiction of it nor as agreement.
The three records are on the question's subject and the page cites none.

Mend:
cite the audit as a dated record and the retirement decision as the design that keeps overrides;
say what the overrides do (raise a GPT window to 750000);
drop "only way".

### Finding 11: Question 6 does not say a live read already follows every session start, and one reason conflates a run-time gate with a build

Seriousness:
should be fixed before asking.

Page:
Question 6 "As put to the owner",
Option A "Stores" and "Gives up",
and the ranking ("A beats B because the offline gate your plan recorded stays a gate,
where B's builds and tests fail without network").

- The plugin serves the recording first and then,
  at every session start and reload,
  replaces the catalog from the live list and keeps the recording only if that read fails,
  times out or maps to zero models
  (`package/pi-plugin/neuralwatt/src/index.ts` lines 1 to 12 and 106 to 126,
  `provider.ts` lines 249 to 330).
  The question says the recordings are "served before any live read" and never says a live read follows.
  So "Option A:
  unchanged" reads as "windows come from a stale copy",
  and the real difference between A and C is only the window before the refresh answers and the resolution of a named model.
- "The offline gate" (`doc/planning/neuralwatt-pi-plugin.md` lines 415 to 418) is a run-time check of the built plugin in a network namespace.
  Option B's built plugin still serves its recording offline,
  so that gate still holds under B;
  what B loses is hermetic builds,
  and the gate's count of 27 would change.
- "69 window and cap values" counts each window twice (27 `max_model_len`,
  27 `max_context_length`,
  15 caps):
  27 windows and 15 caps,
  42 values counted once.

Mend:
say a live refresh follows each start;
say what B loses is offline builds and a day-dependent build output;
say 27 windows,
written twice,
and 15 caps.

### Finding 12: Question 3's option names a file Pi does not export, and omits a catalog row and a source fact

Seriousness:
should be fixed before asking.

Page:
Question 3 Option A "How" and the ranking.

- Option A reads `dist/providers/data/qwen-token-plan-individual.json`.
  The installed pi-ai's `exports` map has `./providers/*` resolving to `./dist/providers/*.js`
  (`package.json`,
  read with `node -e`),
  so that JSON path is not an exported subpath.
  A build must read it by path under `node_modules`,
  or go through Pi's `ModelRuntime`,
  which Question 1's control uses for a provider declared in a models file and which I did not try for builtin rows.
  The option should say which;
  my wording says by path.
- The installed catalog holds 13 rows,
  and one,
  `qwen4-max` (1,000,000 and 262,144),
  is not in the table.
  The page's body says so (lines 576 to 580) and the question omits it,
  so "generate the twelve rows" does not say how a build picks twelve.
- The ranking calls Pi's catalog "the owner the 2026-11-11 design defers to".
  The design record ranks "a pi-ai catalog row" first and says nothing of ownership,
  and its own lines 42 to 46 say,
  of pi-ai 1.5.2,
  that catalog is "auto-generated at release time from a hand-maintained allowlist ... plus models.dev facts".
  So it is a copy of Alibaba's facts,
  as Option A's "gives up" says ("the table follows Pi's catalog and not Alibaba's page"),
  and "owner" contradicts that.
- "The effort maps and the compatibility pins are not in that catalog's shape":
  the catalog rows carry `compat` and `thinkingLevelMap`
  (row keys read with `node -e`),
  and the plan says the pins are "the builtin catalog's own" (lines 198 to 205).
  The better reason they stay typed is that they are not limits,
  and the rule is about limits.

Mend:
as the three points;
my wording is below.

### Finding 13: Question 1 leaves out the accepted proposal's fallback line, misplaces one copy, and states a reason about Pi that Pi 1.7.0's code does not support

Seriousness:
should be fixed before asking.

Page:
Question 1.

- The Neuralwatt plan the owner accepted says "`contextWindow` and `maxTokens` fall back to pi's schema defaults 128000 and 16384 where the listing omits them"
  (`doc/planning/neuralwatt-pi-plugin.md` lines 190 to 192),
  and the Qwen plan puts the same pair last in its facts chain (lines 257 to 259).
  Question 1 asks how those copies are made and cites neither record.
- "The four copies in the two listing packages":
  one pair is in the Neuralwatt plugin (`package/pi-plugin/neuralwatt/src/constants.ts`),
  not in a listing package.
- `extensionModelFromDefinition` (lines 133 to 150) is Pi's path for the legacy `ProviderConfig`.
  These plugins register complete `Provider` objects whose models are full `Model` values with required numbers,
  so Pi applies no default to them either;
  the conclusion holds and the cited function is the neighbour of the path they use.
- The claim that the writer's copy "cannot be left out" (Pi would "compact on any non-empty context" at a window of zero) rests on a comment,
  and the installed Pi 1.7.0 does not support it,
  as a reading:
  the pool yields the answering member's own stream events (`rate-limit-fallback/src/member-attempt.ts` lines 202 to 260:
  it calls `registry.streamSimple(physical, ...)` and yields what comes back),
  so the assistant message names the member and not `writer-pool`,
  and Pi takes the answering member's window after a turn
  (`dist/core/agent-session.js` lines 317 to 322 and 2508 to 2510,
  `routedModel` at 1123 to 1129);
  the pool entry's window is read before a request,
  in `_exceedsCompactionThreshold(route.model, ...)` (line 539),
  which returns false for a window of zero (lines 477 to 479);
  and Pi's docs say a virtual model's limits "are shown before the first response" and unset ones "are unknown" (`docs/virtual-models.md` line 58),
  and that compaction checks "the limits of the model each request is routed to" (line 29).
  So a window of zero would skip the pre-request check and not compact on every turn.
  What a zero output cap would do I could not finish:
  the comment says Pi sizes each request's output limit from the same entry,
  and the pool bounds the forwarded cap by the member's own only when that is positive (`member-attempt-options.ts` lines 55 to 59).
  A missing option therefore exists (declare no pair for the writer's entry),
  and it is unmeasured;
  `verify-held-model.ts` shows the shape of a control that could measure it.
  This is a reading,
  not a run,
  and it contradicts the sentence Question 1 repeats:
  "a window of zero would make Pi compact on any non-empty context".

Mend:
cite the two plan lines,
fix "two listing packages",
and drop "cannot be left out" for the writer's entry:
say it is unmeasured whether it could carry none,
and that Pi's own docs call unset limits unknown.

### Finding 14: Question 4 can go; two clauses would tighten it

Seriousness:
should be fixed before asking (optional;
Question 4 can go as it stands).

- Option B says Pi's estimator "counts 3.5 characters per token".
  Pi has two:
  `@earendil-works/pi-ai` `dist/utils/estimate.js` uses 3.5,
  and the coding agent's compaction code (`dist/core/compaction/compaction.js` lines 215 to 251) divides by 4.
  The goal's typed four equals the second.
  Say which one Option B means.
- The advisor's four is a typed constant in another package,
  `TOKEN_ESTIMATE_CHARS_PER_TOKEN = 4` (`package/agent-harness-shared/model-selection/src/token-estimate.ts` line 18),
  imported by `advisor/src/context.ts` line 13.
  The page's list for this question and its inventory do not name it.

### Finding 15: the page asks the owner something outside the eight questions

Seriousness:
should be fixed before asking.
Page line 223:
"Say if a learned size should ever lapse inside a session."
It sits in prose under "What the session read into those words,
and what has since shipped".
The owner meets questions through the question tool (rule `UQT`),
and this is one he is asked to answer in a paragraph he may not read.
Make it a question,
or record that it is reported and not asked,
without the invitation.

### Finding 22: the questions are written for the page's reader, not for the question tool

Seriousness:
should be fixed before asking.
(Numbered last because I found it last;
it belongs with findings 6 to 15.)

Page:
the eight questions as a group.
The owner meets them one at a time through the question tool (rules `UQT`,
`QRX`),
so each must carry its own words.

- The glossary that defines "run",
  "driver",
  "batch",
  "unit",
  "run limit row",
  "member",
  "virtual writer",
  "router",
  "refusal",
  "catalog" and "DSH plugin" stands once,
  above Question 1.
  Question 2a then says "batch start",
  "launcher" and "run limit row",
  Question 2b says "router" and "refusal",
  Question 6 says "recording" and "snapshot" for one thing,
  and none of those words is explained where the owner reads it.
- The question text carries the page's evidence:
  file names with line numbers (Question 1:
  `provider-composer.js` lines 84 to 111,
  `applyModelsJson` at line 181;
  Question 2a:
  `pool-limits.ts` line 151;
  Question 5:
  `provider-composer.js` lines 355 to 370),
  commit hashes and times (Question 6),
  and option headings that run to a sentence (Question 3's Option A heading is over a hundred characters) where the tool takes a label of five words.
  A reader who has not read the page cannot weigh "`extensionModelFromDefinition` (lines 133 to 150) spreads the definition it was handed";
  the owner needs "a model an extension registers gets no default".
- Separable decisions are bundled without saying a mixed answer is reachable:
  Question 2b covers two rows whose mechanisms differ (a refused request on one is handed on,
  on the other it ends the run),
  and the project's 2026-11-23 answer covers only one;
  Question 6's options B (generate the recording at build) and C (read live first) are complements,
  not alternatives,
  since a build-generated recording can be the fallback of a live-first start.
  Question 1 says a mixed answer is reachable (in its ranking);
  Question 7 does not,
  though its entries differ.

Mend:
my wording below keeps the evidence in "Sources for the wording" under each question and says words in the question itself.

## Minor findings

### Finding 16: the header's revision time is not the last text change

The header says the last revision is `58ab0afea3` at 06:25:36.
Four later commits changed the page:
`d77a947d2c` (06:26:34),
`ec91455301` (06:28:26),
`92d3bd3d4e` (06:29:00),
`71545f592e` (06:31:46),
and the merge is 06:41:09.
The same fault as third finding 17,
in the other direction.

### Finding 17: a body citation to the driver README is stale

The page cites the retry section "at `package/pi-shared/subagent-driver/README.md` lines 2795 to 2804" (page lines 53,
860 and 2907).
The sentence "It's Pi's native retry's responsibility to deal with 429s."
is at line 2816 on `main` at `21b7a11d62`,
under "Which layer retries what" (line 2807);
it was at line 2848 an hour earlier,
after `2fc8771956` (2026-11-30T06:22:08-05:00) and before a merge to the driver and its revert,
so the README's line numbers move with each driver commit.
Cite the heading and not a line.
Not in a question.

### Finding 18: two leftovers of third finding 2 stay in the pool-table paragraph

Page lines 826 and 828:
"one run may hold more than one request" and "nothing on the list says how to convert one into the other".
The third read asked that the first be dropped or restated,
and the page's account says it was.
The 2026-11-09 record measured open calls against runs (median 7 for up to twenty runs),
which is a conversion for one workload.
Not in a question.

### Finding 19: Question 2a's margin quote is one line off

"Neuralwatt said to keep 1 to 2 below the limit" is at `pool-limits.ts` line 152 (it begins the second line of the owner's quotation,
which starts at 151).

### Finding 20: Question 6 cites the wrong lines for "just like how we did it for neuralwatt"

`doc/planning/qwen-token-plan-individual-provider.md` lines 174 to 176 are the adopted item ("Snapshot first,
bounded live fetch,
zero serviceable models keeps the snapshot").
The quoted words are at lines 8 to 9 and 167.

### Finding 21: the `opencode-go` row has no question and no disposition in the eight

Question 2b names it ("`opencode-go` is 20 and no refusal has ever moved it":
I checked `git log -G"OPENCODE_GO"`,
it holds,
and the pool was closed and reopened by the owner's words,
`pool-limits.ts` lines 168 to 170) and asks nothing about it.
The page's own pool-table entry says "no record of where 20 came from".
It is a typed number someone else owns (a count of runs an account answers),
covered by the rule's option text.
Say so in Question 2b's paragraph ("not asked here,
and why") or put it with the Qwen rows.

## Statements of what was decided, or who decided it, checked against the records

Question 1.
"Your rule says a limit someone else owns is read from its owner at build or run time" matches `OLR` (`AGENTS.md`) and the record's rule text.
"Your note about build time" matches "build time is fine too.
Example:
Rust macros."
(record,
subsection "The rule text",
from line 1756).
Holds.

Question 2a.
All of these hold:
"Change flex concurrency to 22-2=20 per model" (`pool-limits.ts` lines 151 to 152,
owner's words of 2026-11-11T17:0x);
"They have their own separate pool of 22 slots" (line 147,
owner,
2026-11-10);
the Kimi flex 20 as the number the closed pool returns to (lines 199 to 200);
the 2026-11-09 reading and the open-call counts (record lines 10 to 16 and 26 to 29);
both 2026-11-18 sentences,
said in plain text in `doc/decision/pi-virtual-provider-fallback-owner-answers-2026-11-18.md` (lines 51 to 54 and 69 to 71);
the voiding (`pool-limits.ts` lines 126 to 128);
the 2026-11-19 decision for the router (README lines 819 to 831);
the plugin reading the endpoint "only at a refusal" (README lines 625 and 794 to 813).
The 2026-11-19 "Refusal's number (Recommended)" answer is recorded only in the plugin README (lines 828 to 829);
`rg -i "refusal.?s number"` over `doc/decision`,
`doc/planning`,
`doc/handover` and that README finds no other record of it.
The scope of the 2026-11-18 sentences (the virtual provider's members) is left out:
finding 7.

Question 2b.
Holds:
"your 18" (`pool-limits.ts` line 225,
owner's words of 2026-11-11T19:27),
the delegation (lines 235 to 236,
2026-11-13T15:2x),
the lowering to 5 "from eighteen quota 429s measured between 13:56:41 and 15:15:53" (lines 228 to 231),
the correction "at 15:45 ... three more endings ... with only two and three runs going" (lines 238 to 239),
the withdrawn rule's words (lines 248 to 250),
the DeepSeek row's 5 as a copy (line 78 and the 2026-11-26 record,
lines 47 to 49),
"Only a measured refusal seen since sets any lower number" (line 207),
`opencode-go` 20 with no refusal ever moving it (`git log -G"OPENCODE_GO"` shows `ff2c70c106`,
`0d1f87e8ca`,
`51c507fcb4` and `369d3ab6a1`,
and `b8e5d09cd5` is the reopening on the owner's words;
none is from a refusal,
lines 168 to 170).
Wrong:
the FAQ's smallest tier (finding 9).
Left out:
the 2026-11-23 answer (finding 3).
Misread:
the comment's counts (finding 1).

Question 3.
Holds:
the design record's rule and its discrepancy (lines 251 to 267),
its two owner answers (lines 142 to 162),
"the owner's chosen freshness-over-accuracy trade" (line 568),
"resolves to the catalog row" (line 579),
the twelve of thirteen (my re-run),
thirteen rows each at 1,000,000 with caps of 131,072 (5 rows),
65,536 (2),
384,000 (5),
393,216 (1).
"No answer on file says the ruling is yours" holds (my search of `doc/decision` and `doc/handover`).

Question 4.
Holds:
constants at `goal/src/constants.ts` lines 55,
60,
65 and `advisor/src/constants.ts` lines 51,
56;
the goal plan's constants (`doc/planning/pi-goal-stop-hook.md` lines 643 to 656:
"Use these repository precedents as fixed review constants");
the 15,664 of 16,384 and the 32,000 ("Resolution and remaining work",
record line 300 onward,
302);
the working reading (owner's record lines 1725 to 1733).
"By decision" in "the goal's three copy the advisor's calculation by decision" means the goal plan's own decision,
a design record whose status line says "implemented";
no owner words are quoted there,
and the page does not claim any.
I searched `doc/planning`,
`doc/troubleshooting`,
`doc/decision` and `doc/audit` for a measurement of the reviewer's verdict length and found none,
as the page says.

Question 5.
Holds:
both owner sentences (record lines 1722 to 1724,
1756 onward),
the record's "no model rows" (line 1747),
the counts (36,
5,
2),
`provider-composer.js` lines 355 to 370.
Left out:
finding 10.

Question 6.
Holds:
acceptance at line 8,
`parity` at lines 107 to 112 (framed as the plan's record of the answer,
which is what it is:
the words have no quotation marks),
offline rule 277 to 280,
accepted risk 456 to 458,
"no hard freshness limit" 231 to 234,
offline gate 415 to 418,
snapshot header lines 17 to 24,
`6d998b589a`,
`2b9dea7609`,
the 27 entries,
the six gone and three new ids against the snapshot.
The live list's 24 ids is second-hand (the second read's capture),
which I did not re-check.

Question 7.
No decision is stated beyond the rule.
Every line cited holds:
`terminal-title/src/constants.ts` 30,
`advisor/src/constants.ts` 46,
`rate-limit-evidence.ts` 51 and 607,
`member-capacity.ts` 162,
`projection.ts` 56 to 65,
README 619 to 621.

The withdrawn-questions section.
Every anchor holds:
merge `d4d72a0c5a` and README lines 507 to 510 ("What is kept is a size a member itself refused"),
`PoolDispatchError` at `src/index.ts` line 250,
`--list-models` listing "128K window,
16.4K output before a session binds" (README lines 74 to 76),
`model-pools.ts` line 131,
the measured caps (README lines 492 to 493,
record lines 370 to 372) with 513,994 + 6,198 = 520,192,
519,384 + 808 = 520,192,
523,810 + 1 = 523,811,
all under 524,288.
The first-revision questions it names as withdrawn are each answered by a record or measurement it cites,
and the owner's 2026-11-19 narrowing is as the README has it.
I did not verify the Synthetic package's fallback behaviour (it is not in this repository);
see "What I did not check".

### Records on the questions' subjects that the page does not cite

- Question 2b:
  `doc/decision/pi-driver-closed-pools-and-the-worktree-launchers-default.md` (finding 3).
- Questions 2a and 2b:
  `doc/decision/owner-instructions-of-2026-11-13-after-the-restart-the-cap-of-four-and-the-scratch-rules.md` lines 47 to 55:
  "The pool limits in `package/pi-shared/subagent-driver/src/pool-limits.ts` stay what a provider answers at once;
  they are no longer a number to fill to".
  It records that the table's numbers are read as what a provider answers,
  the reading the rule now makes a finding.
- Question 2a:
  `pool-limits.ts` lines 126 to 127 and 203 to 204 (finding 7);
  `doc/decision/pi-virtual-provider-fallback-owner-answers-2026-11-18.md` line 107 ("task 383 (the driver's pool table) stays as it is until then",
  the session's note,
  not the owner's).
- Question 1:
  `doc/planning/neuralwatt-pi-plugin.md` lines 190 to 192 (finding 13).
- Question 5:
  `doc/audit/dsh-setup-gaps-2026-10-17.md` lines 967 to 971,
  `doc/decision/pi-model-retirement.md` lines 187 to 191,
  `doc/planning/pi-model-retirement.md` lines 150 to 155 (finding 10).
- Question 7:
  `package/pi-plugin/rate-limit-fallback/doc/captures.md` line 74 (finding 5).
- Question 4:
  `package/agent-harness-shared/model-selection/src/token-estimate.ts` line 18 (finding 14).
- Questions 1 and 6:
  Pi's own installed docs,
  `docs/virtual-models.md` lines 29 and 58,
  `docs/extensions.md` lines 213 to 245,
  `docs/custom-provider.md` line 21 (findings 4 and 13).

## Figures, paths, lines, constants and commits: wrong or stale

Wrong:

- "'3-4 Agents' on the smallest" tier (Question 2b;
  finding 9).
- "the four copies in the two listing packages" (Question 1;
  one is in the Neuralwatt plugin;
  finding 13).
- "a credential in the driver,
  which holds none today" (Question 2a;
  the driver reads Pi's credential files to mask them;
  finding 8).
- "69 window and cap values" (Question 6;
  27 windows written twice and 15 caps,
  so 42 values counted once;
  finding 11).
- "the effort maps and the compatibility pins are not in that catalog's shape" (Question 3;
  the rows carry `compat` and `thinkingLevelMap`;
  finding 12).
- "Pi's own estimator,
  which counts 3.5 characters per token" (Question 4 Option B;
  Pi has two estimators;
  finding 14).
- `pool-limits.ts` "line 151" for the margin quote (line 152;
  finding 19);
  qwen plan "lines 174 to 176" for the "just like how we did it" quote (finding 20).

Stale:

- the header's revision time (finding 16);
- the driver README lines 2795 to 2804 (finding 17).

Every other figure,
path,
line and commit in the eight questions holds on `main` at `21b7a11d62`.

## Options designed against the real mechanism, and where they fail

I looked for a missing plausible option for each question and followed each until it failed or stood.

- Question 1,
  declare no limits for the virtual writer's entry (Pi calls unset limits "unknown (0)").
  Not shown to fail,
  as a reading:
  the message names the answering member,
  a zero window skips the pre-request check,
  and Pi's docs bless unset limits (finding 13).
  What a zero output cap does is unmeasured,
  so it is not offered;
  a disposable-home control would measure it.
- Question 1,
  drop the four plugin copies.
  Not offered by the page and not offered here:
  `Model.contextWindow` is a required number in Pi's types,
  and what a window of `undefined` does after a turn (`undefined` makes `contextTokens > contextWindow - reserve` compare against `NaN`,
  so no threshold compaction) is a reading I did not run.
- Question 2a,
  drop the Neuralwatt flex rows and let the router's `flex_floor` cap do the bounding.
  Fails:
  the cap counts one Pi session's calls and cannot count another process's (README lines 811 to 813),
  and the driver's row is the cross-process bound.
- Question 2a,
  read at a refusal and hand the number to the driver.
  Fails:
  no channel from a run to its launcher exists (the third read's finding 7 stands:
  `start-a-batch-in-its-own-unit.ts` forwards only the caller's `PI_RUNS_POOL_LIMITS`).
- Question 2b,
  a run-time learner that lowers a Qwen row on each quota ending and raises it after a quiet spell.
  Fails on the comment's own finding:
  endings come at any count,
  and the first form "would only walk the pool down to nothing" (`pool-limits.ts` lines 248 to 250);
  there is also no channel from a run to the launcher.
- Question 2b,
  drop the bound on the Qwen rows.
  Fails:
  the table is also the order in which default runs overflow to the next pool,
  so an unbounded first pool takes every default run (the owner's 2026-11-26 order "Qwen,
  opencode-go,
  flex" is by overflow),
  and the project chose "Keep 5" on 2026-11-23.
- Question 3,
  the Pi plugin hands the builtin catalog's rows to the Pi-free core at run time.
  Stands as a variant for the Pi side only:
  the DSH plugin shares the core and has no Pi,
  so the typed table stays for it.
  It is Question 1's mixed answer (read in the Pi plugin,
  keep the neutral core's copy) and needs no separate option.
- Question 6,
  no recording at all.
  Fails:
  the plan's offline gate and `pi --list-models` with no network need a catalog before any read.
- Question 7,
  learn Node's timer ceiling from Node.
  Fails:
  the constant's own comment says a larger delay "overflow[s] to a one-millisecond Node timer" (`advisor/src/constants.ts` line 44),
  so the guard exists to avoid the mis-set timer a probe would cause.

## Which picks a recorded sentence already determines

Asked as the brief asks:
is any question not the owner's,
because its options differ only in cost while one is plainly better,
or a recorded decision determines the answer?

- Questions 1 and 3.
  Option B in each is a typed copy with a comparison,
  which the rule's words exclude ("read from its owner at build or run time ... never typed as a number") and the owner's note allows to be avoided ("build time is fine too").
  So A follows from the rule's sentence and the note,
  and the owner's choice is only the cost each A names:
  a Pi dependency in the package the DSH plugin shares.
  If he declines that cost,
  B is his exception to his own rule for that package,
  and the question should say so.
  Asked as the page asks them,
  with B as an equal alternative,
  they hide that the rule has already chosen.
- Question 2a.
  A follows from two owner sentences (the rule's option text,
  "the driver's pool table ... becomes a finding too",
  and 2026-11-18,
  "published rate limits or end points ... should be preferred and called at key times"),
  unless the credential cost is unacceptable.
  The owner's choice is that cost,
  which the page understates (finding 8).
- Question 4.
  The rule's words "a limit someone else owns" already say a reserve that is our own need is not covered.
  What is left to the owner is the session's wider reading,
  "a window,
  a margin or a reserve",
  which he never wrote;
  A follows from his words,
  and the question asks him to confirm or widen them.
- Question 2b.
  For the DeepSeek row the project already chose "Keep 5" on 2026-11-23 (finding 3).
  What is open is the standing policy,
  which is the owner's.
- Questions 5,
  6 and 7 are the owner's:
  their options differ in what they deliver,
  not in cost alone,
  and no record decides them.

## Do the questions contradict one another

One contradiction and three dependencies:

- Question 7's recommended option contradicts Question 1's ranking (finding 6).
  Ask Question 1 first.
- Question 2a's recommended option keeps a typed margin of two,
  and Question 4 decides whether margins and reserves count (finding 8).
  Ask Question 4 first.
- Question 6's recommended option keeps a typed recording while Question 3's recommended option removes typed numbers from the Qwen table.
  They are reconcilable by one stated principle,
  which neither question states:
  a build-time read of a file Pi ships needs no network and is accepted (the owner's "build time is fine too"),
  and a read of a provider's network endpoint at build time is the cost Question 6 weighs.
  My Question 6 states it.
- Question 3's "third form" (a person-run regeneration) depends on Question 6,
  as the page says.
  Ask Question 6 before Question 3's third form is spoken of,
  or leave the form out of Question 3,
  which my wording does.

Questions 2b and 5 depend on none of the others.

Order I would ask them in:
1,
3,
4,
2a,
2b,
6,
5, 7.
Question 3 follows 1 because both are "read Pi's shipped data at build time or compare it",
and Question 7's image-block entry rides Question 3's answer.

## The questions as I would put them

Each is in the question tool's form:
a header of at most twelve characters,
one paragraph of question text that carries its own ranking,
and two to four options,
each with a label of at most five words and a description that says how it works,
what it stores for good,
what it gives up,
and an example.
The best option is first and marked "(Recommended)".
The rankings are a reviewer's,
by what each option delivers;
the owner decides.
Question numbers stay the page's,
so the owner and the page agree.
Each question stands alone:
none cites another's number.
Under each question,
"Sources for the wording" gives the lines the claims rest on,
for the page's author,
not for the owner.

### Question 1: how should the plugins' copies of Pi's default window and output cap be made?

Header:
Pi defaults

Question text:
Pi gives a model that declares no context window a window of 128,000 tokens and an output cap of 16,384,
and a model an extension registers gets nothing unless the extension's own code declares it.
This repository declares that pair in five declarations that hold six numbers:
the virtual writer's catalog entry before a session starts (the virtual writer is the plugin's model `writer`,
which tries several providers in turn;
two numbers;
Pi's own docs call a virtual model's unset limits "unknown",
and whether this entry could carry none has not been measured),
the Neuralwatt plugin (two numbers,
used where the provider's list states no limit;
the Neuralwatt plan you accepted on 2026-11-07 says to fall back to these two Pi defaults),
and the Qwen listing package that the DSH plugin (this repository's second harness,
beside Pi) shares (two numbers,
used the same way).
Only the writer's copy is checked against Pi,
by a control under the package's `verify:extension` task;
the other copies are compared only with themselves.
Your rule of 2026-11-29 says a limit someone else owns is read from its owner at build or run time and never typed,
and your note says build time is fine.
How should the five declarations be made?
Ranking:
A > B,
because A delivers Pi's own numbers at every build with nothing typed to go stale,
where B delivers a failing check only on the day someone runs it and leaves six typed numbers that a Pi change makes wrong in between;
a mixed answer is reachable (A for the plugins,
B for the neutral Qwen package).

Option A,
label "Generate at build (Recommended)":
How:
a build step asks the installed Pi,
through its public `ModelRuntime`,
what window and cap it gives a model that declares neither,
and writes a file the package imports;
the file is not checked in.
Example:
with Pi 1.7.0 it writes 128,000 and 16,384;
with a Pi that gave 200,000 the next build writes 200,000,
no edit.
Stores:
nothing for good.
Gives up:
each of the three packages needs the installed Pi when it builds,
so a build without it fails where it now succeeds,
and the Qwen listing package,
which carries no Pi types today because the DSH plugin shares it,
gains that dependency.

Option B,
label "Keep typed,
add checks":
How:
each package gets the comparison the writer's copy already has:
compose a model that declares neither limit through the installed Pi and fail when the pair differs.
Example:
with a Pi that gave 200,000 the check fails and a person edits five declarations.
Stores:
the six numbers and four more checks.
Gives up:
your rule's word "read":
a comparison reports a difference and does not supply the number,
so between runs of the check a copy can be wrong and nothing notices.

Sources for the wording:
`provider-composer.js` lines 84 to 111,
133 to 150 and 181 (installed pi-coding-agent 1.7.0);
`rate-limit-fallback/src/model-pools.ts` lines 119 to 144;
`src/verify-provisional-limits.ts` (the control) and `mise.toml` lines 35 to 37;
`neuralwatt/src/constants.ts` lines 22 and 28;
`qwen-token-plan-individual-listing/src/model-facts.ts` lines 126 and 134;
`doc/planning/neuralwatt-pi-plugin.md` lines 190 to 192;
Pi's code and docs on a virtual model's limits in finding 13 (readings:
`member-attempt.ts` lines 202 to 260,
`agent-session.js` lines 317 to 322,
477 to 479,
539 and 2508 to 2510,
`docs/virtual-models.md` lines 29 and 58).

Changed from the page:
cites the accepted proposal's fallback line;
"five declarations" and "Neuralwatt plugin" instead of "four copies in the two listing packages";
drops "cannot be left out" for the writer's entry,
which Pi 1.7.0's code does not support as a reading (finding 13),
and says it is unmeasured.

### Question 2a: should the Neuralwatt flex run limits follow what Neuralwatt enforces for this account?

Header:
Flex limits

Question text:
The driver,
which starts the Pi runs,
lets at most 20 runs be going at once on Neuralwatt's DeepSeek flex lane,
and 20 on its Kimi flex lane (closed now;
20 is the number it returns to).
The 20 is your "Change flex concurrency to 22-2=20 per model" of 2026-11-11:
22 is your 2026-11-10 "They have their own separate pool of 22 slots",
and the 2 is Neuralwatt's advice to keep 1 to 2 below the limit.
Neuralwatt publishes this account's number:
its rate-limits endpoint returns,
per model,
`flex_floor` ("the concurrency enforced for flex-lane (low-priority) requests").
The only reading on record is of 2026-11-09,
for the DeepSeek model alone,
tier max:
`flex_floor` 22 (nothing on record reads the Kimi model).
That number counts requests in flight,
not runs:
in the trial of that day,
with up to twenty runs going,
open requests were a median of 7 and at most 15.
When you chose your rule of 2026-11-29 you were told the driver's table "becomes a finding too".
On 2026-11-18 you said,
about the virtual provider's members,
that published rate limits or endpoints "should be preferred and called at key times",
and the plugin already reads this endpoint when a Neuralwatt member refuses;
the driver never reads it.
Should the two flex limits follow what Neuralwatt enforces for this account?
Ranking:
A > B,
because A follows the account in every state it can be in,
including a lowered lane,
where B delivers your number in every state and never moves;
A's added way for a start to fail is a cost of A,
not something B delivers.

Option A,
label "Read flex_floor at start (Recommended)":
How:
before it starts a run,
the driver reads the model's `flex_floor` from Neuralwatt's endpoint and sets that lane's limit to it minus 2,
the way `PI_RUNS_POOL_LIMITS` sets a limit today;
the key would come from the Neuralwatt plugin's own credential chain (Pi credential,
then the encrypted store,
then the environment;
a first read in a fresh process measured 1.1 s,
and each decryption call is bounded at 15 s).
Example:
on the 2026-11-09 reading it gives 20,
as today;
if Neuralwatt lowers the lane to 14,
the next start sets 12.
Stores:
nothing for good;
the 2 stays typed until the question about margins and reserves is answered.
Gives up:
the driver,
which today only masks the credentials it finds,
would use one for the first time;
a start gains a request and a new way to fail (a stated fallback is needed);
and a count of requests still becomes a count of runs one to one,
as in your 22-2=20.

Option B,
label "Keep 20,
correct comments":
How:
the rows stay at 20 and each row's comment is corrected to say where its number came from;
a batch that must be lower sets `PI_RUNS_POOL_LIMITS=neuralwatt-flex=<n>` by hand.
Example:
flex stays 20 whatever Neuralwatt enforces.
Stores:
the number.
Gives up:
a number the provider changes is followed only when you change the table or a batch overrides it,
so a lowered lane shows up as refusals the router hands on;
and it is the case your rule's option text said would become a finding.

Sources for the wording:
`pool-limits.ts` lines 126 to 128,
147,
151 to 154,
199 to 207 (the Kimi row;
"Neuralwatt rate limits are per model" and "until upstream clarifies or we hit something",
lines 203 to 204);
`doc/planning/pi-agent-concurrency-limit-and-the-2026-11-09-trial.md` lines 10 to 16 and 26 to 29;
`doc/decision/pi-virtual-provider-fallback-owner-answers-2026-11-18.md` lines 51 to 54 and 69 to 71 (said about the virtual provider);
`doc/decision/owner-answers-of-2026-11-29-...md` lines 1781 to 1782;
`rate-limit-fallback/README.md` lines 625 and 794 to 813;
credential chain in `neuralwatt/src/credential.ts` lines 1 to 16 and `constants.ts` lines 80 to 91;
the driver reading Pi's credential files only to mask them in `subagent-driver/src/pi-credential-values.ts` lines 1 to 37.

Changed from the page:
adds the option-text sentence,
the scope of the 2026-11-18 words,
the Kimi row's missing reading,
where the key comes from and what the driver does with credentials today,
the margin's dependence on the reserves question,
and the one-to-one request-to-run mapping.

### Question 2b: may a measured refusal keep setting a run limit on the Qwen plan's rows?

Header:
Qwen rows

Question text:
Two driver rows sit on the Qwen Token Plan,
each at 5 runs at once:
the DeepSeek model,
which is the first member of the virtual writer (the model that tries several providers in turn),
and `qwen4-max-preview`,
which only a run that names it uses and which no virtual model routes to,
so a quota refusal ends that run (Pi never retries the plan's quota answer).
The plan publishes no concurrency number a client can read;
its FAQ recommends from "1-2 Agents" on the smallest personal tier to "6-8 Agents" on the largest.
The `qwen4-max-preview` row was your 18 (2026-11-11).
On 2026-11-13 a session lowered it to 5 from eighteen quota 429s,
under your "You're responsible for the driver,
the wrapper,
mpm,
cargo.
If you find a issue you or a subagent fix it.",
and corrected the same day:
five does not prevent the answer,
because three more endings came with two and three runs going.
By the driver comment's counts,
endings came in 2 of 297 minutes with five or fewer runs going against 8 of 67 minutes with six or more (two minutes is a small sample,
and six to nine runs on the plan's DeepSeek model ran beside each ending,
which the comment says may or may not count against the same limit).
The DeepSeek row's 5 is that number carried across,
not measured on its model.
On 2026-11-23 the project,
asked in the question tool about the DeepSeek row,
chose "Keep 5",
with the cost "the two pools of 5 on one plan may together pass the provider's advice of six to eight";
"Measure first" and "Lower to 3" were not chosen,
and the 2026-11-26 record adds "until a run measures this model's".
The driver's Kimi comment states the policy the table has followed since:
"Only a measured refusal seen since sets any lower number."
The `opencode-go` row (20,
never moved by a refusal) is not asked here.
May a measured refusal keep setting these two rows?
A different answer for each row is reachable.
Ranking:
A > B,
because A delivers the number the project chose on 2026-11-23 and a table only you move,
where B delivers a row that can follow the endings (about eighteen times as frequent per minute at six or more runs as at five or fewer),
but what lowering below five would buy is unmeasured,
and the comment found endings at two and three runs.

Option A,
label "Only your word (Recommended)":
How:
both rows stay at 5 and change only when you say so;
a session that sees a quota ending reports it to you,
with the runs going counted by hand from the run feeds as on 2026-11-13 (no tool counts them).
Example:
the next quota 429 on `qwen4-max-preview` ends that run,
is reported,
and the row stays 5;
a refused writer request on the DeepSeek row goes on to the next member.
Stores:
nothing new.
Gives up:
any further lowering that might buy fewer endings,
and the 2026-11-26 line "until a run measures this model's";
runs on `qwen4-max-preview` keep ending at the measured rate.

Option B,
label "A session may lower it":
How:
a session lowers a row from endings it measured,
writes the counts in the row's comment and commits,
as on 2026-11-13.
Example:
eighteen quota 429s between 13:56:41 and 15:15:53 took the `qwen4-max-preview` row from 18 to 5.
Stores:
the number and its measurement.
Gives up:
the project's answer of 2026-11-23 to keep 5 is reopened by a session's reading;
each lowering spends capacity,
and no count has been found that prevents an ending.

Sources for the wording:
`pool-limits.ts` lines 78,
207,
225 to 250,
258;
`rate-limit-fallback/src/model-pools.ts` lines 36 to 53 (the members);
pi-ai 1.7.0 `dist/utils/retry.js` lines 4 to 17 and 258 (`insufficient_quota` and `quota exceeded` still listed as not retryable;
the comment cites 1.5.2);
`doc/decision/pi-driver-closed-pools-and-the-worktree-launchers-default.md` lines 5 and 15 to 26;
`doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md` lines 47 to 49;
the FAQ tiers:
`pool-limits.ts` lines 245 to 247 and the page's own entry (lines 1726 to 1729);
`opencode-go`:
`pool-limits.ts` lines 168 to 170 and `git log -G"OPENCODE_GO"`.

Changed from the page:
the 2026-11-23 answer is quoted;
the counts are the comment's,
and the ranking no longer says lowering buys nothing;
the handoff is attached to the row it covers;
"reported" is a session's hand count;
the FAQ tiers are corrected;
`opencode-go` is named as not asked.

### Question 3: how should the thirteen rows of the Qwen Token Plan facts table be kept?

Header:
Qwen table

Question text:
The window and output cap of the first Qwen member of the virtual writer (the model that tries several providers in turn) come from a table of thirteen chat rows,
each at 1,000,000 tokens with output caps of 131,072,
65,536,
384,000 or 393,216.
The Qwen plan's design record rules that a Pi catalog row wins over documented facts and that known rows keep Pi's numbers "byte for byte";
no answer of yours on file says the ruling is yours (the record's two owner answers are other ones).
It names one disagreement:
Alibaba documents 393,216 maximum output for the DeepSeek V4.1 Flash family while Pi's catalog records 384,000
(Alibaba's page also says "up to 384K-token maximum output",
and 384 times 1,024 is 393,216,
so the two may be one figure rounded two ways;
that is an inference,
not checked against Pi's source).
The installed Pi (pi-ai 1.7.0) holds twelve of the thirteen rows with both numbers equal,
has no row for `qwen4-max-preview` (the table's one documented row),
and holds one row the table lacks,
`qwen4-max`.
By the Qwen plan's account of pi-ai 1.5.2,
Pi's catalog is generated from an allowlist and models.dev facts,
so it is a copy of Alibaba's facts,
not Alibaba's page.
Its image-capable rows also carry the image-input limits the Qwen plugin types by hand (2,000 wide,
2,000 high,
4,718,592 bytes,
JPEG quality 80).
Your rule of 2026-11-29 says such a number is read from its owner at build or run time or learned from its refusal.
How should the table be kept?
Ranking:
A > B,
because A leaves twelve rows and the image block with no typed number and takes what Pi ships at every build,
where B delivers a diagnosis only when the test runs and keeps every row typed until a person edits it.

Option A,
label "Generate twelve rows (Recommended)":
How:
a build step reads,
for the table's own twelve ids,
the name,
window,
output cap,
input kinds,
reasoning flag and image-input limits from the installed Pi's Qwen catalog by file path under the installed package (the catalog file is not in pi-ai's exports map),
and writes a file the package imports;
the file is not checked in;
`qwen4-max-preview` stays one typed row citing the 2026-11-11 audit,
and the effort maps and compatibility pins stay typed because they are no limits.
Example:
today it writes 1,000,000 and 384,000 for `deepseek-v4.1-flash-1017`;
a later pi-ai carrying 393,216 writes that,
no edit.
Stores:
one typed row.
Gives up:
the table follows Pi's catalog,
not Alibaba's page;
the listing package,
which the DSH plugin (this repository's second harness,
beside Pi) shares and which carries no Pi types today,
gains Pi at build time;
`qwen4-max` is not picked up unless you say so;
and whether a later Pi that drops a row changes membership is unmeasured.

Option B,
label "Keep typed,
test against Pi":
How:
a unit test reads the installed catalog and fails when any of the twelve rows differs in either number;
no key and no network.
Example:
a pi-ai release that changed one row fails the test and a person edits the table.
Stores:
the table and one test.
Gives up:
thirteen typed rows where your rule asks for none;
a test compares and does not read,
so the table is wrong between test runs;
and the package needs the installed Pi as a test dependency anyway.

Sources for the wording:
`doc/planning/qwen-token-plan-individual-provider.md` lines 42 to 46,
142 to 162,
198 to 205,
251 to 267,
563 to 580;
my re-run over `qwen-token-plan-individual.json` and `model-facts.data.ts` (12 equal,
`qwen4-max-preview` absent,
`qwen4-max` extra);
pi-ai's `package.json` `exports` (`./providers/*` resolves to `./dist/providers/*.js`);
reading through Pi's `ModelRuntime` instead is an untested route for builtin rows;
the image block in `qwen-token-plan-individual/src/projection.ts` lines 47 to 65 and on 7 of 7 image rows of the catalog.

Changed from the page:
the image-input limits ride this read (and leave the question about numbers copied from documents);
the unexported file path and the extra row are said;
Pi's catalog is called a copy,
not the owner;
the pins stay typed because they are no limits;
the person-run third form is dropped.

### Question 4: do the goal reviewer's and the advisor's own reserves count under "no fix types a window, a margin or a reserve"?

Header:
Reserves

This question can go as it stands (page lines 4884 to 4953).
With the two optional clauses of finding 14 it reads:

Question text:
The goal reviewer subtracts 16,384 tokens of output room and 256 of framing from a model's window,
then turns tokens into characters at four per token;
the advisor subtracts 32,000 and 256 the same way (its four is a shared constant).
Their owner is us:
no provider publishes how much room a reviewer needs.
Two records give their origin:
the goal's three copy the advisor's calculation by the goal plan's decision,
and the advisor's 32,000 replaced 16,384 after a Kimi K3 call ended on `stopReason: "length"` because reasoning had spent 15,664 of the 16,384 output tokens before any answer.
The working reading recorded for your sentence "Nothing should manually set context limits to a number" is "no fix types a window,
a margin or a reserve" (a session's words,
unapproved).
Do these reserves count?
Ranking:
A > B,
because the reserve is the reviewer's own need,
which no provider publishes,
and the advisor's value has a recorded failure behind it that a model's published cap would not have prevented (the cap was 16,384 and reasoning spent it anyway);
B delivers a number that is not the reviewer's need and spends evidence room nobody has measured.

Option A,
label "No,
cite each record (Recommended)":
How:
keep the five values and write beside each the record that explains it,
which is what the rule for a shipped limit asks.
Example:
a comment beside 32,000 names the call that ended on length,
so a reader sees why it is larger than the goal's copy.
Stores:
one citation per value.
Gives up:
the goal's 16,384 keeps copying a value the advisor has since raised,
so the reviewer reserves less output room than the advisor;
and no record measures how long a verdict actually is (searched in `doc/planning`,
`doc/troubleshooting`,
`doc/decision` and `doc/audit`;
none run).

Option B,
label "Yes,
derive from the model":
How:
take the output reserve from the candidate's own published output cap,
and the characters-per-token estimate from one of Pi's estimators (the pi-ai one counts 3.5,
the coding agent's compaction code counts 4),
in place of a typed four.
Example:
a candidate whose output cap is 65,536 reserves 65,536 of its window for a verdict.
Stores:
nothing.
Gives up:
evidence room by an amount nobody has measured,
because a model's cap is a ceiling and a reviewer's need is far smaller;
and the 256-token framing allowance still has no owner to read from.

Sources for the wording:
`goal/src/constants.ts` lines 55,
60,
65;
`advisor/src/constants.ts` lines 51,
56;
`model-selection/src/token-estimate.ts` line 18;
`doc/planning/pi-goal-stop-hook.md` lines 643 to 656;
`doc/troubleshooting/pi-advisor-reasoning-output-exhaustion.md` lines 102 and 300 to 302;
owner's record lines 1722 to 1733;
pi-ai `dist/utils/estimate.js` (3.5) and pi-coding-agent `dist/core/compaction/compaction.js` lines 215 to 251 (4).

### Question 5: does the rule reach this account's own Pi configuration?

Header:
Account file

Question text:
The account's Pi models file holds 36 lines (by `grep -c ''`),
5 naming `contextWindow`,
5 containing the value 750000 and 2 naming `modelOverrides`;
no line names a virtual writer member.
A dated audit (2026-10-17) records overrides in that file that set `contextWindow` to 750000 for three GPT models under Pi's `openai` provider and two more under `openai-fast`,
and the project's model-retirement plugin was built and verified so that such overrides survive (Pi applies an override last,
after the bundled catalog and any extension's list).
The file changed on 2026-11-17,
after the audit,
so today's names are not re-read here.
Nothing in this repository writes the file;
whether the overrides are your hand edits is yours to say.
The 2026-11-29 record says this account's Pi configuration "holds no model with a typed window (three providers,
no model rows)" (its words do not say whether overrides were in that count).
Your sentences were "Nothing should manually set context limits to a number.
I consider that a code smell."
and then "Any limit someone else owns",
with "build time is fine too.
Example:
Rust macros."
An override typed into that file sets a context limit to a number by hand,
and it can also correct a bundled catalog without waiting for a Pi release.
Is the rule meant to reach these overrides?
Ranking:
A > B,
because A keeps a local correction that works today,
applies to every session on this machine and needs no provider read at start,
where B delivers a configuration with no hand-typed window at the price of that correction and of a provider read for each model that had an override.

Option A,
label "No,
leave them (Recommended)":
How:
the page records the five as outside the rule's scope;
a person who changes one reads the provider's own number first,
as in code.
Example:
an override that raises a GPT model's window to 750000 stays,
and every Pi session on this machine that uses that model uses it.
Stores:
nothing.
Gives up:
five typed windows keep serving every session and nothing compares them with a provider's number.

Option B,
label "Yes,
reach them too":
How:
each override either goes or is replaced by a value a start reads from the provider.
Example:
an override naming 750,000 is dropped,
and the provider's own number (or Pi's bundled one) applies.
Stores:
nothing.
Gives up:
the local correction (a custom model row in the same file does the same job and would go too),
and a start needs a provider read for each model that had an override.

Sources for the wording:
counts above (lines only,
no content);
`doc/audit/dsh-setup-gaps-2026-10-17.md` lines 967 to 971;
`doc/decision/pi-model-retirement.md` lines 187 to 191;
`doc/planning/pi-model-retirement.md` lines 150 to 155;
`provider-composer.js` lines 355 to 370;
owner's record lines 1722 to 1724,
1747,
1756 onward.

Changed from the page:
names the overrides from the dated record and the retirement decision;
drops "the only way to correct a catalog Pi ships wrong";
quotes the 2026-11-29 count without reading it either way.

### Question 6: does your rule of 2026-11-29 change what you answered on 2026-11-07, that the Neuralwatt plugin serves a checked-in snapshot first?

Header:
Snapshot

Question text:
The Neuralwatt plugin keeps a checked-in recording of the provider's model list (the "snapshot"):
27 entries fetched on 2026-10-22 with prices merged on 2026-11-07,
holding each model's window (27 of them,
each written twice) and,
for 15 entries,
an output cap (69 literals in all).
It registers the recording at once,
so `pi --list-models` and the startup model choice work with no network;
then at every session start and reload it replaces the catalog from the provider's live list (bounded at 10,000 ms) and keeps the recording only if that read fails,
times out or maps to zero models.
On 2026-11-07 you accepted the plugin's plan,
whose "Owner answers" list records your answer `parity` as "full behavioral parity.
Snapshot first,
bounded live listing fetch,
...",
with the accepted offline rule ("the checked-in snapshot serves whenever the fetch fails,
times out,
or maps to zero serviceable models")
and the accepted risk ("The snapshot can serve stale models during an outage until someone runs `refresh-snapshot`").
That task was added on 2026-11-07,
after the fetch,
and nothing shows it has rewritten the file;
the live list holds 24 ids against the recording's 27 (six gone,
three new,
among them `kimi-k3.1-pro-flex`,
the model the driver's Kimi pool names),
and whether a start naming a model that arrived since resolves before the session-start refresh is not measured.
The Qwen plugin's recording pins membership only,
and its plan copied your Neuralwatt answer.
Your rule of 2026-11-29 came later.
Does it change your answer of 2026-11-07?
Ranking:
D > B > C > A.
D > B because D adds to B's generated recording a provider read before a model is resolved,
where B serves a copy as old as the last build until the session-start refresh answers.
B > C because B removes the checked-in values,
which is what your rule forbids,
where C only reads live first and keeps the 27-entry recording and its hand-run refresh as the fallback.
C > A because C reads the provider before it resolves a model and serves the recording only after a failure,
where A serves the recording first and live values only after the session has started.
A build-time read of a file Pi ships needs no network and your note allows it;
a build-time read of a provider's network endpoint is the cost B and D weigh,
and I did not read the repository's build graph,
so what that cost is in the containers and CI is not measured here.

Option D,
label "Both,
build and read (Recommended)":
How:
Options B and C together:
the recording is generated at build and not checked in,
and the plugin reads the live list in an async factory before Pi resolves a model,
serving the generated recording only when that read fails,
times out or maps to zero models.
Example:
with network,
`--model neuralwatt/kimi-k3.1-pro-flex` resolves against the live list;
with none,
the start waits up to the 10,000 ms bound,
then serves the recording generated at the last build;
a build with no network fails.
Stores:
nothing for good.
Gives up:
every build and test run of the listing package needs the network,
a build's output depends on the day it ran,
and a start with no network waits up to the bound before it resolves anything.

Option B,
label "Generate at build":
How:
a build step fetches the live list and writes the recording's files;
they are not checked in;
the built plugin still serves them first and offline,
and still refreshes live at each session start.
Example:
a build on 2026-12-01 writes the 24 ids then live,
without the six gone and with the three new;
a build with no network fails.
Stores:
nothing for good.
Gives up:
every build and test run of the listing package needs the network;
a build's output depends on the day it ran;
and the plan's offline gate (`pi --list-models` offline serving the recording,
a run-time check of the built plugin) still holds,
with its count of 27 changed.

Option C,
label "Read first,
recording after failure":
How:
the plugin fetches the live list in an async factory,
which Pi 1.7.0's docs and startup code say Pi awaits before it resolves `--model` (a reading,
not a run),
and serves the recording only when the read fails,
times out or maps to zero models;
the recording stays checked in as the fallback.
Example:
with network,
`--model neuralwatt/kimi-k3.1-pro-flex` resolves against the live list;
with none,
the start waits up to the 10,000 ms bound,
then serves the recording.
Stores:
the recording stays checked in and a person still refreshes it.
Gives up:
a start with no network waits up to the bound before it resolves anything (the number of listing requests per start does not change,
since today's session-start refresh already makes one).

Option A,
label "Keep as it is":
How:
unchanged:
the recording is served first,
the plugin replaces it from the live list at each session start,
and a person runs `refresh-snapshot` and edits the fetch date by hand.
Example:
the next refresh drops six ids and adds three.
Stores:
the recording,
69 literals and a hand-edited date.
Gives up:
offline,
or until the session-start refresh answers,
a value can belong to an id the provider no longer serves,
and a model that arrived since (three) is missing;
whether a start naming such a model resolves is not measured.

Sources for the wording:
`doc/planning/neuralwatt-pi-plugin.md` lines 8,
107 to 112,
231 to 234,
277 to 280,
415 to 418,
456 to 458;
`neuralwatt-listing/src/snapshot.ts` lines 17 to 24,
`mise.toml` lines 37 and 127,
`src/constants.ts` line 46,
my counts (27,
27,
15);
`neuralwatt/src/index.ts` lines 1 to 12 and 106 to 126,
`provider.ts` lines 249 to 330;
Pi 1.7.0:
`docs/extensions.md` lines 213 to 245,
`docs/custom-provider.md` line 21,
`loader.js` line 540,
`agent-session-services.js` lines 72 to 97,
`main.js` lines 673 and 743;
`qwen-token-plan-individual-provider.md` lines 8 to 9,
167,
174 to 176.
The 24 ids and the six and three are second-hand (the second read's capture),
checked here only against the snapshot's own ids.
The ranking reverses the page's (A first) because the reason it gave,
the offline gate,
still holds under B,
and its cost for C is not supported for an async factory (a reading).
It is a ranking by delivered capability and does not weigh the build graph,
which I did not read.

### Question 7: may a number copied from a document with no machine form stay typed when a note cites it?

Header:
Doc numbers

Question text:
Some limits someone else owns are published only as a sentence in a document,
and this repository copies each as a typed number:
Ghostty's 256-byte title buffer,
Node's largest millisecond timer (2,147,483,647),
Alibaba's "Wait about 1 minute before retrying" (60,000 ms,
used only when a Qwen refusal names no delay),
Neuralwatt's cap on a delay a refusal may ask for (60,000 ms,
from its documented `max_delay_s` of 60;
the pool also uses it as the hold on an unreachable member),
and Neuralwatt's "poll at most once per second" (1,000 ms).
Two of them may have a second source:
a Neuralwatt refusal body carries `retry_strategy.max_delay_s` itself (30 in the recorded one),
and the plugin's README says the poll endpoint is rate-limited (no capture of its answer to an over-rate poll is on record).
Pi's copy of the Qwen image-input limits is not asked here,
because it is data in Pi's catalog and goes with the question about the Qwen table.
Your rule says read from the owner or learn from a refusal.
May these five stay typed,
each with a note that names the owner and quotes the sentence?
A mixed answer is reachable,
entry by entry.
Ranking:
A > B,
because A keeps every guard each number exists for,
with its source named and testable by reading,
where B delivers values read from the producer for the cap,
which has a field,
and perhaps the poll interval,
whose endpoint is rate-limited,
but for Ghostty's buffer and Node's timer it removes the guard,
and for the cap it removes the protection against a wrong delay.

Option A,
label "Yes,
cited note (Recommended)":
How:
a comment beside each constant names the document and quotes the sentence.
Example:
Ghostty's 256 stays,
with a note naming Ghostty's source as the number's home.
Stores:
five numbers and their notes.
Gives up:
your rule's word "read" for each,
so a document that changes its sentence leaves the copy wrong until someone re-reads it.

Option B,
label "No,
read or remove":
How:
where a refusal carries its own value it is read first (the cap becomes the body's own `max_delay_s` when present;
a poll answered with a rate-limit refusal backs off,
if the endpoint sends one),
and where nothing carries one (Ghostty's buffer,
Node's timer ceiling,
Alibaba's one-minute fallback) the guard or the wait is removed.
Example:
a Qwen refusal with no delay field is no longer held a minute,
and a title of any length is sent.
Stores:
nothing.
Gives up:
Ghostty's guard (a title of 256 bytes or more is ignored by Ghostty),
the timer guard (a larger delay becomes one millisecond),
the Qwen wait,
and the protection of the cap against a body that asks for a wrong delay.

Sources for the wording:
`terminal-title/src/constants.ts` lines 22 to 30;
`advisor/src/constants.ts` lines 43 to 46;
`rate-limit-evidence.ts` lines 44 to 51,
600 to 623 and 796 to 811;
`member-capacity.ts` lines 155 to 162;
`rate-limit-fallback/README.md` lines 619 to 621 and 794 to 802;
`rate-limit-fallback/doc/captures.md` line 74 (`max_delay_s: 30`);
the image block in finding 5.

Changed from the page:
the image block leaves;
the exported-values clause leaves;
refusals' own fields are named;
a mixed answer is said to be reachable;
five entries,
not six.

## What is sound

- Every source-line citation in the eight questions that I opened holds on `main` at `21b7a11d62`,
  apart from the slips in findings 19 and 20 (finding 17's README citation is in the body,
  not a question).
  This includes `pool-limits.ts` lines 78,
  126 to 128,
  147,
  151,
  207,
  225,
  228 to 250;
  the goal and advisor constants;
  the plugin constants at `neuralwatt/src/constants.ts` lines 22 and 28 and `model-facts.ts` lines 126 and 134;
  `rate-limit-evidence.ts` lines 51 and 607;
  `member-capacity.ts` line 162;
  `projection.ts` lines 56 to 65;
  `provider-composer.js` lines 84 to 111,
  133 to 150,
  181,
  355 to 370;
  README lines 619 to 621,
  794 to 813 and 819 to 831.
- The owner's words are quoted exactly in every question:
  lines 1722 to 1724 and 1756 onward of the record,
  the option text at lines 1781 to 1782,
  the delegation,
  the voiding,
  the 2026-11-18 sentences.
  No question attributes to the owner a sentence that a record gives to a session;
  the page's opening section keeps "the owner's words",
  "the session's reading" and "this page's picks" apart,
  and the questions follow it.
- The page's Question 3 attribution is right:
  the facts-priority ruling is the Qwen plan's,
  and the record's two owner answers are other ones.
- Question 4 stands.
  Its figures,
  records and ranking hold,
  and its reasoning is by what each option delivers.
- Question 6's history is right:
  the task's first commit and date,
  the snapshot's header,
  the sixteen days,
  the plan's acceptance and its three quoted lines.
- Question 5's counts reproduce today (36,
  5, 2) and the member-name count is zero one pattern at a time.
- The Qwen table's twelve-of-thirteen reproduces,
  and so does the Neuralwatt snapshot's 69 (27 + 27 + 15).
- The withdrawn-questions section is sound where I checked it:
  each withdrawn question names the record or measurement that answers it,
  and the figures it quotes (the measured caps,
  the merge and commit dates) hold.
- Question 1's premise that a model an extension registers gets no default from Pi holds (`provider-composer.js` lines 133 to 150 for the legacy path,
  and the required `Model` numbers for the native path).
- The page labels itself unapproved and not final,
  names what it did not determine,
  and keeps its three earlier reads whole beside it.
- I looked for a missing option for each question and found none that stands beyond the ones in the questions above (section "Options designed against the real mechanism,
  and where they fail").

## What I did not check, and why

- Provider documents.
  I made no request to any provider,
  as told.
  The Neuralwatt field wording ("the concurrency enforced for flex-lane (low-priority) requests",
  "does not reflect live shedding",
  "an upper bound,
  not a guarantee"),
  Alibaba's FAQ sentences and tiers,
  Alibaba's "up to 384K-token maximum output",
  Neuralwatt's rate-limit and retry guide and Ghostty's behaviour are as the page and the third read give them.
  The only on-disk sources I could read for them are the driver comment (the FAQ's smallest and largest tiers),
  the plugin's captured refusal and README,
  and the page's own entries.
- The live list's 24 ids and which six and three differ.
  This is second-hand (the second read's capture);
  I checked the six and three against the snapshot's own ids only.
- Anything about the Synthetic package's fallback behaviour (it is not in this repository),
  and the page's "third-party Synthetic package" claims.
- Anything I read in Pi's source and docs that the page or I describe as a reading:
  the startup order (`main.js` 673 before 743),
  that an async factory is awaited,
  that a zero window on the pool entry skips the pre-request check and does not compact after each turn,
  that `contextWindow: undefined` compares to no compaction.
  I ran no Pi,
  so none is a measurement.
  A disposable-home start naming `kimi-k3.1-pro-flex` would sharpen the choice between Question 6's options A and C,
  and a disposable-home start of the writer with no declared pair would measure the missing option of finding 13.
- Whether Pi's `ModelRuntime` exposes the builtin Qwen rows to a build step.
  I know the control uses it for a provider declared in a models file,
  and I know the catalog JSON is not an exported subpath;
  I did not try the builtin lookup.
- The account's Pi models file beyond counts of matching lines,
  as told.
  Its present names,
  its provider count and who wrote its overrides are not read.
- The page's search method and counts (lines 316 to 454,
  "The counts,
  measured",
  the 586 lines in 103 files),
  its lists of tests and stand-ins,
  and its answers to the first and second reads.
  The questions do not rest on them.
- The picks in "What this page picked for itself,
  with the veto open",
  except where a question points at them (finding 6).
- The handover,
  which the page says is stale and which this page may not edit (the third read's finding 25).
- Whether the options' claimed costs for builds (the Qwen listing package gaining Pi at build time,
  a Neuralwatt build needing the network) match the repository's build graph and containers.
  I read the plugin and listing sources,
  not the task graph,
  and ran no build.
- `feed.jsonl` files and Pi session files,
  which I was told not to open.

# A third gate read of the typed-limits planning page after its second revision

This is a second-pass read,
unapproved and not final.
It was made by a Claude Sonnet 5.5 session that did not write the page,
started 2026-11-30T05:17 (creation time of its scratch folder),
and last edited 2026-11-30T05:48:32-05:00.
It is the same vendor as the first two gate reads.
Nothing I read names the vendor behind the Pi runs that wrote the page,
so it is a second pass and not shown to be an independent review in the project's sense (rule `IRW`).
It changes nothing in the repository,
makes no request to any provider,
and is not a verdict on the page's design.
Done and checked:
the page whole (4157 lines at merge `77052990c2`),
the owner's record section "Context limits are never typed as a number" with its rule-text subsection,
the second review whole,
the first review's summary,
method and findings 1 to 5,
and the page's answers to all seventeen of its findings
(I did not reopen a first-read finding the second read accepted),
the diff `git diff 77052990c2^1 77052990c2 -- doc/planning/` (the page's own part,
about 1400 added lines),
and every record and source file the diff's new statements rest on,
opened at the cited lines.
Open:
the owner's answers,
the page author's reply,
and the readings the page names under "Waits on a reading".

What I read and at which commit.
The page and every repository file below are as of `f5dd94ca0f` (2026-11-30T05:23:29-05:00).
`git diff --stat 77052990c2 HEAD` over `package/pi-plugin`,
`package/agent-harness-shared`,
`package/pi-shared/subagent-driver/src/pool-limits.ts`,
`driver-constants.ts` and the driver README is empty,
so every line citation in the page that held at the merge still holds.
Provider sentences were checked against the second read's captures
(kept under its scratch folder,
fetched 2026-11-30T04:08:42-05:00 onward),
which is second-hand:
I made no request to any provider.

## Summary

Twenty-five findings:
six block asking the owner,
eleven should be fixed before asking,
and eight are minor.
Of the page's six questions,
Question 4 can go to the owner as it stands.
Questions 1,
2,
3,
5 and 6 cannot:
Question 1 states Pi's behaviour wider than its source;
Questions 2,
3,
5 and 6 each state what a record decided wider or narrower than the record,
or leave out the owner's own words that bear on the choice.
The second read's seventeen findings were mostly mended:
nine answers stand,
seven stand in part,
one does not stand as answered (its finding 12),
and where an answer says a thing was done that was not (the labels,
the revision time) I say so in Findings 8 and 17.

The six that block:

1. Finding 1.
   Question 2's account of "the table's history" attaches a withdrawn rule to the wrong provider and row,
   and presents the six rows as "your numbers" although two came from a session's reading of refusals after the voiding.
2. Finding 2.
   Question 2 and the page's "Waits on a reading" call this account's Neuralwatt numbers unknown,
   and call the run-to-request conversion unmeasured,
   while a repository record holds the account's reading of 2026-11-09 and an in-flight measurement,
   and the owner's 2026-11-18 words "These should be preferred and called at key times" are not cited at all.
3. Finding 3.
   Question 3 says "you settled" what is a ruling in the Qwen plan's "Settled decisions",
   a section whose owner answers are two others.
4. Finding 4.
   Question 6 cites the Qwen plan's unasked adoption for a Neuralwatt snapshot and omits the owner's own answer on that snapshot,
   `parity` in `doc/planning/neuralwatt-pi-plugin.md`.
5. Finding 5.
   Question 6 says the snapshot was "fetched 2026-10-22 by the package's `refresh-snapshot` task",
   but that task first appears on 2026-11-07,
   after the fetch,
   and the file's header (entries kept that the endpoint has dropped) is not what the task,
   which rewrites every entry from the live list,
   would write,
   so Option A's condition "when a task produced it" is not shown for the file it blesses.
6. Finding 6.
   Question 5 tells the owner his sentence "was about code" where the record's words are "Nothing should manually set context limits to a number",
   which pre-answers the very scope the question asks.

## How this read was made

Provider reads:
none new.
The Neuralwatt guide,
models reference and live list,
the Alibaba model and FAQ pages and Pi's models page
were read from the second read's saved copies (fetched 2026-11-30T04:08:42-05:00),
and every provider sentence the page quotes that I looked for is there as quoted
(`flex_floor` "is the concurrency enforced for flex-lane (low-priority) requests",
"does not reflect live shedding",
"The burst ceiling is an upper bound,
not a guarantee",
"Do not hard-code the burst number",
the account table with Max floor 15 and ceiling 20,
`null` meaning "no separate output cap",
the FAQ's "Standard 3-4 Agents" and "Pro 6-8 Agents",
and Alibaba's "up to 384K-token maximum output" beside Max Output Length 393216).
The captured Neuralwatt list has 24 entries and 8 with a null output cap,
as the page says.

Controls I ran before trusting a result:

- The broad pass reproduces:
  586 lines in 103 files,
  and 2 lines over `.toml`.
- The Qwen table parse (check 3 below) first returned 12 chat rows,
  not 13,
  because a comment sits between `{` and `id:` on the `qwen4-max-preview` row.
  I caught it against two independent counts on the file
  (`grep -c "kind: 'chat'"` gave 13 and `contextWindow` appears on 13 lines),
  fixed the pattern,
  and the parse then returned 13.
  The kept scripts and outputs are beside this file.
- The account's Pi configuration was read by line counts only,
  no value printed:
  `~/.pi/agent/models.json` has 36 lines by `grep -c ''` (35 by `wc -l`),
  5 lines naming `contextWindow`,
  2 naming `modelOverrides`,
  0 naming `maxTokens`.
  These match the page.
  One combined count over the writer members' name patterns matched no line;
  I did not split it by pattern.

Limits I kept:
no test,
build or `mise` task;
no provider request;
no `feed.jsonl`,
Pi session file,
or value from the account's configuration.

## Findings that block asking the owner

### Finding 1: Question 2 attaches a withdrawn rule to the wrong row, and calls six rows "your numbers" when two came from refusals

Seriousness:
blocks asking the owner.

Page:
"Question 2" paragraph "You have been here before with this table" (page line 3831,
the sentence at line 3838),
Option A's heading "the rows stay your numbers" (line 3848) and the closing sentence (line 3845),
and the pool-table text that says the same (lines 815 to 819 and 2784).

Wrong,
in three parts.

First.
The question tells the owner that after the Neuralwatt downgrade he voided,
"the driver's own comment records that a rule of lowering a row by one at each such ending was withdrawn."
Read in place,
that sentence is the last of the comment on `QWEN_PLAN_QWEN4_MAX_PREVIEW`
(`package/pi-shared/subagent-driver/src/pool-limits.ts` lines 221 to 251,
the sentence at lines 248 to 250),
and "such ending" there is a run ended by the Qwen plan's "429 ... Allocated quota exceeded" (lines 228 to 233).
It is another provider,
another cause (a rate quota,
with "the answer comes at any count"),
and the comment gives the withdrawal's reason as its author's,
not as an owner's word.
The Neuralwatt voiding (`doc/decision/pi-driver-and-provider-owner-answers-2026-11-09-to-2026-11-11.md` lines 38 to 46)
and this withdrawn rule are two records,
and the question joins them as one history.

Second.
After the owner's voiding the same file lowers rows from refusals,
and says so:
the qwen4 row went from the owner's 18 ("Make the Qwen 4 pool 18",
line 225) to 5 on 2026-11-13
("The limit now is measured",
line 228,
with the owner's "You're responsible for the driver ... If you find a issue you or a subagent fix it."
at line 235),
and the Kimi flex comment ends "Only a measured refusal seen since sets any lower number" (line 207).
The DeepSeek row's 5 is that number carried over
("taken from {@link QWEN_PLAN_QWEN4_MAX_PREVIEW} on the same plan rather than measured on this model",
line 78),
which the page calls "from the owner's words about a sibling model" (page line 843) and counts among "four of the six rows rest on the owner's words alone" (line 902).
The comment does not say owner's words for that 5,
and the record the page cites for it
(`doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md` line 47:
"Qwen's room is 5 runs at once,
the figure the pool table took from another model") is the record's own text,
not a quotation of the owner.
So "Should the six rows stay your numbers" (line 3845) is false for at least two rows,
and the question omits the one precedent that bears most on "may a refusal ever move one".

Third.
Option B treats the voiding as a standing bar ("it reopens the 2026-11-11 voiding for that exception",
line 3883),
while the owner's voiding was of one episode's 429s after he fixed the account state it named,
and the table has since been moved by refusals under his delegation.
That may still be the owner's meaning,
but it is his to say,
and the question has not shown him the precedent.

Mend:
tell the two records apart (the Neuralwatt voiding is the owner's;
the withdrawn "lower by one" rule is the Qwen row's own comment,
about Alibaba's quota 429s);
list which rows carry the owner's number (flex 20 and Kimi flex 20 from "22-2=20",
opencode-go 20 carried across the reopening,
standard 18 now closed) and which carry a session's reading of refusals (qwen4 5,
and the DeepSeek 5 copied from it);
quote line 207's policy sentence;
and ask whether a measured refusal may keep setting a lower number,
as it did on 2026-11-13,
with that fact in view.

### Finding 2: Question 2 and "Waits on a reading" call known numbers unknown and omit two owner statements about published limits

Seriousness:
blocks asking the owner.

Page:
Question 2 (line 3829:
"one run may hold more than one request";
lines 3885 and 3886:
"a conversion from requests in flight to runs,
which nothing here measures";
line 3895:
"adding a conversion nobody has measured";
line 3897:
"the reading cannot be made here"),
"Which level this account holds" (line 956),
"This account's own Neuralwatt rate-limit numbers" (lines 3361 to 3395,
"this account's own values are unknown",
line 3394),
"What this page did not determine" (the first two bullets about the account's numbers and how requests map onto concurrency),
and the origin of 22 in "The driver's pool table" (line 874:
"The 22 under it came from a refusal that named it").

Wrong.
The page does not cite `doc/planning/pi-agent-concurrency-limit-and-the-2026-11-09-trial.md`
(`rg` over the page for "pi-agent-concurrency" finds nothing),
which holds three things the question needs.
Lines 10 to 16:
"At 2026-11-09T06:19:41Z,
`deepseek-ai/DeepSeek-V4.1-Flash` read `effective_concurrency` 20,
`floor` 15,
`flex_floor` 22,
`burst_ceiling` 20 and `burst_active` true,
on tier `max`."
The owner "found that `GET https://api.neuralwatt.com/v1/rate_limits` reports the account's limits".
So the account's tier is on record (max),
and its `flex_floor` was 22 on that date.
The 22 in the owner's "22-2=20" matches that reading and his own 2026-11-10 words
("They have their own separate pool of 22 slots",
`pool-limits.ts` line 147),
and the driver's comment says the later 429 ("max 22 in flight at once") "was that race",
that is,
it met the number,
not made it (`pool-limits.ts` lines 151 to 154).
The page's "The 22 under it came from a refusal that named it" (line 874) therefore reads the comment backwards.
Lines 26 to 31 of the same record measure the conversion the page says nobody measured:
with up to twenty agents running,
open model calls were a median of 7,
a 99th percentile of 13,
a highest of 15,
never 20.
That does not rule out "one run may hold more than one request",
but it is a measurement of requests in flight against runs,
and the record's lines 19 and 20 say "an agent spends much of its time running tools".
Option B is ranked below A partly for "a conversion nobody has measured" (line 3895),
which is therefore a ranking reason resting on an unsearched negative.

The page also omits two owner statements in
`doc/decision/pi-virtual-provider-fallback-owner-answers-2026-11-18.md` (the owner's two quotations are at lines 51 to 55 and 69 to 71):
"a lot of these providers limit rates according to weather,
so we need to account for that as well",
and,
in plain text,
"Some providers do have published rate limits or end points.
These should be preferred and called at key times."
The second is the owner's own preference between a typed row and a published endpoint.
The page's recommended option for Question 2 keeps typed rows,
and its withdrawn third option (read Neuralwatt's published numbers at launch) was the one that preference favours.
The page quotes the owner's 2026-11-19 refusal rule (which narrows it to the overage exception) and "Read at refusal",
and never the 2026-11-18 words that came first.
The session's reading of those words in that record ("a member's published limit or limit endpoint is used over guessing from refusals") is marked open to the owner's veto,
so the quote is the owner's and the reading is not.

Mend:
cite the 2026-11-09 record for the account's tier and `flex_floor` (dated,
so stated as a reading of that date) and for the measured ratio of open calls to running agents;
drop "which nothing here measures" and "a conversion nobody has measured" and the "one run may hold more than one request" claim,
or restate it as "one run may in principle hold more than one request,
and the trial of 2026-11-09 counted a median of 7 open calls for up to 20 runs";
correct the origin of 22;
quote the owner's 2026-11-18 sentences before the options;
and say in "Waits on a reading" that a dated reading exists and what a fresh one would add.
With those cited,
the withdrawn option "read `flex_floor` at launch" is reachable as a question today,
because what it would give for this account on the dated reading (22,
and the owner's 2 below it) is already visible.

### Finding 3: Question 3 says "you settled" what the Qwen plan's author ruled

Seriousness:
blocks asking the owner.

Page:
Question 3,
"As put to the owner" (line 3910:
"On 2026-11-11 you settled that a Pi catalog row wins and keeps Pi's numbers byte for byte,
and that decision records the one disagreement it knew about"),
Option A's "Gives up" (line 3939:
"the 2026-11-11 choice,
kept"),
the ranking (line 3964:
"keeps the 2026-11-11 decision intact"),
and the heading "A disagreement the 2026-11-11 decision recorded and settled,
not drift" (line 492).

Wrong.
The rule is the bullet "Facts priority" under "Settled decisions" then "New for this provider"
in `doc/planning/qwen-token-plan-individual-provider.md` lines 251 to 267.
That record opens "Design record for the owner's build order ... and two owner answers recorded under the question ids below" (lines 3 to 7),
and its "Owner answers" section (lines 142 to 162) lists exactly two:
`dsh-model-list` ("Full live list in both") and `unknown-facts` ("Serve with fallback facts.
For a newer model,
check its older siblings,
newer to older,
assume the newer model would always have better capabilities than older.").
Neither says a catalog row wins over documented facts,
or "byte for byte",
or that the 393,216 against 384,000 pair is acceptable.
The sibling section "Adopted from the NeuralWatt plan unasked" is labelled as adoption without asking,
and "New for this provider" is the design's own list
(its DSH credential bullet reads "Rationale measured then ruled",
line 278,
with no owner quoted).
The record's "Accepted risks and limits" does call the table "curated" and the discrepancy "resolves to the catalog row" (lines 563 to 580),
and attributes only the freshness-over-accuracy trade to the owner ("the owner's chosen freshness-over-accuracy trade",
line 568).
I found no later owner statement of it:
`rg -i 'catalog row'` and `rg -i 'facts priority'` over `doc/decision` and `doc/handover` return nothing about the Qwen table
except one handover item that lists the page's own earlier question headings
(`doc/handover/what-the-merge-owners-of-2026-11-29-and-30-left-to-hand-on.md` item 63).
The page's own opening section separates "the owner's words",
"the session's reading" and "this page's picks" for exactly this reason,
and then uses the owner's voice in Question 3,
the recommendation's premise.

Mend:
say "the Qwen plan's design record rules (lines 251 to 267)" and keep the owner's `unknown-facts` words as the only owner words in that record;
state that no owner answer on file covers "catalog row wins" or the 384,000 versus 393,216 pair;
cite lines 563 to 580 for the accepted trade;
and let the owner confirm the ruling as a part of the question rather than rest the recommendation on it.
Option A's recommendation does not depend on the ruling being the owner's (it rests on the rule's build-time allowance),
so the question survives the correction.

### Finding 4: Question 6 cites a weaker record and leaves out the owner's answer on the very snapshot it asks about

Seriousness:
blocks asking the owner.

Page:
Question 6 (lines 4090 to 4157),
"The 2026-11-11 decision adopted this shape unasked" (line 4105),
Option B's "Gives up" ("the snapshot-first shape the 2026-11-11 decision adopted",
line 4149),
and the ranking's "keeps the adopted shape" (line 4154).

Wrong.
Of the two recordings in the question,
only the Neuralwatt one carries limits;
the Qwen one "pins membership only" (the page's own words).
The record that governs the Neuralwatt snapshot is `doc/planning/neuralwatt-pi-plugin.md`:
the plan's "Owner answers" list,
under the id `parity`,
"full behavioral parity.
Snapshot first,
bounded live listing fetch,
every mapping rule ... and the compat pins" (lines 107 to 112;
recorded without quotation marks,
so the words are the plan's record of his answer,
not a quotation),
the owner's acceptance of the proposal (lines 8 and 9,
2026-11-07T22:33:58-05:00,
his act),
the offline rule ("the checked-in snapshot serves whenever the fetch fails,
times out,
or maps to zero serviceable models",
lines 277 to 280),
and the accepted risk ("The snapshot can serve stale models during an outage until someone runs `refresh-snapshot`.
The fetch-date header makes the staleness visible.",
lines 456 to 458;
with "no hard freshness limit ships,
since no measured cadence justifies one",
lines 231 to 234,
under "Recorded adoptions",
which the owner accepted as a part of the proposal).
The Qwen plan's line (`doc/planning/qwen-token-plan-individual-provider.md` lines 174 to 176) is the later copy of that answer,
adopted under "just like how we did it for neuralwatt".
So the question asks the owner to overturn (Option B) an answer the plan records as his,
and a proposal he accepted,
for the snapshot it names,
and calls the shape an adoption "unasked".
The owner's 2026-11-29 rule came later and the question may well be live,
but it is a question about whether the rule overrides his earlier answer,
and the owner has not been told he gave one.

Mend:
cite the `parity` entry and the acceptance (his),
and the offline rule and the accepted risk (accepted with the proposal);
say the Qwen plan's line is a copy;
and put the question as "does the rule of 2026-11-29 change your answer of 2026-11-07 for the snapshot".

### Finding 5: Question 6 says the `refresh-snapshot` task fetched the snapshot, and the task did not exist on 2026-10-22

Seriousness:
blocks asking the owner.

Page:
Question 6 "As put to the owner" (line 4096:
"fetched 2026-10-22 by the package's `refresh-snapshot` task,
which a person runs"),
Option A's heading ("when a task produced it,
the file names the task and date",
line 4114),
and its condition ("a recording that a task produced count as read from the owner",
line 4112).

Wrong.
`package/agent-harness-shared/neuralwatt-listing/src/snapshot.ts` lines 18 to 24 say the snapshot was fetched from the endpoint on 2026-10-22,
that its pricing block was merged "from the live endpoint on 2026-11-07T22:41:21-05:00",
and that "entries the endpoint has since dropped carry no pricing block";
it does not name the task.
The task first appears in `6d998b589a` (2026-11-07T22:52:44-05:00;
`git show 6d998b589a:package/agent-harness-shared/neuralwatt-listing/mise.toml`,
line 37),
sixteen days after the 2026-10-22 fetch was committed in `2b9dea7609` in the DSH plugin,
whose `mise.toml` has no such task.
So the fetch the question dates to the task cannot have been made by it.
What I could not show either way is whether the task ever produced the checked-in file:
the shared chunks in `6d998b589a` have the segment header the task's emitter writes and its four entries per chunk (seven files;
the DSH plugin's 2026-10-22 chunks held seven per chunk under the same header),
so the task,
or a script with its emitter,
wrote the layout on 2026-11-07;
but the task as written rewrites every entry from the live list (`mise.toml` lines 102 and 103 and 117 to 125),
which would drop the entries the endpoint has since dropped,
while the file's header says those entries are kept with no pricing.
So the data reads as a 2026-10-22 recording with a 2026-11-07 pricing merge,
not as the task's output.
No commit has rewritten the chunks since `6d998b589a`.
Option A is conditioned on "a task produced it"
and the owner would be told yes to a condition the file is not shown to meet.
(The second read's own Question 6 carries the same sentence,
so the page took it from there.)

Mend:
say what is true:
the chunks are a 2026-10-22 fetch with a 2026-11-07 pricing merge,
laid out in the task's format;
the task was added 2026-11-07 and nothing shows it has regenerated the file;
then either run it (a later round,
not this one) or ask the question about the file as it is.

### Finding 6: Question 5 narrows the owner's sentence to "code" and so pre-answers its own scope

Seriousness:
blocks asking the owner.
Borderline:
the owner's second sentence says "code smell".

Page:
Question 5 "As put to the owner" (line 4049:
"Your sentence was about code setting context limits by hand,
and these are settings rather than code"),
and the recommended option (A,
"no;
the rule covers the repository").

Wrong.
The owner's words (`doc/decision/owner-answers-of-2026-11-29-...md` line 1722) are
"Nothing should manually set context limits to a number.
I consider that a code smell."
The question quotes neither,
replaces "Nothing ... manually" with "code setting ... by hand",
and then says the account's overrides "are settings rather than code",
which is the very scope the question exists to ask.
An override a person types into `~/.pi/agent/models.json` is a manual setting of a context limit to a number in the plain sense of the first sentence;
the owner may still mean code only,
and the rule's later wording ("Any limit someone else owns",
with "Rust macros" as the example) points the same way,
but the page decides the reading in the premise and recommends the answer that follows from it.
The page's answer to the second read's finding 12 calls the overrides "the owner's own acts" (page line 3150),
which the question itself says is "yours to confirm" and which no file the page read shows.

Mend:
quote both sentences,
drop "was about code",
say the overrides' author is unconfirmed,
and rank by what each option delivers without the premise.

## Findings to fix before asking

### Finding 7: Question 2's Option B names a carrier that does not exist and an example the carrier cannot produce

Seriousness:
should be fixed before asking.

Page:
Question 2,
Option B (lines 3870 to 3887),
and "The driver's pool table" (lines 802 to 804:
`PI_RUNS_POOL_LIMITS` "is the one carrier that exists today for 'this pool,
this run'").

Wrong.
Option B says the router "records that cap for the batch,
and the launcher that starts a batch in its own unit sets `PI_RUNS_POOL_LIMITS` to it",
with the example "an overage 429 naming 6 makes the flex row 6 for that batch".
In the source the launcher does not set the variable from anything it learns:
`package/pi-shared/subagent-driver/src/start-a-batch-in-its-own-unit.ts` lines 162 to 164 forward the caller's own value
(`...((env[POOL_LIMITS_VARIABLE] === undefined) ? {} : { poolLimits: env[POOL_LIMITS_VARIABLE] })`),
and `unit-command-of-a-run.ts` line 181 hands it to the unit as `--setenv=PI_RUNS_POOL_LIMITS=...` at the unit's start.
A refusal reaches the router inside a Pi run after its batch's unit has started,
in another process,
and nothing in the driver reads a run's refusal back into a pool limit.
The second read's own version of this option carried the caveat "Proposed,
not verified:
no source shows the router able to set the driver's setting (they are different processes)";
the page dropped the caveat and stated the mechanism as a fact.
The page's section on the driver's table says the variable is a caller's carrier,
which is true,
and is the opposite of what Option B needs.

Mend:
say Option B needs a new channel from a run's router to the launcher (nothing carries one today),
or name the existing one if there is one (I found none in `package/pi-shared/subagent-driver/src`),
and fix the example:
with the environment fixed at a unit's start,
a refusal in batch N can reach batch N plus one at the earliest.

### Finding 8: Option A still carries the labels the page says it moved out, so the options differ by more than the decision

Seriousness:
should be fixed before asking.

Page:
Question 2,
Option A "How" (line 3852:
"each row's comment says where its number came from (your words,
a measured refusal,
or a measurement)") and "Stores" (line 3858:
"the six numbers and their source labels"),
and the answer to the second read's finding 1 (line 2817:
"the labels the option bundled are now a page change nobody has to decide").

Wrong.
The second read's finding 6 asked that the labels be separated from the choice,
because a documentation change bundled into one option makes it look like more.
The page says it did,
and the labels are still in Option A's How and Stores and not in Option B's.
The labels are also not yet the page's own change:
the pool section's origin list (lines 841 to 905) is the page's account,
not a comment in the driver,
and the driver's comments already disagree with that list (Finding 1).

Mend:
take the labels out of Option A's How and Stores and say in the lead-in that each row's comment will be corrected to say where its number came from,
whichever option is chosen.

### Finding 9: the rankings of Questions 2 and 6 lean on fidelity to the incumbent and on a cost premise that fails

Seriousness:
should be fixed before asking.

Page:
Question 2's ranking (lines 3892 to 3895) and Question 6's ranking (lines 4153 to 4157),
and the answer to the second read's finding 12 (lines 3137 to 3160).

Wrong.
Rule `RBE` says cost and disruption are costs to state and never reasons to rank an option lower,
and rule `OPT` asks for a reason by what each option delivers.
Question 2:
"A beats B because it keeps the table as your own numbers" is fidelity to the incumbent (and false for two rows,
Finding 1);
"adding a conversion nobody has measured" is a cost premise the 2026-11-09 record contradicts (Finding 2).
What B delivers that A does not (a cap that follows the account's state during the one exception the owner named) is not weighed against what A delivers.
Question 6:
"keeps the adopted shape" is the same fidelity reason (and is the owner's own `parity` answer,
Finding 4,
not an adoption).
The page's answer to the second read's finding 12 says "two lenient recommendations are left (the account's overrides and the recording)";
four of the six recommended options keep typed numbers (Questions 2,
4,
5 and 6),
with a reason for two (the owner's own numbers,
our own reserves) that is stated and a reason for the other two that is not.

Mend:
for each adjacent pair,
say what one delivers that the other does not for the target workload (a pool that follows the provider's enforced number,
a start that resolves a model before the live read answers,
a catalog that cannot go stale),
and put costs in "Gives up".

### Finding 10: Question 1 states Pi's behaviour wider than its source and offers no way to drop four of the copies

Seriousness:
should be fixed before asking.

Page:
Question 1,
"As put to the owner" (line 3730:
"Pi gives any model that declares no window a context window of 128,000 tokens and an output cap of 16,384"),
the closing sentence (line 3742:
"How should the five copies be kept equal to Pi's?"),
and the ranking's last paragraph (lines 3796 to 3801:
"Leaving the copies out is not offered").

Wrong.
The default is applied in `modelFromJson` (`provider-composer.js` lines 84 to 111,
called from `applyModelsJson` at line 181),
which builds a model a user declared in `models.json`,
and Pi's documentation of that file lists `contextWindow` 128000 and `maxTokens` 16384 as that file's defaults for a custom model.
An extension's model goes through `extensionModelFromDefinition`
(lines 133 to 150),
which spreads the definition it was handed and applies no default.
All five copies serve Pi extension models
(and the Qwen core serves the DSH plugin too),
which is why the copies exist,
and the sentence that follows in the question ("an extension's model gets only the limits in its own definition") contradicts its opening one.
A cold reader meets "Pi gives any model" and then "Pi gives an extension model nothing".
The closing sentence then asks only how to keep five copies "equal to Pi's",
and the ranking excludes dropping them on a reason ("a window of zero would make Pi compact on any non-empty context") that is measured for the writer's placeholder only
(`model-pools.ts` lines 119 to 140);
for the four plugin copies the page says elsewhere that what Pi composes for an extension model with no window or cap "was not measured" (page "What this page did not determine").
A cap the listing leaves unset is also not the same case as a window the listing omits:
Neuralwatt's `null` output means no separate cap (the page's own pick,
lines 258 to 271).

Mend:
say "Pi's `models.json` reader gives a model that declares neither 128,000 and 16,384;
an extension's model gets nothing unless its code declares it,
so each plugin writes the pair itself";
keep the writer's placeholder as the case that cannot be dropped (measured,
with the comment's reason),
and say for the four plugin copies that dropping them is not offered because it was not measured,
or measure it and offer it.

### Finding 11: Questions 1 and 3 offer readings the rule's words rule out, and Option A of Question 3 depends on Question 6

Seriousness:
should be fixed before asking.

Page:
Question 1 heading ("may the five copies ... stay typed") and Option B (lines 3769 to 3801);
Question 3 Option A ("a build step,
or a person-run task that names its date",
line 3926) and Option B (lines 3943 to 3966);
Question 1 Option A "Stores" (one generated file per package) and Question 3 Option A "How".

Wrong,
in three parts.

First.
`OLR` reads "read from its owner at build or run time or learned from its refusal;
never typed as a number",
and the owner's note adds "build time is fine too.
Example:
Rust macros."
Options B of Questions 1 and 3 are typed copies with a check,
which the page itself says "compares and does not read".
The rule's text already answers "may they stay typed" (no,
unless the owner carves out an exception),
and a question headed "may ... stay typed" invites the carve-out the page recommends against.
The real choice in both is what the read costs (Pi at build time in a package that is Pi-free today,
a change the page states well),
so the heading should ask that.

Second.
Question 3 Option A is two mechanisms in one:
a build step (a read at build time,
the rule's own example) and a person-run task that names its date (a recording,
whose status Question 6 asks).
If the owner answers Question 6 "no",
Question 3 Option A's second form is a typed number whatever produced it.
Neither the question nor the page's order says Question 6 governs it.

Third.
Question 1 Option A and Question 3 Option A do not say whether the generated file is checked in.
A file rewritten on each build and not checked in is not a typed number;
one that is checked in is a recording.
Question 3 Option A also says "writes those twelve rows" while its example writes two numbers:
I compared more than the numbers (name,
input kinds and the reasoning flag also match the installed catalog on all twelve rows,
kept output beside this file),
but the effort maps and compatibility pins in the table are not in the catalog's shape,
so which fields a build step generates is a real part of the "How".

Mend:
make each heading ask "how should the read be made",
not "may it stay typed";
split Question 3 Option A into the build-time read and the person-run form,
or order Question 3 after Question 6 and say the person-run form follows its answer;
state whether each generated file is checked in and which fields it holds.

### Finding 12: Question 6 Option B bundles two mechanisms, and its "gives up" is wrong for one

Seriousness:
should be fixed before asking.

Page:
Question 6 Option B (lines 4135 to 4152),
"How" (lines 4137 to 4139:
"the build produces the file itself,
or the pool serves the snapshot only when the live read fails"),
"Gives up" (lines 4148 to 4152:
"builds and starts that work without network ... so a start with no network has no catalog at all").

Wrong.
"The build produces the file itself" and "the pool serves the snapshot only when the live read fails" are two decisions with different costs.
For the first,
a build with no network fails (the page's example) and a start with no network still has the generated file.
For the second,
a start with no network does have a catalog (the snapshot is served when the read fails),
so "has no catalog at all" is false;
the real cost is the one the page uses for Question 1:
Pi resolves `--provider=neuralwatt --model=...` before an extension's live read can answer,
so with the snapshot served only after the read fails,
a launch naming a Neuralwatt model would resolve nothing at that moment
(by the same mechanism the page shows for the writer,
`verify-held-model.ts` line 37;
I did not see it measured for Neuralwatt).
The Neuralwatt plan recorded the offline gate that the snapshot-first shape passes:
"`pi --list-models` serves the 27 neuralwatt models from the snapshot" (`doc/planning/neuralwatt-pi-plugin.md` lines 414 to 418).
The second read's version of this option said "(or a start that waits up to the listing's timeout for the endpoint)";
the page replaced it with the false sentence.

Mend:
split Option B into the two mechanisms and give each its own "How" and "Gives up",
and state the launch-time cost of the second.

### Finding 13: the tail of the list still has no disposition for several entries, and the page decides the policy for the rest by paragraph

Seriousness:
should be fixed before asking.

Page:
"Limits counted in bytes,
characters,
minutes and seconds" (lines 1155 to 1322),
the answer to the second read's finding 8 (lines 3024 to 3056:
"one disposition per entry"),
and "What comes next" (line 3680).

Wrong.
The answer says each entry now has one disposition (read,
check,
cited note,
or outside the rule).
In the entries' own text:
Ghostty (line 1173) and Node's timer (line 1187) get "a note beside the constant";
the truncate ceilings and the retry constants get a check (the pick at lines 243 to 257);
the poll interval is "a typed copy with a citation" (lines 1256 to 1270);
the hold is "ours with a citation".
The Qwen image block (lines 1215 to 1231,
"the page cannot tell which of the two chose them"),
the two 60,000 waits (lines 1236 to 1250,
which quote the documents and stop),
and the Codex and Anthropic window labels (lines 1308 to 1322,
"named here so that a reader knows they were weighed and why they rank last") have none.
For the rest the disposition is "a cited note" or "a typed copy with a citation":
a typed number the rule's words do not allow,
accepted by the page's own paragraph for about ten entries with no question,
and "What comes next" starts rounds only from the six questions,
so no round exists for the entries with no disposition.
The first read objected to asking the owner to bless a note;
the second read's finding 8 said the note was "called the read" by the page's decision.
Neither made the question disappear:
whether a number copied from a document with no machine form may stay typed with a cited note is a separable policy question,
and it covers Ghostty's 256,
Node's timer,
the two waits,
the poll interval and the labels at least.

Mend:
give the three missing entries a stated disposition;
and either add the policy question (see "The questions as I would put them",
Question 7) or list these entries as the page's own pick with the veto stated at the top of the page,
not in an entry paragraph.

### Finding 14: the picks that adopt "compare, do not read" for Pi's exports are the same policy Question 1 ranks last, and nothing ties them

Seriousness:
should be fixed before asking.

Page:
"What this page picked for itself,
with the veto open" (lines 210 to 288),
the picks on `opencode-go`'s row (lines 232 to 242) and on Pi's tool-output ceilings and retry defaults (lines 243 to 257),
against Question 1's ranking (lines 3786 to 3795).

Wrong.
Question 1 ranks "generate at build time" above "compare in a check" because a comparison "does not read",
and the picks adopt the comparison for the truncate ceilings,
the three retry constants and the `opencode-go` row,
saying "a check compares and does not read,
which is the cost this pick states".
If the owner answers Question 1 "generate",
the picks contradict him;
if "compare",
Question 1's answer is already the picks.
The picks do not say they follow Question 1's answer,
and under `QGR` a veto-open adoption is asked in the same turn,
not stated in a paragraph the owner reaches only by reading the page.
The second read's finding 7 made this point for the recording and the table and the page fixed those two;
the same point stands for these.

Mend:
say that the picks wait for Question 1's answer and follow it,
or add them to Question 1's reach as stated cases.

### Finding 15: terms a reader who has not read the page does not have, and a glossary entry that conflicts with a use

Seriousness:
should be fixed before asking.

Page:
"Words this page uses once and then keeps" (lines 3720 to 3724),
Question 1 (line 3741:
"the pool's catalog entry"),
Question 2 ("router",
"driver",
"launcher",
"batch",
"unit"),
Question 3 ("DSH plugin",
"catalog row").

Wrong.
The glossary defines a **pool** as "how many Pi runs may be on one provider account at once",
which is the driver's count (and is a limit rather than a pool),
and Question 1 uses "the pool's catalog entry" for the rate-limit-fallback plugin's virtual model pool,
a different thing.
**router**,
**driver**,
**launcher**,
**batch**,
**unit** and **DSH** are used without a gloss.
The owner built these and will know them,
but the page's own standard (its introduction to the questions) is that a reader who has not read the page can answer.
"A **pool** is how many Pi runs" is also not a definition of a pool.

Mend:
use two words (the plugin's "virtual model" and the driver's "run limit") or define both uses;
gloss router,
driver,
launcher and DSH in one clause each where first used.

### Finding 16: the headline counts cannot be re-run from the page, and the explanation of the gap is backwards

Seriousness:
should be fixed before asking.

Page:
"The counts,
measured" (lines 3468 to 3555,
especially lines 3500 to 3505) and "The list:
shipping code" (lines 428 to 454).

Wrong.
The second read's finding 15 asked that the counts be re-runnable.
The page now lists twelve names and says a reader re-running them "without the classifier gets a larger count,
most of it in tests:
this round's check of the assignment pattern without it gave 268 lines".
I ran the twelve names over `.ts`,
`.tsx` and `.json` in the three package trees,
skipping `node_modules` and `dist`,
as an assignment to a numeric literal:
268 lines in 53 files (287 matches in 53 files if a value may sit on the next line).
That agrees with the page's "268 lines",
which is smaller than the page's 311 occurrences in 64 files,
not larger.
So the classified totals (108,
63,
128,
8,
4,
and 311 over 64 files) include occurrences my reading of the stated rule does not find,
and the classifier ("by its path and name") is not given.
The page's broad pass (586 lines,
103 files) and the `.toml` pass (2) do reproduce.
The totals do not drive any question,
but the page says "a reader re-runs this rule rather than hunting for a deleted file",
and the rule as written does not reproduce them.

Mend:
either state the classifier's rule (which path patterns are tests,
fixtures,
stand-ins,
verification) and what else counts as an occurrence,
or drop the classified totals and keep the two counts that reproduce.

### Finding 17: dates and cross-references that were fixed in one place and left in another

Seriousness:
should be fixed before asking.

Page:
Header (line 6:
"revised again 2026-11-30T04:59:26-05:00"),
line 1747 and line 2308 ("copied into two packages").

Wrong.
`04:59:26-05:00` is the commit time of `main`'s merge `c3bab4715d`,
not a revision time of the page:
the page's own commits are 04:49:46,
04:52:11,
05:00:20,
05:02:02 and 05:02:54 (`git log` over the page),
and the merge to `main` is 05:07:09,
so the stated revision time precedes three of the page's own commits.
The header's first revision time,
`03:11:36-05:00`,
is also still the one the second read flagged as earlier than reads the page itself cites at 03:14 and 03:17:42.
The second read's finding 9 asked for the revision time to be the time of the revision.
The heading "Pi's schema defaults,
copied into three packages" was corrected (line 708),
but line 1747 ("as listed in 'Pi's schema defaults,
copied into two packages'") and line 2308 still point at the old heading.

Mend:
date the revision by the last page commit (05:02:54-05:00) or say "revised on or before the merge at 05:07:09",
and fix the two references.

## Minor findings

### Finding 18: Question 1 counts "five places" for six literals

Seriousness:
minor.
Question 1 (lines 3732 to 3738) says the repository "writes those two numbers in five places":
the writer's pair (two literals in one declaration),
twice in the Neuralwatt plugin (one number each),
twice in the Qwen listing package (one number each).
That is five declarations holding six literals.
"Five copies" is fine as a count of declarations if the question says so.
Mend:
"in five declarations (six numbers)".

### Finding 19: "Only Neuralwatt publishes a number about an account" is wider than the page's own list

Seriousness:
minor.
Question 2 (line 3815 onward) says it,
then names concurrency fields.
The page's own "For each number" section lists Synthetic's `/v2/quotas` (`subscription.limit`,
`subscription.requests`) and OpenCode's `/inference/go/v1/usage` meters,
which are numbers about an account but not about concurrency.
Mend:
"Only Neuralwatt publishes a concurrency number for an account".

### Finding 20: Question 4's heading quotes a shortened rule, and one claim of absence has no search behind it

Seriousness:
minor.
The heading quotes "no fix types a reserve";
the record's words are "no fix types a window,
a margin or a reserve" (`doc/decision/owner-answers-of-2026-11-29-...md` lines 1728 and 1729),
and the question body quotes them correctly.
Option A's "Gives up" says "no record measures how long a verdict actually is",
and the page's search methods (lines 290 to 427) name no search of the goal plugin's records for verdict length.
Mend:
use the full wording in the heading,
and either state the search or say "I found no record".

### Finding 21: a few line citations are one to three lines off

Seriousness:
minor.
The page cites the chosen option's text "the driver's pool table ... becomes a finding too,
and that table holds numbers you gave or that a refusal measured" as lines 1778 to 1781
(page line 140 onward);
in the record the sentence is lines 1781 and 1782 (the option's text runs 1771 to 1782).
The audit's "separate and cannot be used interchangeably" is cited as lines 186 to 191;
it is lines 187 to 192,
the sentence at 189 and 190.
No claim turns on either.

### Finding 22: "with the account's own key" is not in the audit it cites

Seriousness:
minor.
Page line 608 says the audit measured the Token Plan listing "with the account's own key".
The audit (`doc/audit/qwen-token-plan-individual-model-facts-2026-11-11.md` lines 167 to 173) says "observation from the requesting session",
and the page's own other wording (line 1920 of the first-read answer) says "a session that requested it with a key".
Which key is not recorded.
Mend:
"from the requesting session,
key not recorded".

### Finding 23: "calls no provider by hand" sits beside a live run of two providers' authenticated endpoints

Seriousness:
minor.
The introduction to "Waits on a reading" says the round "writes no task and calls no provider by hand";
two paragraphs later the same section reports a run of `verify:quota-deadline` at 04:44:58 that read Synthetic's and Neuralwatt's authenticated quota endpoints with the account's credentials through the registry.
The distinction (a task,
not by hand) is real,
but a reader will take the first sentence as "no provider was called".
Mend:
say "no provider was called other than by the repository's own quota-deadline check".

### Finding 24: Question 3 leaves out the one sentence that makes the 384,000 versus 393,216 pair readable

Seriousness:
minor.
The section "A disagreement the 2026-11-11 decision recorded" carries the inference that Alibaba's "up to 384K-token maximum output" beside 393216 is one figure rounded two ways (384 times 1024 is 393,216),
and marks it an inference.
Question 3's own text says only that Alibaba's documentation says 393,216 "while Pi's catalog holds 384,000".
A reader who has not read the section cannot see why the two might not disagree.
Mend:
put the sentence,
with its inference label,
in the question.

### Finding 25: the handover's list of this page's questions is already stale

Seriousness:
minor.
`doc/handover/what-the-merge-owners-of-2026-11-29-and-30-left-to-hand-on.md` item 63 lists the page's five earlier question headings with page line numbers
(lines 2793,
2878,
2981,
3048,
3107),
and the page now has six questions at other lines and other headings.
Rule `H0P` keeps a handover to current state.
This is not the page's fault;
it is a note for whoever puts the questions.

## Check 3: the Qwen facts table against the installed Pi catalog

I ran the comparison the page describes,
reading two files and calling nothing:
`package/agent-harness-shared/qwen-token-plan-individual-listing/src/model-facts.data.ts` and
`package/pi-plugin/neuralwatt/node_modules/@earendil-works/pi-ai/dist/providers/data/qwen-token-plan-individual.json`
(`@earendil-works/pi-ai` 1.7.0;
every workspace copy of pi-ai is 1.7.0,
13 of them).
Run at 2026-11-30T05:20:52-05:00 from the repository root;
script and output are `keep/qwen-table-vs-installed-pi-catalog.mjs` and `.txt`.
The control:
the parse returned 13 chat rows,
equal to `grep -c "kind: 'chat'"` (13) and to the lines naming `contextWindow` (13);
my first pattern returned 12 and I corrected it against those counts.
The table also holds seven media rows (image,
video,
tts,
asr,
realtime) with no token numbers.

Result,
row by row (window then output cap;
table against catalog):

- `qwen3.8-max`:
  1,000,000 and 131,072;
  equal.
- `qwen3.8-flash`:
  1,000,000 and 131,072;
  equal.
- `qwen3.7-max`:
  1,000,000 and 131,072;
  equal.
- `qwen3.7-plus`:
  1,000,000 and 65,536;
  equal.
- `qwen3.6-flash`:
  1,000,000 and 65,536;
  equal.
- `glm-5.2`:
  1,000,000 and 131,072;
  equal.
- `glm-5.3`:
  1,000,000 and 131,072;
  equal.
- `deepseek-v4-flash-0731`:
  1,000,000 and 384,000;
  equal.
- `deepseek-v4-pro`:
  1,000,000 and 384,000;
  equal.
- `deepseek-v4-pro-0813`:
  1,000,000 and 384,000;
  equal.
- `deepseek-v4.1-flash`:
  1,000,000 and 384,000;
  equal.
- `deepseek-v4.1-flash-1017`:
  1,000,000 and 384,000;
  equal.
- `qwen4-max-preview`:
  table 1,000,000 and 393,216;
  absent from the catalog.
- In the catalog and not in the table's chat rows:
  `qwen4-max`,
  1,000,000 and 262,144.

So the page's statement (thirteen catalog models,
thirteen table chat rows,
twelve equal in both numbers,
one row that differs,
`qwen4-max-preview` absent and `qwen4-max` at 1,000,000 and 262,144) matches my result exactly.
The output-cap tally of the page's "The Qwen Token Plan facts table" also matches the file:
131,072 on five rows (lines 50,
68,
86,
124,
140),
65,536 on two (98 and 111),
384,000 on five (157,
173,
189,
210,
228),
393,216 on one (253),
and the thirteen `contextWindow: 1_000_000` lines the page lists (49,
67,
85,
97,
110,
123,
139,
156,
172,
188,
209,
227,
252).
I also compared name,
input kinds and the reasoning flag on the twelve rows
(`keep/qwen-table-other-fields-vs-installed-pi-catalog.mjs`):
all equal.
I did not compare the effort maps or the compatibility pins,
which are not in the catalog's shape.
One reading note the page could add:
the table's header says the twelve rows came from two files of pi-ai 1.5.2 (ten from `qwen-token-plan-individual.json`,
the DeepSeek V4.1 pair from `qwen-token-plan.json`),
while in 1.7.0 all twelve are in the individual file,
so a build step reading that one file reads a different provenance than the header names.

## Check 4, last clause: the two readings under "Waits on a reading"

The page lists no question under that heading;
it lists two readings that it withdrew from questions.
For each:
is the reading named exactly,
and does any package task make it?

The account's own Neuralwatt numbers (page lines 3361 to 3395).
Named exactly enough:
`GET https://api.neuralwatt.com/v1/rate_limits` for this account,
with the fields it returns.
(It does not say which models:
the flex rows are `deepseek-v4.1-flash-flex` and `kimi-k3.1-pro-flex`.)
No package task makes it:
`rg` over `package` (skipping `node_modules` and `dist`) for `rate_limits`,
`effective_concurrency`,
`flex_floor` and `burst_ceiling`
hits only the plugin's refusal-time read (`rate-limit-fallback/src/quota-endpoints.ts` lines 45,
139 to 186),
its unit test with a stand-in body,
and the live deadline check (`src/verify-live-quota-deadline.ts`),
whose record is a member,
a round,
milliseconds and an outcome with "no header,
key or token ... read here or written anywhere".
So "no task prints them" is true.
What the page misses is that a dated reading is on record (Finding 2),
that the plugin already takes `flex_floor` for the flex member at a refusal (plugin README lines 803 to 813),
and that the reading is therefore "waiting" only for a current value,
not for any value.

Alibaba's own model list (page lines 3397 to 3418).
Named exactly:
`GET https://{WorkspaceId}.ap-southeast-1.maas.aliyuncs.com/api/v1/models` or a sibling regional host,
with a Model Studio console key (audit lines 61 to 70),
with the Token Plan key's right to call it recorded as unknown (audit lines 187 to 192).
No package task makes it:
`rg` over `package`,
the root `mise.toml` and `.agents` for `maas.aliyuncs.com/api`,
`model_info` and `ListModels` finds only the Token Plan compatible-mode base URLs in fixtures
and an unrelated OpenRouter listing;
the Qwen `refresh-snapshot` reads the Token Plan `/models` listing (ids only) and models.dev (`mise.toml` lines 55 to 61).
So the statement is true as written.

## Check 5: does the page type a number of its own

No.
I scanned the six questions and the picks for numerals.
Every number in an option's example is either a recorded value (128,000,
16,384,
1,000,000,
384,000,
393,216,
32,000,
256,
20, 5) or a labelled illustration (200000 for "a Pi that gave",
6 for "an overage 429 naming",
65,536 for "a candidate whose cap is",
200,000 for "an override naming").
None is proposed for any file.
What the page recommends keeping typed is stated:
the six pool rows,
the five reserves,
the account's overrides,
the 69 recorded Neuralwatt values.
Whether keeping them typed fits the rule is what Questions 2,
4,
5 and 6 ask,
and Finding 9 above is about how the recommendations are reasoned.

## The second read's seventeen findings, and whether the page's answer stands

"Stands" means the answer is true against the source the finding cited and mends the finding.
The page's own section is "The second gate read of 2026-11-30,
finding by finding" (lines 2741 to 3258).
I did not reopen a first-read finding the second read accepted;
the last diff changed none of them except the two noted in the second read's own list.

- Second finding 1 (Question 2's option has the driver act on a 429;
  the owner's decision stated wide):
  stands in part.
  The owner's 2026-11-11 voiding is quoted (record lines 38 to 42,
  `pool-limits.ts` lines 126 to 128),
  the 2026-11-19 decision is quoted with its condition and end (plugin README lines 819 to 831 and 814 to 818),
  "a 429 is Pi's" is cited (driver README lines 2795 to 2804,
  classifier line 24),
  and `PI_RUNS_POOL_LIMITS` is named (`pool-limits.ts` lines 354 to 362).
  Not mended:
  the withdrawn rule is attached to the wrong row and the rows are called "your numbers" (Finding 1);
  Option B names a carrier that does not exist (Finding 7);
  and the owner's 2026-11-18 words on published limits are missing (Finding 2).
- Second finding 2 (Question 3's heading against its ranking):
  stands.
  One ranking,
  no condition (page lines 3901 to 3966).
- Second finding 3 (drift;
  the check that cannot see it;
  a workable read on disk):
  stands on all four parts.
  The pair is recorded (Qwen plan lines 263 to 267,
  model-facts header lines 28 to 30,
  audit lines 324 to 333 and 369 to 375),
  the check lives in `refresh-snapshot` (`mise.toml` lines 57 to 60 throw without the key,
  line 172 rewrites `src/snapshot.ts`,
  lines 105 to 116 print drift,
  `buildAndTest` is lines 34 and 35),
  and the installed catalog reproduces twelve of thirteen (check 3,
  matches row by row).
  New defect in the same section:
  "you settled" (Finding 3).
- Second finding 4 (reserve origins;
  the working decision;
  the defect as work;
  one question):
  stands.
  `doc/planning/pi-goal-stop-hook.md` lines 643 to 656 and the exhaustion record's "Resolution and remaining work" (line 300 onward) say what the page says;
  the working decision is at record lines 1725 to 1729;
  the advisor's request is clamped (`advisor-client.ts` lines 253 to 270,
  whose comment says the configured number "is a request budget,
  never an eligibility requirement")
  while its context budget subtracts the configured 32,000 (`context.ts` lines 240 to 248),
  so the defect is real as stated.
  Two small points remain (Finding 20).
- Second finding 5 (Question 1's tail;
  the check is not a unit test;
  the null-cap models):
  stands.
  The tail is out of the question,
  the control runs under `verify:extension` (`mise.toml` lines 35 to 37),
  and the null-cap pick is stated against `listing.ts` lines 476 to 483 and `projection.ts` lines 155 and 156 (both read,
  both as cited).
  The question's premise is a different defect (Finding 10).
- Second finding 6 (`flex_floor`;
  the two sevens;
  ranking by fidelity;
  labels bundled):
  stands in part.
  The `flex_floor` sentence is quoted (guide line 100 of the saved copy),
  the sample's 7 is separated from the refusal's 7 (page "What Neuralwatt publishes").
  Not mended:
  the labels are still inside Option A (Finding 8) and the rankings still lean on fidelity (Finding 9).
- Second finding 7 (picks not among the questions;
  one omits the decision it would overturn):
  stands in part.
  The recording and the Qwen table are Questions 6 and 3.
  The decision cited for the recording is the weaker one and the owner's own answer is missing (Finding 4);
  the remaining picks are still prose (Finding 14).
- Second finding 8 (entries without a read or question;
  the poll interval;
  the third retry constant):
  stands in part.
  The poll interval is now a typed copy with a citation (page lines 1256 to 1270),
  and the third retry constant is traced to `retry.maxAgentDelayMs` (`settings-defaults.js` line 21,
  `DEFAULT_MAX_AGENT_RETRY_DELAY_MS` at `retry.js` line 155,
  importable through the `./utils/*` export).
  Not mended:
  three entries have no disposition and the policy for the tail is decided by paragraph (Finding 13).
- Second finding 9 (citations):
  stands in part.
  I re-read each:
  the stand-in lines 42,
  43,
  51 and 52;
  the composer order at lines 355 to 370;
  the Synthetic fallback row at lines 439 to 452 (window 450,
  cap 451);
  README line 548 against the record's line 320;
  the commit order `41e87033c7` before and `e0dbf4d325` after `d4d72a0c5a`,
  all correct.
  The revision time is still wrong (Finding 17).
- Second finding 10 (Model Studio's needs):
  stands.
  Moved to "Waits on a reading" with the workspace id,
  the region host and the key kind (audit lines 61 to 70 and 187 to 192).
- Second finding 11 (the owner's own act asserted;
  the composer lines):
  stands in part.
  Question 5 now says "look like model overrides" and leaves the authorship to the owner;
  the composer lines are right.
  The answer to second finding 12 still says "the owner's own acts" (Finding 6).
- Second finding 12 (recommended answers keep typed numbers;
  reasons lean on cost):
  does not stand as answered.
  Four of six recommended options keep typed numbers and the answer counts two;
  the Question 2 and Question 6 rankings lean on fidelity (Finding 9).
- Second finding 13 (a README line number):
  stands.
  Line 507 everywhere in the page;
  the only "501" left is in the answer that reports the fix.
- Second finding 14 (Synthetic's fallback row and docs host):
  stands.
  Lines 439 to 452 re-read;
  the Evidence section says the docs host was not fetched.
- Second finding 15 (heading,
  pass number,
  endpoint count,
  re-runnable counts):
  stands in part.
  The heading says three packages,
  the pass is the second,
  the count of endpoints read again is three.
  Not mended:
  two references to the old heading and a counting rule that does not reproduce its totals (Findings 16 and 17).
- Second finding 16 (the driver comment still wrong):
  stands.
  `pool-limits.ts` line 247 holds the slip,
  and the page says so (lines 831 to 837) and changes no code.
- Second finding 17 (the quoted line):
  stands.
  The quotation is at line 312;
  lines 301 and 333 say the same in other words.

Count:
nine stand,
seven stand in part,
one does not stand as answered.
Every answer mended something;
where an answer says a thing was moved and it was not (the labels,
Finding 8) or fixed and it was not (the revision time,
Finding 17),
I count that part as not mended.

## The questions as I would put them

These are my wording for the page's author to take or leave.
The rankings are a reviewer's,
by what each option delivers,
and the owner decides.
Where a question depends on a record the page missed,
I give the record's words.
Terms:
a **run limit** is how many Pi runs the driver lets be on one provider account at once;
the **virtual writer** is the plugin's model that tries its members in order.

### Question 1: how should the plugins' copies of Pi's default window and output cap be made?

As put to the owner:
Pi's reader of `models.json` gives a model that declares no window a context window of 128,000 tokens and an output cap of 16,384.
An extension's model gets nothing unless its own code declares it,
so the Neuralwatt plugin (`src/constants.ts` lines 22 and 28) and the Qwen listing core (`src/model-facts.ts` lines 126 and 134) write that pair themselves for any model whose listing states none,
and the virtual writer writes it once as the window its catalog entry carries before any session starts (`model-pools.ts` line 141).
The writer's copy cannot be left out:
Pi resolves `--provider=rate-limit-fallback --model=writer` before the session starts,
and a zero window would make Pi compact on any non-empty context.
Only the writer's copy is checked against Pi's reader,
by a control under `verify:extension`.
Your rule says never typed;
your note says build time is fine.
How should each copy be made?

Option A,
generate the pair at build time from Pi's reader (recommended).
- How:
  a build step asks the installed Pi,
  through `ModelRuntime`,
  what it gives a model that declares neither limit,
  and writes a file the package imports;
  the file is not checked in,
  so no source types the numbers.
- Example:
  with Pi 1.7.0 it writes 128,000 and 16,384;
  with a Pi that gave 200,000 the next build writes 200,000.
- Stores:
  nothing for good.
- Gives up:
  each of the three packages needs the installed Pi when it builds;
  the Qwen listing core,
  shared with the DSH plugin and Pi-free today,
  gains that dependency or keeps its two copies typed.

Option B,
keep the copies typed and add the writer's comparison to the other packages.
- How:
  each package composes a window-less model through the installed Pi in its verification task and fails when the pair differs.
- Example:
  with a Pi that gave 200,000 the check fails and a person edits the copies.
- Stores:
  the typed numbers and the comparisons.
- Gives up:
  the rule's word "read":
  a copy can be wrong between runs of the check.

Ranking:
A > B.
A beats B because no typed value is left to go stale and Pi's number arrives at each build,
which is what your note allows;
B delivers a diagnosis when someone runs the check,
and leaves a person to edit the copies.
A mixed answer is reachable (A for the plugins,
B for the neutral core).
Not offered:
dropping the four plugin copies,
because what Pi does with an extension model that declares no window or cap was not measured;
it can be put once measured.

### Question 2a: should the Neuralwatt flex run limits follow what Neuralwatt publishes?

As put to the owner:
the driver's run limit for Neuralwatt flex is 20,
your "22-2=20 per model",
and for Kimi flex 20 (closed,
and the number it returns to).
Neuralwatt publishes a number for the account:
`GET /v1/rate_limits` returns per model `floor`,
`flex_floor` ("the concurrency enforced for flex-lane (low-priority) requests"),
`burst_ceiling` ("an upper bound,
not a guarantee") and `effective_concurrency` ("does not reflect live shedding").
On 2026-11-09 it read tier max,
`floor` 15,
`flex_floor` 22 and `burst_ceiling` 20 (`doc/planning/pi-agent-concurrency-limit-and-the-2026-11-09-trial.md` lines 10 to 16),
and in that trial up to twenty runs held a median of 7 open calls and at most 15.
On 2026-11-18 you said "Some providers do have published rate limits or end points.
These should be preferred and called at key times."
On 2026-11-11 you voided the Neuralwatt 429s of the overage episode after re-enabling auto-renew;
on 2026-11-19 you decided for the router that a cap a 429 names under that overage exception governs "until the period ends or a quota read confirms the exception cleared",
and that the program "does not hard-code the historical cap or extrapolate it to another provider or lane".
Should the flex limits stay your 20?

Option A,
the driver reads `flex_floor` when a batch starts and takes your two slots off it (recommended).
- How:
  before it admits a run the launcher calls `/v1/rate_limits` with the account's key and sets the flex row to `flex_floor` minus two.
- Example:
  on the 2026-11-09 reading it gives 20,
  the same as today;
  if Neuralwatt lowers the enforced number it follows.
- Stores:
  nothing for good;
  the two slots stay typed.
- Gives up:
  the account's key in the driver;
  one read per batch start (the router reads only at a refusal,
  by your 2026-11-19 answer);
  and a typed margin of two,
  which the session's working decision "no fix types a window,
  a margin or a reserve" names.
  The two is your relayed Neuralwatt advice ("keep 1 to 2 below the limit"),
  not a field the guide publishes,
  and whether it should itself be dropped is a separate decision I would put after this one.

Option B,
keep 20 as your number.
- How:
  the row stays;
  each row's comment is corrected to say where its number came from.
- Example:
  flex stays 20 whatever Neuralwatt enforces.
- Stores:
  the number.
- Gives up:
  a number the provider changes is followed only when you change the table or a batch sets `PI_RUNS_POOL_LIMITS`.

Option C,
the router hands a cap it accepted under your 2026-11-19 rule to the driver.
- How:
  needs a new channel from a run's router to the launcher;
  nothing carries one today (the launcher forwards only the caller's `PI_RUNS_POOL_LIMITS`,
  `start-a-batch-in-its-own-unit.ts` lines 162 to 164),
  so a cap learned in batch N can reach batch N plus one at the earliest.
- Example:
  an overage 429 naming 6 moves the flex row to 6 for the next batch,
  which starts at 20 again after.
- Stores:
  nothing for good.
- Gives up:
  a second reader of a 429's meaning beside the router,
  and a state you removed by re-enabling auto-renew.

Ranking:
A > B > C,
with the typed two in view.
A beats B because it follows the number Neuralwatt enforces in every state,
where B delivers your number in every state and never moves,
and the two slots are typed in both;
B beats C because C adapts only in the overage exception you have since removed and needs a channel that does not exist,
where B delivers the same number in every state.

### Question 2b: may a session keep lowering the Qwen and opencode-go run limits from measured refusals?

As put to the owner:
Qwen and opencode-go publish no concurrency number (Qwen recommends "Standard 3-4 Agents",
"Pro 6-8 Agents";
OpenCode none).
The Qwen rows are 5:
the `qwen4-max-preview` row is a session's reading of eighteen quota 429s on 2026-11-13,
which lowered your 18,
with your "You're responsible for the driver ... If you find a issue you or a subagent fix it" recorded beside it (`pool-limits.ts` lines 224 to 241),
and the DeepSeek row copies it.
The row's comment records that a rule of lowering "by one at each such ending" was withdrawn "because the answer comes at any count".
`opencode-go` is 20,
carried across your reopening of 2026-11-16.
May a measured refusal keep setting these?

Option A,
yes:
a session may lower a row from measured refusals and records the measurement beside it,
as on 2026-11-13.
- How:
  the row's comment carries the measurement;
  the table changes in a commit.
- Example:
  eighteen quota 429s between 13:56:41 and 15:15:53 took the `qwen4-max-preview` row from 18 to 5.
- Stores:
  the number and its measurement.
- Gives up:
  a number the row's own comment says does not prevent the refusal ("five does not prevent the answer"),
  and your say over each change.

Option B,
no:
only your words change a row,
and a refusal is reported to you.
- How:
  the row stays as it is;
  a refusal is reported with its counts.
- Example:
  the next quota 429 on the Qwen plan is reported and the row stays 5.
- Stores:
  nothing new.
- Gives up:
  a lower number between your answers.

Ranking:
B > A.
B beats A because the Qwen row's own comment finds that the answer comes at any count (three more endings with only two and three runs going),
so lowering the row from refusals delivers no fewer refusals and loses capacity;
A delivers a number that follows refusals which that record says do not follow the count.

### Question 3: how should the thirteen rows of the Qwen Token Plan facts table be kept?

As put to the owner:
the writer's first member takes its window and output cap from a table of thirteen chat rows (`model-facts.data.ts`),
each at 1,000,000 tokens,
with output caps of 131,072,
65,536,
384,000 or 393,216.
The Qwen plan's design record rules that a Pi catalog row wins over documented facts and that known rows keep the catalog's numbers byte for byte (lines 251 to 267),
and names one disagreement:
Alibaba documents 393,216 maximum output for the DeepSeek V4.1 Flash family,
Pi's catalog holds 384,000
(Alibaba's page also says "up to 384K-token maximum output",
and 384 times 1,024 is 393,216:
an inference that the two are one figure rounded two ways,
not checked against Pi's source).
The record's own owner answers are two others (`dsh-model-list` and `unknown-facts`);
no answer on file says the ruling is yours.
The installed `@earendil-works/pi-ai` 1.7.0 holds twelve of the thirteen rows with both numbers equal and no row for `qwen4-max-preview`.
Your rule of 2026-11-29 says such a number is read from its owner at build or run time.
How should the table be kept?

Option A,
generate the twelve catalog rows from the installed Pi at build time (recommended).
- How:
  the build reads `dist/providers/data/qwen-token-plan-individual.json` and writes the twelve rows' name,
  window,
  output cap,
  input kinds and reasoning flag;
  the effort maps and compatibility pins stay typed;
  the file is not checked in;
  `qwen4-max-preview` stays one typed row citing the audit.
- Example:
  today it writes 1,000,000 and 384,000 for `deepseek-v4.1-flash-1017`;
  a later pi-ai carrying 393,216 writes that.
- Stores:
  nothing for good but one typed row.
- Gives up:
  the table follows Pi's catalog and not Alibaba's page;
  the Pi-free listing core gains Pi at build time;
  whether a later Pi that drops a row changes membership is unmeasured.

Option B,
keep all thirteen typed and compare the twelve with the installed catalog in the unit tests.
- How:
  a test reads the catalog and fails on a differing number.
- Example:
  a pi-ai release that changed a row fails the test and a person edits the table.
- Stores:
  the table and the test.
- Gives up:
  thirteen typed rows;
  the table is wrong between test runs;
  the package needs Pi as a test dependency.

Ranking:
A > B.
A beats B because twelve rows then carry no typed number and the ruling is kept;
B catches a difference only when the test runs.
A person-run regeneration that names its date is a third form;
whether it counts is Question 6.

### Question 4: do the goal reviewer's and the advisor's own reserves count under "no fix types a window, a margin or a reserve"?

The page's Question 4 can go as it stands.
I would change the heading to the full words and drop or source "no record measures how long a verdict actually is" (Finding 20).

### Question 5: does the rule reach this account's own Pi configuration?

As put to the owner:
`~/.pi/agent/models.json` has 36 lines (`grep -c ''`),
5 naming `contextWindow` and 2 naming `modelOverrides`;
which models those lines name was not read.
They look like model overrides,
and whether they are your hand edits is yours to confirm.
Pi applies an override last,
after the bundled catalog and after any extension's own list (`provider-composer.js` lines 355 to 370).
You said "Nothing should manually set context limits to a number.
I consider that a code smell.",
and then chose "Any limit someone else owns" with "build time is fine too.
Example:
Rust macros."
The record of 2026-11-29 says this account's Pi configuration "holds no model with a typed window (three providers,
no model rows)".
Is the rule meant to reach these?
Options A and B as the page has them,
with the premise "was about code" removed,
and the ranking reasons by what each delivers (A keeps the one correction that does not wait for a Pi release;
B removes five manually typed windows).

### Question 6: does your rule of 2026-11-29 change what you answered on 2026-11-07, that the Neuralwatt plugin serves a checked-in snapshot first?

As put to the owner:
on 2026-11-07 the plan's "Owner answers" list under your answer `parity` "full behavioral parity.
Snapshot first,
bounded live listing fetch ..." (`doc/planning/neuralwatt-pi-plugin.md` lines 107 to 112),
and you accepted the proposal that records "the checked-in snapshot serves whenever the fetch fails,
times out,
or maps to zero serviceable models" and the accepted risk "The snapshot can serve stale models during an outage until someone runs `refresh-snapshot`" (lines 277 to 280 and 456 to 458).
The checked-in snapshot is 27 entries and 69 window and cap values from a fetch of 2026-10-22 with prices merged 2026-11-07;
the `refresh-snapshot` task that regenerates it was added 2026-11-07,
nothing shows it has regenerated this file,
and no commit has rewritten the chunks since.
The live list today has 24 ids against its 27.
The Qwen listing's snapshot pins membership only;
the Qwen plan copied your Neuralwatt answer.
Your rule of 2026-11-29 came later.
Does it change the answer?

Option A,
no:
the snapshot stays first and offline (recommended).
- How:
  unchanged;
  a person or a later round runs `refresh-snapshot`.
- Example:
  the next run drops six gone ids (`deepseek-v4-flash`,
  `deepseek-v4-flash-flex`,
  `deepseek-v4-flash-speed`,
  `kimi-k3`,
  `kimi-k3-fast`,
  `kimi-k3-flex`) and adds three (`kimi-k3.1-pro`,
  `kimi-k3.1-pro-flex`,
  `mammoth-1`).
- Stores:
  the snapshot,
  69 typed values between refreshes.
- Gives up:
  values about ids the provider no longer serves,
  between refreshes.

Option B,
yes:
the build fetches the list and writes the chunks.
- How:
  a build step replaces the person-run task.
- Example:
  a build with no network fails rather than serving the 2026-10-22 copy.
- Stores:
  a generated file.
- Gives up:
  builds without network.

Option C,
yes:
serve the snapshot only after the live read fails.
- How:
  a normal start takes every window from the provider.
- Example:
  with network,
  the models resolve after the read answers (up to the listing's 10-second bound).
- Stores:
  nothing for good.
- Gives up:
  if Pi resolves `--provider=neuralwatt --model=...` before an extension's live read can answer (it does for the writer,
  `verify-held-model.ts` line 37;
  not measured for Neuralwatt),
  a launch naming a Neuralwatt model resolves nothing at that moment.

Ranking:
A > B > C.
A beats B because the offline gate your plan recorded (`pi --list-models` serves the 27 models from the snapshot) stays,
where B's builds fail without network;
B beats C because B's start still resolves a model before any read,
where C's does not.

### Question 7 (new): may a number copied from a document with no machine form stay typed when a note cites it?

As put to the owner:
for some limits someone else owns,
nothing exports a value to read:
Ghostty's 256-byte title buffer,
Node's 2,147,483,647-millisecond timer,
Alibaba's "wait about 1 minute",
Neuralwatt's `max_delay_s` 60 and its once-a-second poll,
and the Qwen image block (width 2,000,
height 2,000,
4,718,592 bytes,
JPEG quality 80),
whose chooser (Pi's catalog or Alibaba) the page could not tell.
Each constant today either has a docstring naming its source or none.
Your rule says read or learn from a refusal.
May these stay typed with a note beside each that names the owner and quotes the sentence?

Option A,
yes,
with the owner and sentence beside each (recommended).
- How:
  a comment beside each constant cites the document;
  where Pi exports the value (the truncate ceilings,
  the third retry constant) a check holds it.
- Example:
  Ghostty's 256 stays,
  with a note naming Ghostty's source.
- Stores:
  the numbers and notes.
- Gives up:
  the rule's "read" for each.

Option B,
no:
each is removed,
or its value is read from its owner at run time or learned from a refusal.
- How:
  where a refusal names its own delay (Neuralwatt's `retry_strategy.suggested_initial_delay_s` is already read first,
  plugin README lines 619 to 621) the typed wait is dropped.
- Example:
  the one-minute fallback wait goes,
  and a refusal with no delay field is retried at Pi's own pace.
- Stores:
  nothing.
- Gives up:
  for Ghostty's buffer,
  Node's timer and the image block I found no run-time source to read and no refusal to learn from,
  so B means removing the guard or cap itself,
  and the behaviour the notes keep today.

Ranking:
A > B.
A beats B because it keeps each source named and checked where a machine form exists;
B delivers the strict reading of the rule at the price of behaviour no source shows a way to learn.
This question is the policy the page decides by paragraph for these entries (Finding 13).

## What is sound

- The owner's words are quoted where they are,
  and the rule text is exact:
  record lines 1722,
  1725 to 1729,
  1747,
  1756 to 1769,
  1803 to 1810 say what the page says
  (the option's text is lines 1771 to 1782,
  Finding 21).
- The page's account of the plugin's size handoff,
  learned size,
  `RequestTooLargeError`,
  and the learned-size tradeoff is true to
  `doc/troubleshooting/pi-virtual-writer-run-ends-on-a-members-context-limit-exceeded-refusal-that-is-neither-handed-on-nor-retried.md` lines 292 to 330
  and the plugin README (lines 74,
  483 to 499,
  507 to 551,
  625 to 638,
  794 to 831,
  916).
- The page's separation of "the owner's own words",
  "the session's reading" and "this page's picks" is the right structure;
  the faults are where Questions 3,
  5 and 6 leave it.
- The quoted code and docs reproduce:
  `pool-limits.ts` lines 68,
  78,
  103 to 105,
  126 to 128,
  147 to 154,
  203 to 207,
  224 to 250,
  312;
  `driver-constants.ts` lines 204,
  222,
  230;
  `retries-of-a-model-error.ts` line 24;
  driver README lines 162 to 190 and 2795 to 2804;
  `model-facts.data.ts` header lines 23 to 35;
  the thirteen rows;
  the Qwen plan lines 174 to 176 and 251 to 267;
  audit lines 61 to 70,
  165 to 173,
  187 to 192,
  324 to 333,
  369 to 375;
  `goal/src/constants.ts` lines 55,
  60,
  65 and `review-contract.ts` lines 460 to 468;
  `advisor/src/constants.ts` lines 46,
  51,
  56;
  `neuralwatt/src/provider.ts` line 262;
  `projection.ts` lines 155 and 156;
  `listing.ts` lines 476 to 483;
  `provider-composer.js` lines 84 to 111,
  133 to 150,
  355 to 370;
  `settings-defaults.js` lines 18 to 21;
  `retry.js` line 155;
  `truncate.js` lines 10 and 11;
  `index.d.ts` line 26;
  `verify-stand-in-members.ts` lines 42,
  43,
  51,
  52;
  the Synthetic package's `models.ts` lines 265,
  266,
  439 to 452.
- Every provider sentence the page quotes that I looked for is in the second read's captures as quoted
  (second-hand:
  no request of mine).
- The corrected "drift" account,
  the withdrawn first,
  second and fourth first-round questions,
  and the measured caps of the member that refuses below its window are right,
  and the page says which of the second read's claims it weighed and where.
- The Neuralwatt drift (27 recorded,
  24 live,
  six gone and three arrived,
  8 with a null cap) reproduces from the second read's capture of the endpoint.
- The page proposes no typed number of its own (check 5).
- The driver comment slip (line 247) is reported and not "fixed" in a page that changes no code.
- The unchanged state of every cited package since the page's merge:
  the diff of those paths against `f5dd94ca0f` is empty.

## What I did not check, and why

- No provider request,
  by the limits set.
  Provider text was checked against the second read's saved copies,
  so a change at a provider after 2026-11-30T04:08:42-05:00 is not seen.
  The Synthetic models documentation page,
  which neither the page nor either earlier read fetched,
  is still unread by anyone.
- No test,
  build,
  `mise` task or Pi run.
  Statements of what Pi does rest on the installed `dist` sources;
  whether `verify:extension` runs in any gate or in CI is not established.
- The classified inventory totals (108,
  63,
  128,
  8,
  4 and 311 over 64 files) do not reproduce from the page's stated rule,
  and I did not hunt for the classifier (Finding 16).
- I read the moved records under `doc/decision` and `doc/planning` that the findings needed,
  not `doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md`,
  which holds their verbatim originals and is very large;
  a further owner statement about the table's numbers could sit there unmoved.
- I did not search `doc/` for a measurement of the goal reviewer's verdict length (Finding 20).
- I did not compare the effort maps or compatibility pins of the Qwen table with the installed catalog.
- I did not read `.agents/skills/pi-as-subagent/SKILL.md`,
  which states the practical limit of 20 agents.
- I did not establish who typed the five lines of the account's `models.json`,
  and read no value from it,
  by the limits set;
  the line counts match the page.
- I did not check whether anything outside git ever ran `refresh-snapshot` (Finding 5 rests on what git records and on `snapshot.ts`'s own header).
- The Markdown of this review is unrendered and unlinted.

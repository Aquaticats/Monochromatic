# A second-pass read of the typed-limits planning page after its revision

> Moved 2026-12-20 by the advisor package move into `package/advisor`
> (`doc/planning/claude-code-mcp-advisor.md`);
> paths and names below this note are historical:
> `package/agent-harness-shared/advisor` is now `package/advisor/core`;
> `@monochromatic-dev/agent-harness-shared-advisor` is now `@monochromatic-dev/advisor-core`;
> `package/pi-plugin/advisor` is now `package/advisor/pi-plugin`;
> `@monochromatic-dev/pi-plugin-advisor` is now `@monochromatic-dev/advisor-pi-plugin`;
> `package/dsh-plugin/advisor` is now `package/advisor/dsh-plugin`;
> `@monochromatic-dev/dsh-plugin-advisor` is now `@monochromatic-dev/advisor-dsh-plugin`.

This is a second-pass read,
unapproved and not final.
Started 2026-11-30T04:02:26-05:00 (the creation time of its scratch folder,
from `stat`),
last edited 2026-11-30T04:35:46-05:00,
by a Claude Sonnet 5.5 session that did not write the page.
It is the same vendor as the first gate read,
and nothing I read names the vendor behind the Pi runs that wrote the page,
so it is a second pass and not shown to be an independent review in the project's sense (rule `IRW`).
It changes nothing in the repository and is not a verdict on the page's design.
Done and checked:
the page whole (3154 lines),
the first gate read whole,
the decision record's section "Context limits are never typed as a number" with its rule-text subsection,
the removed lines of the revision diff,
every source file the page cites at the cited lines
(exceptions are under "What I did not check"),
the public provider documents and listings it cites (fetched today),
and a comparison of the Qwen facts table with the installed Pi catalog
(`qwen-table-vs-installed-pi-catalog.txt` beside this file).
Open:
the owner's answers,
the authenticated readings the page names,
and the page author's reply.

What was read,
and at which commit:
the page at `c10d194074` (last commit 2026-11-30T03:30:33-05:00),
the revision merge `2c0b6b711c` (2026-11-30T03:42:23-05:00),
and the repository at `059db1f982` (2026-11-30T04:21:27-05:00).
Between the merge and `059db1f982` the cited packages changed only in the driver
(`package/pi-shared/subagent-driver`:
ten source files,
its README and a rules doc);
`pool-limits.ts`,
`driver-constants.ts` and `retries-of-a-model-error.ts` are not among them,
and I re-pinned the README lines I cite.
The page and the fallback plugin did not change after the merge.

## Summary

Seventeen findings:
three block asking the owner,
nine should be fixed before asking,
five are minor.
The five questions cannot go to the owner as they stand.
Two of them (questions 2 and 3) contradict recorded owner words or the page's own ranking,
and the page itself says two readings should be made before they are put,
and neither has been made.
Question 4 does not look for the records that give each reserve's origin and puts a defect as a choice.
Questions 1 and 5 can go after small mends (findings 5,
9 and 11).
Most of the first read's seventeen answers stand;
the list headed "The seventeen first findings" says which do not.

The three that matter most:

1.  Finding 1.
    Question 2's recommended option has the driver lower a pool's run count from a refusal's cap,
    yet after an earlier refusal-driven downgrade of this very table the owner asked "Why did you downgrade everything
    to 6 and 7?",
    declared those refusals void,
    and the driver's own comment records a withdrawn lower-on-ending rule.
    The question cites none of that and states the 2026-11-19 decision without its overage condition;
    the driver README also gives 429s to Pi's retry,
    which is about who retries and so only supports the point.
2.  Finding 3.
    Question 3 calls the 384,000 against 393,216 disagreement drift and says no workable read exists.
    The settled decision of 2026-11-11 already recorded that exact pair and chose the catalog row,
    and the installed Pi 1.7.0 catalog reproduces twelve of the thirteen rows with no key,
    so the question offers a choice between the decision and the rule where a third answer satisfies both.
3.  Finding 2.
    Question 3's option A is headed "recommended unless the account's key cannot call Model Studio's list",
    and its ranking says A is the answer exactly when the key cannot call it.
    The call that decides it has not been made,
    so the owner has no single ranking to answer.

## How this read was made

Provider reads,
kept beside this file under `provider-reads/` and treated as data
(fetched 2026-11-30T04:08:42-05:00 onward,
no key sent,
no model provider called):
the Neuralwatt rate-limits guide,
flex-tier guide and models reference;
the Neuralwatt,
OpenCode Go and Synthetic public model listings;
the Alibaba DeepSeek V4.1 Flash page and Token Plan FAQ;
Pi's models-configuration page;
the OpenCode Go and console-models docs;
the Synthetic quotas page;
and the models.dev v2 dump (kept as its `alibaba-token-plan` slice).
The Synthetic models page at `docs.synthetic.new` does not resolve from this machine (curl exit 6);
the same path on `dev.synthetic.new` answers but its text holds none of the field names (client-rendered).

Controls I ran before trusting a result:
the Neuralwatt drift comparison reproduced the page's six gone and three arrived ids (27 recorded,
24 live),
so my id extraction works;
the Qwen table extraction returned thirteen chat rows,
equal to the page's count,
before I compared them with the installed Pi catalog;
the broad pass reproduced the page's 586 lines in 103 files and its two `.toml` lines.

The account's Pi configuration was read by counts only:
`~/.pi/agent/models.json` has 35 lines,
5 matching `contextWindow`,
2 matching `modelOverrides`,
none matching `maxTokens`,
and none matching the writer's four members
(case-insensitive patterns for the DeepSeek V4.1 Flash ids,
Kimi,
Qwen,
Neuralwatt,
Synthetic and OpenCode);
`~/.pi/agent/settings.json` has one line naming the Synthetic provider package.
No value was printed.

## Findings that block asking the owner

### Finding 1: question 2's recommended option has the driver act on a 429, and the question states the owner's decision wider than the record

Page:
"Question 2" (line 2878 onward),
option A (line 2908),
the section on what the owner decided about reading such a number (line 836,
"Those two bind the router"),
and the pool-table text about the Kimi row (line 756).

Wrong,
in five parts.

The owner has already reacted to a refusal-driven downgrade of this table,
and the page does not cite it.
On 2026-11-11 the owner asked "What is going on?
Why did you downgrade everything to 6 and 7?"
and decided "I've re-enabled auto-renew.
Treat the prev Neuralwatt 429s void."
(`doc/decision/pi-driver-and-provider-owner-answers-2026-11-09-to-2026-11-11.md` lines 38 to 47;
the same words in `pool-limits.ts` lines 126 to 128 and 205).
The refusal the driver's comment quotes ("6/6 slots in use ... Your subscription is in overage with auto-renew off")
was an account state the owner then declared void.
The same file records a withdrawn rule:
"A first form of this comment said to lower the number by one at each such ending;
that rule is withdrawn,
because the answer comes at any count and the rule would only walk the pool down to
nothing" (`pool-limits.ts` line 249).
The page mentions the 7 only as "an assumption the owner overturned" (page line 756) and never the voiding or the
withdrawn rule.

The driver's own layering points the same way,
though it is about who retries and not about pool sizes.
The README,
section "Which layer retries what",
says "a 429 is Pi's" and quotes the owner of 2026-11-11:
"It's Pi's native retry's responsibility to deal with 429s."
(`package/pi-shared/subagent-driver/README.md` lines 2784 to 2793).
The classifier's module doc says "A 429 in any form is not the driver's to answer"
(`src/retries-of-a-model-error.ts` line 24).
Option A retries nothing,
so these do not forbid it;
they say which component the owner gave 429s to,
and option A has the driver read a cap a 429 names and lower a pool by it.

The 2026-11-19 decision is stated wider than it was made.
The plugin README says:
"If a 429 names that exception and reports a lower concurrency,
the cap that refusal reports governs until the period ends or a quota read confirms the exception cleared,
even when it sits below a published
ceiling ... The program does not hard-code the historical cap or extrapolate it to another provider or lane"
(`package/pi-plugin/rate-limit-fallback/README.md` lines 815 to 830;
"that exception" is pay-as-you-go limits during overage with auto-renew off).
The question says "a cap a refusal reports governs even below a published ceiling" with no condition,
and option A applies it to any named cap,
to another component,
and ends it only with the batch.

Which runs it would touch is not said.
In a virtual-writer run the router hands a 429 to the next member,
so the run does not end on it;
"the first refusal in a batch still ends one run" (page option A,
"Gives up") holds only for runs pinned to one provider,
or when every member refused.
The page says "the refusal lands in the router,
so carrying its cap to the pool table is new work",
which leaves a second reader of 429s beside the router unexamined (rule `OWK`).

A per-command setting that already exists is not named.
`PI_RUNS_POOL_LIMITS` sets a pool's limit for one command,
used by `start-a-batch-in-its-own-unit.ts`
(`pool-limits.ts` lines 353 to 362).
It is the natural carrier for "for the rest of the batch" and is the thing a refusal-learned cap would have to feed.

Mend:
put the three records in the question as the owner said them,
with the 2026-11-19 condition and end condition;
ask first whether the driver may ever lower a pool because of a 429 at all;
if yes,
ask who reads the 429 (the router stays the only reader and hands a cap on) and how long it lasts;
say which runs it affects.

### Finding 2: question 3's recommendation clause contradicts its ranking, and the ranking depends on a call nobody has made

Page:
"Option A" heading (line 3001),
the ranking paragraph (line 3036),
"What comes next" ("Two readings are worth making before Questions 2 and 3 are put",
line 2767),
and the end of question 2 (line 2975).

Wrong:
the heading reads "(recommended unless the account's key cannot call Model Studio's list)",
which recommends A when the key can call it.
The ranking says "B > A if the measurement succeeds,
A otherwise",
which makes A the answer when the key cannot call it.
They say opposite things.
The ranking is also conditional on a measurement that has not been made,
so the owner has no single ranking to answer,
and the options are listed A then B while the page's own best-if-measured is B (rule `OPA`:
best first).
The two readings (the account's key against Model Studio's list,
and `GET /v1/rate_limits`) are measurable facts
(rules `QF1`,
`QAB`) that the page says "only the owner's session can make".
A session that holds the account's keys can make them (rules `URF`,
`CB1`);
a gate-read session such as this one cannot,
and I did not.
By the page's own text,
questions 2 and 3 are not ready to be put.

Mend:
make the two calls (or record that one is refused or unavailable) and state each result inline before asking;
put question 3 with one ranking;
until the Model Studio call is made,
leave option B out and say why.

### Finding 3: question 3 rests on a "drift" the record shows was decided on 2026-11-11, recommends a check that cannot see it, and says no workable read exists when one is on disk

Page:
"What the provider publishes today,
and where the table disagrees" (line 482;
"clearest evidence on the whole list that a typed copy drifts",
line 492),
"What a read from the provider would need" (line 508;
"offers no read it can name as workable",
line 536),
and "Question 3" (line 2981 onward).

Wrong,
in four parts.

It is not drift.
The settled decision records this pair:
"The one recorded discrepancy:
the research report documents 393,216 max
output for the `deepseek-v4.1-flash` family while pi-ai's sibling catalog records 384,000;
the catalog row wins" (`doc/planning/qwen-token-plan-individual-provider.md` lines 251 to 267),
and the table's own header says the same (`model-facts.data.ts` lines 28 to 33).
The audit recorded Alibaba's 393216 on 2026-11-11
(`doc/audit/qwen-token-plan-individual-model-facts-2026-11-11.md` lines 316 to 333).
Nothing has moved since:
models.dev and the installed pi-ai 1.7.0 still hold 384000,
and Alibaba's page still holds 393216.
The same Alibaba page also says "384K-token maximum output" in prose beside 393216 in its limits table,
and 384 times 1024 is 393,216,
so 384,000 reads as a decimal rounding of "384K" (my inference;
I did not check it against Pi's source).
So question 3's "Since then your rule ... says" and "the table holds 384,000" present a decided disagreement as news.
The first gate read's Finding 5 called it drift too;
its answer on this point does not stand.

The recommended check cannot show the one disagreement on the list,
and nothing runs it.
Option A says it "would print nothing for these rows" today (page line 3010);
a check shown unable to see the single known disagreement has not been shown able to see any (rule `QPC`).
It lives inside `refresh-snapshot` (`package/agent-harness-shared/qwen-token-plan-individual-listing/mise.toml`
starting at line 37),
which throws unless the account's Qwen key is in the environment,
is not part of `buildAndTest`,
`test:unit` or `lint`,
is called by no other task,
and rewrites the snapshot as it runs.
Making it exit non-zero makes a manual task fail;
it is not a gate.
The page says neither.

A workable read is on disk.
Installed pi-ai 1.7.0 ships `dist/providers/data/qwen-token-plan-individual.json`,
with thirteen rows that carry a window
and an output cap.
Twelve of the table's thirteen chat rows equal their row there for both numbers
(my comparison:
all twelve equal;
`qwen4-max-preview` has no row;
Pi 1.7.0 has `qwen4-max` at 262144 instead).
The decision of 2026-11-11 names Pi's catalog row as the authority and keeps its numbers "byte for byte".
Generating those twelve rows at build time from the installed catalog (the mechanism question 1's option A proposes
for another number),
or checking them against it in the unit tests (the shape the page picks for `opencode-go`),
honours the decision and the rule's build-time allowance,
leaves one documented row typed,
and needs no credential.
It defers to Pi,
which the page calls "deferring,
not reading from the owner" elsewhere,
so it is an option to rank
and not a free answer;
its costs are that it couples the harness-neutral listing package (README lines 1 to 15:
no Pi types,
shared with the DSH plugin) to Pi or needs a person-run step.
The page says at line 536 it "offers no read it can name as workable".

Question 3 therefore asks "which governs,
the decision or the rule" as a choice,
while a third answer satisfies both and is not offered (rule `YKZ`).

Mend:
call the difference a decided disagreement and give the K reading as an inference;
state that the check runs only by hand and only with the key;
add the installed-catalog option with its costs;
re-rank.

## Findings to fix before asking

### Finding 4: question 4 does not look for the records that give each reserve's origin, and asks an owner question about a defect

Page:
"Budgets subtracted from someone else's window" (line 860 onward;
"None of the five does",
line 908),
"Question 4" (line 3048 onward;
"none of the five has one",
line 3061;
"a verdict that is a few hundred tokens",
line 3089).

Wrong,
in five parts.

The origin of the values is recorded.
`doc/planning/pi-goal-stop-hook.md` lines 640 to 655:
"Use these repository precedents as fixed review constants:
... 16,384 output tokens for request budgeting and cost ranking,
matching Advisor's default maximum secondary-review output.
256 reserved framing tokens and four estimated characters per token,
matching Advisor's context-budget
calculation ... Do not add global or project goal configuration for these values in this implementation."
So the goal's three constants are recorded copies of an advisor default,
not unexplained.
`doc/troubleshooting/pi-advisor-reasoning-output-exhaustion.md` (section "Resolution and remaining work")
records that the advisor's earlier 16,384 ended a Kimi K3 call with `stopReason: "length"` because reasoning used the
budget,
and that the default and the account's configuration were raised to 32,000.
So the advisor's 32,000 has a recorded failure behind it,
and the goal's 16,384 copies the value that failure replaced.
"None of the five has one" is true of a citation beside the value (rule `LQM`),
which is what the page says;
what it missed is that records of each value's origin exist.

Option A's example is the wrong evidence.
"Beside 32,000 the longest advisor answer recorded" misdescribes the reserve:
it covers reasoning and answer together,
which is what the record shows.
Option B's "a verdict that is a few hundred tokens long" is an unmeasured size (rule `QJ1`).

The page's own working decision is left out.
The page says (line 143 and the section around it) that "no fix types a window,
a margin or a reserve" stands as the project's working decision.
Question 4 tells the owner the rule about someone else's limit does not reach the reserves
but not that this working decision names reserves.

A defect is put as a choice.
The advisor's request is clamped to the route's cap (`advisor-client.ts` lines 250 to 272)
while its context budget subtracts the configured 32,000 regardless
(`context.ts` lines 236 to 248).
That is a defect in code we own (rule `WDQ`);
it needs a fix,
not an answer.

Five constants with different owners are one question:
two output reserves,
two framing allowances and one characters-per-token ratio.
The page then decides the ratio alone ("Separately,
and not a question",
line 3102).

Mend:
cite the two records in the question;
take the clamped-budget defect out as work;
ask one question,
whether reserves count under the working decision,
and treat the ratio inside it.

### Finding 5: question 1 bundles three more decisions in its tail, settles notes as reads, and misdescribes two things

Page:
"Question 1" (line 2793 onward),
the tail at line 2862 ("this answer reaches three more places,
which is why they are stated here rather than asked separately"),
and "Only the writer's copy is held to Pi by a test" (line 2802).

Wrong,
in four parts.

The tail bundles.
It carries the truncate ceilings (a generation or a check,
in another package),
the `opencode-go` row
(a page pick with the veto open,
page line 242),
and Ghostty and Node ("they get a note naming their owner").
A note is not a read:
the first gate read objected to asking the owner to bless a note
(its Finding 13),
and the page calls a note "the honest read" at line 983.
The reach list also omits the driver's three retry copies,
which the page itself calls "the same kind" as the Pi defaults,
and the Qwen image block.

The check is not a test in the unit suite.
`verify-provisional-limits.ts` runs from `verify-pi-session.ts` under the `verify:extension` task
(`package/pi-plugin/rate-limit-fallback/mise.toml` lines 35 to 37),
not `test:unit`.
Option B says "four more tests" and "the test run fails in four packages" (page line 2837);
the four unchecked copies sit in two packages (the Neuralwatt plugin and the Qwen listing package),
and which task would run the new checks is not said.

Not every copy is "kept equal to Pi's".
Neuralwatt says `max_output_tokens` null "means no separate output cap:
prompt and output together must fit within `max_context_length`" (`docs.neuralwatt.com/api/models.md`,
field table).
Twelve of the twenty-seven snapshot entries carry no output cap,
and `listing.ts` lines 476 to 483 leaves `maxTokens` unset for them,
so `projection.ts` lines 155 to 156 serves Pi's 16,384.
In today's live list (`provider-reads/neuralwatt-v1-models.json`) three of those twelve are gone (`kimi-k3`,
`kimi-k3-fast`,
`kimi-k3-flex`),
three now carry a cap the snapshot lacks (`qwen3.6-35b` and its `-fast` and `-flex`,
131072),
and six still publish `null` (`nw-large`,
`nw-large-flex`,
`glm-5.3`,
`glm-5.3-flex`,
`glm-5.3-flash`,
`glm-5.3-flash-flex`).
For those six the typed 16,384 stands in for an absence the owner defines,
which is a different question from keeping a copy equal to Pi;
for the three with a cap now,
the snapshot is stale in a way no copy check would show.
The page says of every Pi-default copy that they are in the list "not because they are wrong" (page line 648).

The title asks a yes-or-no ("may a typed copy ... stay") and the options answer "how should the five copies be kept
equal".

Mend:
ask about the five copies only;
move the tail's three decisions and the null-cap models to their own questions
or to page picks the owner sees;
say where the check runs.

### Finding 6: question 2's option C is mischaracterised, its example conflates two numbers, and its ranking rests on fidelity and cost

Page:
option C (line 2948 onward;
"a minimum the provider calls a floor",
line 2973;
the example at line 2956) and the ranking.

Wrong,
in five parts.

The guide defines the field differently.
It says "`flex_floor` is the concurrency enforced for flex-lane (low-priority) requests"
(`docs.neuralwatt.com/guides/rate-limits.md`,
"Checking your current limit"),
and the flex guide says flex uses "a separate low-priority concurrency pool".
For the flex rows,
the only open Neuralwatt pool,
the guide's word is "enforced",
not a minimum.
The page cites the field list and never this sentence.

The example conflates two sevens.
"The guide's sample ... `flex_floor` 7 ... a number you overturned on 2026-11-11 as an assumption":
the sample is another account's field;
the overturned 7 was a refusal-named cap.
A reader would think option C reproduces the rejected number.

The ranking reason "B beats C because it changes nothing you decided" is fidelity to the incumbent
(rules `OPT`,
`RBE`:
score by what each delivers),
and "puts a credential in the driver" is a cost.
Option C's read "at each launch" is the admission-time read the owner declined for the router
(README line 630:
"Nothing is read on admission");
the page does not say so.

Option A bundles "label each row by its source",
which option B has too,
with the learning.
The labels are a page change that needs no decision;
the choice is learn,
do not learn,
or read.

A and C are complements (one learns from a refusal,
one reads what is enforced),
and "both" is not reachable.

Mend:
quote the `flex_floor` sentence;
replace the example;
rank by what each delivers;
separate the labels.

### Finding 7: the page's veto-open picks are not where the owner answers, and one omits the decision it would overturn

Page:
"What this page picked for itself,
with the veto open" (line 187 onward;
the picks start at lines 193,
215,
231,
242 and 251) and "Is a recorded copy of a listing a typed number".

Wrong:
five picks decide the status of the two largest typed blocks (the 69 Neuralwatt values and the 26 Qwen values:
a recording is a cache;
a hand-run task is a build-time read),
of stand-ins,
and of `opencode-go`.
None is among the questions,
so the owner meets the veto only if the page is read.
Rule `QGR` asks that veto-open adoptions be asked in the same turn with options,
and rule `UQT` puts what the owner must see in the question tool.
The first gate read's mend for its Finding 10 allowed either marking each as a pick with its reason or turning it into
the policy question;
the page took the first,
which leaves the biggest blocks classed by the page's own pick.
The recording pick does not cite the settled decision that adopted its shape:
"Snapshot first,
bounded live fetch,
zero serviceable models keeps the snapshot" (`doc/planning/qwen-token-plan-individual-provider.md`,
"Adopted from the NeuralWatt plan unasked").
The stand-in exemption is also still used in the body as if settled (page lines 392 and 936),
after the pick calls it the page's own.

Mend:
put the recording pick and the build-time pick as a question,
citing the settled snapshot decision.

### Finding 8: list entries still have no proposed read and no question, and the poll interval is misread against `OLR`

Page:
"Limits counted in bytes,
characters,
minutes and seconds" (line 965 onward),
especially lines 983,
997 and 1070.

Wrong,
in three parts.

Line 1070 says `QUOTA_READ_INTERVAL_MS` "is a number read from its owner and written down,
which is what `OLR` asks".
By the page's own standard a number written down from a document is a typed copy,
as the Pi defaults and the retry counts are called;
the sentence in Neuralwatt's guide has no machine form.
The page puts it as satisfying the rule and asks nothing.

Entries with a readable owner or none,
and neither a read nor a question:
the three retry constants (`driver-constants.ts` lines 204,
222 and 230),
the Qwen image block,
the two 60,000 waits and the hold,
and the Codex window lengths.
The third retry constant says it matches `retry.maxAgentDelayMs`;
Pi exports that default as `DEFAULT_MAX_AGENT_RETRY_DELAY_MS = 60_000`
(`@earendil-works/pi-ai` `dist/utils/retry.js` line 155,
importable as `@earendil-works/pi-ai/utils/retry`),
so it has the same cheap read the page grants the truncate ceilings.
The page cites `provider.maxRetryDelayMs` (another setting,
also 60000) for it.

Ghostty and Node:
"a note beside the constant" is called the read (lines 983 and 997),
decided by the page,
with no question.

Mend:
one disposition per entry (read,
check,
cited note,
or outside the rule),
as page picks the owner sees or one question.

### Finding 9: citations in owner-facing text are wrong, and the revision says every citation was refreshed

Page:
"Finding 12" in the finding-by-finding section (line 2365:
"every citation is refreshed");
"Question 5" (line 3113);
"The list:
tests,
fixtures and stand-ins" (line 1133);
"Finding 2" (line 2047).

Wrong:

- `provider-composer.js` "lines 380 to 383" (page lines 1255,
  3115 and the evidence list) are,
  in the installed 1.7.0 file,
  the body of `streamWith`.
  The order the page says they prove (`applyExtension(applyModelsJson(...))`,
  then the override map) is lines 355 to 370.
  Question 5's text repeats the wrong lines.
- The stand-in lines:
  the list section cites `verify-stand-in-members.ts` "lines 38 and 39" and "lines 47 and 48" (page line 1133 onward);
  the file's lines are 42,
  43,
  51 and 52,
  which the page's own Finding 12 gives.
- Finding 2 quotes the README for "The learned size is per session and never widens while the session lives."
  That sentence is the troubleshooting record's line 320;
  the README says "It holds for the session and never widens" at line 548.
- "The driver's own half landed earlier" (page line 171):
  the commit `41e87033c7` is earlier (2026-11-29T23:42:30-05:00),
  but it reached main with merge `e0dbf4d325` at 2026-11-30T02:43:19-05:00,
  after `d4d72a0c5a` at 02:10:41
  (`git merge-base --is-ancestor 41e87033c7 e0dbf4d325^1` answers no).
- Page line 5 says "revised 2026-11-30T03:11:36" while the page holds reads at 03:14 and 03:17:42 and its last commit
  is 03:30:33.

Mend:
re-pin each line against the file at the commit named;
date the revision by the last commit.

### Finding 10: question 3's option B omits what the read needs

Page:
option B (line 3019 onward) and the owner-facing sentence "if the account's key can call it".

Wrong:
the audit says the request URL carries a workspace id and a per-region host
(`https://{WorkspaceId}.ap-southeast-1.maas.aliyuncs.com/api/v1/models` and others) and authenticates with an API key
from the Model Studio console,
and that Token Plan keys and pay-as-you-go keys "are separate and cannot be used
interchangeably" (audit lines 49 to 67 and 186 to 191).
The question asks only whether "the account's key" can call it.
A build step would also need a workspace id and region (a second thing to hold),
and a credential of another kind.
It does not say whether the list covers a Token Plan only id such as `qwen4-max-preview`.
"Head member" (line 2984) is a term the first gate read flagged for a cold reader.

Mend:
state the workspace id,
region and key kind in "Gives up".

### Finding 11: question 5 asserts the owner's own act, and uses the wrong lines

Page:
"Question 5" (line 3107 onward),
lines 3113 and 3119.

Wrong:
"these are your own hand edits" is asserted as fact.
Nothing in this repository writes the account's file (the model-retirement package writes overrides only into a
disposable host),
but that does not show who wrote them.
The page's count is of lines naming `contextWindow` (five,
in a 35-line file with two lines naming `modelOverrides`);
"five model overrides" is an inference from the key,
which is reasonable and should be labelled.
The composer lines are wrong (finding 9).

Mend:
say "which look like overrides" and let the owner confirm they are hand edits;
fix the lines.

### Finding 12: the recommended answers keep typed numbers in four of five questions, and the reasons lean on cost

This is a pattern,
not a defect in one place.
Page:
option A of question 2 (line 2908),
question 3 (line 3001),
question 4 (line 3067) and question 5 (line 3123);
the cost-shaped reasons are at lines 2973 (and the ranking after it),
3036,
3089 and 3139 onward.
Question 2 option A,
question 3 option A,
question 4 option A and question 5 option A are the lenient readings;
each strict reading sits second.
Several reasons are about cost or disruption ("costs a provider read per overridden model at every start",
"puts a credential in the driver",
"changes nothing you decided"),
which rule `RBE` says are costs to state,
not reasons to rank lower.
Question 1 and question 3's option B are ranked by what they deliver.
The page proposes no new typed number:
its examples (200000,
15, 2027) are illustrations,
and the only durations are "until the batch ends" and "for the session".
Question 3 option A asks the owner to accept an exception the rule's text does not contain;
that is asked,
so it is fine.

Mend:
where a reason is a cost,
state it as a cost and rank by delivery.

## Minor findings

### Finding 13: one README line number is off

Page line 167 says "the paragraph at line 501 onward" and lines 1359,
1766,
2045 and 2509 say "line 507 onward".
README line 507 is right:
it starts "What is kept is a size a member itself refused"
(the section "A refusal for the size of the request" starts at line 516).
Line 167 is six lines off.

Mend:
change line 167 to 507.

### Finding 14: Synthetic's fallback row and its docs host

Page line 1304 cites the third-party package's `extensions/models.ts` "lines 441 to 448" for the 524288 and 65536 row;
in version 1.2.8 the entry is lines 439 to 452 (window line 450,
cap line 451).
The page's documentation host `docs.synthetic.new` does not resolve from this machine.
The page already says it read that page through a search engine;
the cited URL is not reachable to check it.

Mend:
cite the lines of the package's `models.ts` as 439 to 452 and give the documentation URL that answers,
or say the page was not fetched.

### Finding 15: wording and headings

The heading "Pi's schema defaults,
copied into two packages" (line 620) sits over text that says three packages
(line 1534:
"Copied exactly in three of our packages").
"The inventory's third pass" (line 402) is the second pass in the numbered list.
"This revision read four of them again" (line 2653) lists three endpoints with 2026-11-30 times.
Pass 2's counting script was deleted and its rule ends "and the like",
so the 108,
311 and 300 cannot be re-run
(the broad pass of 586 lines in 103 files and the two `.toml` lines do reproduce).

Mend:
fix the heading to say three packages,
the pass number,
and the count of re-read endpoints;
keep the counting script (or its exact name list) in the evidence folder so the counts can be re-run.

### Finding 16: the code comment the page corrected is still wrong in the code

`pool-limits.ts` lines 244 to 250 say "five stays as a number inside what the largest tier is recommended";
five is below "6-8 Agents".
The page corrected its own sentence (the first read's Finding 11)
but does not say the code comment still holds the slip.

Mend:
say so,
and fix the comment in the driver in the round that carries the driver's other changes.

### Finding 17: quoted-line coverage

The page cites `pool-limits.ts` lines 301,
312 and 333 for the quoted words "Synthetic's member belongs to no pool of this table".
Those words are at line 312 only;
lines 301 and 333 say the same in other words.

Mend:
cite line 312 for the quotation and 301 and 333 as saying the same.

## Check 2: the reads the page proposes

Exist as described:
Neuralwatt `max_model_len` and `metadata.limits.max_context_length` and `max_output_tokens`
(1048560,
1048560 and 393216 for `deepseek-v4.1-flash-flex`),
the `scope` field,
and `GET /v1/rate_limits` with `floor`,
`flex_floor`,
`burst_ceiling`,
`effective_concurrency`,
`burst_active` and `source`;
the guide's sentences on live shedding,
"not a guarantee",
"Do not hard-code the burst number" and the
"2 requests per second per customer ... poll at most once per second" (all on lines 71 to 108 of the guide I fetched);
Synthetic `context_length` 524288 and `max_output_length` 65536;
OpenCode `limit.context` 1000000 and `limit.output` 384000 with no `input` for `deepseek-v4.1-flash`;
Alibaba "Max Input Length 1000000,
Max Output Length 393216,
Context Window 1000000" for the model and its `-1017` snapshot;
the FAQ's "Pro 6-8 Agents",
"Standard 3-4 Agents" and "wait about 1 minute";
Pi's documented 128000 and 16384;
models.dev's `alibaba-token-plan` slice (31 models,
384000 for both Flash rows and 393216 for `qwen4-max-preview`).

Rests on something that does not exist or does not mean what the page assumes:
none is blocking in itself,
but two reads are described incompletely:
Model Studio's list (finding 10) and `flex_floor` (finding 6).
Where the page says a limit can only be learned from a refusal:
the shipped size handoff exists
(`rate-limit-evidence.ts`,
`member-admission.ts`);
the only proposed new learning (question 2's option A) is named as work to do,
but its reader is not named (finding 1).
The page does not offer to learn the Qwen window from a refusal and says why (Pi needs a window at registration).

## Check 3: the fallback plugin and the driver on main today

The page's account of the fallback plugin at `d4d72a0c5a` holds.
Verified at the cited lines:
`PROVISIONAL_LIMITS` at `model-pools.ts` lines 141 to 144 and its return at line 219;
the comment naming `--list-models` at line 131 and the extension having "no model registry" before `session_start`;
`memberLimitsReader` at `index.ts` line 130,
the region at lines 195 to 371,
`PoolDispatchError` at line 250,
the `session_start` handler at lines 348 to 366;
`memberWindow: physical.contextWindow` at `member-attempt.ts` line 166;
`dispatch-request.ts` at 228 lines;
`isSizeRefusal`,
`SIZE_REFUSAL_WORDINGS`,
`RequestTooLargeError`,
`SizeBound` and `exceedsLearnedBound` exist and do what the page says;
the README lines 74,
437 to 515,
516 to 560,
625 to 640,
815 to 830 and 916;
`verify-held-model.ts` line 37;
the stand-in values at lines 42,
43,
51 and 52.
The driver as it stands:
`pool-limits.ts` rows,
`CLOSED_POOL_LIMIT` at line 68,
the Synthetic mentions,
and `driver-constants.ts` lines 204,
222 and 230 (and the commit `41e87033c7` adds `ASKS_TO_GO_ON_AFTER_A_REFUSAL_FOR_SIZE` equal to one,
which is the driver's own choice and not someone else's limit);
none of the driver's cited files changed after the revision merge.
Defects are in findings 9,
13,
14 and 15.

## Check 4: does the page type a number of its own

No new number,
margin,
fraction or default is proposed by any option.
The examples carry hypothetical numbers for illustration (a Pi that gives 200000,
a refusal naming 15).
What the page keeps typed by recommendation is in finding 12.

## The seventeen first findings, and whether the page's answer stands

The columns of a table (first finding,
whether the answer stands,
why,
my finding) are kept as list entries,
because the project's Markdown rule bans pipe tables.
"Stands" means the page's answer is true against the source the first finding cited and it mends the finding.

- First finding 1 (question 4's option was already measured as a no-op):
  stands.
  README lines 483 to 497 and the record's "What does not work" hold the measurement;
  `simple-options.js` lines 3 to 23 give 6,198,
  808 and 1 at the three sizes (I redid the arithmetic against the file:
  524288 minus 513994 minus 4096 is 6198,
  and the 15% branch is dropped below 32,768);
  `model-runtime.js` lines 519 to 526 clamp an `options.maxTokens` only when present.
- First finding 2 (question 1 asked for what merge `d4d72a0c5a` shipped):
  stands,
  with a quote that is misattributed.
  The behaviour is in the plugin (`rate-limit-evidence.ts`,
  `member-admission.ts`,
  README lines 507 to 515 and 548);
  the sentence the page gives to the README is the record's (my finding 9).
- First finding 3 (question 2's facts were settled by cited files,
  and the option would break the launch):
  stands.
  `verify-held-model.ts` line 37,
  `index.ts` lines 195 to 371 and 250,
  `model-pools.ts` lines 118 to 140 all say it;
  the policy question that remains is question 1 (with my finding 5 on its tail).
- First finding 4 (question 3 rested on a live count,
  omitted two decisions,
  named a row that does not exist):
  stands in part.
  The live count,
  the floors,
  Synthetic's missing row,
  the closed row and runs against requests are mended and true.
  The two owner decisions of 2026-11-19 are cited wider than the README makes them,
  the 2026-11-11 reversals and "a 429 is Pi's" are still omitted (my finding 1),
  and `flex_floor` is mischaracterised (my finding 6).
- First finding 5 (the Qwen table has no question and no workable read,
  and the decision that made it is left out):
  does not stand on the last point.
  The question exists,
  the audit measurement and the 2026-11-11 decision are added and true.
  But "drift" is wrong,
  the recommended check cannot see the disagreement and nothing runs it,
  and a workable read is on disk (my findings 2 and 3).
- First finding 6 (no read and no question for the budgets;
  never held to `LQM`):
  stands in part.
  The five are classified,
  put as question 4,
  and the clamped-versus-unclamped advisor budget is stated correctly.
  The records that give each reserve's origin were not looked for,
  the working decision naming reserves is omitted,
  and entries in other sections still have neither a read nor a question (my findings 4 and 8).
- First finding 7 (the list is not whole):
  stands.
  Every entry named exists at the line given
  (`terminal-title/src/constants.ts` line 30,
  `advisor/src/constants.ts` line 46,
  `truncate/src/truncate.ts` lines 25,
  45 and 50,
  `qwen-token-plan-individual/src/projection.ts` lines 56 to 64,
  the two 60,000 waits at `rate-limit-evidence.ts` lines 51 and 607,
  `member-capacity.ts` line 162,
  the Codex lengths at `codex-rate-limit-headers.ts` lines 46 to 71).
  My own search for other owner-published numbers outside the token words found none the page lacks.
- First finding 8 (exclusions that contradict the owner's widening):
  stands on the list;
  the poll interval is then misread against `OLR` (my finding 8).
- First finding 9 (the headline count):
  stands in part.
  The arithmetic of the 108 is right (69,
  26,
  4,
  1,
  2,
  2 and 4) and the sentence says what it holds and leaves out;
  the counting script was deleted and the rule ends "and the like",
  so the counts cannot be re-run (my finding 15).
- First finding 10 (things settled that the owner did not decide):
  stands in part.
  The text is split into the owner's words,
  the session's reading and the page's picks,
  each with its veto,
  and that is a real mend;
  the picks are not asked (my finding 7).
- First finding 11 (factual slips):
  stands.
  The six are corrected;
  the evidence section's dating has a new slip ("four of them again",
  my finding 15).
- First finding 12 (stale citations after `d4d72a0c5a`):
  does not stand as stated.
  The preamble now names the commit and most lines are right,
  but "every citation is refreshed" is false (my finding 9).
- First finding 13 (questions not answerable cold):
  stands in part.
  Every option now has how,
  example,
  stores and gives up,
  and the options are ranked with a reason per pair;
  questions 1 and 5 have no complement problem.
  Remaining:
  question 2's option A and its ranking (my finding 6),
  question 3's inverted heading (finding 2),
  question 1's tail (finding 5),
  and a few cold-reader terms ("head member",
  "pool",
  "admission").
- First finding 14 (questions a measurement could answer):
  stands in part.
  Question 4 is withdrawn with its measurement and question 2's facts are stated from the plugin's text;
  the two authenticated readings are named but not made (my finding 2).
- First finding 15 (the account's configuration holds typed windows):
  stands.
  My counts agree:
  5 lines naming `contextWindow`,
  none naming a writer member.
- First finding 16 (the fixture is the only typed copy of two members' windows):
  stands.
  `member-limits-fixture.ts` lines 31 to 50 are as the page says and the two rows are separated correctly.
- First finding 17 (smaller wording points):
  stands.
  The Neuralwatt drift reproduces exactly (27 recorded,
  24 live;
  gone:
  `deepseek-v4-flash`,
  `deepseek-v4-flash-flex`,
  `deepseek-v4-flash-speed`,
  `kimi-k3`,
  `kimi-k3-fast`,
  `kimi-k3-flex`;
  arrived:
  `kimi-k3.1-pro`,
  `kimi-k3.1-pro-flex`,
  `mammoth-1`),
  Option D is marked unmeasured,
  and the "fewest first" wording is gone.

## The questions as I would put them

These are my wording,
for the page's author to take or leave;
the ranking in each is a reviewer's,
and the owner decides.
Each states the choice in plain words with concrete inputs and puts the best option first.
Two things are work,
not questions:
the advisor's unclamped budget (a defect to fix) and the labels on the pool table
(a documentation change).

### Question 1: how should the five copies of Pi's default window and output cap be kept equal to Pi's?

As put to the owner:
Pi gives a model that declares no window a context window of 128,000 tokens and an output cap of 16,384.
The code writes those two numbers in five places:
the virtual writer's placeholder before any session starts (`package/pi-plugin/rate-limit-fallback/src/model-pools.ts`
line 141),
twice in the Neuralwatt plugin (`src/constants.ts` lines 22 and 28),
and twice in the Qwen listing package (`src/model-facts.ts` lines 126 and 134).
Only the writer's is compared with Pi's own,
by a verification arm
(`verify-provisional-limits.ts`,
run under `verify:extension`,
not by the unit tests).
Your rule says a limit someone else owns is read at build or run time and never typed.
The writer cannot announce no window:
Pi picks `--model=writer` before the session starts,
and an extension has no model registry until the session starts.

Option A,
generate them at build time from the installed Pi (recommended).
- How:
  a build step asks the installed Pi through its public `ModelRuntime` (as `verify-provisional-limits.ts` already does)
  which window it gives a model that declares none,
  and writes a generated file each place imports.
- Example:
  with Pi 1.7.0 the step writes 128000 and 16384;
  with a Pi that gave 200000 the next build writes 200000.
- Stores:
  one generated file per package.
- Gives up:
  each package needs the installed Pi when it builds (the Pi in the workspace,
  which is the `pi` this machine resolves today);
  the Qwen listing package is shared with the DSH plugin and carries no Pi types,
  so it either gains a Pi build dependency or keeps its two numbers typed and checked.

Option B,
keep the typed numbers and add the existing comparison to the four unchecked copies.
- How:
  each package compares a window-less model composed by the installed Pi with its copy.
- Example:
  with a Pi that gave 200000 the check fails and a person edits five places.
- Stores:
  five typed numbers and four comparisons,
  in whichever task runs them.
- Gives up:
  the rule's word "read";
  a copy can be stale between runs of that task.

Ranking:
A > B.
A beats B because it leaves no typed value to go stale and matches your note that build time is fine;
B stays an option because it is one comparison per package and nothing at build.
A mixed answer is reachable (A for the two plugins,
B for the neutral listing package),
but it does not avoid Pi in that package:
B's comparison needs the installed Pi there too (as a dev dependency),
so the neutral package gains a Pi dev dependency either way and only A also needs it at build.
Apart from this question:
the truncate ceilings,
the `opencode-go` row,
Ghostty and Node,
the driver's retry copies,
and the twelve Neuralwatt models that publish no output cap and get Pi's 16,384 although Neuralwatt says `null` means
no separate cap.

### Question 2: may anything lower the driver's run count for a provider because a refusal named a smaller cap?

As put to the owner:
the driver counts Pi runs per provider account from a table:
Qwen plan DeepSeek 5,
Qwen plan `qwen4-max-preview` 5,
Neuralwatt standard 0 (closed),
Neuralwatt flex 20 (your 22 minus 2),
Neuralwatt Kimi flex 20 (closed),
`opencode-go` 20;
Synthetic has no row.
Only Neuralwatt publishes a number about an account:
`GET /v1/rate_limits` returns,
per model,
`floor` ("always yours"),
`flex_floor` ("the concurrency enforced for flex-lane requests"),
`burst_ceiling` ("an upper bound,
not a guarantee") and `effective_concurrency` (which "does not reflect live shedding").
You have said,
on 2026-11-11,
"It's Pi's native retry's responsibility to deal with 429s",
and after a downgrade to 6 and 7,
"Why did you downgrade everything to 6 and 7?"
and "Treat the prev Neuralwatt 429s void".
On 2026-11-19 you decided for the router only:
"If a 429 names that exception [overage with auto-renew off] and reports a lower concurrency,
the cap that refusal reports governs until the period ends or a quota read confirms the exception cleared."
Should the table stay your numbers,
or take something from a refusal or from Neuralwatt?

Option A,
keep your numbers and let the router stay the only reader of a 429 (recommended).
- How:
  the rows stay;
  the table's header names each row's source.
- Example:
  flex stays 20;
  in a writer run a Neuralwatt 429 is handed to the next member by the router and no pool changes.
- Stores:
  the six numbers.
- Gives up:
  the numbers stay typed,
  justified by your words,
  and a run pinned to one provider still ends on a 429.

Option B,
let the router hand a cap it accepted under your 2026-11-19 rule to the driver for one batch.
- How:
  when the router accepts a lower cap from the overage exception,
  the driver's per-command setting
  (`PI_RUNS_POOL_LIMITS`) is set to it for that batch;
  the next batch starts at the table.
- Example:
  a 429 in overage naming 6 makes flex 6 for that batch;
  the next batch starts at 20.
- Stores:
  nothing for good.
- Gives up:
  it reopens your 2026-11-11 words and puts a second consumer of a 429's meaning beside the router;
  it is new work in the router and the driver.
- Proposed,
  not verified:
  no source shows the router able to set the driver's setting (they are different processes),
  and a requests-in-flight cap from a refusal is not a count of runs,
  so a conversion would have to be decided.

Option C,
read what Neuralwatt enforces at each launch.
- How:
  before admitting a run the driver calls `/v1/rate_limits` with the account's key and takes `flex_floor` for the
  flex rows and `floor` for standard.
- Example:
  for a Standard account the guide's sample shows `flex_floor` 7,
  which would cut flex from 20 to 7;
  this account's own values are unknown until one authenticated call is made.
- Stores:
  nothing for good.
- Gives up:
  the account's key in the driver,
  one request per launch,
  an admission-time read (the router's read is at refusal,
  not admission),
  and your 22 minus 2.

Ranking:
A > B > C.
A beats B because B reverses two statements of yours and adds a second reader of 429s,
while A leaves the cost on runs pinned to a single provider,
since the router already hands a 429 on in writer runs.
B beats C because B uses your own refusal rule in the one state you have addressed and needs no credential in the
driver,
while C delivers a number whose value for this account has not been read and reads it at admission.
Make the one authenticated call and state its result before putting this question.

### Question 3: how should the Qwen Token Plan facts table be kept?

As put to the owner:
the window and output cap of the first member of the virtual writer come from a table of thirteen chat rows
(`package/agent-harness-shared/qwen-token-plan-individual-listing/src/model-facts.data.ts`),
each at 1,000,000 tokens,
with output caps of 131,072,
65,536,
384,000 or 393,216.
The Qwen plan's settled decisions (`doc/planning/qwen-token-plan-individual-provider.md`,
2026-11-11) record that a Pi catalog row wins and keeps Pi's numbers byte for byte,
and name one discrepancy that was decided:
Alibaba documents 393,216 maximum output for the DeepSeek V4.1 Flash family while Pi's catalog
holds 384,000 (Alibaba's page also says "384K" in prose,
and 384 times 1024 is 393,216).
Your rule of 2026-11-29 says such a number is read from its owner at build or run time.
Twelve of the thirteen rows equal the rows in the installed Pi 1.7.0 catalog today;
the thirteenth,
`qwen4-max-preview`,
has no Pi row.
Which governs,
or can both?

Option A,
generate the twelve rows at build time from the installed Pi catalog and keep the documented row typed
(recommended).
- How:
  a build step reads `dist/providers/data/qwen-token-plan-individual.json` of the installed `@earendil-works/pi-ai`
  and writes those rows;
  `qwen4-max-preview` stays as a recorded row citing the audit.
- Example:
  today it writes the same numbers (384,000 for `deepseek-v4.1-flash`);
  a later pi-ai carrying 393,216 would write that with no edit.
- Stores:
  one generated data file and one typed row.
- Gives up:
  the table follows Pi's catalog and not Alibaba's page (the 2026-11-11 choice,
  kept);
  the neutral listing package (shared with DSH) needs Pi at build or a person-run step;
  one row stays typed.

Option B,
keep the table typed and compare it with the installed Pi catalog in the unit tests.
- How:
  a test asserts each of the twelve rows equals its row in the installed catalog;
  no key,
  no network.
- Example:
  a pi-ai release that changed a row fails the test and a person edits the table.
- Stores:
  the table and one test.
- Gives up:
  thirteen typed rows;
  a test compares and does not read.

Ranking:
A > B.
A beats B because it leaves twelve rows with no typed number and keeps your 2026-11-11 decision intact,
while B keeps all thirteen typed.
Not offered yet:
generating from Model Studio's model list,
because that needs a workspace id,
a region host and a Model Studio console key,
and nobody has made the call that shows whether it returns these ids;
if that call succeeds it can be put as a third option.

### Question 4: do the goal reviewer's and the advisor's own reserves count under "no fix types a reserve"?

As put to the owner:
the goal reviewer subtracts 16,384 tokens of output room and 256 of framing from a model's window and turns tokens into
characters at four per token;
the advisor subtracts 32,000 and 256 the same way
(`package/pi-plugin/goal/src/constants.ts` lines 55,
60 and 65;
`package/agent-harness-shared/advisor/src/constants.ts` lines 51 and 56).
Their owner is us.
The goal's three come from `doc/planning/pi-goal-stop-hook.md` lines 640 to 655,
which copied the advisor's earlier default (16,384) as "fixed review constants";
the advisor's 32,000 replaced 16,384 after a Kimi K3 call ended on `stopReason: "length"` because reasoning used the
budget (`doc/troubleshooting/pi-advisor-reasoning-output-exhaustion.md`).
The project's working reading of your sentence is "no fix types a window,
a margin or a reserve".
Do these count?

Option A,
no:
keep the values and cite those records beside each (recommended).
- How:
  a comment beside each value cites its record.
- Example:
  beside 32,000,
  the exhaustion record;
  beside 16,384,
  the planning record and the advisor value it copies.
- Stores:
  one citation per value.
- Gives up:
  the values stay typed,
  and the goal's 16,384 keeps copying a value the advisor has since raised.

Option B,
yes:
derive them from the model.
- How:
  the output reserve is the candidate's published output cap,
  and tokens-to-characters uses Pi's estimator (3.5).
- Example:
  a candidate with a 65,536 cap reserves 65,536 of its window for a verdict whose length nobody has measured.
- Stores:
  nothing.
- Gives up:
  evidence room by an unmeasured amount,
  and the framing allowance still has no owner.

Ranking:
A > B.
A beats B because the advisor's reserve has a recorded failure behind it that a model's published cap would not have
prevented (the model's cap was 16K and reasoning still used it),
while B changes evidence room with no measurement of verdict lengths;
measure those first if B is to be put again.
The ratio can be answered apart from the reserves.

### Question 5: does the rule reach this account's own Pi configuration?

As put to the owner:
`~/.pi/agent/models.json` has five lines naming `contextWindow`,
which look like model overrides
(counted by matching lines,
no value read),
and none names one of the writer's four members.
Pi applies overrides last,
after the bundled catalog and any extension's own list
(`provider-composer.js` lines 355 to 370).
The decision record of 2026-11-29 says the account's configuration "holds no model with a typed window";
those five lines are the difference.
Your sentence was about code setting limits by hand;
the overrides are a person's correction applied on purpose.
Is the rule meant to reach them?

Option A,
no:
the rule covers the repository and the overrides stay (recommended).
- How:
  the page records them as outside its scope.
- Example:
  an override that raises a model's window stays,
  and every Pi session on this machine uses it.
- Stores:
  nothing.
- Gives up:
  typed windows keep serving every session and nothing compares them with a provider's number.

Option B,
yes:
each override goes or is replaced by a value a start reads from the provider.
- How:
  an override naming a window is dropped and the provider's listing supplies it.
- Example:
  an override naming 200,000 is removed.
- Stores:
  nothing.
- Gives up:
  a start needs a provider read per overridden model,
  and an override is sometimes the only way to correct a catalog Pi ships wrong,
  short of a Pi release.

Ranking:
A > B.
A beats B because B removes the only way to correct a wrong catalog without a Pi release,
which is what an override is for;
B is the stricter reading of your sentence.

### Question 6 (new): does a checked-in recording of a provider's listing count as read from the owner?

As put to the owner:
two recordings are served before any live read:
the Neuralwatt snapshot (27 entries,
69 window and cap values,
fetched 2026-10-22 by the `refresh-snapshot` task,
which a person runs) and the Qwen facts table (extracted by a person from Pi's catalog on 2026-11-11,
see question 3).
The Qwen plan's settled decisions (`doc/planning/qwen-token-plan-individual-provider.md`,
2026-11-11) adopted the Neuralwatt plan's shape unasked:
"Snapshot first,
bounded live fetch,
zero serviceable models keeps the snapshot."
The live Neuralwatt list today holds 24 ids against the snapshot's 27.
Your note was "build time is fine too.
Example:
Rust macros."

Option A,
yes when a task produced it,
the file names the task and date,
and a live read replaces it (recommended).
- How:
  the Neuralwatt snapshot stays as a cached copy;
  a person-run task regenerates it.
- Example:
  the next `refresh-snapshot` drops the six gone ids and adds the three arrived.
- Stores:
  the snapshot.
- Gives up:
  69 values stay typed between refreshes and the date is kept by hand.

Option B,
no:
a recording served before a live read is a typed number.
- How:
  the Neuralwatt snapshot is generated by the build itself or served only when the live read fails.
- Example:
  the build fetches the list and writes the chunks,
  and fails offline.
- Stores:
  a generated file,
  or nothing.
- Gives up:
  offline builds (or a start that waits up to the listing's timeout for the endpoint),
  and the snapshot-first settled snapshot-first shape.

Ranking:
A > B.
A beats B because it keeps the adopted snapshot-first start and offline builds,
while B delivers the strictest reading of "Rust macros" at the cost of both;
B is the answer if you meant a build that produces the number itself.

## What is sound

- The owner's words are quoted in their places and the rule text is exact:
  the decision record's lines 1722,
  1725,
  1747,
  1767,
  1779 to 1781 and 1803 to 1810 say what the page says they say.
- The page's own account of the plugin's size handoff,
  learned bound and `RequestTooLargeError` is true to the source,
  and its decision to withdraw the first,
  second and fourth first-round questions is right.
- The measurement under question 4's withdrawal reproduces from the installed Pi,
  and the page keeps the margin correct (4,096 fixed,
  not 15% of the input,
  at these sizes).
- The distinctions the page added are right and useful:
  runs against requests in flight,
  the 0 as a closure,
  Synthetic having no row,
  Neuralwatt guaranteeing a floor and not a ceiling,
  the Qwen plan's 5 sitting between tiers.
- Every provider field and sentence the page quotes that I could fetch exists as quoted
  (see "Check 2:
  the reads the page proposes"),
  including the poll-rate sentence,
  which is on line 100 of the guide.
- The Neuralwatt drift,
  the 586 and 103 broad-pass counts,
  the two `.toml` lines,
  the Qwen row and cap counts and the Neuralwatt field counts (27,
  27, 15) all reproduce.
- The page marks itself unapproved and not final,
  says what it did not read,
  and keeps the first gate read whole beside it.
- The question set puts each question's context in plain words,
  gives how,
  example,
  stores and gives up,
  and ranks every adjacent pair;
  the faults are in particular questions,
  not in the form.
- Sources I opened late and found as the page says:
  the Neuralwatt snapshot's fetch date (2026-10-22) and pricing date in `snapshot.ts` lines 18 to 23,
  the flex row at `snapshot-chunk-5.ts` lines 114 to 148,
  both listing timeouts at 10,000 milliseconds,
  `quota-endpoints.ts` line 61 ("not free slots"),
  `QUOTA_READ_TIMEOUT_MS` at 2,000,
  the `model-selection` fixture's use of named constants,
  `priority-stream-simple.unit.test.ts` line 89,
  and the capture heading in the plugin's `doc/captures.md`.

## What I did not check, and why

- No authenticated call:
  no Neuralwatt `/v1/rate_limits`,
  no Model Studio call,
  no credential used or read.
  I was told to spend no quota and not to print the account's configuration.
  What a read would return for this account is unknown here (findings 1,
  2,
  10).
- No Pi run,
  test,
  build or `mise` task,
  by the limits set.
  Statements about what Pi does rest on the installed `dist` sources and the repository's own controls.
- I did not re-run the page's inventory (108,
  311,
  300):
  its script was deleted and its rule is open-ended (finding 15).
  I summed the 108 from the page's parts and checked the broad pass.
- I did not read the 128 test and 63 fixture literals one by one;
  I spot-checked `member-limits-fixture.ts`,
  the stand-in lines and the model-retirement lines.
- I did not establish whether `verify:extension` runs in any gate or CI (finding 5).
- I did not check my K reading of "384K" against Pi's source:
  the 1.5.2 and 1.7.0 catalogs hold 384000,
  and I did not open the repository that generates them.
- I did not read the Synthetic models documentation page (the cited host does not resolve and the other host is
  client-rendered),
  so the page's "documentation shows the same two field names" is unchecked.
- I read the decision record only in the section the task named;
  other owner-answer records,
  the driver README and the pool table's comments were read where a finding needed them,
  not whole.
- No rendered check of this Markdown and no linter run;
  the review is unrendered text.
- I did not check whether the router's `member-capacity.ts` reads a cap from every Neuralwatt 429 text or only the
  overage exception,
  beyond the README's statement of it.
- I read the removed lines of the revision diff in three passes;
  the third left out blank lines and stopped at a cap of 150 printed lines,
  so the final removed lines may be unread.
  The added lines are the page I read whole.

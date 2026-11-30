# Every typed limit the Pi packages stand on, who owns each, and how a read would arrive

Unapproved and not final.
Written 2026-11-29T23:36:05-05:00,
revised 2026-11-30T03:11:36-05:00 against the first gate read of 2026-11-30,
and revised again 2026-11-30T04:59:26-05:00 against the second gate read of 2026-11-30,
each time by a Pi run reading the branch's own worktree.
The gate read is kept whole beside this page,
as `every-typed-limit-someone-else-owns-in-the-pi-packages-and-how-each-would-be-read-from-its-owner-evidence/gate-read-of-2026-11-30-a-second-pass-read.md`,
and the second gate read as
`every-typed-limit-someone-else-owns-in-the-pi-packages-and-how-each-would-be-read-from-its-owner-evidence/second-gate-read-of-2026-11-30-a-second-pass-read.md`.
Their findings are answered one by one,
the first read's seventeen in "The gate read of 2026-11-30,
finding by finding" and the second read's seventeen in "The second gate read of 2026-11-30,
finding by finding".
The second read is a second pass by the same model vendor as the first and not an
independent review in the project's sense (rule `IRW`),
so each of its findings was weighed against the lines it rests on,
and the section says which did not hold.
The owner has not declared this page complete,
and nothing in it is a decision:
no code and no configuration is changed by it.
Open:
the owner's answers to the questions at the end,
two readings named under "Waits on a reading" that no task here can make,
and what this page did not determine.

Every statement here about a package is about the commit named beside it.
The fallback plugin is described as it stands at merge `d4d72a0c5a`
(2026-11-30T02:10:41-05:00),
an ancestor of `main` at `b0dcc80a57`,
because that merge is what shipped the handoff of a size refusal and the size it teaches.
The driver is described as it stands at `c3bab4715d`,
`main` at 2026-11-30T04:59:26-05:00,
merged into this branch,
whose driver changes since `059db1f982`,
the commit the second read read,
touch the plugin refresh and the system-manager guard and neither `pool-limits.ts`,
`driver-constants.ts` nor `retries-of-a-model-error.ts`;
its README's retry section moved to lines 2795 to 2804,
which is the citation here.
Of the other source packages this page cites,
none changed after this page was written:
`git log --since='2026-11-30 03:42' --format='%h %cI %s' origin/main -- <each cited package path>`
printed nothing for the Qwen listing package,
the Qwen plugin,
the Neuralwatt listing package,
the Neuralwatt plugin,
the goal plugin,
the advisor package,
the terminal-title package,
the truncate package or the statusline plugin,
and for the driver it printed the guard's and the plugin-refresh files alone.

What it holds,
in the order a reader needs it:

- what the owner decided,
  what the session read into it,
  and what this page picked for itself with the veto open;
- how the list was searched,
  and what the search cannot see;
- the list itself:
  limits in shipping code,
  in recorded copies of a provider's listing,
  and separately in tests,
  fixtures and stand-ins;
- where each of the virtual writer's four members gets its window today,
  traced to the line that types it,
  and what the pool does with a member's refusal since `d4d72a0c5a`;
- for each number,
  its owner,
  whether that owner publishes it,
  and what the published number counts where the owner says;
- what a number that is read and never checked cannot tell you,
  with the caps Pi measured at the sizes that ended four runs;
- what would replace each literal,
  each design followed until its disqualifying problem shows,
  and which of them shipped;
- what each of those costs a run;
- the first gate read's seventeen findings,
  each with the lines that decided it;
- the second gate read's seventeen findings,
  each with the lines that decided it and what changed;
- the questions for the owner,
  ranked,
  the questions withdrawn because a record or a measurement answers them,
  and the readings that wait;
- what this page did not determine.

The record under all of this is
`doc/troubleshooting/pi-virtual-writer-run-ends-on-a-members-context-limit-exceeded-refusal-that-is-neither-handed-on-nor-retried.md`
(read whole at the start of this round),
and the owner's words of 2026-11-29 at about 22:12 and 22:17 in
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "Context limits are never typed as a number",
which became rule `OLR` in `AGENTS.md`.

## What the owner decided, what the session read into it, and what this page picked

The three are kept apart here,
because the gate read found them mixed:
the owner's words,
the session's reading of them in a record marked unapproved and not final,
and this page's own picks,
which the owner can veto.
None of them is a decision of the owner's except the first.

### The owner's own words

- 2026-11-29 at about 22:12:
  "Nothing should manually set context limits to a number.
  I consider that a code smell."
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  line 1722.)
- 2026-11-29T22:30:56-05:00,
  asked whether the sentence becomes rule text and choosing from three widths:
  "Any limit someone else owns",
  with the note "build time is fine too.
  Example:
  Rust macros."
  (the same record,
  section "The rule text:
  `OLR`,
  for any limit someone else owns",
  line 1756 onward).
- The rule that answer produced,
  `AGENTS.md` rule `OLR`:
  "A limit someone else owns (a model's context window,
  a provider's quota,
  a tool's maximum) is read from its owner at build or run time
  or learned from its refusal;
  never typed as a number."
- The record's own account of what that width brings in:
  "What follows from the wider words,
  as the question said it would:
  the driver's table of how many runs each provider takes at once ... is in the rule's reach,
  and so is every typed quota,
  rate and output cap.
  The planning round's list is widened to all of them."
  (lines 1803 to 1810).
  The option the owner chose had said what that would cover:
  "the driver's pool table of how many runs each provider takes at once becomes a finding too,
  and that table holds numbers you gave or that a refusal measured" (lines 1778 to 1781).
  So the driver's run counts are inside this page's subject,
  and so are every typed quota,
  rate and output cap.
- Two rules of the repository bear on how a limit is written.
  `LQM` asks that a shipped resource limit cite a workload measurement or an owner decision beside the value.
  `MGN` asks that tests,
  code and docs never use magic numbers,
  and that they derive values from the named constant,
  the input,
  or the relation under test.

### What the session read into those words, and what has since shipped

The record continues,
under "What the session takes from that,
as the project's decision" (line 1725):

- "no fix types a window,
  a margin or a reserve;
  a member's bound is what its owner publishes at run time,
  or what its own refusal shows;"
- "a refusal for size is handed to the next member,
  so the run never sees it while any member can hold the request."

Those two are the session's reading,
not the owner's sentence:
the owner said "context limits",
and then "any limit someone else owns";
neither says "a margin",
"a reserve" or "handed to the next member".
The record holding them is marked unapproved and not final.
They stand here as the project's working decision,
which the owner can overturn as easily as confirm.

The second one is no longer only a reading:
it is what the code does.
Merge `d4d72a0c5a` (2026-11-30T02:10:41-05:00) is what landed it:
it handed a size refusal to the next member that can hold the request
and made the member remember the size it refused,
so that size and larger are not asked of it again in the session
(`package/pi-plugin/rate-limit-fallback/README.md`,
"A refusal for the size of the request" and the paragraph at line 507 onward;
the troubleshooting record's section "The plugin hands the refusal on and remembers the size (landed)").
When no member can hold the request the pool raises a failure Pi reads as a context overflow,
so Pi compacts and asks the turn again.
The driver's own half is the earlier commit,
`41e87033c7` (2026-11-29T23:42:30-05:00),
which reached `main` later than the plugin's merge,
with merge `e0dbf4d325` (2026-11-30T02:43:19-05:00):
a run whose turn ended on a refusal for size that Pi compacted after is asked to go on once.
So the commit is earlier and the landing is later,
and the page first had it the other way round.

The one tradeoff that shipped without the owner's word on it,
reported here rather than asked,
because the record states it as a limit and not as a choice:
the learned size is per session and never widens while the session lives,
so a provider that raises its window costs that member every request at or above the old bound
until a new session reads its window again.
The record's words:
"A provider that raises its limit costs that member the requests at or above the old bound until a
new session reads its window again,
and nothing demotes it."
Say if a learned size should ever lapse inside a session.

### What this page picked for itself, with the veto open

Each of these decides something no record decides.
Each is offered with its reason,
and each is the owner's to overturn.
Two things that were picks in the first revision are questions now,
because the second read is right that the owner meets a veto only by reading the page
and that the two class the largest blocks on the list:
the status of a recording of a provider's listing is Question 6,
and the status of the Qwen facts table is Question 3.

- A stand-in's limit is the test's own input only where the number is the test's,
  which `MGN`'s words allow:
  derived from the relation under test (`100_000` in `verify-stand-in-members.ts`
  is "small enough to sit under Pi's built-in members of the same pool")
  or a boundary value that cannot be confused with a real one (`654_321`).
  A stand-in that repeats a provider's real number is a typed copy and belongs on the list,
  which is why `member-limits-fixture.ts` and the `model-retirement` verification files are there.
  The page earlier stated a rule that a stand-in's numbers "are allowed to be anything";
  no rule of this repository says that,
  and the phrase occurred nowhere outside this page.
  Veto open.
- `opencode-go`'s row keeps Pi's bundled number and gets a check against OpenCode's own list,
  which needs no key and states `limit.context` and `limit.output`
  (read 2026-11-30T03:08:41-05:00:
  `limit.context` 1000000 and `limit.output` 384000 for `deepseek-v4.1-flash`).
  The reason is that Pi's row is a deferred read of the same number,
  so a check turns a silent mismatch into a failing test for one network test.
  The second read is right that reading Pi's copy is deferring and not reading from the owner,
  which is why the check holds Pi's row to OpenCode's own list rather than to itself.
  Veto open:
  the alternative is to declare the provider's models from OpenCode's own list at each start,
  which takes a provider Pi ships into our hands.
- Pi's two tool-output ceilings and the driver's three retry defaults are checked against Pi's
  own exports rather than retyped by hand.
  Pi exports `DEFAULT_MAX_BYTES` and `DEFAULT_MAX_LINES` from `@earendil-works/pi-coding-agent`
  (`dist/index.d.ts` line 26),
  so the truncate package's check is one import,
  and `@earendil-works/pi-ai/utils/retry` exports `DEFAULT_MAX_AGENT_RETRY_DELAY_MS`,
  which is the number `MODEL_ERROR_RETRY_MAX_DELAY_MILLISECONDS` copies
  (`dist/utils/retry.js` line 155).
  The driver's other two retry constants copy `retry.maxRetries` and `retry.baseDelayMs`,
  whose defaults sit in `@earendil-works/pi-coding-agent`'s `dist/core/settings-defaults.js`,
  a path that package does not export,
  so their check reads the installed settings defaults rather than importing them.
  A check compares and does not read,
  which is the cost this pick states.
  Veto open.
- Where a provider publishes no output cap,
  the listing leaves `maxTokens` unset
  and the Neuralwatt plugin serves Pi's 16,384 for that row.
  Neuralwatt's field table says `null` "means no separate output cap:
  prompt and output together must fit within `max_context_length`" (`https://docs.neuralwatt.com/api/models.md`,
  read by the second read on 2026-11-30),
  `listing.ts` lines 476 to 483 leave `maxTokens` undefined for such a row,
  and `projection.ts` lines 155 and 156 serve `PI_SCHEMA_DEFAULT_MAX_TOKENS`.
  So for those rows the typed number stands in for an absence the owner defines,
  which is a different thing from keeping a copy equal to Pi:
  it asks whether "no separate cap" should mean the window alone rather than Pi's default.
  The pick is to keep the present behaviour and state it here,
  because what Pi composes for an extension model that declares no `maxTokens` was not measured this round,
  and a change would rest on that guess.
  Veto open.
- The goal reviewer's and the advisor's own reserves stay typed until the owner answers Question 4,
  and each gets the record that gives its origin cited beside it:
  the goal's three are copies of the advisor's defaults by decision
  (`doc/planning/pi-goal-stop-hook.md` lines 643 to 656),
  and the advisor's 32,000 replaced 16,384 after a Kimi K3 call ended on `stopReason: "length"`
  (`doc/troubleshooting/pi-advisor-reasoning-output-exhaustion.md`,
  "Resolution and remaining work").
  That is a citation to write,
  not a number to change.
  The advisor's context budget subtracting its configured 32,000 while its request is clamped to a
  route's smaller cap is a defect in code we own (rule `WDQ`),
  so it is work for a later round and not a question here.

What is open is how each of the rest is done,
what each way costs,
and the six questions at the end.

## How the list was searched, and what the search cannot see

Six passes over the three package trees this round names
(`package/pi-plugin`,
`package/pi-shared`,
`package/agent-harness-shared`):

1. A broad `rg` for every identifier that carries a token limit
   (`contextWindow`,
   `maxTokens`,
   `max_context_length`,
   `max_output_tokens`,
   `max_model_len`,
   `context_length`,
   `max_output_length`),
   over `.ts`,
   `.tsx` and `.json`,
   skipping `node_modules` and `dist`:
   586 matching lines in 103 files,
   measured 2026-11-30T03:14 with the command named in "The counts,
   measured".
   The 626 lines in 104 files this page first printed were the tree before the fallback plugin's merge;
   the difference is the plugin's own edits,
   not a change of the pass.
2. A counted inventory whose rule is:
   a field or constant named for a token limit,
   assigned a numeric literal.
   The names are the seven identifiers this pass searches plus the constants this tree spells for them
   (`PI_SCHEMA_DEFAULT_CONTEXT_WINDOW`,
   `QWEN_TOKEN_PLAN_DEFAULT_MAX_TOKENS`,
   `OVERRIDDEN_CONTEXT_WINDOW`,
   and the like),
   and the files are `.ts`,
   `.tsx` and `.json`,
   with `node_modules` and `dist` skipped.
   It sorts each file into shipping code,
   test,
   fixture,
   stand-in,
   or verification driver by its path and name.
   The totals are in "The counts,
   measured" and this rule is the whole of the inventory,
   so a reader who wants a later count re-runs this rule rather than hunting for a deleted file.
3. A reading of each algorithm that makes a decision from a window or an output cap,
   so the list holds the arithmetic and not only the declarations:
   the router's admission and head-member window,
   the goal reviewer's prompt budget,
   the advisor's context budget,
   and the verification models.
4. A separate reading of the two places outside the repository that type a window for these packages:
   Pi's own `~/.pi/agent/models.json`,
   read by a script that printed only provider names,
   how many model rows each holds,
   and which fields its model overrides name;
   and the installed Pi packages under `~/.pi/agent/npm/node_modules`.
5. A pass for the limits a token word cannot see:
   a byte ceiling,
   a line ceiling,
   a timer maximum,
   a window length in minutes.
   Two shapes were searched over shipping `.ts`,
   skipping tests,
   verification drivers,
   fixtures and the snapshot chunks:
   a top-level constant whose name carries `BYTES`,
   `LINES`,
   `GRAPHEMES`,
   `CHARS`,
   `MILLISECONDS`,
   `MINUTES`,
   `SECONDS`,
   `CAP`,
   `CEILING`,
   `FLOOR`,
   `LIMIT`,
   `MAX` or `MIN` and is assigned a literal (`153` lines),
   and a field named `maxWidth`,
   `maxHeight`,
   `maxBytes`,
   `maxLines`,
   `maxRetries`,
   `maxDelay`,
   `reserveTokens` or `keepRecentTokens` inside an object literal (`11` lines).
   The control was the gate read's own claim that four such limits exist and were missed:
   Ghostty's `256` bytes,
   Node's `2_147_483_647` millisecond timer,
   the truncate package's two ceilings,
   and the Qwen image block.
   All four appeared in the pass's output,
   which is how a reader knows the pass could have found them.
6. `.toml` was searched with the seven token identifiers too,
   because a `mise.toml` holds task code.
   Two lines matched,
   both field names inside the Qwen drift check and neither a literal
   (`mise.toml` lines 107 and 108).

What the search cannot see,
and what a reader should therefore not read as an absence:

- Numbers computed from another number rather than written:
  a window halved,
  an output cap taken as a fraction of a window,
  a bound built by arithmetic inside a function.
  The two budget builders in this list were found by reading those functions,
  not by the pattern,
  and the truncate package's byte ceiling is a product rather than a literal.
- A limit carried in a `.js` file,
  a compiled artifact,
  or a JSON file whose key is none of these names.
  `dist/` was skipped on purpose:
  it is built from the sources counted here.
- A number passed as an argument inline rather than bound to a name,
  which neither pass reads.
  None is known to this page,
  and that is a limit of the search rather than a finding.
- Numbers in prose.
  The planning and decision records quote the owner's own numbers,
  and this page quotes them too;
  a quotation is not a typed limit.
- Two `@example` blocks that the fifth pass matched and that set nothing:
  `truncate.ts` line 212 and `terminal-title/src/boundary.ts` line 70.
- Anything inside a provider.
  The numbers a provider serves today are read at the endpoint and cited with a date,
  and each can change the hour after it was read.
- The account's Pi configuration was read for a count and for field names,
  not for values:
  five lines of `~/.pi/agent/models.json` name `contextWindow`,
  and none names one of the writer's four members.
  A reader who wants the numbers there reads them where they live.
  What that means for the rule's reach is Question 5.
- The verification drivers under `package/pi-plugin/*/src/verify-*` are counted apart,
  because most of their numbers are the test's own input.
  They are listed,
  and the ones that repeat a provider's real number are on the list with the rest.
  That split is this page's pick and not a rule:
  see "What this page picked for itself,
  with the veto open".

## The list: shipping code that carries a limit someone else owns

108 token-limit literals in 14 shipping files,
the inventory's second pass in "How the list was searched,
and what the search cannot see",
of which 106 are nonzero
(the two zeros are the router's "no limits" sentinel and are a shape,
not a bound).
What that 108 holds:
69 recorded Neuralwatt values,
26 Qwen facts values,
four from two scripted verification providers whose file names carry no `verify-` prefix,
one documentation example (`review-contract.ts` line 439),
two Qwen schema defaults and two Neuralwatt ones,
and four in `model-pools.ts`.
What it leaves out,
and the rest of this section lists them separately:
the six pool counts,
the goal reviewer's and the advisor's own reserves,
the truncation ceilings,
the Qwen image block,
the provider-published waits and holds,
the retry counts copied from Pi,
the Codex and Anthropic window lengths,
and the usage percentages.
The page first printed that 108 without saying what it counted,
and said "the file's fourteenth literal" where it meant the count's fourteenth file's example.

### The Qwen Token Plan facts table

This is the largest typed block on the list and the first window the decision record names:
thirteen chat rows,
each at the same million-token window.
`package/agent-harness-shared/qwen-token-plan-individual-listing/src/model-facts.data.ts`:
thirteen chat rows,
each with `contextWindow: 1_000_000`
(lines 49,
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
252),
and thirteen `maxTokens` values beside them:
`131_072` on five rows,
`65_536` on two,
`384_000` on five,
`393_216` on `qwen4-max-preview` (line 253).

The file's own header says where each group came from (lines 23 to 34):
the builtin rows from pi-ai 1.5.2's bundled `dist/providers/data/qwen-token-plan-individual.json`,
extracted 2026-11-11 and pinned in `src/test-fixtures/fixture.pi-ai-qwen-token-plan-individual-catalog.ts`;
the sibling catalog rows from pi-ai 1.5.2's `qwen-token-plan.json`,
whose 384,000 max output wins over the research report's 393,216;
and the one documented row (`qwen4-max-preview`) from `doc/audit/qwen-token-plan-individual-model-facts-2026-11-11.md`,
question 2,
"with no catalog row anywhere".

#### A disagreement the 2026-11-11 decision recorded and settled, not drift

The table is not an accident of copying,
and the 384,000 against 393,216 pair is not news.
A settled decision of 2026-11-11 says a Pi catalog row wins over the provider's documentation:
"Facts priority" reads "a pi-ai catalog row (builtin or the sibling `qwen-token-plan` catalog) wins,
then documented facts,
then sibling inheritance,
then pi's schema defaults (128000 context,
16384 max output)",
and "Known rows keep the builtin's numbers byte for byte so the override changes membership,
not facts."
It names this very pair:
"The one recorded discrepancy:
the research report documents 393,216 max output for the `deepseek-v4.1-flash` family while pi-ai's
sibling catalog records 384,000;
the catalog row wins" (`doc/planning/qwen-token-plan-individual-provider.md` lines 251 to 267).
The table's own header says the same at lines 28 to 30,
and the audit recorded Alibaba's 393216 for the model and its `-1017` snapshot on 2026-11-11
(`doc/audit/qwen-token-plan-individual-model-facts-2026-11-11.md` lines 324 to 332 and 369 to 375).
The page's first revision called this "the clearest evidence on the whole list that a typed copy drifts",
and the second read is right that it is not:
the pair was known when the row was chosen,
and nothing has moved since.

What the two figures are is worth saying,
because it is why a check against the owner's page would fail on a rounding.
Alibaba's page for the model,
read 2026-11-30T03:08:36-05:00,
states Max Output Length 393216 in its limits table,
and its own prose beside it says "With a 1M-token context window and up to 384K-token maximum output"
(the audit quotes the same sentence with its text fragment,
`doc/audit/qwen-token-plan-individual-model-facts-2026-11-11.md` line 324).
384 times 1024 is 393,216,
so "384K" is 393,216 tokens and 384,000 is the same 384K read as a decimal thousand.
That 384,000 is a decimal rounding of the provider's own "384K" is an inference,
not something checked against the source that writes Pi's catalogs,
and this page keeps it one.

#### The read on disk: the installed Pi catalog reproduces twelve of the rows

The decision of 2026-11-11 names Pi's catalog row as the authority,
and the installed `@earendil-works/pi-ai` 1.7.0 still carries such a row for twelve of the thirteen:
its `dist/providers/data/qwen-token-plan-individual.json` holds thirteen models,
and each of the table's twelve builtin and sibling rows equals its row there in both numbers.
That measurement needs no key and no provider call:
it reads two files.
Run from the worktree at 2026-11-30T04:42:53-05:00 against
`package/pi-plugin/neuralwatt/node_modules/@earendil-works/pi-ai`,
it gave thirteen catalog models,
thirteen table chat rows,
twelve equal in both numbers,
and one row that differs:

- `qwen4-max-preview` is absent from the installed catalog.
  It is the table's one documented row,
  whose header says it has no catalog row anywhere,
  and the installed catalog carries a different id instead,
  `qwen4-max`,
  at a window of 1,000,000 and a cap of 262,144.
  So the row that differs is the row the decision never covered,
  and the reason is that it has no Pi row to keep byte for byte.

The same measurement shows the table's other twelve rows have needed no edit since 2026-11-11,
which is what "byte for byte" was for.
What it does not show is whether a later Pi release would keep them,
and that is what a read at build or test time would catch.

#### The comparison the table has today, and what it cannot see

The table has a build-time comparison,
against a third source rather than against the owner or Pi:
the package's `refresh-snapshot` task fetches models.dev's `alibaba-token-plan` slice and prints a
`drift: changed facts` line wherever `contextWindow`,
`maxTokens`,
name,
image input or efforts differ
(`mise.toml` lines 37 to 175,
the comparisons at 105 to 116).
Three things about it matter to this page,
and the first revision said none of them:

- It throws unless `QWEN_TOKEN_PLAN_INDIVIDUAL_API_KEY` is set in the environment
  (`mise.toml` lines 57 to 60),
  and it rewrites `src/snapshot.ts` as it runs (line 172).
  It is a task a person runs with the account's key,
  not a gate.
- Nothing runs it:
  the package's `buildAndTest` is `build` then `test:unit` (`mise.toml` lines 34 and 35),
  `test:unit` extends the shared task,
  and no other task calls it.
- It compares with an aggregator,
  which today holds `384000` for both DeepSeek V4.1 Flash rows and `393216` for `qwen4-max-preview`
  (read 2026-11-30T03:08:41-05:00),
  so on the one disagreement that exists it agrees with the table and cannot see the owner's page at all.
  A check shown unable to see the single known disagreement has not been shown able to see any
  (rule `QPC`).

So the honest sentence is:
the table has a hand-run comparison with an aggregator that today prints nothing for these rows,
and it has no comparison with the authority its own decision names.

#### What a read from the provider would need, and what is known about it

The provider's own listing is read by this package,
but for membership only:
`src/snapshot.ts` says "Facts come from `qwenTokenPlanIndividualFacts`,
so this snapshot pins membership only",
and `src/listing.ts` types a listing entry as `{ readonly id: string; readonly created?: number }`.
The run-time refresh in `package/pi-plugin/qwen-token-plan-individual/src/provider.ts`
(`refreshModels`,
around line 334) calls the same fetch,
so a window cannot arrive from that read as the code stands.

The only shape proposed for reading the facts from Alibaba is `model_info` from Model Studio's `ListModels`,
and the audit this page cites for that shape had already measured the answer on 2026-11-11,
with the account's own key:
"`GET /models` on both Token Plan `/compatible-mode/v1` endpoints returned the same 21 bare model ids with only `id`,
`created`,
`owned_by`,
`object`",
and "no Token Plan document describes a per-model metadata endpoint on `token-plan.maas.qwencloudapi.com`"
(`doc/audit/qwen-token-plan-individual-model-facts-2026-11-11.md`,
"What the OpenAI-compatible surface returns").
Model Studio's list is another host and another credential:
the audit records that its request URL is per region and carries a workspace id
(`https://{WorkspaceId}.ap-southeast-1.maas.aliyuncs.com/api/v1/models` and its siblings,
lines 61 to 67),
that it authenticates with a key from the Model Studio console,
and that Token Plan and pay-as-you-go keys "are separate and cannot be used interchangeably" (lines 186 to 191),
with whether a Token Plan `sk-sp-` key may call it recorded as unknown.
No task in this repository makes that call,
so the reading waits,
and what it would settle is named under "Waits on a reading".

### The Neuralwatt recording

`package/agent-harness-shared/neuralwatt-listing/src/snapshot-chunk-1.ts` to `snapshot-chunk-7.ts`:
27 entries,
each carrying `max_model_len` (27 literals) and `metadata.limits.max_context_length` (27 literals),
15 of them also carrying `max_output_tokens`,
and the other 12 carrying no output cap at all.
69 literals in all,
and each entry carries the same window twice,
once as `max_model_len` and once as `max_context_length`,
which the provider's documentation says matches.

`src/snapshot.ts` names the source and the date:
"fetched from GET `https://api.neuralwatt.com/v1/models` on 2026-10-22",
with pricing merged on 2026-11-07T22:41:21-05:00.
A `refresh-snapshot` task regenerates it (`mise.toml`,
line 37) and its last line asks a person to update the fetch date by hand,
so the recording is produced by a read but its date is maintained by hand.

`package/pi-plugin/neuralwatt/src/provider.ts` serves this snapshot as the baseline catalog
and replaces it from the live listing in `refreshModels`,
which means the snapshot's numbers serve on every start until that refresh answers,
and always when the host forbids network access
(`if (!context.allowNetwork)` returns before the fetch).

### The router's provisional window

`package/pi-plugin/rate-limit-fallback/src/model-pools.ts` lines 141 to 144,
after merge `d4d72a0c5a`:

```ts
const PROVISIONAL_LIMITS: PoolLimits = {
  contextWindow: 128_000,
  maxTokens: 16_384,
};
```

Its comment says the "pair below is Pi's own fallback for a model that declares no window"
(`@earendil-works/pi-coding-agent` 1.7.0,
`dist/core/provider-composer.js`,
`modelFromJson`,
which I read at lines 110 and 111:
`contextWindow: definition.contextWindow ?? 128000` and `maxTokens: definition.maxTokens ?? 16384`).

It is used in one place only,
`headMemberLimits` returning it when no member reports a usable pair (line 219).
After `session_start` the pool re-registers with the registry reader
(`src/index.ts`,
`memberLimitsReader` at line 130 and the `session_start` handler at lines 348 to 366,
inside the region titled "Register the provider before startup model selection"),
so this value stands for the window between Pi's loading of the extension
and the first session's start.

Four things now settle what that window is,
and the page first left them open:

- Pi resolves `--provider=rate-limit-fallback --model=writer` before `session_start`,
  so the session holds the catalog entry the pool carried then
  (`package/pi-plugin/rate-limit-fallback/src/verify-held-model.ts`,
  the module docstring at line 37 onward).
  The registration at load is therefore deliberate,
  and it is what makes the launch command work.
- Nothing is dispatched before a session binds:
  `src/index.ts` rejects a request with `PoolDispatchError('The rate-limit-fallback provider requires a
  started Pi session.')` when no session is bound.
- A model captured in `--models` or `enabledModels` before a session binds keeps the provisional pair,
  because Pi composes a scoped list from the catalog it read then
  (`README.md` line 916 onward).
- The printed column itself was measured once and recorded:
  `pi --list-models rate-limit-fallback` listed `writer` and `reviewer` with a 128K window and a 16.4K
  output before a session binds
  (`README.md`,
  the paragraph at line 74 onward,
  moved verbatim from an older handover),
  and the comment beside `PROVISIONAL_LIMITS` names `--list-models` as what prints the pair
  (`src/model-pools.ts` line 131).

What is still open is not a fact but a policy:
whether a typed copy held to the installed Pi by a control counts as reading the number from its owner.
That is Question 1.

### Pi's schema defaults, copied into three packages

`package/pi-plugin/neuralwatt/src/constants.ts` lines 22 and 28:
`PI_SCHEMA_DEFAULT_CONTEXT_WINDOW = 128_000` and `PI_SCHEMA_DEFAULT_MAX_TOKENS = 16_384`,
whose docstring says
"pi's `models-configuration` documentation states these defaults for `contextWindow` and `maxTokens`,",
cited to `https://pi.dev/docs/latest/models-configuration`
and used in `src/projection.ts` lines 155 and 156 for any listing entry that discloses no limit.

`package/agent-harness-shared/qwen-token-plan-individual-listing/src/model-facts.ts` lines 126 and 134:
`QWEN_TOKEN_PLAN_DEFAULT_CONTEXT_WINDOW = 128_000` and `QWEN_TOKEN_PLAN_DEFAULT_MAX_TOKENS = 16_384`,
the same two numbers,
used in `src/listing.ts` lines 232,
233,
286 and 294 for a row that states neither
and for the sibling walk when no sibling states one.

The planning record that decided their precedence puts them last in the chain:
"then pi's schema defaults (128000 context,
16384 max output)."

These four,
with the pool's pair in "The router's provisional window",
are five copies of a number Pi publishes.
The owner is Pi,
the number is published (read 2026-11-29 at `https://pi.dev/docs/latest/models-configuration`),
and every copy is exact today.
They are in the list because they are literals in our tree,
not because they are wrong.

Only one of the five is held to Pi by anything:
the pool's pair,
through `src/verify-provisional-limits.ts`,
which composes a window-less model through the installed release's own `models.json` reader and compares.
That control is not a unit test:
it runs from `src/verify-pi-session.ts`,
which the package's `verify:extension` task runs
(`mise.toml` lines 35 to 37).
The other four are not:
their unit tests,
`neuralwatt/src/projection.unit.test.ts` lines 148 and 149 and
`qwen-token-plan-individual-listing/src/listing.unit.test.ts` lines 313 and 314,
use the constants as the expected value,
so they compare the copy with itself.
That asymmetry is what Question 1 is about,
and it is also why the page's earlier text called the pool's pair a typed window `OLR` forbids,
while calling the same two numbers in the two listing packages copies that are "not wrong".
Both readings are defensible;
only the owner can choose between them.

### The driver's pool table

`package/pi-shared/subagent-driver/src/pool-limits.ts`.
Six rows over three providers:
two for the qwen plan (`qwen-plan-deepseek` and `qwen4-max-preview`),
three for Neuralwatt (standard,
flex,
and Kimi flex),
one for `opencode-go`.
Each row is a count of Pi runs that provider account answers at once,
plus `wallFactor`,
how much longer a run there may last.

Three things the page first got wrong about this table:

- It counted four providers and wrote "four of the six rows".
  Synthetic's member belongs to no pool of this table:
  the words "Synthetic's member belongs to no pool of this table" stand at `pool-limits.ts` line 312,
  lines 301 and 333 say the same in other words,
  and the writer's `memberPools` lists only those three pools.
- Its "(5,
  20,
  20,
  20,
  0,
  5)" presented the 0 as a provider's limit.
  It is the owner's closure of a pool (`CLOSED_POOL_LIMIT`,
  `pool-limits.ts` line 68:
  "A pool whose limit is {@link CLOSED_POOL_LIMIT} takes no new run at all").
- It treated the table's number and a provider's concurrency as the same quantity.
  The table counts runs,
  which are Pi processes;
  Neuralwatt's `effective_concurrency` counts requests in flight for one model,
  and one run may hold more than one request.
  So a published concurrency and a row here are not interchangeable,
  and nothing on the list says how to convert one into the other.

What the table can be changed by,
and what the owner has already said about it:

- `PI_RUNS_POOL_LIMITS` sets one or more pools' limits for one command,
  as `name=<n>` pairs
  (`pool-limits.ts` lines 354 to 362),
  and the launcher that starts a batch in its own unit uses it
  (`src/start-a-batch-in-its-own-unit.ts`).
  It is the one carrier that exists today for "this pool,
  this run".
- On 2026-11-11 the owner overturned a refusal-driven downgrade of this very table.
  Asked "What is going on?
  Why did you downgrade everything to 6 and 7?",
  the owner decided "I've re-enabled auto-renew.
  Treat the prev Neuralwatt 429s void."
  (`doc/decision/pi-driver-and-provider-owner-answers-2026-11-09-to-2026-11-11.md` lines 36 to 43,
  and the same words in `pool-limits.ts` lines 126 to 128).
  The refusal the table had followed named 6 of 6 slots in use while the subscription was in overage
  with auto-renew off (`pool-limits.ts` lines 103 to 105),
  which is the account state the owner then made void.
- The rule of lowering a row by one at each such ending was withdrawn,
  in the file's own words:
  "A first form of this comment said to lower the number by one at each such ending;
  that rule is withdrawn,
  because the answer comes at any count and the rule would only walk the pool down to nothing"
  (`pool-limits.ts` lines 248 to 250).
- A 429 is Pi's to answer,
  not the driver's:
  the driver's README says so and quotes the owner's 2026-11-11 words
  ("It's Pi's native retry's responsibility to deal with 429s.")
  at `package/pi-shared/subagent-driver/README.md` lines 2795 to 2804,
  and the classifier's module doc adds "A 429 in any form is not the driver's to answer"
  (`src/retries-of-a-model-error.ts` line 24).
  That is about who retries,
  and it says which component the owner gave 429s to.

The code's own comment still holds a slip this page corrected once:
it says five "stays as a number inside what the largest tier is recommended" (`pool-limits.ts` line 247),
while the plan's largest tier recommends six to eight Agents.
That is a wrong sentence in the driver,
not a wrong number,
and the round that next changes the driver fixes it;
this page changes no code.

Which rows rest on the owner's words and which on a measured refusal:

- `qwen-plan-deepseek`,
  5,
  from the owner's words about a sibling model on the same plan,
  as the code's comment puts it,
  "taken from {@link QWEN_PLAN_QWEN4_MAX_PREVIEW} on the same plan rather than measured on this model",
  and the record of 2026-11-26
  (`doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md`) says "Qwen's room is 5 runs at once,
  the figure the pool table took from another model on the same plan,
  until a run measures this model's".
  Not measured on this model.
  Five is below the largest personal tier's published "6-8 Agents" and above Standard's "3-4 Agents"
  (`https://www.alibabacloud.com/help/en/model-studio/token-plan-faq`,
  "How many concurrent Agents are supported?",
  read 2026-11-30T03:08:40-05:00),
  so it sits between two tiers rather than inside one;
  the page first said it sat inside the top tier's range.
  The owner reopened the pool on 2026-11-18 and put it first.
- `neuralwatt`,
  `CLOSED_POOL_LIMIT` (0),
  closed by the owner's words of 2026-11-11 replacing it with the qwen plan;
  it was 18,
  the owner's number of 2026-11-11T17:0x.
- `neuralwatt-flex`,
  20,
  the owner's words of 2026-11-11T17:0x:
  "Change flex concurrency to 22-2=20 per model",
  and,
  in the same answer,
  "Neuralwatt said to keep 1 to 2 below the limit",
  and,
  quoting Neuralwatt,
  "a slot frees up a moment after your client sees the response finish,
  so a request sent straight away can land as the 23rd".
  The 22 under it came from a refusal that named it
  ("max 22 in flight at once",
  the Kimi flex 429 of 2026-11-11T21:4xZ),
  so this row is part owner's words and part measured refusal.
  Its `wallFactor` of 2 is the owner's words of 2026-11-10
  ("They're around 100% slower than standard in practice").
- `opencode-go`,
  20,
  the number it had before it was closed,
  carried across the owner's reopen of 2026-11-16.
  No measurement.
  Its `wallFactor` of 2 is a floor taken from the owner's words that its speed may be worse than flex's.
- `neuralwatt-kimi-flex`,
  20,
  the owner's words of 2026-11-11T17:0x setting every flex pool,
  kept as the number the closed pool returns to.
  The 7 an earlier refusal named was an assumption the owner overturned the same night.
- `qwen-token-plan` (`qwen4-max-preview`),
  5,
  measured from refusals:
  the file records eighteen runs ended by "429 ... Allocated quota exceeded ... insufficient_quota"
  between 2026-11-13T13:56:41 and 15:15:53,
  counted per minute against how many runs were going,
  then corrected at 15:45 when three more ended with only two and three runs going.
  Five is where the plan's published recommendation and that measurement met,
  and the two differ:
  the plan's largest tier recommends six to eight.

So four of the six rows rest on the owner's words alone,
one rests on a refusal and the owner's words,
and one rests on a measured set of refusals.

#### What Neuralwatt publishes, and what it guarantees

Of the three providers,
only Neuralwatt publishes a number a client can read:
`GET /v1/rate_limits` returns,
per model,
`floor`,
`flex_floor`,
`burst_ceiling`,
`effective_concurrency`,
`burst_active` and `source`,
rate-limited to two requests a second per customer
(`https://docs.neuralwatt.com/guides/rate-limits.md`,
"Checking your current limit",
read 2026-11-30T03:08:40-05:00).

The page first called that "a live count" and offered its `effective_concurrency` as "the effective cap for the
model and lane at the moment of admission".
The provider's own guide says otherwise,
in two sentences:

- "`effective_concurrency` is the resolved cap for this model (your `burst_ceiling` when burst is available to
  your tier)",
  and the same sentence goes on to say that it "does not reflect live shedding:
  under fleet stress,
  admission may temporarily enforce
  as low as `floor` while this field still reads the ceiling".
- "The burst ceiling is an upper bound,
  not a guarantee.
  Plan your steady-state concurrency around your floor,
  and let burst absorb the spikes",
  and "Do not hard-code the burst number."

So the only number the provider guarantees is the floor,
and the guide's own words for the flex field are not "a minimum" but the enforced number:
"`flex_floor` is the concurrency enforced for flex-lane (low-priority) requests"
(`https://docs.neuralwatt.com/guides/rate-limits.md`,
"Checking your current limit"),
which is why the flex rows are the ones where a read would say something the page cannot.
The account-level table publishes both numbers per level:
Standard floor 5 and ceiling 10,
Pro floor 10 and ceiling 14,
Max floor 15 and ceiling 20.
The guide's own sample reading is a Standard account with `floor` 5 and `flex_floor` 7.
That sample is another account's row,
and the 7 the table once carried was a cap a refusal named,
which is a different number from a different source;
the page's first revision ran the two together.
The driver's 20 for the flex rows equals Max's burst ceiling and sits five above Max's floor;
the 5 for the qwen model is below the plan's largest tier's 6 to 8.
Which level this account holds,
and what its own readings are,
is not something this page can see:
it is one authenticated call away,
in the owner's session.

#### What the owner already decided about reading such a number

Two answers of 2026-11-19 bear on this table even though they were given about the router:

- "Read at refusal,
  quota endpoints have separate extremely high rate limits",
  which the plugin records beside "Nothing is read on admission,
  on the first eligible attempt,
  or on reentry" (`package/pi-plugin/rate-limit-fallback/README.md`,
  "Authenticated quota endpoints are read when a member refuses").
- "Refusal's number",
  chosen from a list,
  with its condition and its end written beside it:
  "If a 429 names that exception and reports a lower concurrency,
  the cap that refusal reports governs until the period ends or a quota read confirms the exception cleared,
  even when it sits below a published ceiling:
  the refusal's own number describes the account as it stands,
  while the published number is the plan's promise.
  The owner decided this on 2026-11-19 ("Refusal's number (Recommended)").
  The program does not hard-code the historical cap or extrapolate it to another provider or lane"
  (`README.md` lines 819 to 831).
  "That exception" is the one named two lines above,
  the pay-as-you-go limit during overage with auto-renew off (`README.md` lines 814 to 818).

Those two bind the router,
not the driver's table,
so they do not settle Question 2.
They are the owner's own principle on exactly this choice,
and the page offers them as that rather than as an answer.
Read closely,
they are narrower than the page first put them:
the cap governs while the overage exception lasts,
and the program neither hard-codes it nor carries it to another provider or lane.
They also make the page's earlier fault-finding wrong:
it said the plugin does not use the endpoint "to admit",
which is precisely what the owner decided against.

#### `wallFactor`, and who owns it

`wallFactor` is our own judgement of a provider's speed,
written beside the owner's words that justify each value,
so rule `OLR` does not reach it:
nobody else publishes how much slower their lane is.
`LQM` does apply,
and every value here has the owner's words or a measurement beside it,
which is why it is classified here rather than left unclassified as the page first did.

The two lists that repeat each other,
the driver's member pools and the plugin's member order,
are pinned to one record by comment;
a change to one is a change to the other.

### Budgets subtracted from someone else's window

`package/pi-plugin/goal/src/constants.ts`:
`REVIEW_OUTPUT_TOKENS = 16_384` (line 55),
`REVIEW_FRAMING_TOKENS = 256` (line 60),
`ESTIMATED_CHARACTERS_PER_TOKEN = 4` (line 65).
`src/review-contract.ts` lines 460 to 468 subtract the first two from a candidate's
`contextWindow` to decide how much evidence fits,
and turn the difference into characters with the third.

One literal of the goal package is a documentation example rather than a default:
`buildBudgetedGoalReviewPrompt({ evidence, contextWindow: 128000, humanInputAvailable: true })`
in the `@example` at line 439.
It is counted by the inventory because the field is named `contextWindow` and is assigned a literal,
and it needs nothing done to it.

The window is the candidate's,
so its owner is whoever serves that model.
The other three are ours:
an output request,
a framing allowance and a ratio.
They are in the list because they are numbers about somebody else's window that decide
whether the request is truncated before it is sent.

`package/agent-harness-shared/advisor/src/constants.ts`:
`DEFAULT_MAX_ADVISOR_OUTPUT_TOKENS = 32_000` (line 56),
`DEFAULT_CONTEXT_OVERHEAD_TOKENS = 256` (line 51).
The advisor clamps the output it requests to the route's own advertised capacity
(`src/advisor-client.ts` lines 253 to 272:
`requestMaxTokens = Math.min(maxAdvisorOutputTokens, advertisedOutputTokens)`),
but the context budget in `src/context.ts` lines 240 to 248 subtracts the configured `maxAdvisorOutputTokens`,
not the clamped value,
so a route advertising less than 32,000 still loses 32,000 of its window to the reserve.
The page first said "the route's number wins where there is one",
which is true of the request and false of the budget.

#### Where each of these numbers came from

None of the five has a record cited beside it,
but each has a record of its origin,
which the page's first revision did not look for:

- The goal's three are copies of the advisor's calculation by decision,
  not unexplained choices:
  "Use these repository precedents as fixed review constants:
  ...
  16,384 output tokens for request budgeting and cost ranking,
  matching Advisor's default maximum secondary-review output.
  256 reserved framing tokens and four estimated characters per token,
  matching Advisor's context-budget calculation ...
  Do not add global or project goal configuration for these values in this implementation"
  (`doc/planning/pi-goal-stop-hook.md` lines 643 to 656).
- The advisor's 32,000 has a recorded failure behind it:
  its earlier 16,384 ended a Kimi K3 call with `stopReason: "length"` because reasoning had spent
  15,664 of the 16,384 output tokens before any answer,
  and the default and the account's configuration were raised to 32,000
  (`doc/troubleshooting/pi-advisor-reasoning-output-exhaustion.md`,
  "Resolution and remaining work").
  So the goal's 16,384 copies the value that failure replaced,
  which is worth knowing before either is cited as measured.

#### Who owns these five, and which rule governs them

Ours,
all five.
A model's cap is a candidate's,
but the reviewer's need for room,
the advisor's request and both framing allowances are our own choices about somebody else's window.
So rule `OLR` does not reach them:
nobody publishes a reviewer's output need.
Rule `LQM` does reach them,
because they are shipped limits:
each should cite a workload measurement or an owner decision beside it,
and the two records above are the citations to write.
The project's working reading of the owner's sentence is wider than the sentence,
and it names reserves:
"no fix types a window,
a margin or a reserve"
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"What the session takes from that,
as the project's decision",
line 1725).
So whether these five are the kind of limit that working decision names is the owner's to say,
which is Question 4,
and the ratio is one of the five rather than a separate decision.

The advisor's budget subtracting its configured 32,000 while its request is clamped to a route's
smaller cap is a defect in code we own (rule `WDQ`),
so it is work for a later round and not a question:
the fix is to subtract the value the request actually asks for.

### Scripted models in verification sessions

Three that are shipped code and run in a real Pi session,
with windows chosen for the script and not for a provider:

- `package/pi-plugin/goal/src/pi-runtime-verifier-provider.ts` lines 486 and 487:
  `contextWindow: 16_384`,
  `maxTokens: 4_096`.
- `package/pi-plugin/guardrail/src/pi-runtime-verifier-scripted-provider.ts` lines 41 and 42:
  the same pair as `SCRIPTED_LIMITS`,
  whose docstring gives it as "Context and output limits of the scripted model,
  enough for three tool calls."
- `package/pi-plugin/model-retirement/src/mise.verify-extension.ts` lines 126 and 127
  (`128_000`,
  `4_096`) and line 190 (`8_000` for a classifier),
  and `src/disposable-host.ts` line 37:
  `OVERRIDDEN_CONTEXT_WINDOW = 750_000`,
  written into a disposable host's `models.json` for two models,
  against a comment that says "against the bundled 272000",
  a number that also appears as text in `src/verify-host.ts` line 165.

The first two are stand-ins for a model whose numbers are the test's own input,
and the third and fourth are copies of somebody's real numbers:
272_000 is a window some model really has,
and 750_000 was chosen to differ from it.
The 272_000 is the one that should be derived from whatever the run reads,
not restated in a comment and a check line.
The page first stated this as a rule that "a stand-in's numbers are allowed to be anything";
no rule of this repository says that,
and the split it is asked to make is the page's pick in "What this page picked for itself,
with the veto open".

### Percentages of a provider's own quota

`package/agent-harness-shared/usage-projection/src/constants.ts` lines 47,
52,
57,
62 and 69:
`RATE_LIMIT_REMAINING_THRESHOLD = 50`,
`RATE_LIMIT_CRITICAL_THRESHOLD = 10`,
`RATE_LIMIT_CAUTION_THRESHOLD = 25`,
`PROJECTED_OVERRUN_THRESHOLD = 100`,
`MIN_USAGE_PERCENT_FOR_PROJECTION = 5`.
These are cutoffs on a percentage the provider reports,
so they scale with the provider's own number and are not a typed copy of it.
They are listed because they are the closest thing in the tree to "a fraction of a quota typed as a literal",
and because the answer for them is different:
they decide a colour on a status line,
never whether a request is sent.

### Limits counted in bytes, characters, minutes and seconds

These are the fifth pass's finds,
and none was on this page when it was written.
Each is a number someone else owns,
each is outside the inventory's 108 because the inventory's rule looks for token words,
and each is named with the owner and the cheapest honest read.

#### Ghostty's title buffer

`package/agent-harness-shared/terminal-title/src/constants.ts` line 30:
`GHOSTTY_IGNORED_TITLE_UTF8_BYTES = 256`,
"Ghostty's current normal app title buffer size",
with payloads at that byte length or larger ignored by Ghostty.
Owner Ghostty,
a tool's maximum in `OLR`'s words.
Nothing exports it,
so there is no value to read at build or run time;
the honest read is a note beside the constant naming Ghostty's source as the number's home.
The package's own emitted maximum is a second constant of ours,
`MAX_TERMINAL_TITLE_UTF8_BYTES`,
derived as one less.

#### Node's timer maximum

`package/agent-harness-shared/advisor/src/constants.ts` line 46:
`MAX_ADVISOR_TIMER_MS = 2_147_483_647`,
"Largest millisecond timer supported without overflow to a one-millisecond Node timer".
Owner Node.js,
a tool's maximum,
published in Node's documentation for timers.
Nothing in Node exports it as a value,
so a note beside it is the read;
the alternative,
computing the largest 31-bit value beside the constant,
types the number in a shape a reader has to recognise as the same number.

#### Pi's tool-output ceilings

`package/agent-harness-shared/truncate/src/truncate.ts`:
`DEFAULT_MAX_KIBIBYTES = 50` (line 25),
`DEFAULT_MAX_LINES = 2_000` (line 45),
and `DEFAULT_MAX_BYTES` built from the first (line 50),
documented as "matching Pi's tool-output limits".
Owner Pi,
which exports both:
`@earendil-works/pi-coding-agent` 1.7.0 exports `DEFAULT_MAX_BYTES` and `DEFAULT_MAX_LINES`
(`dist/index.d.ts` line 26) and holds `DEFAULT_MAX_LINES = 2000` and `DEFAULT_MAX_BYTES = 50 * 1024`
(`dist/core/tools/truncate.js` lines 10 and 11).
The package keeps Pi as a development dependency and has a parity suite,
but no test names Pi's two exports:
`rg --line-number 'DEFAULT_MAX_BYTES|DEFAULT_MAX_LINES' package/agent-harness-shared/truncate`
finds only the package's own constants and its own assertions,
and the parity suite's option corpus never crosses a ceiling,
so a Pi release that changed either default would not move a test.
This is the cheapest honest read on the whole list:
one import in a test,
or a generated constant at build time,
where the owner already publishes the value.

#### The Qwen image input limits

`package/pi-plugin/qwen-token-plan-individual/src/projection.ts` lines 56 to 64:
`maxWidth: 2_000`,
`maxHeight: 2_000`,
`maxBytes: 4_718_592`,
`jpegQuality: 80`,
whose docstring says every image-input row of the builtin catalog "carries exactly this block".
The same four values appear four times in `src/builtin-catalog.fixture.json`
(lines 219,
284,
331 and 378).
Owner Pi's catalog,
or Alibaba behind it;
the page cannot tell which of the two chose them,
and says so rather than guessing.

#### Waits and holds quoted from a provider's documentation

- `package/pi-plugin/rate-limit-fallback/src/rate-limit-evidence.ts` line 51:
  `QWEN_REQUEST_RATE_WAIT_MS = 60_000`,
  quoting the Token Plan FAQ's "Wait about 1 minute before retrying"
  (that sentence stands twice in the FAQ's error table,
  read 2026-11-30T03:08:40-05:00).
- The same file,
  line 607:
  `BODY_DELAY_CAP_MS = 60_000`,
  from Neuralwatt's documented retry strategies,
  `"max_delay_s": 60` in the uncached-TPM case's `retry_strategy` block.
- The same file,
  line 623:
  `UNREACHABLE_MEMBER_HOLD_MS = BODY_DELAY_CAP_MS`.
  The hold is ours,
  set by the pool itself,
  and it is defined as a published cap,
  so it is ours with a citation (rule `LQM`'s case) rather than a provider's limit.
  The page first listed it among "Wall clocks,
  timeouts and holds that bound our behaviour toward a
  provider" and said of that group "none is a number a provider publishes",
  which its own definition contradicts.
- `package/pi-plugin/rate-limit-fallback/src/member-capacity.ts` line 162:
  `QUOTA_READ_INTERVAL_MS = 1_000`,
  from Neuralwatt's guide,
  "This endpoint is rate-limited to 2 requests per second per customer",
  and asks a client to "poll at most once per second".
  Written down from a document it does not become a read:
  by this page's own standard it is a typed copy with a citation,
  the same kind as Pi's schema defaults and the retry counts,
  because the guide's sentence has no machine form to import.
  What the package does with it is what `OLR` asks of a copy it must keep:
  it names the owner and the sentence,
  and the value is the owner's.
  The page first left it out of the list because counting it twice "would double the question",
  and a page's convenience is not a reason to shorten a list the owner's choice of "Any limit someone
  else owns" widened.
  It belongs here,
  and Question 2 is about the driver's table rather than this interval.

#### Retry counts copied from Pi

`package/pi-shared/subagent-driver/src/driver-constants.ts`:
`MODEL_ERROR_RETRY_CAP = 3` (line 204),
`MODEL_ERROR_RETRY_BASE_SECONDS = 2` (line 222),
and `MODEL_ERROR_RETRY_MAX_DELAY_MILLISECONDS = 60_000` (line 230),
each "chosen to match" a default of Pi's own retry,
named in its docstring as `retry.maxRetries`,
`retry.baseDelayMs` and `retry.maxAgentDelayMs`.
Pi 1.7.0 holds `maxRetries: 3` and `baseDelayMs: 2000`
(`@earendil-works/pi-coding-agent`,
`dist/core/settings-defaults.js` lines 18 to 20),
and `DEFAULT_MAX_AGENT_RETRY_DELAY_MS = 60_000`
(`@earendil-works/pi-ai`,
`dist/utils/retry.js` line 155),
so all three copies are exact today.
The page's first revision cited `provider.maxRetryDelayMs` for the third,
which is another setting in the same file;
the constant copies `retry.maxAgentDelayMs`.
One of the three has a cheap read:
`DEFAULT_MAX_AGENT_RETRY_DELAY_MS` is importable as `@earendil-works/pi-ai/utils/retry`,
which the package's exports map allows (`utils/*`).
The other two are in a file `@earendil-works/pi-coding-agent` does not export,
so a check reads the installed file rather than importing a value.
They are the same kind as the four Pi schema defaults in "Pi's schema defaults,
copied into three packages",
and the page first excluded them as "the copy exact" while listing those four,
which classified one kind of number two ways.

`START_ATTEMPTS = 3` is not one of them:
its docstring rests on a measurement of 1,936 finished runs in `${HOME}/temp/agent/pi-runs`,
and nothing in it copies Pi.
The page put it with the copies in one sentence,
and it does not belong there.

#### Window lengths used as labels

`package/pi-plugin/statusline/src/codex-rate-limit-headers.ts`:
`CODEX_DURATION_LOWER_MULTIPLIER = 0.95` (line 46),
`CODEX_DURATION_UPPER_MULTIPLIER = 1.05` (line 51),
`CODEX_FIVE_HOURS_MINUTES = 300` (line 56),
`CODEX_WEEK_MINUTES = 10_080` (line 66) and `CODEX_MONTH_MINUTES = 43_200` (line 71),
"matching Codex CLI approximate-window checks";
the day's length is a product rather than a literal.
`package/pi-plugin/statusline/src/rate-limit-types.ts` line 17 types Anthropic's per-minute token bucket the same way.
These classify a window a provider reports and never bound a request,
so they are labels rather than bounds,
the weakest candidates on this list.
They are named here so that a reader knows they were weighed and why they rank last,
not left out.

## The list: tests, fixtures and stand-ins

128 limit literals in 36 test files,
63 in 10 fixture files,
8 in 2 stand-in files,
and 4 in the two verification files,
`model-retirement`'s `mise.verify-extension.ts` and its `disposable-host.ts`,
300 nonzero numbers in 311 occurrences over 64 files,
measured 2026-11-30T03:14.
The page first printed six stand-in literals and 298 nonzero numbers,
which was the tree before the fallback plugin's size-refusal arms landed two more.

Where those are fine,
by rule `MGN` and by the split this page picks for a stand-in's numbers
(the pick is in "What this page picked for itself,
with the veto open",
and not a rule of this repository):

- A stand-in whose window exists to make a behaviour reachable:
  `package/pi-plugin/rate-limit-fallback/src/verify-stand-in-members.ts` lines 42 and 43
  (`1_048_560`,
  `65_536`,
  "the size of a modern DeepSeek lane") and lines 51 and 52 (`contextWindow: 100_000`,
  `32_768`,
  "small enough to sit under Pi's built-in members of the same pool,
  so a stale provisional window cannot pass for the registry's value").
  The second pair is derived from the relation under test,
  which is exactly what `MGN` asks.
- A boundary input that holds no provider's number:
  `package/pi-plugin/openai-fast/src/catalog.unit.test.ts`
  (`654_321`,
  `777_777`,
  `543_210`),
  `src/catalog-registration.unit.test.ts`
  (`123_123`,
  `98_765`,
  `321`),
  `src/host-auth-catalog.unit.test.ts` (`444_444`,
  `22_222`),
  `src/provider-catalog.unit.test.ts` (`987_654`).
  A test that the catalog copies a field needs a value the field cannot be confused with,
  and these are that.
- A small window a test needs to reach a clamp:
  `src/priority-stream-simple.unit.test.ts` line 89 (`contextWindow: 512`),
  `package/pi-shared/model-review/src/attempt.unit.test.ts`.

Where a test repeats a number it should derive:

- `package/pi-plugin/rate-limit-fallback/src/member-limits-fixture.ts` lines 31 to 50:
  `1_000_000`,
  `384_000`,
  `524_288`,
  `65_536`,
  `1_000_000`,
  `384_000`,
  `1_048_560`,
  `393_216`.
  These are the four members' real windows,
  copied into a fixture that answers "what limits does each member report".
  Every test that uses it asserts against them.
  Two of the four rows have a shipped table to read from and two do not,
  which the page first got wrong by calling all four "a second typed copy":
  the qwen row's numbers are `model-facts.data.ts`'s,
  so a fixture that imported the shipped constant would repeat them nowhere,
  while the Synthetic row (`524_288` with `65_536`) and the `opencode-go` row (`1_000_000` with
  `384_000`) have no shipped table in this repository at all.
  For those two this fixture is the only typed copy here,
  and the shape a test should have is the one Question 1 answers for every other copy of a number
  this tree does not produce.
- `package/pi-plugin/qwen-token-plan-individual/src/builtin-catalog.fixture.json`:
  20 literals (`1000000`,
  `131072`,
  `384000`,
  `65536`).
  Its header calls it a pinned copy of pi-ai 1.5.2's catalog,
  extracted once,
  and a characterization test asserts our table reproduces it byte for byte.
  As a recording of a catalog it is legitimate;
  as a fixture every future change must also satisfy it is a second place a provider number lives.
- `package/agent-harness-shared/model-selection/src/test-fixtures.ts` lines 123 and 124
  use `CONTEXT_WINDOW` and `MAX_TOKENS` constants rather than bare numbers,
  which is the shape the rest should have.
- The verification literals in `model-retirement` that restate 272_000 in a comment and a check line,
  named in "Scripted models in verification sessions".

## Literals this page does not call limits, and why

Two groups the page first put here have moved into the list:
the retry counts copied from Pi,
and the poll interval copied from Neuralwatt's guide.
Each is a number someone else owns,
so each belongs on the list,
and a page's wish to keep its question set short is not a reason to leave one out.

What stays here is two groups:

- Wall clocks and timeouts that bound our behaviour toward a provider,
  which nobody publishes and which the page did not count:
  `COMMAND_ANSWER_MILLISECONDS`,
  `START_UP_ANSWER_MILLISECONDS`,
  `SHUTDOWN_GRACE_MILLISECONDS` and `TEARDOWN_ANSWER_MILLISECONDS`
  in `package/pi-shared/subagent-driver/src/driver-constants.ts`,
  and `QUOTA_READ_TIMEOUT_MS` in the plugin.
  Each already cites a measurement or an owner decision beside it,
  which is what `LQM` asks of any shipped limit,
  and none of them is a number a provider names.
  `UNREACHABLE_MEMBER_HOLD_MS` was in this group and is not:
  it is defined as a provider's documented delay cap,
  so it is in the list with its citation.
- Protocol and format constants:
  a status code,
  a per-minute multiplier,
  a character-per-token ratio used to size our own buffer.
  They are not limits anybody else owns,
  and no fix is asked of them.
  The one exception is the goal reviewer's four characters per token,
  which is a ratio about somebody else's window and is listed in "Budgets subtracted from someone else's window".

## Where each member of the virtual writer gets its window today

The virtual writer is `rate-limit-fallback/writer`,
whose members are,
in order,
`qwen-token-plan-individual/deepseek-v4.1-flash-1017`,
`synthetic/hf:deepseek-ai/DeepSeek-V4.1-Flash-1017`,
`opencode-go/deepseek-v4.1-flash`,
`neuralwatt/deepseek-v4.1-flash-flex`
(`package/pi-plugin/rate-limit-fallback/src/model-pools.ts`,
`BOTH_POOLS_MEMBERS`,
lines 36 to 53).

The path every member's window travels:

1. Each provider package registers its models with Pi.
   A model record is `{ id, contextWindow, maxTokens, ... }`.
2. Pi composes that record from several layers
   (`@earendil-works/pi-coding-agent` 1.7.0,
   `dist/core/provider-composer.js`):
   a bundled catalog row,
   then `models.json` custom rows,
   then the extension's own list,
   then `models.json` `modelOverrides` on top (lines 355 to 370 prove the order:
   `applyModelsJson` then `applyExtension` then the override map).
   An extension model's limits come from its own definition and nothing else:
   `extensionModelFromDefinition` (line 133) spreads the definition it was handed.
3. At request time the router asks the registry for the exact member and compares that with the
   request's estimated input tokens,
   with Pi's own estimator rather than a count of its own
   (`src/request-size.ts`;
   the attempt now lives in `src/member-attempt.ts`,
   where line 166 reads `memberWindow: physical.contextWindow`;
   `src/dispatch-request.ts` fell from 476 to 228 lines in the same refactor
   and no longer holds that line).
4. At registration the pool advertises a window to Pi,
   taken from the head member the registry can resolve
   (`src/model-pools.ts`,
   `headMemberLimits`),
   so Pi compacts on that member's window.

Each member,
to the line that types its window:

### qwen-token-plan-individual/deepseek-v4.1-flash-1017

The window comes from this repository,
not from the provider.
`package/pi-plugin/qwen-token-plan-individual/src/provider.ts`
seeds its catalog from `qwenTokenPlanIndividualListingSnapshot.entries`
(`snapshotModels`,
line 111),
and the mapping resolves each id's facts from `qwenTokenPlanIndividualFacts`,
row `deepseek-v4.1-flash-1017`:
`contextWindow: 1_000_000`,
`maxTokens: 384_000` (`model-facts.data.ts`,
lines 224 to 229).
That is the first typed number on this path.
The run-time refresh reads the listing for ids and `created` stamps only,
so nothing corrects it later.

### synthetic/hf:deepseek-ai/DeepSeek-V4.1-Flash-1017

This member comes from outside the repository,
from an installed Pi package:
`@benvargas/pi-synthetic-provider` version 1.2.8,
listed as `npm:@benvargas/pi-synthetic-provider` in `~/.pi/agent/settings.json`.
Its `extensions/models.ts` maps the provider's own listing:
`contextWindow: model.context_length || 128000` and `maxTokens: model.max_output_length || 32768`
(lines 265 and 266),
and when that fetch fails it serves `getFallbackModels()`,
which for this id holds `contextWindow: 524288`,
`maxTokens: 65536` (the entry at lines 439 to 452,
the window at line 450 and the cap at line 451).
So on a normal start the number is the provider's own,
read at start;
on a failed read it is this package's typed copy of a past reading,
which is where the 524_288 the record names comes from.

### opencode-go/deepseek-v4.1-flash

Pi's own bundled catalog,
not ours and not the provider's live listing.
`@earendil-works/pi-ai` 1.7.0,
`dist/providers/data/opencode-go.json`,
row `chat:deepseek-v4.1-flash`:
`"contextWindow":1000000,"maxTokens":384000`.
`~/.pi/agent/models.json` holds no `opencode-go` entry,
so nothing overrides it.
The provider's own listing publishes the same pair today,
and Pi's bundled copy is as old as the installed Pi.

### neuralwatt/deepseek-v4.1-flash-flex

Our own `package/pi-plugin/neuralwatt`,
seeded from the snapshot row `deepseek-v4.1-flash-flex`:
`max_model_len: 1_048_560`,
`max_context_length: 1_048_560`,
`max_output_tokens: 393_216`
(`snapshot-chunk-5.ts`,
lines 114 to 148),
and replaced at run time by `GET https://api.neuralwatt.com/v1/models`
through `refreshModels` when the host allows network.

### What the pool advertises, what the run meets, and what has changed since

The head member is the qwen one,
so the pool advertises `contextWindow: 1_000_000` after the first session binds,
and Pi compacts against a million tokens.
The member Pi actually meets may be the second,
whose window is 524_288,
and the record's runs show what happened in that gap:
Pi compacted at 519_384 and 513_994 tokens,
which are over the second member's window and far under the advertised one,
and the turn ended on that member's `400 "Context limit exceeded"`.

That is the failure before merge `d4d72a0c5a`,
and the page's whole account of the pool was of that state.
What the plugin does since the merge,
in the four places the page's picture changed:

- A refusal for size is recognised and handed to the next member that can hold the request,
  rather than ending the turn:
  `isSizeRefusal` in `src/rate-limit-evidence.ts`,
  the handoff in `src/member-attempt.ts`,
  and `src/size-refusal.unit.test.ts` with `src/verify-size-refusal-arms.ts` holding both readings.
- The size a member refused is remembered against that member for the session,
  and a smaller request still is not:
  `README.md` line 507 onward.
- When no member can hold a request,
  the pool raises `RequestTooLargeError`,
  whose text the installed `isContextOverflow` answers true for,
  so Pi compacts and asks the turn again
  (`src/request-too-large.ts`).
- The plugin no longer compares input plus output:
  adding Pi's output cap to the comparison was measured on 2026-11-30 and decides nothing,
  which is the subject of the gate read's first finding and of "The member that refuses below the window it publishes".

New files carry the pool's own parts:
`src/request-too-large.ts`,
`src/verify-provisional-limits.ts`,
`src/verify-size-refusal-arms.ts`,
`src/member-attempt.ts`.
The two lists that name the members,
the driver's `memberPools` and the plugin's member order,
still point at each other by comment,
which is why Question 2's answer about the driver's table is read beside this one.

## For each number: its owner, and whether the owner publishes it

One provider at a time.
Every endpoint and the time it was read are in "Evidence".

### Qwen Token Plan individual

- The window and the output cap:
  owner Alibaba Cloud.
  Published,
  per model,
  on the model's documentation page:
  `deepseek-v4.1-flash` and the `-1017` snapshot both read Max Input Length 1000000,
  Max Output Length 393216,
  Context Window 1000000.
- The shape of a listing that carries them:
  Alibaba's "List models" documentation describes `model_info` as "Context length information of the model",
  carrying `context_window` ("Total context window length"),
  `max_input_tokens`,
  `max_output_tokens` and three reasoning-specific fields
  (read through the audit at `doc/audit/qwen-token-plan-individual-model-facts-2026-11-11.md`,
  question 1,
  which cites the page).
  That documentation is for Model Studio's `ListModels`.
  This package's listing endpoint is a different host
  (`token-plan.maas.qwencloudapi.com`,
  from `src/snapshot.ts`),
  and the audit measured what that host returns,
  by the session that requested those endpoints,
  on 2026-11-11:
  21 bare ids carrying `id`,
  `created`,
  `owned_by` and `object`,
  and no documented metadata endpoint on that host.
  This page sent no request of its own,
  so the audit's measurement is the whole of what is known here.
- Reads a window at run time today:
  no.
  It reads ids and `created` stamps only.
- Concurrency:
  not published per account.
  Published is a recommendation by tier:
  Lite 1-2 Agents,
  Essential 2-3,
  Standard 3-4,
  Pro 6-8,
  with "Rate limits are adjusted dynamically based on overall load" and "Plan rate limits cannot be increased".
  The pool's 5 sits between Standard's 3-4 and the largest tier's 6-8,
  not inside the largest tier's range,
  which the page first reported the other way round;
  which tier this account holds is not something this page determined.

### Synthetic

- The window:
  owner Synthetic.
  Published,
  and readable with no key:
  `GET https://api.synthetic.new/openai/v1/models` returns,
  for `hf:deepseek-ai/DeepSeek-V4.1-Flash-1017` today,
  `context_length: 524288`,
  `max_output_length: 65536`,
  `always_on: true`.
  The documentation page for that endpoint shows the same two field names in its example.
- Reads it at run time today:
  yes,
  through the third-party package named in "synthetic/hf:deepseek-ai/DeepSeek-V4.1-Flash-1017",
  with its own table as the fallback when the read fails.
- Concurrency:
  not published.
  What is published is a subscription quota,
  `GET /v2/quotas`,
  whose documented fields are `subscription.limit`,
  `subscription.requests` and `subscription.renewsAt`.
  It carries no concurrency field,
  and the plugin already reads it after a refusal
  (`src/quota-endpoints.ts`).

### opencode-go

- The window:
  owner OpenCode.
  Published,
  readable with no key:
  `GET https://opencode.ai/inference/go/v1/models` returns,
  for `deepseek-v4.1-flash`,
  `"limit": {"context": 1000000, "output": 384000}`.
  The Console documentation says "`context` is the context window.
  `input` caps a request's input when the model sets one.
  `output` caps the response",
  and this model sets no `input`.
- Reads it at run time today:
  no.
  The value is Pi's bundled catalog row.
- Concurrency:
  not published as a count.
  Published instead:
  the plan's window rules
  (the 5-hour limit is "20% of your monthly allowance",
  the weekly limit "50%",
  the monthly allowance resets with the paid period),
  a usage endpoint,
  `GET /inference/go/v1/usage`,
  whose meters are `rolling`,
  `weekly` and `monthly`,
  each with `status`,
  `percent` and `resetsAt`,
  and each model's monthly allowance in the model's own `go.monthly_usage`.

### Neuralwatt

- The window:
  owner Neuralwatt.
  Published,
  readable with no key:
  `GET https://api.neuralwatt.com/v1/models` returns for `deepseek-v4.1-flash-flex` `max_model_len: 1048560` and
  `metadata.limits: { max_context_length: 1048560, max_output_tokens: 393216, ... }`.
  The same endpoint documents a `scope` field (`public` or `customer`)
  so a caller can tell a credential-less read from an authenticated one.
- Reads it at run time today:
  yes,
  after the snapshot has already answered.
- Concurrency:
  published per model and lane,
  with a floor that is always yours and a burst ceiling that is an upper bound rather than a guarantee.
  `GET /v1/rate_limits` returns,
  per model,
  `floor`,
  `flex_floor`,
  `burst_ceiling`,
  `effective_concurrency`,
  `burst_active` and `source`,
  and the guide says "Do not hard-code the burst number",
  that the burst ceiling is "an upper bound,
  not a guarantee",
  and that `effective_concurrency` "does not reflect live shedding".
  The plugin already reads this after a 429 (`src/quota-endpoints.ts`).
  It is the only provider of the three this page's table covers that publishes any number.
  The account-level table publishes floors and ceilings too
  (Max:
  floor 15,
  burst ceiling 20;
  Standard:
  floor 5,
  ceiling 10),
  and the Max burst ceiling is the nearest published number to the 20 in the driver's table,
  while Max's floor is the nearest guarantee and is 15.

### Pi

- The `128_000` and `16_384`:
  owner Pi,
  published in its models documentation,
  and written into any model record that declares neither
  (`provider-composer.js` lines 110 and 111).
- Copied exactly in three of our packages,
  as listed in "Pi's schema defaults,
  copied into two packages",
  and held to Pi by a control in only one of them.

### The driver's pool counts

Owners:
the provider accounts,
as the owner described them,
plus the owner's own words.
Published by their owners:
only Neuralwatt publishes per-account numbers at all,
and what it guarantees is its floor rather than its ceiling.
Qwen publishes a recommendation by tier;
OpenCode publishes none.
Synthetic has no row here.
So four of the six rows rest on the owner's words alone,
one rests on a refusal and the owner's words,
and one rests on a measured set of refusals,
and the table counts runs rather than requests in flight.

## What a published window counts, where the provider says

This matters more than the size,
because the router compares input alone against the number.

- Alibaba,
  for this model,
  publishes the two capacities separately:
  Max Input Length 1000000 and Max Output Length 393216,
  with Context Window 1000000 equal to the input figure.
  Read plainly,
  the published window is what the input may be,
  and the answer has its own cap beside it.
  The page does not say the output is counted inside the context window.
- Neuralwatt publishes the opposite,
  in so many words:
  `max_context_length` is "Maximum tokens (prompt + completion) the API will accept",
  and `max_output_tokens` is "Maximum tokens the API will return in a single completion.
  A request whose `max_tokens` is larger is lowered to this cap rather than rejected".
  So for this member the answer comes out of the same window the input is counted against.
- OpenCode publishes two fields and a sentence about each,
  and says nothing about whether output counts inside `context`.
- Synthetic publishes `context_length` and `max_output_length` with no statement about the relation.
- Pi's own `contextWindow`,
  as its documentation frames it,
  is what compaction is measured against,
  and Pi fits the answer inside what the window leaves:
  `clampMaxTokensToContext` (`@earendil-works/pi-ai` 1.7.0,
  `dist/api/simple-options.js`,
  lines 13 to 23) computes `room = model.contextWindow - input - margin`
  and returns the output cap from it,
  with `margin = Math.max(4096, ceil(input * 0.15))`.
  So the Pi that hands the request over already treats the window as holding both.

Two of the four members' published windows carry a documented meaning,
and they disagree with each other.
Reading a window therefore does not by itself tell a router what to compare it with.

The plugin's own README already states both halves of this,
and it was written before the runs that ended:

- "A member's window holds the request's input and its answer together,
  and the router compares only the input:"
- "No margin sits between that estimate and a member's window."

The first sentence is true of the Neuralwatt member and of Pi's own arithmetic,
and is not what Alibaba publishes for its model.
The second is a decision about estimates,
and it leaves the semantic gap in the first one untouched.

## The member that refuses below the window it publishes

The record's measurement:
Synthetic's member,
registered with a window of 524_288,
refused requests the router had counted at 513_994 and 519_384 input tokens,
while it had answered a request it reported as 514_915 prompt tokens two minutes before.
`opencode-go` answered a request of 518_872 tokens in the same minute.

What that means for a number that is read and never checked:

- A read window is an upper bound the owner is willing to advertise,
  not a promise that a particular request of that size will be accepted.
  The record's own words for the gap,
  as it now reads:
  "So what it can take as input is less than the window it publishes.
  What the published number counts is the provider's statement,
  and the provider does not state it for input alone.
  ...
  The reading that the answer's room counts against the same window is an inference,
  consistent with Pi's own `clampMaxTokensToContext` reserving output room out of `contextWindow`,
  and it is not measured".
  The record files that as an inference and not a measurement,
  and so does this page.
  The page first quoted an older draft of that sentence
  ("most likely because the answer's room counts against the same window"),
  which the record no longer holds.
- Pi's own margin is not 15% of the input at these sizes,
  which the page first said it was.
  `clampMaxTokensToContext` keeps the 15% only while it leaves at least 32,768 output tokens,
  and otherwise keeps the fixed 4,096
  (`@earendil-works/pi-ai` 1.7.0,
  `dist/api/simple-options.js` lines 3 to 21:
  `MIN_OUTPUT_WITH_RATIO_MARGIN = 32768`,
  `CONTEXT_SAFETY_TOKENS = 4096`,
  and the branch that drops the ratio).
  Measured against the installed release,
  at the three sizes the refusals carried,
  Pi asks Synthetic's member for 6,198 output tokens at 513,994 input tokens,
  808 at 519,384 and 1 at 523,810,
  so input plus request is 520,192,
  520,192 and 523,811 against a 524,288-token window,
  inside it every time
  (`package/pi-plugin/rate-limit-fallback/README.md`,
  "What the router knows of a request's size",
  measured 2026-11-30;
  the record's "What does not work",
  "Adding Pi's output cap to the admission comparison").
  Those numbers are why adding the output request to the comparison decides nothing:
  it admits exactly what the input alone admits.
- A handled refusal is the only evidence that is about this member and this request.
  A read number cannot stand in for it,
  so a design that only reads still meets the refusal the record describes,
  one request later at best.
- The refusal is also the only place a provider's own semantics show up as behaviour.
  Synthetic publishes no statement about input and answer sharing a window;
  its refusal is consistent with sharing,
  and with a dozen other explanations.
  A read cannot turn that into knowledge.
- Conclusion this page draws,
  and offers:
  reading is necessary but not sufficient.
  Whatever replaces each literal,
  the refusal path has to carry the run,
  which is what the decision already says.
  Reading changes how often the refusal path is used,
  not whether it works.

## What would replace each literal

Five designs,
each followed until its disqualifying problem shows.
They are not exclusive:
one of them has shipped since this page was written,
and the shape the evidence points at for the rest is a combination the questions at the end decide.
Read them in this order:
C is what the code does,
E is what two packages do and a recording is,
and A,
B and D are what a read could be.

### Option A: read the window from the provider's listing when the run starts

How it works:
at the moment a member is registered or refreshed,
read that provider's own model listing and take the member's own published window from it.
Neuralwatt and Qwen already have the transport for this,
Synthetic's package already does it,
OpenCode's endpoint needs no key.
Nothing is typed;
the value lives in memory.
Stores nothing for good.

Its disqualifying problem:
the number arrives with no meaning.
Reading gives a window and an output cap,
and nothing in either says whether the answer is counted inside the window
(Neuralwatt says it is,
Alibaba's page reads as if it is not),
so a router that reads and then compares input alone against it commits exactly the mistake the record describes,
with a fresher number.
Second,
for Qwen's plan the listing that our code reads carries ids and stamps only,
and the audit measured that on this very host from a session that requested it with a key
(`doc/audit/qwen-token-plan-individual-model-facts-2026-11-11.md`),
so the field this option needs is absent where the code reads.
Third,
a read at start adds one request per provider to every start,
which is the cost section's subject.

### Option B: read the window from Pi's own catalog

How it works:
the router already does this.
`memberLimitsReader` (`src/index.ts`,
line 130) reads the registry for the member's pair
and returns `{ contextWindow, maxTokens }`,
and the pool re-registers with it on `session_start`
(`src/index.ts` lines 348 to 366).
Pi's registry recomposes the whole provider list on each `getModels()` call
(`provider-composer.js` line 357 to 381),
so a window that changed inside a member's package arrives at the next read with no code change.
The literal it would replace is `PROVISIONAL_LIMITS`.

Stores nothing for good.
Costs no request:
the catalogs are already loaded.

Its disqualifying problem:
before a session starts there is no registry,
and Pi reads provider catalogs with no session in at least one path
(`--list-models`:
`dist/main.js` line 326 and lines 810 to 813,
 then `dist/cli/list-models.js` prints `context` and `max-out` for each model).
So the pre-bind catalog needs a number from somewhere,
and the only sources are Pi's own default,
a recording,
or nothing.
It also does not remove the typed number from the tree in the two members this repository does not register:
Pi's bundled `opencode-go.json` row and the third-party Synthetic table are somebody else's typed numbers,
and reading them is deferring,
not reading from the owner.

### Option C: learn the bound from the member's refusal, which is what shipped

How it works:
a refusal that names size is recognised at the member,
the same request is handed to the next member that can hold it,
and the size the member refused is recorded against that member for the session.
A later request is not sent to that member when its estimate is at or above the recorded bound,
and a smaller request still is.
Nothing is written at build time.
When no member can hold a request,
the pool raises a failure Pi reads as an overflow and the turn is asked again after a compaction.

This is not a design any more.
Merge `d4d72a0c5a` (2026-11-30T02:10:41-05:00) landed it:
`isSizeRefusal` in `src/rate-limit-evidence.ts`,
the handoff in `src/member-attempt.ts`,
`src/request-too-large.ts`,
`README.md` line 507 onward,
and the record's section "The plugin hands the refusal on and remembers the size (landed)".
Its own merge did not take effect until the main checkout's built file was rebuilt at 02:16:39,
which is a fact about how Pi loads a plugin and not about this design.
That gap closed the same night:
the launcher now brings the built files Pi loads up to the commit the main checkout stands at,
before it asks Pi whether it loads what the session's settings name
(`package/pi-shared/subagent-driver/README.md`,
"The built files Pi loads",
lines 162 to 190,
landed in `f0e0683b9c` at 2026-11-30T02:47:50-05:00).

Its costs,
which stand and are not a question:

- the first request of a session that outgrows a member pays that member's refusal,
  one round trip and a handoff;
- the refusal may arrive after Pi has already compacted;
- it depends on recognising the wording,
  which is nobody's published contract:
  `Context limit exceeded` is what this member says,
  and Pi 1.7.0's own list does not hold it
  (`@earendil-works/pi-ai` 1.7.0,
  `dist/utils/overflow.js`),
  which is why the plugin asks Pi's detector first and adds only a capture-backed wording;
- the learned size never widens while the session lives,
  reported in "What the session read into those words,
  and what has since shipped".

Why it is not a question:
the answer is the shipped behaviour,
which the owner can change but does not have to decide.
### Option D: leave the window unknown

How it works:
the pool advertises no window,
and Pi decides compaction from what remains.
Nothing is typed and nothing is read.

Its disqualifying problem:
Pi compacts on a threshold taken from the selected model's window,
so a window of zero makes it compact on any non-empty context
(`src/model-pools.ts` says exactly this beside the pair,
in the comment at lines 118 to 140).
What Pi does with a window it reads as absent is not measured here;
the page first said it "makes it compact never and then refuse at every member in turn",
which is a guess and is marked as one.
So this is not a design;
it is a description of what the code does today if the literal is deleted and nothing takes its place.

### Option E: keep a recorded copy of the owner's own words

How it works:
the checked-in snapshot stays and is served before any live read,
regenerated by the `refresh-snapshot` task in each listing package,
which fetches the provider's endpoint and rewrites the data files.

Its disqualifying problem:
a recording is stale by construction.
The Neuralwatt snapshot of 2026-10-22 no longer matches the endpoint:
read 2026-11-30T03:17:42-05:00,
the endpoint holds 24 entries where the snapshot holds 27;
`deepseek-v4-flash`,
`deepseek-v4-flash-flex`,
`deepseek-v4-flash-speed`,
`kimi-k3`,
`kimi-k3-fast` and `kimi-k3-flex` are gone,
and `kimi-k3.1-pro`,
`kimi-k3.1-pro-flex` and `mammoth-1` have arrived.
Every window the gone ids carried is now a number about nothing.
As a fallback while a live read is unavailable it is defensible;
as the source of a bound a router compares against it is the drift `OLR` exists to prevent.

### Is a recorded copy of a listing a typed number

Yes:
it is a number written into our tree,
and `OLR`'s "read at build time" branch is what can make it acceptable.
What separates the two recordings here is what produced them and what else reads them,
and that is the first of this page's picks in "What this page picked for itself,
with the veto open",
where the reason and the veto stand.
The short form:
a task that fetches the owner produced the Neuralwatt chunks and names its date,
a person extracted the Qwen facts table from Pi's catalog,
and because both are served before any live read,
the test that separates them is how each one got there.

### Literals in tests and stand-ins

Where a test's number is fine,
by `MGN`:

- it is the input that makes the behaviour reachable and the assertion names the same constant
  (`test-fixtures.ts` line 123,
  `verify-stand-in-members.ts` line 51);
- it is a boundary value chosen so it cannot be confused with a real one
  (`654_321`,
  `987_654`,
  `444_444`);
- it is derived from the relation under test,
  and the test says so.

Where a test repeats a number it should derive:

- `member-limits-fixture.ts` holds four real members' windows,
  two of which the shipped code also carries and two of which it does not
  (`member-limits-fixture.ts` is the only typed copy of Synthetic's and `opencode-go`'s windows here);
- `builtin-catalog.fixture.json` holds Pi's old catalog a second time;
- `model-retirement`'s 272_000 appears in a comment,
  a constant's docstring and a check line,
  so a change to the bundled window has three places to find.

A fix for the two rows that have a shipped table needs no new machinery:
the fixture can import the shipped constant,
as `model-selection`'s fixture already does.
The other two rows are the same question as every other copy of a number this tree does not produce,
which is Question 1.

## What each option costs a run

The costs here are what a run pays for each design.
C's costs are paid today,
by every session that meets a refusal for size;
the rest are what a run would pay from the day one is built.

### Start time

- A:
  one request per provider whose listing is read,
  plus the time the endpoint takes.
  Neuralwatt's and Qwen's listing reads already happen at mount and are bounded at
  10 seconds each (`NEURALWATT_LISTING_TIMEOUT_MS`,
  `QWEN_TOKEN_PLAN_INDIVIDUAL_LISTING_TIMEOUT_MS`),
  so the cost is the endpoint's latency inside a bound that already exists,
  and the route stands from the snapshot meanwhile.
- B:
  nothing.
- C:
  nothing at start;
  one refused request per member per session when it first happens.
- D:
  nothing.
- E:
  the `refresh-snapshot` task's own run,
  outside the run's start.

### A request to a provider at start

- A:
  yes,
  one per provider.
  Synthetic's and OpenCode's listings need no credential;
  Qwen's does;
  Neuralwatt's does not have to.
- B:
  no.
- C:
  no.
- D:
  no.
- E:
  no,
  if the recording is regenerated by a person or a task rather than by the run.

### With no network

- A:
  the live read fails and the catalog is whatever the package already serves:
  our snapshot for Neuralwatt and Qwen,
  the third-party table for Synthetic,
  Pi's bundled row for OpenCode.
  All four then carry typed numbers again,
  which is the second half of why A alone is not a fix.
- B:
  unchanged;
  the registry composes the same static catalog.
- C:
  unchanged;
  nothing is learned,
  and every member is tried.
- D:
  unchanged.
- E:
  unchanged,
  and this is the case E exists for.

### When the provider's listing is wrong

- A:
  the pool believes it.
  A window published larger than the service accepts produces exactly the record's failure,
  with the router's decision freshly justified;
  a window published smaller passes over members that could hold the request.
- B:
  the pool believes Pi's copy of it,
  which can be older than the listing.
- C:
  the member's own refusal corrects a wrong read for the rest of the session,
  which is the only one of these that gets more right over time.
- D:
  nothing to be wrong,
  nothing to be right.
- E:
  the pool believes the date on the recording.

### What none of them changes

Pi's compaction threshold is still taken from one member's window,
and the record's failure began with that:
Pi compacted against the member that answered,
after the run had already ended.

## The gate read of 2026-11-30, finding by finding

The read is kept whole beside this page,
at
`every-typed-limit-someone-else-owns-in-the-pi-packages-and-how-each-would-be-read-from-its-owner-evidence/gate-read-of-2026-11-30-a-second-pass-read.md`.
It was made by a reviewer on Claude Sonnet that did not write the page,
it calls itself a second-pass read,
unapproved and not final,
and it names seventeen findings,
of which it says six block asking the owner.
Its own page line numbers refer to the page as committed 2026-11-29T23:36:39-05:00,
so this section names a heading of the revised page rather than a line.

Each entry here gives the finding as this page reads it in one sentence,
whether it held when I read the lines it rests on,
the lines that decided,
and what changed.

### Finding 1: the fourth question's recommended option is measured as a no-op, and cannot reach the member that refused

The claim:
adding Pi's output cap to the admission comparison decides nothing,
because Pi derives the cap from the same window,
and it cannot help the member that refused because that provider states nothing about what its window counts.

Held:
yes,
on every part.
The measurement is in `package/pi-plugin/rate-limit-fallback/README.md`,
"What the router knows of a request's size" (line 483 onward),
made 2026-11-30 against the installed release:
at 513,994 input tokens Pi asks Synthetic's member for 6,198 output tokens,
at 519,384 for 808,
and at 523,810 for 1,
so input plus cap is 520,192,
520,192 and 523,811 against a 524,288-token window,
inside it every time.
The record says the same under "What does not work",
"Adding Pi's output cap to the admission comparison".
The margin in force at those sizes is the fixed 4,096,
not 15% of the input:
`clampMaxTokensToContext` keeps the ratio margin only while it leaves 32,768 output tokens
(`package/agent-harness-shared/advisor/node_modules/@earendil-works/pi-ai`,
`dist/api/simple-options.js` lines 3 to 21).
The only member whose provider documents the window as holding the answer is Neuralwatt,
which is the page's own statement in "What a published window counts,
where the provider says";
Synthetic publishes no such statement,
so for the member that refused the option reduced to input alone.
The premise that the router already holds Pi's cap was not found in the source:
`pi-coding-agent` 1.7.0's `dist/core/model-runtime.js` lines 519 to 526 clamps an `options.maxTokens`
only when one is present and never sets one,
and the cap is computed inside the member's own adapter.

Changed:
the question is withdrawn and its measurement stands in "Questions withdrawn,
and what answers them";
the paragraph that explained the gap with a 15% margin is replaced by the measured caps in
"The member that refuses below the window it publishes".

### Finding 2: the first question asks for what merge `d4d72a0c5a` already shipped

The claim:
the pool now remembers a member's size refusal for the session,
so the page's recommended option is the shipped behaviour.

Held:
yes.
`git merge-base --is-ancestor d4d72a0c5a HEAD` answers yes,
and the merge is dated 2026-11-30T02:10:41-05:00.
The record's section "The plugin hands the refusal on and remembers the size (landed)" gives the behaviour,
including the sentence the page needed:
"that size and larger are not asked of it again in the session".
`README.md` line 507 onward says the same in the package's own words,
and names the same limit at line 548,
"It holds for the session and never widens".
The sentence this page quoted as the README's is the record's line 320.

Changed:
"What the session read into those words,
and what has since shipped" now reports the shipped behaviour and the one tradeoff,
as a report rather than a question;
"Option C:
learn the bound from the member's refusal,
which is what shipped" replaces the option;
the question is withdrawn;
"What comes next" no longer starts from its answer.

### Finding 3: the second question's open facts are settled by files the page cites, and its recommended option would break the launch

The claim:
Pi resolves the pool's model before a session starts,
so registering the pool only at `session_start` would remove it from every writer launch;
the pool also refuses to dispatch before a bind,
so the zero-window hazard was already measured by the package's own code;
and the page treated Pi's default pair inconsistently between two sections.

Held:
yes,
on all four parts.
`package/pi-plugin/rate-limit-fallback/src/verify-held-model.ts` line 37 states it:
"`--provider=rate-limit-fallback --model=writer` resolves the model before `session_start`,
so the session holds the catalog entry the pool carried then".
`src/index.ts` holds the region titled "Register the provider before startup model selection" (lines 195 to 371),
and its dispatch rejects a request before a bind with
`PoolDispatchError('The rate-limit-fallback provider requires a started Pi session.')` (line 250).
`README.md` line 916 onward says a model captured in `--models` or `enabledModels` keeps the provisional pair,
the comment beside the pair names `--list-models` as what prints it (`src/model-pools.ts` line 131),
and the README records a run that printed it:
a 128K window and a 16.4K output before a session binds
(the paragraph at line 74 onward).
Only the pool's pair is held to Pi,
by `src/verify-provisional-limits.ts` through `src/verify-pi-session.ts`;
the four copies in the two listing packages have tests that compare each with itself.

Changed:
"The router's provisional window" now states the three settled facts and says what is left is a policy;
the asymmetry is in "Pi's schema defaults,
copied into two packages";
the bullet in "What this page did not determine" that this finding answered is gone;
the question is replaced by Question 1,
which is the policy question and not a fact question.

### Finding 4: the third question rests on a "live count" its provider contradicts, omits two recorded owner decisions, and names a row that does not exist

The claim:
five parts,
each about the driver's table or the question built on it.

Held:
yes,
on all five.
Neuralwatt's guide says `effective_concurrency` "does not reflect live shedding:
under fleet stress,
admission may temporarily enforce as low as `floor` while this field still reads the ceiling",
that "The burst ceiling is an upper bound,
not a guarantee",
and "Do not hard-code the burst number" (`https://docs.neuralwatt.com/guides/rate-limits.md`,
"Checking your current limit",
read 2026-11-30T03:08:40-05:00).
Its sample reading is a Standard account with `floor` 5 and `flex_floor` 7,
and reading four fields would give four answers.
The two owner decisions of 2026-11-19 are in the plugin's README:
"Read at refusal,
quota endpoints have separate extremely high rate limits" beside "Nothing is read on admission",
and "Refusal's number",
where a refusal's cap governs even below a published ceiling because "the published number is the plan's promise".
Synthetic has no row:
`pool-limits.ts` lines 301,
312 and 333 each say its member belongs to no pool of the table.
The 0 in the page's list is the owner's closure of a pool,
not a limit a provider set (`CLOSED_POOL_LIMIT`,
line 68).
And the table counts runs while `effective_concurrency` counts requests in flight.

Changed:
"The driver's pool table" is rewritten with its three new subsections,
and the question is now Question 2,
rewritten with the floors,
the guarantee and the decisions.

### Finding 5: the Qwen facts table has no question and no workable read, and the page leaves out the decision that made it

The claim:
four parts about the largest typed block on the list.

Held:
yes,
except the words "drift" and "no workable read",
which the second gate read corrected.
The audit the page cites measured the answer on 2026-11-11 from a session that requested those endpoints with a key:
"`GET /models` on both Token Plan `/compatible-mode/v1` endpoints returned the same 21 bare model ids with only `id`,
`created`,
`owned_by`,
`object`",
and no per-model metadata endpoint is documented on that host
(`doc/audit/qwen-token-plan-individual-model-facts-2026-11-11.md`,
"What the OpenAI-compatible surface returns").
The settled decision the page left out is in `doc/planning/qwen-token-plan-individual-provider.md`,
"Settled decisions",
"New for this provider":
a pi-ai catalog row wins,
known rows keep the builtin's numbers byte for byte,
and for this very family "the catalog row wins" over a documented 393,216.
Alibaba's page states Max Output Length 393216 for the family
(read 2026-11-30T03:08:36-05:00),
while the table holds `384_000` for two rows,
and models.dev holds `384000` as well
(read 2026-11-30T03:08:41-05:00),
so the one drift check the table has agrees with the table.
The `refresh-snapshot` task prints that drift and exits zero
(`mise.toml` lines 55 and 107 to 108).
There was no question.

Changed:
"The Qwen Token Plan facts table" is rewritten with four subsections and the measurement that would change it,
and the table is now Question 3;
the same audit evidence also replaces the page's "not verified here" in "Qwen Token Plan individual".
Read again against the second gate read,
two of this answer's sentences did not stand and are gone:
the pair 384,000 against 393,216 is not drift but a disagreement the 2026-11-11 decision recorded and settled,
and a workable read is on disk in the installed Pi catalog,
which reproduces twelve of the thirteen rows.
The section above says both,
with the measurement.

### Finding 6: entries have no proposed read and no question, and the budgets are never held to `LQM`

The claim:
nothing in the page replaces the goal reviewer's and the advisor's own reserves,
none of the five cites a measurement,
and the page applies `OLR` to numbers whose owner is us.

Held:
yes.
The five are `REVIEW_OUTPUT_TOKENS = 16_384`,
`REVIEW_FRAMING_TOKENS = 256` and `ESTIMATED_CHARACTERS_PER_TOKEN = 4`
(`package/pi-plugin/goal/src/constants.ts` lines 55,
60 and 65),
and `DEFAULT_MAX_ADVISOR_OUTPUT_TOKENS = 32_000` and `DEFAULT_CONTEXT_OVERHEAD_TOKENS = 256`
(`package/agent-harness-shared/advisor/src/constants.ts` lines 51 and 56).
Each docstring says what the number is for and nothing about why that value,
which is what `LQM` asks of a shipped limit.
The page's own sentence called a reserve "exactly what the owner's sentence rules out typing",
so the page could not tell a reader which rule governs.
`wallFactor` was not classified at all.

Changed:
"Budgets subtracted from someone else's window" gains the subsection "Who owns these five,
and which rule governs them",
the page's pick adds the `LQM` citations,
and `wallFactor` is classified in "The driver's pool table".
The question is Question 4.

### Finding 7: the list is not whole

The claim:
the search looked for token words only,
so limits counted in bytes,
characters,
minutes and milliseconds were missed,
and each of the ones it names is real.

Held:
yes.
Every entry the finding names exists at the line it names:
Ghostty's `256` bytes,
Node's `2_147_483_647` millisecond timer,
Pi's `50 * 1024` bytes and `2_000` lines copied into the truncate package,
the Qwen image block,
Alibaba's one minute and Neuralwatt's `max_delay_s: 60`,
Neuralwatt's poll interval,
and the Codex and Anthropic window lengths.
Pi exports both truncation ceilings
(`pi-coding-agent` 1.7.0 `dist/index.d.ts` line 26,
`dist/core/tools/truncate.js` lines 10 and 11),
and no test in the truncate package names either export,
which I measured with `rg` over the package.
The finding's own claim that Pi is a development dependency there holds.

Changed:
two passes are added to "How the list was searched,
and what the search cannot see",
with the control that had to find these four and did;
"Limits counted in bytes,
characters,
minutes and seconds" holds all of them;
the truncate ceilings are named there as the cheapest honest read on the list.

### Finding 8: exclusions the page chose contradict the owner's widening

The claim:
the poll interval was left out for the page's own convenience,
the retry counts were excluded as "the copy exact" while the same kind of copy was listed,
and `START_ATTEMPTS` was put with them although it copies nothing.

Held:
yes.
The decision record says the list "is widened to all of them" (lines 1803 to 1810).
`QUOTA_READ_INTERVAL_MS = 1_000` is `member-capacity.ts` line 162.
`MODEL_ERROR_RETRY_CAP = 3` and `MODEL_ERROR_RETRY_BASE_SECONDS = 2` are `driver-constants.ts` lines 204 and 222,
both "chosen to match" Pi's defaults,
and Pi 1.7.0 holds `maxRetries: 3` and `baseDelayMs: 2000` (`dist/core/settings-defaults.js` lines 18 to 20).
`START_ATTEMPTS` rests on a measurement of 1,936 finished runs (`driver-constants.ts` lines 120 to 129),
so it copies nothing.

Changed:
the poll interval and the three retry constants are in the list,
`START_ATTEMPTS` is separated from them with the reason,
and "Literals this page does not call limits,
and why" holds only what is genuinely not a limit.

### Finding 9: the headline count does not say what it counts

The claim:
the 108 counted only literals whose field or constant names a token limit,
so it holds recorded provider values and a documentation example,
and leaves out the pool counts,
the budgets and the usage thresholds it lists in the same section.

Held:
yes.
Re-run at 2026-11-30T03:14 by the rule the page now states,
the totals are 108 in 14 shipping files,
63 in 10 fixture files,
8 in 2 stand-in files,
128 in 36 test files,
4 in 2 verification files:
311 occurrences in 64 files,
300 of them nonzero.
The breakdown is exactly as the finding says,
and "the file's fourteenth literal" was a muddle.

Changed:
the opening paragraph of the list says what the 108 holds and what it leaves out,
and the sentence about the fourteenth literal is replaced.

### Finding 10: things are settled in the text that the owner did not decide, and one of them contradicts itself

The claim:
four parts,
about what the page presents as settled.

Held:
yes,
on all four.
The record gives "no fix types a window,
a margin or a reserve" and "a refusal for size is handed to the next member" under "What the session takes from that,
as the project's decision" (line 1725),
in a record marked unapproved and not final,
after the owner's words at line 1722.
"Stand-in's numbers are the test's own input" is in no rule and nowhere but this page:
`rg` over `AGENTS.md` and `doc/` finds it only in this page and in the gate read's quotation of it,
and `MGN` has no stand-in exception.
The three-part test for a recording contradicted the page's own text,
which said the Neuralwatt snapshot serves before any live read,
and that is criterion three.
And a hand-run task is not a build:
`neuralwatt-listing/mise.toml` has `refresh-snapshot` with `depends = ["build"]`,
so nothing in the build runs it,
and its last line asks a person to edit the date.

Changed:
the opening section is split into the owner's words,
the session's reading,
and this page's picks,
each with its reason and the veto open;
the recording pick,
the stand-in pick and the build-time pick are three of those;
"Is a recorded copy of a listing a typed number" now points at the pick and states no test of its own;
and the page's rule about a stand-in is deleted with the pick that replaces it.

### Finding 11: factual slips

The claim:
six statements in the page are wrong.

Held:
yes,
all six.
The Token Plan FAQ lists Pro as "6-8 Agents" and Standard as "3-4 Agents",
so a pool of 5 sits between tiers
(read 2026-11-30T03:08:40-05:00).
`src/advisor-client.ts` lines 253 to 272 clamps the request,
while `src/context.ts` lines 240 to 248 subtracts the configured `maxAdvisorOutputTokens`,
so the "route's number wins" claim was true of the request and false of the budget.
The evidence section's "fetched with `curl` ... on 2026-11-30" contradicted its own 2026-11-29 times.
The quoted record sentence is no longer in the record.
`options.maxTokens` and the 15% margin were the subject of Finding 1.
And "Question 2 is a code deletion either way" was false because its option C kept the code.

Changed:
each is corrected in place,
and the places are the Qwen owner section,
"Budgets subtracted from someone else's window",
Evidence,
"The member that refuses below the window it publishes",
and "What comes next".

### Finding 12: line citations to the fallback plugin are stale after merge `d4d72a0c5a`

The claim:
the plugin's source moved,
so the page's citations and its account of what the pool does are both out of date.

Held:
yes.
`PROVISIONAL_LIMITS` is now at `model-pools.ts` lines 141 to 144,
and the return of it at line 219;
`memberLimitsReader` is `index.ts` line 130 and the `session_start` handler is lines 348 to 366;
`memberWindow: physical.contextWindow` is `src/member-attempt.ts` line 166;
`dispatch-request.ts` fell to 228 lines;
the stand-in limits are at lines 42,
43,
51 and 52;
and `request-too-large.ts`,
`request-size.ts`,
`verify-provisional-limits.ts`,
`verify-size-refusal-arms.ts` and `member-attempt.ts` are new.

Changed:
the preamble says which commit the page describes;
the plugin's citations are refreshed;
"What the pool advertises,
what the run meets,
and what has changed since" replaces the page's pre-merge picture;
"Option C" is the shipped behaviour.

The sentence "every citation is refreshed" was false,
which the second gate read measured:
the stand-in limits still read lines 38 and 39 and 47 and 48 instead of 42,
43,
51 and 52,
`provider-composer.js` was cited at lines 380 to 383 instead of 355 to 370,
and the Synthetic package's row at lines 441 to 448 instead of 439 to 452.
All three are corrected in this revision,
and the second read's finding 9 lists the rest it found.

### Finding 13: the questions are not yet in a form an owner can answer cold

The claim:
no example,
jargon an owner who has not read the page does not have,
options not in rank order,
two complements offered as alternatives,
a bundle inside one option,
and a recommendation the page's own text called deferring.

Held:
yes,
on every part.
Question 5's recommended option changed no code and wrote a note,
and the page's own Option B text called reading Pi's copy "deferring,
not reading from the owner";
its options B and C could both be done;
Question 3's option A bundled two decisions;
Question 2's option C was the status the rule already forbids.

Changed:
the question set is rewritten.
Each question states the choice in plain words with a concrete example,
each option says how it works,
what it stores for good and what it gives up,
the options are listed best first with the reason for each adjacent pair,
no option bundles two decisions,
and nothing asks the owner to bless a note.
`opencode-go`'s row became a page pick with the veto open rather than a question,
and Synthetic's needs no question because its package already reads the provider at run time.

### Finding 14: questions a measurement could answer, or the record already answers

The claim:
question 4 was measured,
question 2 was one read of plugin text,
and question 3's inputs are one authenticated call away.

Held:
yes.
The record already held the measurement for question 4,
the plugin's own text settles question 2's cost,
and the account's `floor`,
`flex_floor` and `effective_concurrency` are one authenticated call,
which only the owner's session can make.

Changed:
question 4 is withdrawn with its measurement;
question 2's facts are stated with the plugin's text as their source;
and the reading this answer called one authenticated call away is now under "Waits on a reading",
where the package's live check that reads those endpoints is named for what it does and does not record;
and two authenticated readings are named as the first step of Questions 2 and 3 rather than as the owner's choice.
I did not run Pi with `--list-models`:
it loads the account's own configuration,
and I was told neither to print that nor to spend a provider's quota.

### Finding 15: the account's Pi configuration holds typed windows the page does not reconcile with the record

The claim:
the record says the account's Pi configuration holds no model with a typed window,
while five overrides name `contextWindow`.

Held:
yes,
as far as a count can show it.
`grep -c 'contextWindow' ~/.pi/agent/models.json` answers 5 in a file of 36 lines,
and no line names `deepseek-v4.1-flash`,
`kimi`,
`qwen4` or `claude`,
so none of the five touches the writer's members.
I printed the count and nothing else.
The record's sentence stands at line 1747 of the decision record.

Changed:
the search section says the five exist and that the count is all this page knows of them,
and Question 5 asks whether the rule is meant to reach them.

### Finding 16: the fixture is the only typed copy of two members' windows

The claim:
`member-limits-fixture.ts` holds Synthetic's and `opencode-go`'s windows,
which are in no shipping code here,
so the page's mend ("read the shipped table") is impossible for those two rows.

Held:
yes.
The fixture is at lines 31 to 50,
and the page's own sections say those two numbers come from a third-party package and from Pi's bundled catalog.

Changed:
the fixture bullet in "The list:
tests,
fixtures and stand-ins" separates the two rows that have a shipped table from the two that do not,
and puts the two under the same rule Question 1 decides.

### Finding 17: smaller wording points

The claim:
four wording points,
of which one says the Neuralwatt drift claim is right.

Held:
yes on the four,
and the drift claim reproduces:
read 2026-11-30T03:17:42-05:00,
the endpoint holds 24 entries where the snapshot holds 27,
with `deepseek-v4-flash`,
`deepseek-v4-flash-flex`,
`deepseek-v4-flash-speed`,
`kimi-k3`,
`kimi-k3-fast` and `kimi-k3-flex` gone and `kimi-k3.1-pro`,
`kimi-k3.1-pro-flex` and `mammoth-1` arrived.
Its remark about Synthetic's documentation is right too:
this page read the models page through a search engine's copy,
and that has not changed this round.
The quotas page is the one the page fetched directly and the finding's read agrees with it.

Changed:
Option D's unmeasured claim is marked as unmeasured;
"Five,
fewest first" is replaced by a sentence saying what is counted;
the drift date is now a measured time;
the Synthetic documentation source is named as the page names it,
with the review's finding recorded here as the reason a later round should fetch it directly.

### What the seventeen findings leave open

Nothing they name as blocking.
What they do not settle is the questions at the end,
which are the page's own subject and not the read's,
and the two readings under "Waits on a reading",
which no task in this repository makes.

## The second gate read of 2026-11-30, finding by finding

The read is kept whole beside this page,
at
`every-typed-limit-someone-else-owns-in-the-pi-packages-and-how-each-would-be-read-from-its-owner-evidence/second-gate-read-of-2026-11-30-a-second-pass-read.md`,
unchanged except for line breaks the linter asked for.
It was made by a Claude Sonnet session that did not write the page,
it calls itself a second pass and not an independent review,
and it names seventeen findings:
three it says block asking the owner,
nine to fix first,
and five minor.
Its page line numbers refer to the page as committed at `c10d194074`,
so this section names a heading of this page rather than a line.

Each entry gives the finding as this page reads it in one sentence,
whether it held when I read the lines it rests on,
the lines that decided,
and what changed.
Where a detail of a finding did not hold,
the entry says which.

### Second finding 1: the second question's recommended option has the driver act on a 429, and the question states the owner's decision wider than the record

The claim:
option A of the second question would have the driver lower a pool's run count from a cap a refusal names,
after the owner had already overturned exactly such a downgrade of this table,
and the question quotes the 2026-11-19 decision without the condition it was made under.

Held:
yes,
on every part.

- The owner overturned a refusal-driven downgrade of this table on 2026-11-11:
  "What is going on?
  Why did you downgrade everything to 6 and 7?",
  then "I've re-enabled auto-renew.
  Treat the prev Neuralwatt 429s void."
  (`doc/decision/pi-driver-and-provider-owner-answers-2026-11-09-to-2026-11-11.md` lines 36 to 43,
  and the same words in `package/pi-shared/subagent-driver/src/pool-limits.ts` lines 126 to 128).
  The refusal that downgrade followed named 6 of 6 slots in use while the subscription was in overage
  with auto-renew off (`pool-limits.ts` lines 103 to 105),
  which is the state the owner then declared void.
- A rule of lowering a row by one at each such ending was withdrawn in the file itself
  (`pool-limits.ts` lines 248 to 250),
  and the page never mentioned either record.
- The 2026-11-19 decision reads,
  in the plugin's README,
  "If a 429 names that exception and reports a lower concurrency,
  the cap that refusal reports governs until the period ends or a quota read confirms the exception
  cleared" (`package/pi-plugin/rate-limit-fallback/README.md` lines 819 to 831),
  where "that exception" is the pay-as-you-go limit during overage with auto-renew off
  (lines 814 to 818),
  and the same paragraph ends "The program does not hard-code the historical cap or extrapolate it to
  another provider or lane."
  The page quoted the middle of it as a general rule and dropped the condition,
  the end and the bar on extrapolation.
- A 429 is Pi's to answer rather than the driver's:
  the driver's README says "a 429 is Pi's" and quotes the owner's 2026-11-11 words
  (`package/pi-shared/subagent-driver/README.md` lines 2795 to 2804),
  and the classifier's module doc says "A 429 in any form is not the driver's to answer"
  (`src/retries-of-a-model-error.ts` line 24).
  Those settle who retries,
  and they are why option A's second reader of a 429 had to be named.
- The per-command setting the finding says is not named is `PI_RUNS_POOL_LIMITS`
  (`pool-limits.ts` lines 354 to 362),
  used by `src/start-a-batch-in-its-own-unit.ts`.
  It is now named in "The driver's pool table".

What changed:
the second question is asked about the one thing that is open,
whether anything may lower a row because a refusal named a smaller cap at all,
with the 2026-11-11 voiding,
the withdrawn rule,
the 2026-11-19 decision with its condition and end,
and "a 429 is Pi's" all stated;
the labels the option bundled are now a page change nobody has to decide;
the reader of the 429 and its lifetime are stated for the option that needs them;
which runs it touches is stated (in a writer run the router hands a 429 to the next member,
so the cost falls on runs pinned to one provider);
and the option that reads Neuralwatt's own numbers at launch is out of the question and under "Waits on a reading",
because the reading it needs is not one this repository's tasks make.

### Second finding 2: the third question's heading recommends what its ranking refuses, and the ranking waits on a call nobody made

The claim:
the heading said "recommended unless the account's key cannot call Model Studio's list" while the
ranking made that option the answer exactly when the key cannot,
the options were listed against the page's own best-first rule,
and both candidate readings were unmade.

Held:
yes.
The heading and the ranking said opposite things about the same option,
a reader had two rankings and no way to choose,
and the page's own "What comes next" said two readings should be made before the question was put.

What changed:
the third question is rebuilt on a read that is already on disk,
so it has one ranking with no condition;
the Model Studio option moved to "Waits on a reading" with what it needs and what it would settle;
and the two candidate readings are no longer conditions of a question.
Only one reading was made this round,
and it is the repository's own task,
named in "Waits on a reading".

### Second finding 3: the third question rests on a "drift" the 2026-11-11 decision recorded, recommends a check that cannot see it, and says no workable read exists when one is on disk

The claim:
four parts about the Qwen facts table.

Held:
yes,
on all four.

- It is not drift.
  The settled decision records the pair:
  "the research report documents 393,216 max output for the `deepseek-v4.1-flash` family while pi-ai's
  sibling catalog records 384,000;
  the catalog row wins" (`doc/planning/qwen-token-plan-individual-provider.md` lines 263 to 267),
  and the table's own header says the same at lines 28 to 30.
  The audit recorded Alibaba's 393216 on 2026-11-11
  (`doc/audit/qwen-token-plan-individual-model-facts-2026-11-11.md` lines 324 to 332).
- The check the page recommended cannot see the one disagreement that exists:
  it compares with the models.dev slice,
  which holds 384000 for both DeepSeek V4.1 Flash rows
  (read 2026-11-30T03:08:41-05:00),
  and it lives in `refresh-snapshot`,
  which throws without the account's Qwen key
  (`package/agent-harness-shared/qwen-token-plan-individual-listing/mise.toml` lines 57 to 60),
  rewrites `src/snapshot.ts` (line 172),
  prints its drift and exits zero (lines 105 to 116),
  and is called by no task and no gate (the package's `buildAndTest` is lines 34 and 35).
- A workable read is on disk:
  the installed `@earendil-works/pi-ai` 1.7.0 catalog,
  which reproduces twelve of the table's thirteen rows in both numbers and has no `qwen4-max-preview` row,
  measured at 2026-11-30T04:42:53-05:00 and stated row by row in "The read on disk:
  the installed Pi catalog reproduces twelve of the rows".
- On 384,000 against 393,216 the reading the finding offers is right and is an inference:
  Alibaba's own prose says "up to 384K-token maximum output" beside 393216 in its limits table,
  and 384 times 1024 is 393,216,
  so the two are one figure rounded two ways,
  with which one a catalog writer used unchecked against Pi's source.
  The page marks it an inference and does not decide it.
- The third answer the finding says is missing is now the first option:
  generate the twelve rows from the installed catalog,
  which honours the 2026-11-11 decision and the rule's build-time allowance,
  leaves one documented row typed,
  and needs no credential.
  Its cost,
  that it defers to Pi rather than to Alibaba and couples a harness-neutral package to Pi,
  is stated in the option.

What changed:
"The Qwen Token Plan facts table" is rewritten,
the third question is rebuilt on the installed catalog,
and the page says what the hand-run check can and cannot see.

### Second finding 4: the fourth question does not look for the records that give each reserve's origin, and asks an owner question about a defect

The claim:
five parts about the budgets.

Held:
yes,
on every part.

- The origins are recorded:
  the goal's three constants are copies of the advisor's calculation by decision
  (`doc/planning/pi-goal-stop-hook.md` lines 643 to 656),
  and the advisor's 32,000 replaced 16,384 after a Kimi K3 call ended on `stopReason: "length"`
  because reasoning spent 15,664 of the 16,384 output tokens before any answer
  (`doc/troubleshooting/pi-advisor-reasoning-output-exhaustion.md`,
  "Resolution and remaining work").
  "None of the five has one" was true of a citation beside the value and false of a record of its origin.
- The page's own working decision names reserves:
  "no fix types a window,
  a margin or a reserve"
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md` line 1728),
  and the question did not tell the owner that.
- The clamped request against the unclamped budget is a defect in code we own
  (`advisor-client.ts` lines 253 to 270 clamp the request;
  `context.ts` lines 240 to 248 subtract the configured 32,000),
  so it is work,
  not a choice.
- The five constants have three different kinds of owner and one question asked all of them,
  while the ratio was decided separately.

What changed:
"Where each of these numbers came from" cites both records;
the defect is stated as work for a later round;
the ratio is inside the question rather than beside it;
and the examples no longer use an unmeasured verdict length.

### Second finding 5: the first question bundles three more decisions, settles notes as reads, and misdescribes two things

The claim:
four parts about the first question and its tail.

Held:
yes,
on all four.

- The tail carried the truncate ceilings,
  the `opencode-go` row,
  and Ghostty's and Node's maxima,
  as if one answer about five copies also decided those.
- The reach list omitted the driver's three retry copies and the Qwen image block.
- The check that holds the pool's pair to Pi is not a unit test:
  it runs from `src/verify-pi-session.ts` under the package's `verify:extension` task
  (`package/pi-plugin/rate-limit-fallback/mise.toml` lines 35 to 37),
  so "four more tests" and "the test run fails in four packages" misdescribed both the task and the count:
  the four unchecked copies sit in two packages.
- Not every copy is held equal to Pi's in the same sense,
  because twelve entries of the Neuralwatt snapshot publish no output cap,
  `listing.ts` lines 476 to 483 leave `maxTokens` unset for them,
  and `projection.ts` lines 155 and 156 serve Pi's 16,384 where the owner defines the absence.
  On today's live list eight entries publish no cap:
  six of the snapshot's twelve and two ids the snapshot never held,
  measured at 2026-11-30T04:45:06-05:00.

What changed:
the first question asks about the five copies only;
the tail's three decisions are page picks with the veto open,
or are stated;
the task that runs the check is named;
and the models that publish no cap are a statement plus a pick of this page.

### Second finding 6: the second question's third option is mischaracterised, its example conflates two numbers, and its ranking rests on fidelity and cost

The claim:
five parts about that option and the ranking.

Held:
yes,
on every part.

- The guide's own word for `flex_floor` is "the concurrency enforced for flex-lane (low-priority)
  requests" (`https://docs.neuralwatt.com/guides/rate-limits.md`,
  "Checking your current limit",
  quoted in the read's own captured page),
  and the page had cited the field list and not that sentence.
- The sample reading of `flex_floor` 7 is another account's row,
  while the 7 this table once carried was a cap a refusal named,
  which is a different number from a different source.
- "changes nothing you decided" is fidelity to the incumbent and "puts a credential in the driver" is a cost;
  rule `RBE` says neither ranks an option.
- The labels were a documentation change bundled into an option that also decided something else.

What changed:
the `flex_floor` sentence is quoted in "What Neuralwatt publishes,
and what it guarantees";
the example is gone with the option,
which now waits on a reading;
the labels are a page change;
and the rebuilt question ranks its two options by what each delivers.
The pair the finding calls complements cannot be offered together while the reading waits,
and "Waits on a reading" says so.

### Second finding 7: the page's veto-open picks are not where the owner answers, and one omits the decision it would overturn

The claim:
five picks decided the status of the two largest typed blocks,
the stand-ins and the `opencode-go` row,
none was among the questions,
and the recording pick did not cite the settled decision that adopted its shape.

Held:
yes.
The two largest blocks are the 69 Neuralwatt values and the 26 Qwen facts values,
and a veto a reader has to find in prose is not the question tool's,
which rules `QGR` and `UQT` ask for.

What changed:
the status of a recording is Question 6,
which cites the adopted shape,
"Snapshot first,
bounded live fetch,
zero serviceable models keeps the snapshot" (`doc/planning/qwen-token-plan-individual-provider.md` lines 174 to 176);
the status of the Qwen table is Question 3;
the picks that remain say in one line each that they are picks and not rules,
and the body no longer uses the stand-in exemption as if it were a rule.

### Second finding 8: list entries still have no proposed read and no question, and the poll interval is misread against `OLR`

The claim:
three parts about the list's dispositions.

Held:
yes.
`QUOTA_READ_INTERVAL_MS` was called "a number read from its owner and written down,
which is what `OLR` asks",
while by the page's own standard a number written down from a document is a typed copy,
because the guide's sentence has no machine form;
the retry constants,
the Qwen image block,
the two 60,000 waits and the hold had neither a read nor a question;
and Ghostty and Node were settled by a note the page decided.
The third retry constant copies `retry.maxAgentDelayMs`,
which `@earendil-works/pi-ai/utils/retry` exports as `DEFAULT_MAX_AGENT_RETRY_DELAY_MS`,
and the page had cited `provider.maxRetryDelayMs`,
another setting.

What changed:
one disposition per entry,
in "What this page picked for itself,
with the veto open" or in the entry's own paragraph:
a check against Pi's export for the truncate ceilings and the retry max delay,
a cited note where no machine form exists (Ghostty,
Node's timer,
the two provider waits,
the Codex window labels),
and a check that reads the installed settings defaults for the two retry constants Pi does not export.
None of those is a read,
and each says so.

### Second finding 9: citations in owner-facing text are wrong, and the revision said every citation was refreshed

The claim:
five citations and one date,
against the page's claim that every citation was refreshed.

Held:
yes,
on all six.

- The installed `provider-composer.js` lines 380 to 383 are the body of `streamWith`;
  the order the page says they prove is lines 355 to 370.
- The stand-in limits are at lines 42,
  43,
  51 and 52,
  not 38,
  39,
  47 and 48,
  which the page's own first-read finding 12 already gave.
- The sentence "The learned size is per session and never widens while the session lives" is the
  troubleshooting record's line 320;
  the README's own words are "It holds for the session and never widens" (line 548).
- `41e87033c7` is the earlier commit and reached `main` later,
  with merge `e0dbf4d325` (2026-11-30T02:43:19-05:00),
  after `d4d72a0c5a` (02:10:41).
- The Synthetic package's fallback row is lines 439 to 452,
  the window at 450 and the cap at 451,
  not 441 to 448.
- The page's stated revision time,
  2026-11-30T03:11:36-05:00,
  was earlier than reads the page itself
  cites at 03:14 and 03:17:42-05:00 and earlier than its last commit at 03:30:33-05:00.

What changed:
each citation is re-pinned against the file at the commit named in the preamble;
the commit's landing is stated as it happened;
the revision time is the time of this revision;
and the first-read answer that claimed every citation refreshed says which were not.

### Second finding 10: the third question's Model Studio option omits what the read needs

The claim:
the option asked only whether "the account's key" can call Model Studio's list,
while the audit records a per-region host carrying a workspace id and a key from the Model Studio console,
and that Token Plan and pay-as-you-go keys are not interchangeable.

Held:
yes.
The audit says the request URL is per region and carries a workspace id
(`doc/audit/qwen-token-plan-individual-model-facts-2026-11-11.md` lines 61 to 67),
that it authenticates with a key from the Model Studio console,
and that the two key kinds "are separate and cannot be used interchangeably" (lines 186 to 191),
with a Token Plan `sk-sp-` key's right to call it unknown.

What changed:
the Model Studio read is not an option any more;
it is under "Waits on a reading",
where the workspace id,
the region and the key kind are named,
with what it would settle and which question waits on it.

### Second finding 11: the fifth question asserts the owner's own act, and uses the wrong lines

The claim:
"these are your own hand edits" was asserted rather than shown,
the count of overrides was an inference from a key,
and the composer lines were wrong.

Held:
yes.
Nothing in this repository writes the account's file;
the model-retirement package writes overrides only into a disposable host.
The count of lines naming `contextWindow` is measurable,
and calling them overrides is an inference from the key.

What changed:
the question says which lines match and that they look like overrides,
and leaves the owner to confirm they are hand edits;
the composer lines are 355 to 370.

### Second finding 12: the recommended answers keep typed numbers in four of five questions, and the reasons lean on cost

The claim:
a pattern rather than one defect,
with lenient readings recommended and strict readings second,
and several ranking reasons about cost or disruption.

Held:
yes as a pattern,
with one correction of emphasis.
Some of the recommended options do keep a typed number,
and that is deliberate where the number's owner is the owner answering the question:
the pool rows are the owner's own scheduling numbers,
the account's overrides are the owner's own acts,
and the reserves are ours with a record of origin behind each.
The correction is that the page's first revision also ranked on cost,
and the new set states cost as a cost and ranks by what each option delivers.

What changed:
the rebuilt questions' rankings give a delivery reason for each adjacent pair;
two lenient recommendations are left (the account's overrides and the recording),
and both say what they give up in what the owner loses,
not in what the work costs.

### Second finding 13: one README line number is off

The claim:
the page said "the paragraph at line 501 onward" in one place and 507 elsewhere.

Held:
yes.
README line 507 starts "What is kept is a size a member itself refused".

What changed:
the one place says 507.

### Second finding 14: Synthetic's fallback row and its documentation host

The claim:
the fallback row is at lines 439 to 452,
and the documentation host `docs.synthetic.new` does not resolve from this machine.

Held:
yes on the lines.
On the host,
the page already says it read that page through a search engine's copy rather than fetching it,
and this round did not fetch it either;
the review's own attempt failed with curl exit 6.

What changed:
the lines are corrected;
the Evidence section keeps saying the page was read through a search-engine copy,
and now says the second read could not reach the host either,
so a later round should fetch the quotas page's sibling directly.

### Second finding 15: wording and headings

The claim:
the heading over the Pi defaults said two packages where the text says three,
the inventory's pass was numbered wrong,
the endpoint re-read count was wrong,
and the counting script was deleted so the counts cannot be re-run.

Held:
yes,
on all four.

What changed:
the heading says three packages,
the pass number is corrected,
the count of endpoints read again is three,
and "The counts,
measured" carries the exact identifier list the inventory searches,
so a reader re-runs the count from the page rather than from a deleted script.

### Second finding 16: the code comment the page corrected is still wrong in the code

The claim:
`pool-limits.ts` still says five "stays as a number inside what the largest tier is recommended",
and five is below the tier's 6 to 8.

Held:
yes.
The comment stands at `pool-limits.ts` line 247.

What changed:
"The driver's pool table" says the code's sentence is wrong and that the round which next changes the driver fixes it;
this page changes no code.

### Second finding 17: quoted-line coverage

The claim:
the words "Synthetic's member belongs to no pool of this table" stand at line 312 only,
while the page cited lines 301,
312 and 333 for them.

Held:
yes.
Lines 301 and 333 say the same in other words.

What changed:
the quotation is cited to line 312 and the other two are described as saying the same.

### What the second read's seventeen findings leave open

Nothing it names as blocking,
once these changes are made.
It does not settle the questions at the end,
which are the page's own subject,
and it could not make the two readings the page wanted before asking,
which is why one of them is now a question's missing input rather than a condition on a question.

The read's own "What is sound" and its three checks were weighed too,
and this page keeps the distinctions it found right:
runs against requests in flight,
the zero as a closure,
Synthetic having no row,
Neuralwatt guaranteeing a floor and not a ceiling,
and the plan's 5 sitting between tiers.
Its "The seventeen first findings" list is answered where it disagrees with the first read:
first findings 5 and 12 do not stand as worded,
and the first-read answers say why.

## Questions withdrawn, and what answers them

- The first question of the first revision,
  "does the pool remember a member's size refusal,
  and for how long":
  withdrawn.
  Merge `d4d72a0c5a` (2026-11-30T02:10:41-05:00) shipped the remembering for the session,
  and the record's section "The plugin hands the refusal on and remembers the size (landed)" and
  `README.md` line 507 onward state it.
  What is left is one tradeoff,
  reported in "What the session read into those words,
  and what has since shipped",
  not asked:
  a learned size never lapses inside a session.
- The second question of the first revision,
  "what the pool advertises before a session binds":
  withdrawn as a question of fact.
  Pi resolves `--provider=rate-limit-fallback --model=writer` before `session_start`
  (`src/verify-held-model.ts` line 37 onward),
  the pool refuses to dispatch before a bind (`PoolDispatchError`,
  `src/index.ts` line 250),
  and `--list-models` prints the provisional pair,
  which the package's README records as measured:
  `pi --list-models rate-limit-fallback` listed a 128K window and a 16.4K output before a session binds
  (`README.md`,
  the paragraph at line 74 onward),
  and the comment beside the pair names `--list-models` as what prints it
  (`src/model-pools.ts` line 131).
  What was left of it is the first question of this revision,
  which is a policy and not a fact.
- The third question of the first revision,
  "how the pool's run counts are read":
  withdrawn and replaced by this revision's second question,
  because its facts were wrong:
  Neuralwatt guarantees a floor and not a ceiling,
  its `effective_concurrency` is not live,
  Synthetic has no row,
  the 0 is a closure,
  and the owner's 2026-11-19 decision is narrower than the page put it.
- The fourth question of the first revision,
  "what the router compares a window with":
  withdrawn.
  Adding Pi's output cap to the comparison was measured on 2026-11-30 and decides nothing:
  at 513,994 input tokens the cap is 6,198,
  at 519,384 it is 808 and at 523,810 it is 1,
  so input plus cap is 520,192,
  520,192 and 523,811 against a 524,288-token window,
  inside it every time
  (`README.md`,
  "What the router knows of a request's size";
  the record's "What does not work").
  The handoff and the learned size already answer a refusal below a published window,
  and what Synthetic's `context_length` counts is Synthetic's to state.
- The fifth question of the first revision,
  "where the two members this repository does not register keep their windows":
  withdrawn,
  split into a page pick and a statement.
  Synthetic's package reads Synthetic's own list at run time and its table serves only when that read fails,
  so nothing is asked about it.
  `opencode-go`'s row is the page's pick:
  keep Pi's row and add a check against OpenCode's own list,
  with the veto open,
  in "What this page picked for itself,
  with the veto open".
  Reading Pi's copy is still deferring rather than reading from the owner,
  which is why the pick adds the owner's own list as the number a check holds it to.
- The first question's tail from the first revision,
  which carried the truncate ceilings,
  the `opencode-go` row and the notes for Ghostty and Node:
  withdrawn as part of that question,
  which the second read is right to say it did not belong to.
  Each is now its own page pick with the veto open,
  and the picks section says what each reads or checks and what it gives up.
- The second question's third option from the first revision,
  "read Neuralwatt's published floors at each launch":
  withdrawn from the question.
  The reading it needs is this account's own numbers,
  and no task in this repository prints them,
  so it waits,
  with what it would settle,
  under "Waits on a reading".
- The third question's second option from the first revision,
  "generate the rows from Model Studio's model list at build time":
  withdrawn from the question for the same reason,
  with its workspace id,
  region and key kind named under "Waits on a reading".
- The fourth question's second half,
  the advisor's context budget subtracting its configured output reserve while its request is clamped to the route's:
  withdrawn as a question.
  It is a defect in code we own (rule `WDQ`),
  and the fix is the work of a later round,
  not a choice for the owner.

## Waits on a reading

Two readings would settle an option the questions no longer offer.
Neither is made,
and neither is a question for the owner:
each is a read that no task in this repository performs,
and this round writes no task and calls no provider by hand.

### This account's own Neuralwatt rate-limit numbers

What is missing:
`GET https://api.neuralwatt.com/v1/rate_limits` for this account,
which returns `floor`,
`flex_floor`,
`burst_ceiling` and `effective_concurrency` per model.
The plugin already calls it at a refusal (`src/quota-endpoints.ts`),
and the driver would need the account's key to call it at a start.

What exists instead:
the package's live check,
`mise run //package/pi-plugin/rate-limit-fallback:verify:quota-deadline`,
which reads every pool member's quota endpoint once per round under the shipped deadline and records the member,
the round,
the milliseconds and how the read ended.
Run once from this worktree at 2026-11-30T04:44:58-05:00,
it answered every member that publishes an endpoint inside the 2,000 ms deadline:
Synthetic's 97,
43 and 40 ms,
Neuralwatt's 597,
93 and 166 ms,
no request for the qwen plan or `opencode-go` because neither publishes one,
and the control abandoned at the deadline.
So the endpoints answer for this account,
and the check records no number they return,
which is why it cannot settle the option.

What it would settle:
whether the flex rows should give way to the number Neuralwatt enforces for this account,
which is the third option withdrawn from the second question.
Until it is read,
the page says what the guide says of the fields,
that this account's own values are unknown,
and that the flex rows are 20 because the owner said 22 minus 2.

### Alibaba's own model list for the Token Plan ids

What is missing:
`GET https://{WorkspaceId}.ap-southeast-1.maas.aliyuncs.com/api/v1/models`,
or its sibling in another region,
with a key from the Model Studio console.
The audit records the host shape and the workspace id
(`doc/audit/qwen-token-plan-individual-model-facts-2026-11-11.md` lines 61 to 67),
that the two key kinds cannot be used interchangeably (lines 186 to 191),
and that whether a Token Plan `sk-sp-` key may call it at all is unknown.
No task in this repository makes that call;
the Qwen package's `refresh-snapshot` reads the Token Plan listing,
which returns ids and stamps only.

What it would settle:
whether the facts table's thirteen rows can be generated from the owner's own list,
which would be a third option to the third question,
and whether that list carries a row for `qwen4-max-preview`,
the table's one documented row and the one the installed catalog does not hold.
Until it is read,
the third question offers only the two options that need no credential.

## What this page did not determine

- Nothing about the printed column:
  the plugin's README records a run that printed it.
  What this page did not do is run it again,
  because Pi loads this account's configuration and may read provider catalogs,
  and this round was told neither to print that configuration nor to spend a provider's quota.
  So the reading that stands here is the package's own recorded measurement,
  not one of mine.
- This account's own Neuralwatt numbers.
  They are one read away and no task here prints them;
  what is missing,
  what exists instead and what it would settle are under "Waits on a reading".
  Nothing here rests on a number this page did not read,
  and nothing here says what those numbers are.
- Whether this account's Token Plan key may call Model Studio's `GET /api/v1/models`.
  The 2026-11-11 audit records it as unknown,
  the documentation says the two key kinds are not interchangeable,
  and the reading waits;
  "Waits on a reading" says what it would settle.
- What Pi composes for an extension model that declares no `maxTokens`.
  Neuralwatt publishes no output cap for eight of its twenty-four live entries,
  the plugin serves Pi's 16,384 for them,
  and whether Pi would treat an extension model with no cap at all as having none was not measured.
  The pick in "What this page picked for itself,
  with the veto open" keeps the present behaviour
  because a change would rest on that guess.
- The plan tier this account holds.
  The pool's 5 for the qwen model sits between the published tiers rather than inside one,
  and the repository holds no tier.
- Whether Synthetic's window holds the answer.
  Its refusal is consistent with it and with other explanations,
  and its documentation states no relation between `context_length` and `max_output_length`.
  The record's reading stays an inference,
  and this page keeps it one.
- How a run's requests map onto a provider's concurrency.
  The driver's table counts runs and Neuralwatt counts requests in flight,
  and nothing here measures how many requests one run holds at once.
  That gap is why the second question's second option states the conversion as work it needs,
  rather than assuming one run is one request.
- What the third-party Synthetic package does when its read succeeds but the model is absent.
  I read its fallback path and its live path,
  and a model missing from a successful read is simply not registered,
  but I did not run it.
- What the refused requests carried as `max_tokens`.
  `src/member-attempt-options.ts` lines 62 to 67 bound the cap by the member's own,
  and the measured caps in "The member that refuses below the window it publishes" are what Pi computes at those sizes,
  but which number each refused request carried is not in the files read.

## The counts, measured

- The inventory's rule is in "How the list was searched,
  and what the search cannot see",
  and its names are these twelve,
  matched as a field or a constant assigned a numeric literal:
  `contextWindow`,
  `maxTokens`,
  `max_context_length`,
  `max_output_tokens`,
  `max_model_len`,
  `context_length`,
  `max_output_length`,
  `PI_SCHEMA_DEFAULT_CONTEXT_WINDOW`,
  `PI_SCHEMA_DEFAULT_MAX_TOKENS`,
  `QWEN_TOKEN_PLAN_DEFAULT_CONTEXT_WINDOW`,
  `QWEN_TOKEN_PLAN_DEFAULT_MAX_TOKENS` and `OVERRIDDEN_CONTEXT_WINDOW`,
  over `.ts`,
  `.tsx` and `.json` with `node_modules` and `dist` skipped,
  each hit sorted by its path into shipping code,
  test,
  fixture,
  stand-in or verification driver.
  Run at 2026-11-30T03:14 by a script the first round of this page kept in its own scratch,
  which is gone,
  it gave 108 token-limit literals in 14 shipping files (106 nonzero),
  128 in 36 test files,
  63 in 10 fixture files,
  8 in 2 stand-in files,
  4 in 2 verification files:
  311 occurrences in 64 files,
  300 of them nonzero.
  The page first printed 6 and 309 and 298,
  which was the tree before the fallback plugin's size-refusal arms.
  A reader re-running the names without the classifier gets a larger count,
  most of it in tests:
  this round's check of the assignment pattern without it gave 268 lines,
  which is why the classifier is part of the rule and not an afterthought.
- The broad pass,
  `rg --line-number --no-heading --glob '*.ts' --glob '*.tsx' --glob '*.json' --glob '!**/node_modules/**'
  --glob '!**/dist/**' -e '<the seven identifiers>' package/pi-plugin package/pi-shared
  package/agent-harness-shared | wc --lines`,
  gives 586 lines in 103 files,
  and `cut -d: -f1 | sort -u | wc --lines` gives the file count.
  Both reproduce at 2026-11-30T04:52:54-05:00,
  which is this round's control that the tree has not moved under the page.
- The same seven identifiers over `.toml` give 2 lines,
  both field names inside the Qwen drift check (`mise.toml` lines 107 and 108),
  and that reproduces too.
- The fifth pass:
  153 lines for the top-level constants and 11 for the object fields,
  with Ghostty's `256`,
  Node's `2_147_483_647`,
  the truncate package's two ceilings and the Qwen image block all present in the output.
- The Neuralwatt snapshot's field counts:
  `rg -o 'max_context_length' ... | wc -l` gives 27,
  `rg -o 'max_model_len' ... | wc -l` gives 27,
  `rg -o 'max_output_tokens' ... | wc -l` gives 15,
  so twelve of its twenty-seven entries carry no output cap.
- The Neuralwatt drift:
  24 live ids at 2026-11-30T04:45:06-05:00 against 27 recorded,
  six gone and three arrived,
  by comparing the endpoint's ids with `rg -o "id: '[^']+'"` over the snapshot chunks.
- The live Neuralwatt entries with no published output cap:
  8 of the 24 at the same reading,
  six of them ids the snapshot holds and two the snapshot never held.
- The Qwen table against the installed Pi catalog:
  thirteen catalog models and thirteen table chat rows,
  twelve equal in both numbers,
  `qwen4-max-preview` absent and `qwen4-max` at 1,000,000 and 262,144 present,
  from the script this round kept beside its report.
- The live quota-deadline check:
  every member with an endpoint answered inside the 2,000 ms deadline (Synthetic 97,
  43 and 40 ms,
  Neuralwatt 597,
  93 and 166 ms),
  the two without an endpoint sent no request,
  and the control was abandoned at the deadline,
  measured 2026-11-30T04:44:58-05:00.
- The four members' windows:
  read from the files named in each member's section.
- The account's Pi configuration:
  `grep -c 'contextWindow' ~/.pi/agent/models.json` answers 5,
  `grep -c '' ~/.pi/agent/models.json` answers 36 lines,
  of which `grep -c modelOverrides` answers 2,
  and no line names one of the writer's members.
  No value was printed.

## Evidence: every source read, with the date

Provider endpoints,
fetched with `curl` from the worktree.
The page's first round read three of them on 2026-11-29,
the revision of 2026-11-30 read three of them again,
and the round that answered the second read read one again:

- `GET https://api.neuralwatt.com/v1/models`,
  2026-11-30T04:45:06-05:00,
  HTTP 200,
  24 entries,
  8 of them with no published output cap.
  The revision before read the same endpoint at 2026-11-30T03:17:42-05:00 and got 24 as well,
  and the first round got 24 at 2026-11-29T23:17:54-05:00.
- `GET https://opencode.ai/inference/go/v1/models`,
  2026-11-30T03:08:41-05:00,
  HTTP 200,
  `limit.context` 1000000 and `limit.output` 384000 for `deepseek-v4.1-flash`.
- `GET https://models.dev/experimental/v2.0/api.json`,
  2026-11-30T03:08:41-05:00,
  HTTP 200,
  331 providers,
  and its `alibaba-token-plan` slice holds 31 models with `limit.output` 384000 for both DeepSeek V4.1
  Flash rows and 393216 for `qwen4-max-preview`.
- `GET https://api.synthetic.new/openai/v1/models`,
  2026-11-29T23:18:22-05:00,
  HTTP 200,
  13 entries.

Provider documentation.
Each was read in the round that first wrote this page,
and the three marked here were read again on 2026-11-30:

- `https://www.alibabacloud.com/help/en/model-studio/deepseek-v4-1-flash`,
  read 2026-11-30T03:08:36-05:00:
  Max Input Length 1000000,
  Max Output Length 393216,
  Context Window 1000000,
  for the model and for its `-1017` snapshot,
  with "up to 384K-token maximum output" in the prose beside the table.
- `https://www.alibabacloud.com/help/en/model-studio/token-plan-faq`,
  read 2026-11-30T03:08:40-05:00:
  the tier table's "3-4 Agents" for Standard and "6-8 Agents" for Pro,
  "Rate limits are adjusted dynamically based on overall load",
  "Wait about 1 minute before retrying",
  and the four failure classes.
- `https://docs.neuralwatt.com/guides/rate-limits.md`,
  read 2026-11-30T03:08:40-05:00:
  the account-level table (Max floor 15 and ceiling 20,
  Standard floor 5 and ceiling 10),
  the sample reading with `floor` 5 and `flex_floor` 7,
  "`flex_floor` is the concurrency enforced for flex-lane (low-priority) requests",
  "`effective_concurrency` ... does not reflect live shedding",
  "The burst ceiling is an upper bound,
  not a guarantee",
  "Do not hard-code the burst number",
  and "poll at most once per second".
- `https://docs.synthetic.new/docs/openai/models`,
  read in the first round through a search engine's copy of the page rather than fetched directly:
  the listing's shape and the `hf:moonshotai/Kimi-K3.1-Pro` example with `context_length: 524288`.
  The gate read fetched the quotas page directly and found it agrees with what this page says of it,
  and the second read could not resolve that host either (curl exit 6),
  so a later round should fetch it directly before relying on it.
- `https://dev.synthetic.new/docs/synthetic/quotas`,
  read:
  `/v2/quotas` and its `subscription` fields,
  and no concurrency field.
- `https://opencode.ai/docs/go/`,
  read:
  the 5-hour,
  weekly and monthly allowance rules and the usage endpoint's shape.
- `https://opencode.ai/docs/console/api/models`,
  read:
  `limit.context`,
  `limit.input`,
  `limit.output` and the inference lists.
- `https://docs.neuralwatt.com/api/models.md`,
  read:
  `max_context_length` is "Maximum tokens (prompt + completion) the API will accept",
  `max_output_tokens` lowers a larger `max_tokens`,
  `null` output means "no separate output cap:
  prompt and output together must fit within `max_context_length`",
  and the `scope` field.
- `https://pi.dev/docs/latest/models-configuration`,
  read:
  `contextWindow` default 128000,
  `maxTokens` default 16384,
  `modelOverrides`.

Installed code,
read at the version named:

- `package/agent-harness-shared/advisor/node_modules/@earendil-works/pi-ai` 1.7.0:
  `dist/api/simple-options.js` lines 3 to 21 (`clampMaxTokensToContext`,
  its two margins and the branch that drops the ratio),
  `dist/utils/estimate.js` (3.5 characters per token),
  `dist/utils/overflow.js` (the wordings Pi recovers from),
  `dist/utils/retry.js` line 155 (`DEFAULT_MAX_AGENT_RETRY_DELAY_MS`),
  `dist/providers/data/opencode-go.json` (`chat:deepseek-v4.1-flash`).
- `package/agent-harness-shared/advisor/node_modules/@earendil-works/pi-coding-agent` 1.7.0:
  `dist/core/provider-composer.js` lines 67,
  110 to 111,
  133 to 150,
  355 to 370,
  `dist/core/model-runtime.js` lines 519 to 526,
  `dist/core/settings-defaults.js` lines 18 to 20,
  `dist/core/tools/truncate.js` lines 10 and 11,
  `dist/index.d.ts` line 26,
  `dist/main.js` lines 326 and 810 to 813,
  `dist/cli/list-models.js` lines 24 to 47.
- `package/pi-plugin/neuralwatt/node_modules/@earendil-works/pi-ai` 1.7.0:
  `dist/providers/data/qwen-token-plan-individual.json`,
  thirteen models,
  read against the facts table at 2026-11-30T04:42:53-05:00.
- `~/.pi/agent/npm/node_modules/@benvargas/pi-synthetic-provider` 1.2.8:
  `extensions/models.ts` lines 265 to 266,
  294 to 300,
  and the fallback entry at 439 to 452.

This repository's own files are cited by path and line where each claim is made.

## What comes next

Nothing until the owner answers.
The fixes are not this page's,
and the rounds that carry them start from the answers to the six questions:
whether the five copies of Pi's default may stay typed and how they are held to Pi,
whether anything may lower a driver pool from a refusal,
how the Qwen table is kept,
whether the reserves count under the working decision,
whether the rule reaches this account's own configuration,
and whether a recording served before a live read counts as read from the owner.
Two readings wait,
and neither is the owner's choice:
this account's Neuralwatt numbers and Alibaba's own model list,
with what each would settle under "Waits on a reading".
Until then,
the list,
the shipped behaviour,
and the two reads' findings are what the page holds.

## Questions for the owner

Six,
each a real choice between ways that differ in what they do.
Each question says in plain words what the choice is,
so a reader who has not read the page can answer it,
and each option says how it works,
what it stores or changes for good,
and what it gives up,
with a concrete example.
The options are listed best first,
and the ranking gives the reason for every adjacent pair by what each delivers.
Two things that could have been questions are not,
because a record or a measurement answers them:
what a size refusal does (merge `d4d72a0c5a`),
and whether adding Pi's output cap to the admission comparison helps (it does not,
measured 2026-11-30).
Two more are not,
because no task here can make the reading they need:
they are under "Waits on a reading",
with what each would settle.

Words this page uses once and then keeps:
a **pool** is how many Pi runs may be on one provider account at once;
a **member** is one provider and model the virtual writer may send a request to,
so a writer run tries its members in order until one answers;
a **refusal** is a provider's error answer,
and a 429 is one kind of it.

### Question 1: may the five copies of Pi's default window and output cap stay typed, and how are they held to Pi?

As put to the owner:
Pi gives any model that declares no window a context window of 128,000 tokens and an output cap of 16,384.
This repository writes those two numbers in five places:
the virtual writer's placeholder before any session starts
(`package/pi-plugin/rate-limit-fallback/src/model-pools.ts` line 141),
twice in the Neuralwatt plugin (`src/constants.ts` lines 22 and 28),
and twice in the Qwen listing package (`src/model-facts.ts` lines 126 and 134).
Only the writer's copy is compared with Pi's own,
by a control that runs under the package's `verify:extension` task rather than its unit tests.
Your rule says a limit someone else owns is read from its owner at build or run time and never typed.
The writer cannot announce no window:
Pi resolves `--provider=rate-limit-fallback --model=writer` before it starts the session,
so the pool's catalog entry has to carry some window at that moment.
How should the five copies be kept equal to Pi's?

#### Option A: generate the two numbers at build time from the installed Pi (recommended)

- How:
  a build step asks the installed Pi,
  through its public `ModelRuntime`,
  which window it gives a model that declares none,
  and writes the two numbers into a generated file that each place imports.
  No source file types them.
  The control that already does the asking,
  `src/verify-provisional-limits.ts`,
  is the shape the step reuses.
- Example:
  with Pi 1.7.0 the step writes 128000 and 16384.
  If a Pi release in 2027 gave such a model 200000,
  the next build would write 200000 with no edit.
- Stores:
  one generated file per package,
  rewritten on each build.
- Gives up:
  each of the three packages needs the installed Pi when it builds,
  so a build without the workspace's Pi fails where it used to succeed,
  and the Qwen listing package,
  which carries no Pi types today because it is shared with the DSH plugin,
  gains that dependency.

#### Option B: keep the five typed numbers and compare each with the installed Pi

- How:
  each package gets the comparison the writer's copy already has:
  compose a model that declares no window through the installed Pi,
  and fail when the pair it gets differs from the copy.
  The two copies in each listing package go in that package's unit tests,
  which means the installed Pi becomes a test dependency there.
- Example:
  with a Pi that gave 200000,
  the check fails in two packages and a person edits five places.
- Stores:
  five typed numbers and four more comparisons.
- Gives up:
  the rule's word "read":
  a comparison reports a difference and does not supply the number,
  so between runs of the check the copy can be wrong without anything noticing,
  and a person still edits five places on every Pi change.

Ranking:
A > B.
A beats B because it leaves no typed value to go stale and takes Pi's number at each build,
which is what your note about build time allows;
B delivers a diagnosis when someone runs the check,
and keeps five numbers a person must edit and two packages tied to Pi anyway.
A mixed answer is reachable:
A for the two plugins and B for the neutral listing package.
Leaving the copies out is not offered:
an extension's model gets only the limits in its own definition
(`provider-composer.js` lines 133 to 150),
and a window of zero would make Pi compact on any non-empty context
(the comment beside `PROVISIONAL_LIMITS`,
`model-pools.ts` lines 119 to 140).

### Question 2: may anything ever lower a driver pool's run count because a refusal named a smaller cap?

As put to the owner:
the driver limits how many Pi runs may be on one provider account at once from a table
(`package/pi-shared/subagent-driver/src/pool-limits.ts`):
the qwen plan's DeepSeek model 5,
the qwen plan's `qwen4-max-preview` 5,
Neuralwatt standard 0 (you closed it),
Neuralwatt flex 20 (your 22 minus 2),
Neuralwatt Kimi flex 20 (closed,
and that is the number it returns to),
and `opencode-go` 20.
Synthetic's member has no row.
Only Neuralwatt publishes a number about an account:
`GET /v1/rate_limits` returns,
per model,
`floor`,
`flex_floor`,
`burst_ceiling` and `effective_concurrency`,
and the guide says the burst ceiling is "an upper bound,
not a guarantee",
that `effective_concurrency` "does not reflect live shedding",
and that `flex_floor` is "the concurrency enforced for flex-lane (low-priority) requests".
The table counts runs,
which are Pi processes,
while that endpoint counts requests in flight for one model,
and one run may hold more than one request.

You have been here before with this table.
On 2026-11-11 you asked "What is going on?
Why did you downgrade everything to 6 and 7?",
then decided "I've re-enabled auto-renew.
Treat the prev Neuralwatt 429s void."
The refusal that downgrade followed was a 6-of-6-slots answer given while the subscription was in overage
with auto-renew off,
and the driver's own comment records that a rule of lowering a row by one at each such ending was withdrawn.
On 2026-11-19 you decided,
for the router only,
that a cap a 429 names during that overage exception governs "until the period ends or a quota read
confirms the exception cleared",
and that the program "does not hard-code the historical cap or extrapolate it to another provider or lane".
You also said on 2026-11-11 that 429s are Pi's native retry's to deal with.
Should the six rows stay your numbers,
or may a refusal ever move one?

#### Option A: no; the rows stay your numbers, and the router stays the only reader of a refusal (recommended)

- How:
  the six numbers stay as they are,
  each row's comment says where its number came from (your words,
  a measured refusal,
  or a measurement),
  and a 429 changes no pool.
  In a writer run the router hands a refused request to the next member,
  as it does today.
- Example:
  flex stays 20.
  A Neuralwatt 429 on one request in a writer run moves that request to the next member and the pool
  count is unchanged;
  a run pinned to Neuralwatt alone still ends on that 429.
- Stores:
  the six numbers and their source labels.
- Gives up:
  a provider that enforces less than the table says is not reflected until you change the table or a
  batch sets `PI_RUNS_POOL_LIMITS`,
  and a run pinned to one provider still pays the refusal.

#### Option B: yes, only through your 2026-11-19 rule: the router hands an accepted cap to the driver for one batch

- How:
  when the router accepts a lower cap under the overage exception you named,
  it records that cap for the batch,
  and the launcher that starts a batch in its own unit sets `PI_RUNS_POOL_LIMITS` to it;
  the next batch starts at the table again.
- Example:
  an overage 429 naming 6 makes the flex row 6 for that batch,
  and the batch after it starts at 20.
- Stores:
  nothing for good.
- Gives up:
  it reopens the 2026-11-11 voiding for that exception,
  it puts a second reader of a 429's meaning beside the router,
  and it needs a conversion from requests in flight to runs,
  which nothing here measures:
  a refusal's number counts requests,
  and a row counts Pi processes.

Ranking:
A > B.
A beats B because it keeps the table as your own numbers and one component reading a 429,
and it carries the run through a refusal on the router's handoff rather than by moving the table;
B is the only way to let a refusal touch the table,
and it delivers that at the price of reopening what you voided and adding a conversion nobody has measured.
Reading what Neuralwatt enforces for this account at each start is not offered,
because the reading cannot be made here;
"Waits on a reading" says what it would settle,
and it could be put as a third option once it exists.

### Question 3: how should the thirteen rows of the Qwen Token Plan facts table be kept?

As put to the owner:
the window and output cap of the writer's first member come from a table of thirteen chat rows
(`package/agent-harness-shared/qwen-token-plan-individual-listing/src/model-facts.data.ts`),
each at 1,000,000 tokens,
with output caps of 131,072,
65,536,
384,000 or 393,216.
On 2026-11-11 you settled that a Pi catalog row wins and keeps Pi's numbers byte for byte,
and that decision records the one disagreement it knew about:
Alibaba's documentation says 393,216 maximum output for the DeepSeek V4.1 Flash family while Pi's
catalog holds 384,000.
The installed `@earendil-works/pi-ai` 1.7.0 still holds every one of the table's twelve catalog rows,
with both numbers equal,
and has no row for the thirteenth,
`qwen4-max-preview`,
which the table carries from a documented audit.
Your rule of 2026-11-29 says such a number is read from its owner at build or run time.
How should the table be kept?

#### Option A: generate the twelve catalog rows from the installed Pi at build time, and keep the documented row typed (recommended)

- How:
  a build step,
  or a person-run task that names its date,
  reads `dist/providers/data/qwen-token-plan-individual.json` of the installed
  `@earendil-works/pi-ai` and writes those twelve rows;
  `qwen4-max-preview` stays as one recorded row citing the 2026-11-11 audit.
- Example:
  today it writes 1,000,000 and 384,000 for `deepseek-v4.1-flash-1017`;
  a later pi-ai carrying 393,216 would write that with no edit.
- Stores:
  one generated data file and one typed row.
- Gives up:
  the table follows Pi's catalog and not Alibaba's page (which is the 2026-11-11 choice,
  kept);
  the listing package,
  which is shared with the DSH plugin and carries no Pi types today,
  gains Pi at build time or a person-run step;
  and one row stays typed.

#### Option B: keep all thirteen rows typed and compare the twelve with the installed catalog in the unit tests

- How:
  a test reads the installed catalog and fails when any of the twelve rows differs in either number;
  no key and no network.
- Example:
  a pi-ai release that changed one row fails that test and a person edits the table.
- Stores:
  the table and one test.
- Gives up:
  thirteen typed rows,
  where the rule asks for none;
  a test compares and does not read,
  so the table is wrong between test runs,
  and the package needs the installed Pi as a test dependency anyway.

Ranking:
A > B.
A beats B because it leaves twelve rows with no typed number and keeps the 2026-11-11 decision intact,
while B keeps all thirteen typed and catches a difference only when someone runs the test.
Generating the rows from Alibaba's own model list is not offered,
because nobody has made the call that would show it returns these ids;
"Waits on a reading" names what the call needs and what it would settle.

### Question 4: do the goal reviewer's and the advisor's own reserves count under "no fix types a reserve"?

As put to the owner:
the goal reviewer subtracts 16,384 tokens of output room and 256 of framing from a model's window,
then turns tokens into characters at four per token;
the advisor subtracts 32,000 and 256 the same way
(`package/pi-plugin/goal/src/constants.ts` lines 55,
60 and 65;
`package/agent-harness-shared/advisor/src/constants.ts` lines 51 and 56).
Their owner is us:
no provider publishes how much room a reviewer needs.
Two records give their origin:
the goal's three copy the advisor's calculation by decision
(`doc/planning/pi-goal-stop-hook.md` lines 643 to 656),
and the advisor's 32,000 replaced 16,384 after a Kimi K3 call ended on `stopReason: "length"`
because reasoning had spent 15,664 of the 16,384 output tokens before any answer
(`doc/troubleshooting/pi-advisor-reasoning-output-exhaustion.md`,
"Resolution and remaining work").
The project's working reading of your sentence is "no fix types a window,
a margin or a reserve".
Do these count?

#### Option A: no; they are our own requests, so cite each record beside its value (recommended)

- How:
  keep the five values and write beside each the record that explains it,
  which is what the rule for a shipped limit asks.
  A comment beside 32,000 cites the exhaustion record;
  beside 16,384 the goal planning record and the advisor value it copies;
  beside 256 and the four the same two records.
- Example:
  the advisor's 32,000 keeps a comment naming the call that ended on length,
  and a reader can see why the number is larger than the goal's copy.
- Stores:
  one citation per value.
- Gives up:
  the goal's 16,384 keeps copying a value the advisor has since raised,
  so the reviewer reserves less output room than the advisor does;
  and no record measures how long a verdict actually is.

#### Option B: yes; derive them from the model

- How:
  take the output reserve from the candidate's own published output cap,
  and the token estimate from Pi's own estimator,
  which counts 3.5 characters per token,
  in place of a typed four.
- Example:
  a candidate whose output cap is 65,536 reserves 65,536 of its window for a verdict.
- Stores:
  nothing.
- Gives up:
  evidence room by an amount nobody has measured,
  because a model's cap is a ceiling and a reviewer's need is far smaller;
  and the 256-token framing allowance still has no owner to read from.

Ranking:
A > B.
A beats B because the reserve is the reviewer's own need,
which no provider publishes,
and the advisor's value has a recorded failure behind it that a model's published cap would not have prevented:
the cap was 16,384 and reasoning spent it anyway;
B delivers a number that is not the reviewer's need and spends evidence room nobody has measured.

### Question 5: does the rule reach this account's own Pi configuration?

As put to the owner:
`~/.pi/agent/models.json` holds 36 lines,
by `grep -c ''`,
5 of which name `contextWindow`,
by `grep -c contextWindow`,
and 2 of which name `modelOverrides`.
Which models those five lines name was not read,
and none of them matches one of the writer's four members,
counted by lines alone.
They look like model overrides,
and whether they are your own hand edits is yours to confirm.
Pi applies an override last,
after the bundled catalog and after any extension's own list
(`provider-composer.js` lines 355 to 370).
The decision record of 2026-11-29 says this account's Pi configuration "holds no model with a typed window",
which those five lines are the difference from.
Your sentence was about code setting context limits by hand,
and these are settings rather than code,
which are also the only way to correct a catalog that is wrong without waiting for a Pi release.
Is the rule meant to reach them?

#### Option A: no; the rule covers the repository, and the overrides stay (recommended)

- How:
  the page records the five as outside its scope,
  and a person changing one reads the provider's own number as they would in code.
- Example:
  an override that raises a model's window stays,
  and every Pi session on this machine uses it,
  including writer runs.
- Stores:
  nothing.
- Gives up:
  five typed windows keep serving every session,
  and nothing compares them with a provider's number.

#### Option B: yes; the rule reaches the account's configuration too

- How:
  each override either goes or is replaced by a value a start reads from the provider.
- Example:
  an override naming a 200,000-token window would be dropped,
  and the provider's listing would supply the window.
- Stores:
  nothing.
- Gives up:
  a start needs a provider read for each overridden model,
  and an override stops being the local correction of a catalog Pi ships wrong,
  so a wrong bundled row stays wrong until a Pi release.

Ranking:
A > B.
A beats B because an override is a deliberate correction applied last on purpose,
and it is the only correction that does not wait for a release;
B delivers the stricter reading of your sentence,
and takes away that correction.

### Question 6: does a checked-in recording of a provider's listing count as read from the owner?

As put to the owner:
two recordings are served before any live read.
One is the Neuralwatt snapshot:
27 entries and 69 window and cap values,
fetched 2026-10-22 by the package's `refresh-snapshot` task,
which a person runs,
and whose last line asks that person to update the fetch date by hand.
The pool serves it on every start until the live read answers,
and always when network access is refused.
The other is the Qwen listing snapshot,
which pins membership only;
its facts are the table Question 3 asks about.
The Neuralwatt live list today holds 24 ids against the snapshot's 27.
The 2026-11-11 decision adopted this shape unasked:
"Snapshot first,
bounded live fetch,
zero serviceable models keeps the snapshot".
Your note with the rule was "build time is fine too.
Example:
Rust macros."
Does a recording that a task produced count as read from the owner?

#### Option A: yes, when a task produced it, the file names the task and date, and a live read replaces it (recommended)

- How:
  the Neuralwatt snapshot stays a cached copy that a person-run task regenerates;
  the pool serves it first and replaces its numbers from the live read when the read answers.
- Example:
  the next `refresh-snapshot` drops the six ids that are gone
  (`deepseek-v4-flash`,
  `deepseek-v4-flash-flex`,
  `deepseek-v4-flash-speed`,
  `kimi-k3`,
  `kimi-k3-fast` and `kimi-k3-flex`) and adds the three that arrived
  (`kimi-k3.1-pro`,
  `kimi-k3.1-pro-flex` and `mammoth-1`).
- Stores:
  the snapshot,
  with 69 typed values between refreshes and the date kept by hand.
- Gives up:
  between refreshes a value can be about an id the provider no longer serves,
  and the fetch date is a person's edit rather than the task's own record.

#### Option B: no; a recording served before a live read is a typed number, whatever produced it

- How:
  the build produces the file itself,
  or the pool serves the snapshot only when the live read fails,
  so a normal start takes every window from the provider.
- Example:
  the build fetches the list and writes the chunks,
  and a build with no network fails rather than serving the 2026-10-22 copy.
- Stores:
  a generated file,
  or nothing.
- Gives up:
  builds and starts that work without network,
  and the snapshot-first shape the 2026-11-11 decision adopted,
  so a start with no network has no catalog at all.

Ranking:
A > B.
A beats B because it delivers a start that works with or without network and keeps the adopted shape,
at the price of a hand-kept date and values that can go stale between refreshes;
B delivers the strictest reading of "build time",
at the price of offline builds and of the adopted shape.

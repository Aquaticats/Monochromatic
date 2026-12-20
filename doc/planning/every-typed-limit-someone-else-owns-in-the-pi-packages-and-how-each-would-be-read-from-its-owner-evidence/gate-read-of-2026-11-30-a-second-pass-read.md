# A second-pass read of the typed-limits planning page, with the owner's questions rewritten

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
Started 2026-11-30T02:29:31-05:00,
first written 2026-11-30T02:50:30-05:00,
last edited 2026-11-30T03:02:00-05:00,
by a Claude Sonnet 5.5 session that did not write the page.
The main checkout moved while I worked;
I read it at `f04334d91d`,
re-confirmed the cited lines at `e0dbf4d325`
(2026-11-30T02:43:19-05:00) and again at `81e4b6ba9f` (2026-11-30T03:00:44-05:00),
where `git diff --name-only` since `e0dbf4d325` touches none of the cited Pi-package files
and only appends to the decision record (its cited lines 1735,
1747 and 1810 did not move).
It changes nothing in the repository and is not a verdict on the page's design.
Done and checked:
the page whole,
the rules and records it rests on,
the source files it cites for the claims I tested
(exceptions are named under "What I did not check"),
three provider listings and seven provider or Pi documents fetched today,
and an independent search of the three trees.
Open:
the owner's answers,
the measurements named under "What I did not check",
and the page author's reply to the findings.

The page under read:
`doc/planning/every-typed-limit-someone-else-owns-in-the-pi-packages-and-how-each-would-be-read-from-its-owner.md`
(1637 lines,
last commit 2026-11-29T23:36:39-05:00,
three commits).

## Summary

Seventeen findings:
six block asking the owner,
eight should be fixed before asking,
three are minor.
The five questions cannot go to the owner as they stand.
Two of them ask for what the repository already shipped or already measured (questions 1 and 4),
one rests on facts that files the page itself cites settle the other way (question 2),
one is built on a "live count" that the provider's own guide contradicts and on a row that does not exist (question 3),
and one asks the owner to bless what the page's own text calls "deferring,
not reading from the owner" (question 5).
The largest typed block on the list,
the Qwen facts table,
has no question and no workable read.

The three that matter most:

1. Finding 1.
   Question 4's recommended option adds Pi's output cap to the admission comparison,
   and the plugin's README and the troubleshooting record both say,
   from a measurement made 2026-11-30,
   that this decides nothing.
   It also cannot help the one member that refused,
   because that provider states nothing about what its window counts.
2. Finding 2.
   Question 1 asks whether the pool remembers a member's size refusal for the session;
   merge `d4d72a0c5a` (2026-11-30T02:10:41-05:00) shipped exactly that,
   and the page's "What comes next" starts the follow-up rounds from the answer to it.
3. Finding 5.
   The Qwen facts table is the largest typed block on the list (thirteen windows of one million,
   and the first window the decision record names;
   that list is the session's text,
   not the owner's words),
   yet the page proposes a read from `model_info`,
   a field its own cited audit measured absent on that host,
   omits the 2026-11-11 settled decision that made the table byte-for-byte Pi's,
   and asks no question about it.

## How this read was made

Read whole:
the page;
`AGENTS.md` rules `OLR` (line 1625),
`MGN` (line 1610),
`LQM` (line 1619);
the decision record section "Context limits are never typed as a number" with its subsection "The rule text:
`OLR`,
for any limit someone else owns"
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
lines 1701 onward);
the troubleshooting record on the virtual writer's size refusal.
The record changed under me:
the version first read was 557 lines (the commit `e92d18b9af` text),
at `e0dbf4d325` it is 597.
The added text (the driver's own part,
and a note that the plugin merge took effect only after a rebuild) changes no finding.
The page itself was written against an older record (its quoted sentence "most likely because the answer's room counts
against the same window" is in the record at `ce4b3b1b0c` and `840cd1d7c3` and is not in the current file).

Also read:
every source file the page cites at the cited lines,
the plugin README,
`doc/audit/qwen-token-plan-individual-model-facts-2026-11-11.md`,
`doc/planning/qwen-token-plan-individual-provider.md` lines 235 to 275,
the page author's scratch inventory script and its output,
and Pi 1.7.0's `dist` under `package/agent-harness-shared/advisor/node_modules/@earendil-works` and the pnpm store
copy of `pi-agent-core`.

Fetched 2026-11-30 (kept under `keep/provider-reads/` beside this file,
treated as data):
the three public model listings at 02:33:50-05:00 (Neuralwatt HTTP 200 with 24 entries,
Synthetic 200 with 13,
OpenCode Go 200 with 37,
no key sent);
the Neuralwatt rate-limits guide and models reference,
the OpenCode Go docs page,
the Alibaba DeepSeek V4.1 Flash page and Token Plan FAQ,
the Synthetic quotas page,
and Pi's models-configuration page.
Account credentials were never used.
Pi's account configuration was queried by line count only (finding 15).

### The independent search

Helper,
kept as `keep/search-pass.sh` (takes an output file and one regex):

```bash
# keep/search-pass.sh, the one command every pass here runs
rg --line-number --no-heading --ignore-case \
  --glob '*.ts' --glob '*.tsx' --glob '*.json' --glob '*.toml' \
  --glob '!**/node_modules/**' --glob '!**/dist/**' \
  --glob '!**/*.test.ts' --glob '!**/verify-*' --glob '!**/*fixture*' --glob '!**/test-fixtures/**' --glob '!**/snapshot-chunk-*' \
  -e "$REGEX" package/pi-plugin package/pi-shared package/agent-harness-shared
```

Control,
run through the helper before trusting any empty result:
`QUOTA_READ_INTERVAL_MS = 1` returned `package/pi-plugin/rate-limit-fallback/src/member-capacity.ts:162`;
a direct `rg` for `const PROVISIONAL_LIMITS` returned `model-pools.ts:141`.
My first attempt held the globs in a shell variable and returned zero lines for a pattern that must match;
I treated that as a broken search,
wrote the helper,
proved it on the control,
and reran.

Passes (output files in `keep/`):

- pass 1,
  words for rates,
  quotas,
  concurrency and slots followed by a numeric literal:
  17 lines.
- pass 2,
  every top-level upper-case numeric constant in shipping code:
  257 lines,
  each read for who owns the number.
- pass 3,
  words for windows and output caps followed by a numeric literal:
  45 lines.
- pass 4,
  the same words anywhere,
  not only assigned a literal:
  181 lines in 39 files.
- pass 5,
  words for max,
  min,
  limit,
  cap,
  ceiling,
  floor and threshold followed by a literal:
  111 lines.
- pass 6,
  provider window lengths (five-hour,
  weekly,
  monthly,
  minutes,
  seconds):
  112 lines.

File extensions in the three trees,
excluding `node_modules` and `dist`:
1076 `ts`,
114 `png`,
73 `md`,
66 `json`,
31 `toml`,
16 `txt`,
6 `jsonl`,
1 `html`.
The page searched `ts`,
`tsx` and `json` only.
I added `toml` (task code lives there).
The rest hold no limits:
licence texts,
latency recordings,
an html review,
markdown.
The page's own broad pass reproduced at this HEAD gives 586 lines in 103 files with my regex of its seven identifiers,
against its 626 in 104;
the tree moved under the page (the plugin merge),
so I do not count the difference as an error.

## Findings that block asking the owner

### Finding 1: question 4's recommended option is already measured as a no-op, and cannot reach the member that refused

Page:
"Question 4" (page lines 1351 to 1405),
the sentence at 1361 ("the router already has Pi's output cap in `options.maxTokens`"),
the ranking reason at 1401 ("it closes the gap the record measured"),
and 864 to 905.

Wrong:
the option adds Pi's output cap to the comparison `input + cap <= window`.
The plugin README now says the opposite,
with a measurement:
"Adding that output limit to the comparison would decide nothing,
because Pi derives the limit from the same window" (`package/pi-plugin/rate-limit-fallback/README.md` lines 483 to 497,
measured 2026-11-30),
and the record lists it under "What does not work" (record lines 363 to 376):
at 513,994,
519,384 and 523,810 input tokens Pi's cap is 6,198,
808 and 1,
so input plus cap is 520,192,
520,192 and 523,811 against a window of 524,288,
inside it every time.
Three further defects stand on their own.

- The only members for which the page's rule would add the cap are those whose provider "documents the window as
  holding the answer".
  That is Neuralwatt alone (page 828 to 833).
  Synthetic,
  the member that refused,
  publishes no such statement (page 836 and 893 to 897),
  so for it option A reduces to input alone:
  the failure the page says A closes.
- The premise that the router already holds Pi's cap is not shown.
  I found no place in `pi-agent-core` 1.7.0 or `pi-coding-agent` 1.7.0 `dist/core` that sets `maxTokens` in the
  options passed to a stream function
  (the only hits are model definitions,
  `model-runtime.js:519-526`,
  which clamps an `options.maxTokens` only when one is present,
  and `agent-session.js:2542`).
  The cap is computed inside the member's own adapter from the member's model (`pi-ai` `dist/api/simple-options.js:36`,
  `buildBaseOptions`).
  "Not found in the source read",
  not "false":
  I ran nothing.
- The page's account of Pi's margin at 879 to 889 ("15% of the input") is not the margin in force at these sizes.
  `clampMaxTokensToContext` drops the 15% margin when it would leave under 32,768 tokens and keeps only the fixed 4,096
  (`simple-options.js` lines 3 to 21);
  the record's measured caps match the 4,096 branch exactly (524,288 minus 513,994 minus 4,096 is 6,198).
  Fifteen percent of 519,384 is about 77,900,
  not "of the order of" the roughly 10,000 gap.

Mend:
withdraw question 4 and say in its place that the measurement exists and where.
Replace the margin paragraph at 879 to 889 with the record's measured caps.

### Finding 2: question 1 asks for what the repository already shipped

Page:
"Question 1" (1191 to 1240),
the cut-questions note at 1184 to 1189,
and "What comes next" (1630 to 1637,
which starts the follow-up rounds from the answers to questions 1 and 4).

Wrong:
option A,
"Remember it for the session (recommended)",
is merged and recorded.
Merge `d4d72a0c5a` (2026-11-30T02:10:41-05:00) landed "hands the refusal on and remembers the size"
(record lines 292 to 327:
"that size and larger are not asked of it again in the session",
"The learned size is per session and never widens while the session lives",
"It is never a window,
a margin or a number this package sets"),
and the README says the same at lines 502 to 510.
The record also notes the merge took effect only after the built file was rebuilt at 02:16:39 and two rounds went on.
The page's "Settled by the record" already concedes the handoff;
the remaining sliver (should a learned bound ever lapse inside a session) is stated in the record as a tradeoff,
not as an open choice.
Option C (until the next compaction) is also at odds with the page's own reasoning:
it says the bound is about the member's capacity,
not the transcript.

Mend:
withdraw the question,
cite the merge and the record lines,
and carry the no-expiry tradeoff to the owner as a one-line report,
not a question.

### Finding 3: question 2's open facts are settled by files the page cites, and its recommended option would break the launch command

Page:
"Question 2" (1242 to 1293),
"What this page did not determine",
first bullet (1475 to 1483),
and the claim at 1282 to 1286.

Wrong,
in four parts:

- The page says it did not determine whether a command line's `--model rate-limit-fallback/writer` resolves before
  `session_start` (page 1256 to 1259).
  The header of a file the page cites in the same question,
  `package/pi-plugin/rate-limit-fallback/src/verify-held-model.ts` lines 36 to 41,
  states it:
  "`--provider=rate-limit-fallback --model=writer` resolves the model before `session_start`,
  so the session holds the catalog entry the pool carried then".
  I did not run that control;
  it is the repository's own recorded statement of a behaviour its test asserts through a real Pi session.
  Option A (register the pool from `session_start` only) would therefore remove the pool from the very command the
  driver uses to start a writer run.
  The region title in `src/index.ts` lines 195 and 371,
  "Register the provider before startup model selection",
  says the load-time registration is deliberate.
- Option B's unknown ("whether a request can be dispatched in that window") is no longer unknown:
  the current doc comment on `PROVISIONAL_LIMITS` (`src/model-pools.ts` lines 119 to 140)
  says the pool refuses to dispatch before a session binds,
  and `src/index.ts` lines 249 and 250 do it (`PoolDispatchError`:
  "requires a started Pi session").
- The README (lines 916 to 920,
  read at this HEAD) says "A model captured in `--models` or `enabledModels` before a
  session binds keeps that provisional window",
  and the same comment names `--list-models` as what prints it.
  So the page's "one measurement answers" is answered by plugin text.
  Most of it stood before the page was written:
  the README sentence dates from 2026-11-19 (commit `70fd13ccc6`),
  the dispatch refusal and the "before startup model selection" region in `src/index.ts` are in `ca5413de6c`,
  and the `verify-held-model.ts` header was added 2026-11-19 (commit `cd6bf84aa6`);
  only the rewritten `PROVISIONAL_LIMITS` comment and the `verify-provisional-limits.ts` control are newer.
- The page treats Pi's default pair inconsistently.
  At page 265 to 291 the four copies of 128_000 and 16_384 in the Neuralwatt and Qwen packages are "copies of a number
  Pi publishes... not because they are wrong".
  At 1282 to 1286 the same two numbers in `PROVISIONAL_LIMITS` are "a typed window,
  which `OLR` forbids".
  The plugin's copy is now held to the installed Pi by `src/verify-provisional-limits.ts`
  (it composes a window-less model through `ModelRuntime` and compares);
  the other four are not shown to be held by any check.
  Their own unit tests (`neuralwatt/src/projection.unit.test.ts` lines 148 and 149,
  `qwen-token-plan-individual-listing/src/listing.unit.test.ts` lines 313 and 314)
  use the constants as the expected value,
  which compares nothing with Pi.
  The real undecided policy is whether a typed copy that a check holds to its owner counts as read from the owner.
  The page settles that for itself at 1032 to 1056 (finding 10) instead of asking it.

Mend:
rewrite as the policy question in "The five questions,
rewritten",
question 2.
Update the "did not determine" bullet to say what the plugin text now settles.

### Finding 4: question 3 rests on a "live count" its provider contradicts, omits two recorded owner decisions, and names a row that does not exist

Page:
"Question 3" (1295 to 1349),
plus 783,
807,
810 to 812 and 1298.

Wrong,
in five parts:

- The page says Neuralwatt "publishes a live count" and that `/v1/rate_limits` supplies "the effective cap for the
  model and lane at the moment of admission".
  The guide it cites says the field "does not reflect live shedding:
  under fleet stress,
  admission may temporarily enforce as low as `floor` while this field still reads the ceiling"
  and that the burst ceiling is "an upper bound,
  not a guarantee.
  Plan your steady-state concurrency around your floor" (`keep/provider-reads/neuralwatt-guide-rate-limits.md`,
  "Burst Ceilings" and "Checking your current limit").
  The only guaranteed number is `floor`.
  Ranking reason 1346 to 1349 ("a published endpoint costs one request") rests on the word "live".
- The page never says which field would set a row.
  The guide's own example shows `flex_floor` 7 for a Standard account;
  the owner overturned a 7 on 2026-11-11 as an assumption (page 342 to 345),
  and the owner's 20 is "22-2",
  a deliberate two-slot margin under a refused 22 (page 320 to 330).
  Reading `floor`,
  `flex_floor`,
  `burst_ceiling` and `effective_concurrency` give four different answers,
  and which this account holds is not known.
- Two owner decisions bear on it and are not cited.
  The plugin README records the owner's 2026-11-19 answer "Read at refusal,
  quota endpoints have separate extremely high rate limits",
  with "Nothing is read on admission" (README lines 630 to 640),
  and "Refusal's number (Recommended)":
  the cap a 429 reports governs even below a published ceiling,
  "the published number is the plan's promise" (README line 828;
  `src/member-capacity.ts` lines 534 to 540;
  `src/quota-endpoints.ts` line 61:
  "Published ceiling for the requested model and lane,
  not free slots").
  Those decisions concern the router,
  not the driver's table,
  so they do not settle question 3,
  but they are the owner's own principle on exactly this choice.
  The page instead faults the plugin for not using the endpoint "to admit" (page 1342).
- Synthetic has no row.
  The page says "Qwen,
  OpenCode and Synthetic have no such endpoint,
  so their counts stay in the table" (1310) and counts "four of the six rows" over four providers (810 to 812).
  `package/pi-shared/subagent-driver/src/pool-limits.ts` lines 301,
  312 and 333 say Synthetic's member "belongs to no pool of this table".
  The six rows cover three providers.
  Also,
  the 0 in "(5,
  20,
  20,
  20,
  0,
  5)" is the owner's closure of a pool,
  not a provider's limit.
- The table counts runs (Pi processes);
  `effective_concurrency` counts requests in flight per model.
  A run may hold more than one request.
  The page equates them without saying so,
  and does not say whether the driver can read the Neuralwatt key (I did not establish that).

Mend:
rewrite as in "The five questions,
rewritten",
question 3,
and cite the 2026-11-19 decisions with the plain statement that they bind the router and are offered as the owner's
principle,
not as a settled answer here.

### Finding 5: the Qwen facts table has no question and no workable read, and the page omits the decision that made it

Page:
"The Qwen Token Plan facts table" (168 to 210),
"Qwen Token Plan individual" (660 to 697),
"Option A" (915 to 941,
the clause at 937),
"Where a number can be read when the code is built" (1455 to 1474),
"What this page did not determine" (the second bullet).

Wrong,
in four parts:

- The only read proposed for the table is `model_info` from "the endpoint that would carry" it,
  and the page says whether that endpoint returns it "is not verified here" because it needs a credential (page 682 to
  690).
  The audit the page cites for that very shape had already measured the answer on 2026-11-11:
  "`GET /models` on both Token Plan `/compatible-mode/v1` endpoints returned the same 21 bare model ids with only `id`,
  `created`,
  `owned_by`,
  `object`",
  and "no Token Plan document describes a per-model metadata endpoint on `token-plan.maas.qwencloudapi.com`"
  (`doc/audit/qwen-token-plan-individual-model-facts-2026-11-11.md` lines 165 to 183).
  The `ListModels` documentation is for another host,
  and whether a Token Plan key may call it is recorded there as unknown (lines 186 to 190,
  again at 705).
  So the field the build-time read would need is,
  on the evidence the page cites,
  absent where the code reads.
- The page omits the settled decision that produced the table:
  "Facts priority:
  a pi-ai catalog row wins... Known rows keep the builtin's numbers byte for byte... the research
  report documents 393,216 max output for the `deepseek-v4.1-flash` family while pi-ai's sibling catalog records
  384,000;
  the catalog row wins" (`doc/planning/qwen-token-plan-individual-provider.md` lines 251 to 267).
  The 2026-11-29 rule `OLR` and that decision are in tension,
  and only the owner can say which governs.
  The page prints both numbers (page 168 to 183 and 666 to 670) but never says that the typed 384_000 for
  `deepseek-v4.1-flash-1017` disagrees today with the owner-published 393216 (I read the Alibaba page:
  "Max Output Length 393216",
  `keep/provider-reads/alibaba-ds41flash.txt`),
  which is the clearest evidence it has that a typed copy drifted.
- The page omits that the table already has a build-time comparison against a third source.
  The Qwen `refresh-snapshot` task fetches the models.dev `alibaba-token-plan` slice and prints drift for
  `contextWindow` and `maxTokens`
  (`package/agent-harness-shared/qwen-token-plan-individual-listing/mise.toml` lines 55 and 107 to 108).
  models.dev is an aggregator,
  not the owner,
  which the page should say before offering "a build-time read would have to grow a step".
- There is no question.
  The page classifies the table "a typed number" (1056) and moves on;
  the decision record of 2026-11-29,
  which is the session's text and not the owner's words,
  lists this table first among the typed windows (lines 1735 to 1741).

Mend:
add the settled decision and the two measured facts;
make the table's treatment a question after the one measurement that can change it:
whether the account's Token Plan key can call Model Studio's `GET /api/v1/models`.
That is a call only the owner's key can make,
so it is the page author's step,
not the owner's choice.

### Finding 6: entries on the list have no proposed read and no question, and the budgets are never held to `LQM`

Page:
"Budgets subtracted from someone else's window" (359 to 392),
"Scripted models in verification sessions" (393 to 421),
"Percentages of a provider's own quota" (422 to 439),
"The driver's pool table" (293 to 358),
and the heading and the sentence at 907 to 913.

Wrong:
the page promises "what would replace each literal" and "the questions at the end put to the owner" the combination.
Options A to E replace a window's source.
Nothing replaces `REVIEW_OUTPUT_TOKENS = 16_384`,
`REVIEW_FRAMING_TOKENS = 256`,
`ESTIMATED_CHARACTERS_PER_TOKEN = 4`
(`package/pi-plugin/goal/src/constants.ts` lines 55,
60,
65),
or `DEFAULT_MAX_ADVISOR_OUTPUT_TOKENS = 32_000` and `DEFAULT_CONTEXT_OVERHEAD_TOKENS = 256`
(`package/agent-harness-shared/advisor/src/constants.ts` lines 51 and 56),
although the page itself says a reserve "is exactly what the owner's sentence rules out typing" (page 383).
None of these cites a measurement or an owner decision beside the value,
which rule `LQM` (`AGENTS.md` line 1619) requires of shipped limits;
the one-line docstrings say only what the number is for.
The page applies `OLR` to them and never `LQM`.
Their owners are ours,
not someone else's (the page says so),
so `OLR` may not reach them;
the project decision of 2026-11-29 ("no fix types a window,
a margin or a reserve") does.
The page does not say which rule governs,
so the owner cannot tell what a yes would cover.
Concrete alternatives exist and are not offered:
the goal and advisor budgets could take the candidate's own `maxTokens` from Pi's registry as the output reserve,
and Pi's estimator `estimateContextTokens` (already used by the router,
`src/request-size.ts`) instead of a typed four characters per token.
The pool table's `wallFactor` (the owner's judgement of a provider's speed) is not classified at all.

Mend:
classify each as ours or someone else's,
and put the budgets in the rewritten question N2.

## Findings to fix before asking

### Finding 7: the list is not whole

Page:
the title,
"How the list was searched" (85 to 159),
and "Adjacent literals this list leaves out" (513 to 545).

Wrong:
the page's search names token identifiers only,
so it cannot see limits counted in bytes,
characters,
minutes or milliseconds that a tool or provider owns.
Each of these is in the three trees,
was missed,
and has a named owner:

- `package/agent-harness-shared/terminal-title/src/constants.ts:30`,
  `GHOSTTY_IGNORED_TITLE_UTF8_BYTES = 256`:
  "Ghostty's current normal app title buffer size";
  owner Ghostty;
  a tool's maximum,
  named in `OLR`'s text.
- `package/agent-harness-shared/advisor/src/constants.ts:46`,
  `MAX_ADVISOR_TIMER_MS = 2_147_483_647`:
  "Largest millisecond timer supported without overflow to a one-millisecond Node timer";
  owner Node.js;
  a tool's maximum.
- `package/agent-harness-shared/truncate/src/truncate.ts:25, 45, 50`,
  50 KiB and 2_000 lines:
  "matching Pi's tool-output limits";
  owner Pi,
  which exports `DEFAULT_MAX_BYTES` and `DEFAULT_MAX_LINES`
  (`pi-coding-agent` 1.7.0 `dist/index.d.ts:26`,
  `dist/core/tools/truncate.js:10-11`).
  The package keeps Pi as a dev dependency only and a parity suite,
  but its tests name no `DEFAULT_MAX` (searched,
  no hit),
  so these two defaults have no stated check.
- `package/pi-plugin/qwen-token-plan-individual/src/projection.ts:56-64`,
  `maxWidth: 2_000`,
  `maxHeight: 2_000`,
  `maxBytes: 4_718_592`,
  `jpegQuality: 80`:
  image input limits copied from the pi-ai catalog ("carries exactly this block");
  owner Pi's catalog or Alibaba;
  the same block appears four times in `builtin-catalog.fixture.json` (lines 216,
  281,
  328 and 375).
- `package/pi-plugin/rate-limit-fallback/src/rate-limit-evidence.ts:51`,
  `QWEN_REQUEST_RATE_WAIT_MS = 60_000`:
  "Alibaba Cloud's suggested pause for a request-rate error";
  the Token Plan FAQ says "Wait about 1 minute before retrying" (I read it).
- the same file,
  line 607,
  `BODY_DELAY_CAP_MS = 60_000`:
  "the provider's own documented retry strategies name at most 60 seconds (`max_delay_s: 60`...)",
  Neuralwatt's guide (I read it,
  lines 166 and 256).
  `UNREACHABLE_MEMBER_HOLD_MS` (line 623) is set equal to it.
  The page says at 526 that none of the timeouts and holds it names "is a number a provider publishes";
  the hold it names is defined as this cap,
  which is copied from one.
- `package/pi-plugin/statusline/src/codex-rate-limit-headers.ts:56, 66, 71`,
  300,
  10_080 and 43_200 minutes,
  and the 0.95 and 1.05 tolerances at lines 46 and 51:
  Codex's quota window lengths,
  "matching Codex CLI approximate-window checks".
  These classify a reported window rather than bound a request,
  so they are the weakest candidate;
  `statusline/src/rate-limit-types.ts:17` types Anthropic's per-minute window the same way.

Mend:
extend the search beyond token words (the commands in "The independent search"),
classify each,
and say which are labels rather than bounds.
Where the owner exports the number (Pi's truncation ceilings,
`ModelRuntime`'s default),
reading it is a one-line import or build step,
which the page's own option list should show as the cheapest honest case.

### Finding 8: exclusions the page chose contradict the owner's widening

Page:
513 to 545,
in particular 532 to 541 (the poll interval).

Wrong:
the decision record says the planning list "is widened to all of them" (decision record line 1810,
after "every typed quota,
rate and output cap" at lines 1808 to 1809).
The page concedes `QUOTA_READ_INTERVAL_MS = 1_000` (`member-capacity.ts:162`)
"belongs to the list by the letter of `OLR`" and leaves it out because "counting it twice would double the question".
Convenience for the question set is not a reason to shorten a list that the owner's choice of "Any limit someone else
owns" widened.
The same sentence says the fix "follows the same path as the last question's answer";
the last question (5) is about the two unregistered members,
and the live-count question is 3.

The same section (page 527 to 531) excludes "Retry counts copied from Pi" as "the copy exact":
`MODEL_ERROR_RETRY_CAP = 3` and `MODEL_ERROR_RETRY_BASE_SECONDS = 2`
(`package/pi-shared/subagent-driver/src/driver-constants.ts` lines 204 and 222,
"chosen to match" Pi's `retry` defaults per "`docs/settings.md` in Pi 1.5.0").
They are the same kind as the four Pi schema defaults the page does list,
so the two are classified differently for no stated reason.
Pi 1.7.0 holds `maxRetries: 3` and `baseDelayMs: 2000` (`pi-coding-agent` `dist/core/settings-defaults.js` lines 19
and 20),
so the copies match today.
But the page says `START_ATTEMPTS = 3` "is the same kind",
and it is not:
its docstring (`driver-constants.ts` lines 120 to 129) rests on a measurement of 1,936 finished runs,
and nothing in it copies Pi.

Mend:
list them,
name each owner (Neuralwatt's guide,
Alibaba's FAQ,
Pi's settings defaults),
say whether each is a read or a typed copy,
and drop the sentence that puts `START_ATTEMPTS` with the Pi copies.

### Finding 9: the headline count does not say what it counts

Page:
160 to 167 and 359 to 376,
1510 to 1519.

Wrong:
"108 limit literals in 14 shipping files" is the page author's inventory script
(`keep/inventory-of-typed-limits.mjs`,
read) counting only the listed token identifiers assigned a literal.
Its 108 holds 69 recorded Neuralwatt values,
26 Qwen facts values,
4 values from two scripted verification providers
(`goal/src/pi-runtime-verifier-provider.ts` and `guardrail/src/pi-runtime-verifier-scripted-provider.ts`,
classed "shipping" because their names do not start with `verify-`),
one documentation example (`review-contract.ts:439`),
2 Qwen defaults,
2 Neuralwatt defaults and 4 in `model-pools.ts`.
It does not hold the six pool counts,
the goal and advisor budgets,
or the usage thresholds that the same section lists.
"The file's fourteenth literal in the count" (page 369) is muddled:
fourteen is the count of files.

Mend:
say in one sentence what 108 is and what it leaves out,
or drop the headline.

### Finding 10: things settled in the text that the owner did not decide, and one that contradicts itself

Page:
47 to 83 ("What is already settled"),
415,
449,
1032 to 1056,
1455 to 1474.

Wrong:

- "No fix types a window,
  a margin or a reserve" and "a refusal for size is handed to the next member" are listed as settled.
  The decision record gives them as "What the session takes from that,
  as the project's decision",
  in a record marked "Unapproved and non-final",
  after the owner's sentence about context limits.
  The owner's words are "Nothing should manually set context limits to a number" and "Any limit someone else owns".
  Extending "context limits" to "a margin or a reserve" is the session's reading.
  The page marks it "the project's reading",
  which is fair,
  but then lists it under "already settled,
  and is therefore not asked".
- "By the rule that a stand-in's numbers are the test's own input they are allowed to be anything" (page 415;
  again at 155 and 449).
  I searched `AGENTS.md`,
  `doc/` and the plugin's README and docs:
  the phrase occurs only in the page.
  `MGN` says tests "never use magic numbers... derive values from the named constant,
  the input,
  or the relation under test",
  with no stand-in exception.
  This is the page's own pick presented as a rule.
- The three-part test that separates "a recording" from "a typed number" (page 1032 to 1056)
  is the page's invention and decides the central policy question,
  then concludes "the Neuralwatt recording is a cache with a citation and the Qwen facts table is a typed number".
  It contradicts itself:
  criterion three says a recording is a cache when it is "only a fallback,
  with the live endpoint read first" (page 1051 to 1052),
  yet page 233 says the Neuralwatt snapshot's numbers "serve on every start until that refresh answers,
  and always when the host forbids network",
  and page 1012 says the snapshot "is served before any live read".
  By the page's own criterion the Neuralwatt snapshot is a typed number with a citation too.
- "Build time" is read as satisfied by a hand-run task.
  The owner's example is Rust macros:
  the number is produced by the build itself.
  `refresh-snapshot` is a task a person runs;
  it `depends = ["build"]`,
  not the reverse
  (`neuralwatt-listing/mise.toml` lines 37 to 40,
  and its last line asks a person to edit the date).
  The page says "The read is at build time;
  only the date is at hand" (1464).
  Whether a hand-run regenerate counts is the owner's to say.

Mend:
mark each of these as a pick with its reason,
or turn it into the policy question (question 2 rewritten).

### Finding 11: factual slips

Page and evidence:

- "The pool's 5 sits inside the top tier's range" (page 696;
  "is inside the top tier's published range" at 1490;
  "six to eight agents" at 352).
  The Alibaba Token Plan FAQ lists Pro as "6-8 Agents" (`keep/provider-reads/alibaba-tpfaq.txt`);
  5 is below that range and above Standard's "3-4".
- The advisor's "32_000 is a request budget the advisor clamps to the route's own advertised capacity... so the
  route's number wins" (page 389 to 391).
  The clamp is in `advisor-client.ts` 253 to 272 for the request,
  but the context budget in `advisor/src/context.ts` lines 240 to 248 still subtracts
  the configured `maxAdvisorOutputTokens`,
  not the clamped value;
  the typed reserve stands in the budget.
- "Provider endpoints,
  fetched with `curl` from the worktree on 2026-11-30" (page 1546),
  while the listed times are 2026-11-29T23:17 to 23:18 and the page was written 2026-11-29T23:36.
- The quoted record sentence "most likely because the answer's room counts against the same window" (page 879)
  is no longer in the current record,
  which now says the reading "is an inference,
  consistent with Pi's own `clampMaxTokensToContext`... and it is not measured".
- Question 3's "Synthetic" (finding 4);
  question 4's "options.maxTokens" and "15%" (finding 1).
- Page 1636:
  "Question 2 is a code deletion either way":
  option C keeps the code.

Mend:
correct each.

### Finding 12: line citations to the fallback plugin are stale after merge `d4d72a0c5a`

The plugin's source changed on 2026-11-30 after the page was written (the page cites the state before the merge).
Where the page's account of that plugin is out of date:

- `model-pools.ts` lines 128 to 131 (`PROVISIONAL_LIMITS`) are now 141 to 144;
  line 206 (`return PROVISIONAL_LIMITS`) is now 219;
  the docstring the page quotes was rewritten (it now names what reads the value and when,
  and the control that holds it).
- `src/index.ts` "around line 108" (`memberLimitsReader`) is now line 130;
  "around line 330" (the `session_start` handler) is now 348 to 366.
- `src/dispatch-request.ts` line 197 (`memberWindow: physical.contextWindow`) is now `src/member-attempt.ts` line 166:
  `dispatch-request.ts` fell from 476 to 228 lines and a new `member-attempt.ts` holds the attempt.
- `src/verify-stand-in-members.ts` lines 38,
  39,
  47,
  48 are now 42,
  43,
  51, 52.
- `src/member-attempt-options.ts` lines 62 to 67 and `src/verify-held-model.ts` lines 137 to 147 are unchanged.
- New since the page:
  `request-too-large.ts`,
  `verify-provisional-limits.ts`,
  `verify-size-refusal-arms.ts`,
  the learned size bound,
  the size-refusal handoff,
  and the README section "A refusal for the size of the request" (line 516) with the paragraph at lines 898 to 930.
  The page's picture (the pool "does not hand a size refusal on",
  and the router compares only the input with nothing kept) is the pre-merge one.
  Everything the page says in "What the pool advertises,
  and what the run actually meets" (644 to 653) is a description of the failure before the merge.

Mend:
refresh the citations and say in the preamble which commit of the plugin the page describes.

### Finding 13: the questions are not yet in a form an owner can answer cold

Page:
1174 to 1453.

Wrong,
per rule `OPA`,
`ODM`,
`QSP`,
`QRX`:

- No option carries a concrete example with real inputs;
  the record has the numbers (a request of 519,384 tokens,
  a window of 524,288) and none appears in an option.
- Terms an owner who has not read the page does not have:
  "pool",
  "member",
  "bound",
  "binds",
  "`session_start`",
  "`PROVISIONAL_LIMITS`",
  "head member",
  "admission".
- Options are listed in label order,
  not rank order (questions 1,
  2 and 5 rank A,
  then C,
  then B but list A,
  B,
  C);
  the question tool wants best first.
- Question 5's options B and C can both be done (read here,
  and ask the maintainers),
  so they are complements,
  not alternatives.
- Question 3's option A bundles two decisions (read Neuralwatt's count;
  keep the owner's numbers for the rest as a setting) so "read where published and learn from refusal elsewhere" is
  unreachable.
- Question 5's recommended option A changes no code and writes a note.
  That is a documentation change the page's author can make unasked,
  and the page's own Option B text (line 971) calls reading Pi's copy "deferring,
  not reading from the owner",
  so the recommendation asks the owner to accept as "read from its owner" the very thing the page's own Option B text
  says is not.
  Option C asks the maintainers of the two packages;
  for Pi's catalog the record's upstream section says a new issue
  from an account outside `APPROVED_CONTRIBUTORS` is closed automatically and this account is not on the list
  (I did not check the third-party Synthetic package's tracker).
- Question 2 option C is not an option an owner can choose:
  it is the status the rule already forbids,
  listed as an alternative.

Mend:
use the rewritten questions.

### Finding 14: questions that a measurement could answer, or the record already answers

Page:
question 2 (the page says "one measurement answers" at 1291),
question 3,
and question 4.

Wrong:
question 4 was measured in the record (finding 1).
Question 2's cost was one command (`pi --list-models` with the pool installed) or one read of plugin text (finding 3);
the page's own words call it "one measurement".
Question 3's inputs (the account's `floor`,
`flex_floor`,
`effective_concurrency`) are one authenticated call away,
which only the owner's session can make;
the page asks the owner to rank readings before anyone has seen what number a reading would give.
Rule `QF1` and `QAB` say measure first.

Mend:
make the measurements and state their results before asking.
I did not run `pi --list-models` (it loads the account's Pi configuration,
which I was told not to print or copy),
nor any authenticated provider call.

## Minor findings

### Finding 15: the account's Pi configuration holds typed windows the page does not reconcile with the decision record

Page:
"The counts,
measured" (1536 to 1541:
"5 `modelOverrides`,
each naming `contextWindow`").
The decision record (lines 1735 to 1749) says "this account's Pi configuration holds no model with a typed window
(three providers,
no model rows)".
Five overrides that name `contextWindow` are five typed windows,
applied last (page 566 to 570).
By line count only:
`~/.pi/agent/models.json` has 5 lines containing `contextWindow`,
5 containing `gpt-`,
and none containing `deepseek-v4.1-flash`,
`kimi`,
`qwen4` or `claude`,
so they do not touch the writer's members;
I printed nothing else.
The page should say they exist,
say which models they name (the owner knows),
and note they sit outside the repository.

Mend:
add one sentence stating the five overrides and that they do not touch the writer's members,
and ask the owner only whether the rule is meant to reach the account's own configuration.

### Finding 16: the fixture is the only typed copy of two members' windows

Page:
449 to 470.
`member-limits-fixture.ts` lines 31 to 50 hold Synthetic's 524_288 and opencode-go's 1_000_000 with 384_000.
Neither number is in shipping code of this repository (the page itself says they come from Pi and a third-party
package),
so for those two members the fixture is the only typed copy here,
not "a second typed copy of the same provider numbers the sources carry".
The page's mend ("the fixture reads the same table the shipped code reads") is impossible for them.

Mend:
say the two rows have no shipped table to read from,
and put them under the same policy as the opencode-go and Synthetic windows (question 5).

### Finding 17: smaller wording points

- Option D (page 994 to 1007) says a window treated as absent "makes it compact never and then refuse at every member
  in turn";
  nothing measured it.
- "Five,
  fewest first" (page 1176) does not say what is counted.
- The page labels Neuralwatt's 24 against 27 entries as drift read "today";
  I reproduced the exact difference at 2026-11-30T02:33 (six gone,
  three arrived),
  so this one is right.
- The page's evidence for Synthetic's documentation was "a search engine's copy of the page" (1577 to 1579);
  the quotas page I fetched directly agrees with the quoted fields and has no concurrency field.

Mend:
say what "fewest first" counts,
mark Option D's claim as unmeasured,
and cite the page that was fetched directly.

## The five checks, answered in one place

### Check 1: is the list whole

No.
Findings 7 and 8 name entries it misses,
with path and line,
and say who owns each;
finding 9 says what its headline count does and does not hold;
finding 6 names entries it lists and then leaves without a proposed read.
The search I ran,
its controls and its first false empty are in "The independent search".
Before I trusted any empty result I proved the helper on two known lines
(`member-capacity.ts:162`,
`model-pools.ts:141`).

### Check 2: owners and reads

The windows of the four members:
named rightly,
and the fields exist.
I opened each and found the field:
Neuralwatt `max_model_len` 1048560 and `metadata.limits.max_context_length` 1048560,
`max_output_tokens` 393216 for `deepseek-v4.1-flash-flex`;
Synthetic `context_length` 524288 and `max_output_length` 65536 for `hf:deepseek-ai/DeepSeek-V4.1-Flash-1017`;
OpenCode `limit.context` 1000000 and `limit.output` 384000 for `deepseek-v4.1-flash`,
plus `go.monthly_usage`;
Alibaba's page "Max Input Length 1000000,
Max Output Length 393216,
Context Window 1000000";
Pi `contextWindow ?? 128000` and `maxTokens ?? 16384` at `provider-composer.js:110-111`,
and in `docs/models-configuration.md` lines 53 and 54.
Reads that rest on something that is not there or does not mean what the page says:

- Alibaba `model_info` on the Token Plan host:
  absent by the cited audit (finding 5).
- Neuralwatt `effective_concurrency` as a "live" count:
  the guide says it is not (finding 4).
- Pi's output cap in `options.maxTokens`:
  not found in the source read (finding 1).

Where the owner is named less than rightly:
the Qwen facts table is attributed to Alibaba,
but the typed values are copies of Pi's catalog by a settled decision
(finding 5);
the pool's 20 for the flex lanes is the owner's 22 minus a margin of two,
so the owner of that number is partly the owner (finding 4).

### Check 3: decided, picked, asked

Finding 10 lists what the page settles without the owner's decision;
findings 4 and 5 list owner decisions it leaves out;
finding 13 lists questions whose recommended answer is the page's own text called "deferring".

### Check 4: the five questions

Answerable cold:
none of them (finding 13).
Already shipped or measured:
questions 1 and 4 (findings 1 and 2).
Rests on facts the cited files settle:
question 2 (finding 3).
Rests on a provider claim the provider contradicts and on a row that does not exist:
question 3 (finding 4).
A documentation change presented as a decision,
with a recommendation the page itself called deferring:
question 5 (finding 13).
Adjacent-pair reasons are given for every pair in all five,
which is sound.

### Check 5: does the page type a limit as a number in its own proposal

No new number,
margin,
fraction or default is introduced by any proposed design.
Three proposals keep existing typed numbers by design:
question 2 option C keeps 128_000 and 16_384;
question 3 option A keeps 5,
20,
20,
20 and 5 as "a setting" without saying whether that satisfies `OLR` (a read,
or learned from a refusal) or only `LQM` (an owner decision cited beside the value);
and option E keeps the recorded snapshots.
Question 4 option A leans on Pi's own margin constants (4,096,
0.15,
32,768),
which are Pi's,
not typed by the page.
The page should state,
for question 3 and option E,
which rule each retained number is offered under.

## The five questions, rewritten

Each question here stands alone,
ranks its options best first with the reason for every adjacent pair,
and marks the recommended option.
The slots are one-to-one with the page's questions;
withdrawn slots say why.
New questions are listed after them.
Every example number here is taken from a file or a fetch named in the findings.

### Question 1: withdrawn

Reason:
already shipped and recorded (finding 2).
Replacement:
a report line to the owner,
not a question:
"A member's size refusal now teaches the pool the size it refused for the rest of the session,
and nothing lets a provider that raises its window be asked at that size again until a new session (merge `d4d72a0c5a`,
record lines 292 to 327).
Say if a learned size should lapse."

### Question 2: may a typed copy of Pi's own default window stay in the code?

As put to the owner:
"Pi gives any model that declares no window a context window of 128,000 tokens and an output cap of 16,384.
This repository writes those two numbers in five places:
the virtual writer's placeholder before a session starts (`package/pi-plugin/rate-limit-fallback/src/model-pools.ts`
line 141),
twice in the Neuralwatt plugin (`src/constants.ts` lines 22 and 28),
and twice in the Qwen listing package (`src/model-facts.ts` lines 126 and 134).
Only the first is held to Pi by a test that fails when Pi's number changes.
Your rule says a limit someone else owns is read from its owner at build or run time and never typed.
The writer has to announce some window when Pi starts,
before any session exists,
because Pi resolves `--provider=rate-limit-fallback --model=writer` before it starts the session,
so it cannot announce none.
How should the five copies be kept equal to Pi's?"

#### Option A: Generate them at build time from the installed Pi (Recommended)

How:
a build step asks the installed Pi,
through its public `ModelRuntime`,
which window it gives a model that declares none
(the existing test `verify-provisional-limits.ts` already does this),
and writes the two numbers into a generated file that the five places import.
No source file types them.
Example:
with Pi 1.7.0 the step writes 128000 and 16384;
if Pi 1.8 changed the window to 200000,
the next build writes 200000 with no edit.
Stores:
one generated file per package,
rewritten on each build.
Gives up:
each of the three packages needs the installed Pi when it builds,
and a Pi release that changes how the default is composed fails the build until a person repairs the step.
The Qwen listing package is harness-neutral (its README lines 1 to 15:
no Pi types,
shared with the DSH plugin,
no Pi dependency),
so for it this couples a neutral package to Pi.

#### Option B: Keep the typed numbers and add the existing test to the four unchecked copies

How:
each package gets the same check,
which composes a window-less model through the installed Pi and compares.
Example:
with Pi 1.8 at 200000 the test run fails and a person edits five places.
Stores:
five typed numbers and four more tests.
Gives up:
your rule's word "read":
a test compares and does not read,
and a copy can be stale between test runs.

Ranking:
A > B,
because A leaves no typed value to go stale and matches your note that build time is fine (Rust macros),
while B keeps five typed numbers that a person must edit on every Pi change;
B stays an option because it costs one test per package and nothing at build.
A mixed answer is reachable:
A for the Neuralwatt plugin and the fallback plugin,
B for the neutral Qwen listing package.
Leaving the copies out is not offered:
an extension's model gets only the limits in its own definition (`provider-composer.js` lines 133 to 150),
and what Pi does with an absent window has not been measured.
Your answer would also be applied,
where the owner exposes the number,
to Pi's tool-output ceilings in the `truncate` package
(Pi exports `DEFAULT_MAX_BYTES` and `DEFAULT_MAX_LINES`);
Ghostty's title limit and Node's timer maximum have no exposed value to generate from and would be named in a note
instead.

### Question 3: what sets how many runs the driver puts on Neuralwatt at once

As put to the owner:
"The driver limits how many Pi runs may be on one provider account at once from a table
(`package/pi-shared/subagent-driver/src/pool-limits.ts`):
qwen DeepSeek 5,
Neuralwatt standard 0 (you closed it),
Neuralwatt flex 20 (your 22 minus 2),
opencode-go 20,
Neuralwatt Kimi flex 20 (closed),
and qwen4-max-preview 5.
Synthetic has no row.
Only Neuralwatt publishes a count the account can read:
`GET /v1/rate_limits` returns,
per model,
`floor`,
`flex_floor`,
`burst_ceiling` and `effective_concurrency`.
Its guide says the burst ceiling is 'an upper bound,
not a guarantee',
that `effective_concurrency` may read the ceiling while the service enforces as low as `floor`,
and to plan around `floor`.
On 2026-11-19 you decided the router reads such an endpoint at refusal and not at admission,
and that the cap a refusal reports beats a published ceiling because 'the published number is the plan's promise'.
What should set the Neuralwatt rows?"

#### Option A: Keep your numbers, label each row by its source, and let a refusal's cap win for the rest of the batch (Recommended)

How:
the rows stay as they are,
each with a label (your words,
or a measured refusal);
when a run ends on a 429 that names a cap,
such as 'max 22 in flight at once',
the driver uses that cap for that pool until the batch ends.
Example:
flex stays 20;
a refusal naming 15 makes it 15 for that batch,
and the next batch starts at 20.
Stores:
the six numbers and a label for each.
Gives up:
the numbers stay typed (justified by your decisions,
not read),
and the first refusal in a batch ends one run.
Proposed,
not verified:
the driver has no code today that reads a cap a 429 names
(a search of the driver's non-test sources for "in flight",
"slots in use" and "Concurrent limit" finds only comments in `pool-limits.ts`);
the refusal lands in the router,
so this would be new work that carries the cap from a run's summary or events to the pool table.

#### Option B: Keep your numbers and labels, and learn nothing

How:
labels only.
Example:
a refusal naming 15 changes nothing;
the next run still goes to 20.
Stores:
the same.
Gives up:
the table stays as stale as it is today,
with the reason now readable.

#### Option C: Read Neuralwatt's published floors at launch

How:
before admitting a run the driver calls `/v1/rate_limits` with the account's key and takes `flex_floor` for the flex
rows and `floor` for the standard row.
Example:
the guide's sample for a Standard account shows `flex_floor` 7,
which would cut the flex row from 20 to 7,
a number you overturned on 2026-11-11 as an assumption.
Stores:
nothing for good.
Gives up:
the driver would need the Neuralwatt key (not established that it can read one),
one request per launch,
and your 22 minus 2 would give way to a published minimum.

Ranking:
A > B > C.
A beats B because it follows your 2026-11-19 principle that a refusal describes the account as it stands,
at the price of one ended run per refusal;
B beats C because it changes nothing you decided,
while C replaces your number with a minimum the provider calls a floor and puts a credential in the driver.
Before asking,
read the account's own `/v1/rate_limits` once (only the owner's session can)
so the example shows this account's numbers.

### Question 4: withdrawn

Reason:
measured,
and the measurement says the option does nothing (finding 1).
Nothing replaces it:
the handoff and the learned size already answer a refusal below a published window,
and what Synthetic's `context_length` counts is Synthetic's to state.

### Question 5: how opencode-go's window is kept equal to OpenCode's own

As put to the owner:
"The virtual writer has four members.
Qwen and Neuralwatt get their windows from this repository,
Synthetic from a third-party Pi package that reads Synthetic's own model list when Pi starts,
and opencode-go from a row inside Pi's bundled catalog
(`@earendil-works/pi-ai` 1.7.0,
`dist/providers/data/opencode-go.json`:
window 1,000,000,
output 384,000).
OpenCode's own model list needs no key and returns the same pair today
(`GET https://opencode.ai/inference/go/v1/models`,
`limit.context` 1000000,
`limit.output` 384000,
read 2026-11-30T02:33:50-05:00).
The router compares each request with that member's window,
and the window is as old as the installed Pi.
How should opencode-go's window be kept equal to OpenCode's own?"

#### Option A: Keep Pi's row and write down whose number it is

How:
one sentence in the plugin README where the members are named;
no code change.
Example:
if OpenCode raised the window to 2,000,000 tomorrow,
the writer would keep advertising 1,000,000 until a Pi release carried the new row.
Stores:
a note.
Gives up:
the number stays typed,
in Pi,
and follows Pi's release cadence.

#### Option B: Keep Pi's row and add a check against OpenCode's list (Recommended)

How:
a test,
run by a person or by CI,
fetches the list and fails when `limit.context` or `limit.output` for
`deepseek-v4.1-flash` differs from what Pi's registry reports for `opencode-go`.
Example:
with the list at 2,000,000 and Pi at 1,000,000 the check fails and the owner decides whether to wait for Pi or
override.
Stores:
one test and no number.
Gives up:
a network test,
and it detects without reading:
Pi's number still serves until someone acts.

#### Option C: Read OpenCode's list at start and re-declare opencode-go's models from it

How:
the plugin registers the provider `opencode-go` with a `models` list built from OpenCode's own list,
so the window and output cap come from `limit.context` and `limit.output`.
Pi replaces a provider's whole model list with the one an extension supplies (`provider-composer.js` lines 189 to 196),
so every opencode-go model,
not only this one,
would have to be re-declared from the listing.
Example:
with the list at 2,000,000 the writer advertises 2,000,000 at the next start,
with no Pi release.
Stores:
nothing for good.
Gives up:
the plugin would own a provider Pi ships (37 entries in today's list:
31 chat,
3 decision and 3 embedding);
a failed read would have to leave the provider unregistered so that Pi's own row stays,
which is code to write;
and one request of about 49 KB at each start.

Ranking:
B > C > A,
because B turns a silent mismatch into a failing check for the cost of one network test,
while C changes what every other opencode-go model looks like in Pi to fix one number;
C beats A because C reads the owner and A only records that the number is Pi's.
Synthetic needs no question:
its package reads Synthetic's own list at run time (`extensions/models.ts` lines 265 and 266),
and the 524288 in its fallback table serves only when that read fails,
which belongs in a note.
Option A's note is a documentation change the page's author can make without asking.

### New question N1: how the Qwen facts table is kept (ask only after one measurement)

Measure first:
whether the account's Token Plan key can call Model Studio's `GET /api/v1/models`
(`doc/audit/qwen-token-plan-individual-model-facts-2026-11-11.md` lines 186 to 190 record it as unknown).
Only the owner's session can make that call.
If it can,
option B of N1 is real;
if not,
only A remains.

As put to the owner:
"The head member's window and output cap come from a table of thirteen chat rows
(`package/agent-harness-shared/qwen-token-plan-individual-listing/src/model-facts.data.ts`),
each at a window of 1,000,000 tokens with output caps of 131,072,
65,536,
384,000 or 393,216.
On 2026-11-11 you settled that a Pi catalog row wins and keeps Pi's numbers byte for byte
(`doc/planning/qwen-token-plan-individual-provider.md` lines 251 to 267).
The Token Plan list the code reads returns only ids.
Alibaba's model page states an output cap of 393216 for this model family today;
the table holds 384,000 for `deepseek-v4.1-flash-1017`.
Your rule of 2026-11-29 says such a number is read from its owner at build or run time.
Which governs the table?"

#### Option A: Keep the table as a recorded exception, and make the existing drift check fail (Recommended)

How:
the `refresh-snapshot` task already compares the table's window and cap with the models.dev `alibaba-token-plan` slice
and prints the differences;
it would exit non-zero on one,
and the table's header would say it is an exception and why.
Example:
it would exit non-zero wherever models.dev's `limit.output` differs from the table's `maxTokens`;
which number models.dev carries for the DeepSeek V4.1 Flash rows I did not read.
Stores:
the table and a failing check.
Gives up:
the numbers stay typed,
and the comparison is against an aggregator,
not the owner.

#### Option B: Generate the table's numbers at build time from Model Studio's list (only if the measurement succeeds)

How:
a build step reads `model_info` per model and writes the rows,
refusing to guess where it is absent.
Example:
the step would write 393216 for the DeepSeek V4.1 Flash rows where the table holds 384,000.
Stores:
a generated file.
Gives up:
the build needs the account's key and the network,
and the 2026-11-11 rule is retired.

Ranking:
if the measurement succeeds,
B > A,
because B reads the owner and ends the drift;
if it fails,
A is the only option and the owner is only asked whether to accept it as an exception.
Learning the window from a refusal is not offered for this table:
Pi needs a window when the model is registered,
to decide when to compact.

### New question N2: do the goal reviewer's and advisor's typed reserves count under your rule?

As put to the owner:
"The goal reviewer subtracts 16,384 tokens of output room and 256 of framing from a model's window,
then turns tokens into characters at four per token;
the advisor subtracts 32,000 and 256 the same way
(`package/pi-plugin/goal/src/constants.ts` lines 55,
60 and 65;
`package/agent-harness-shared/advisor/src/constants.ts` lines 51 and 56).
They are the code's own requests,
not a provider's limits,
but the 2026-11-29 record says no fix types 'a window,
a margin or a reserve',
and none of them cites a measurement.
Do they count?"

#### Option A: No: they are our own requests, so cite a measurement beside each (Recommended)

How:
keep the values,
and write beside each the measured length of past reviewer verdicts or advisor answers that justifies it,
as the rule for shipped limits asks.
Example:
beside 16,384 would stand the longest verdict measured in the recorded goal reviews.
Stores:
a citation per value.
Gives up:
the values stay typed.

#### Option B: Yes: derive them from the model

How:
take the output reserve from the candidate's own published output cap,
and the token estimate from Pi's `estimateContextTokens`.
Example:
a candidate with an output cap of 65,536 would reserve 65,536 of its window for a verdict that is a few hundred tokens
long.
Stores:
nothing.
Gives up:
evidence room,
since a model's cap is a ceiling and a reviewer's need is far smaller;
and the 256-token framing allowance still has no owner to read from.

Ranking:
A > B,
because a reviewer's need is the reviewer's own and a model's cap is not that need,
so B spends evidence room to avoid a typed number that a cited measurement makes honest.
Separately,
and not a question:
the goal and advisor budgets could use Pi's estimator in place of a typed four characters per token,
as the router already does (`src/request-size.ts`).

## What is sound

- The owner's words are quoted verbatim and placed correctly:
  "Nothing should manually set context limits to a number.
  I consider that a code smell.",
  "Any limit someone else owns",
  and "build time is fine too.
  Example:
  Rust macros."
  all appear in the decision record (lines 1701 to 1810),
  and rule `OLR` is quoted exactly (`AGENTS.md` lines 1625 to 1630).
- The Qwen facts table counts (thirteen rows,
  the listed window lines,
  caps five,
  two,
  five and one) and the Neuralwatt snapshot counts (27,
  27,
  15,
  69 literals) are right,
  as is the `allowNetwork` gate at `neuralwatt/src/provider.ts:262`.
- The Neuralwatt drift (24 live ids against 27 recorded,
  six gone,
  three arrived) reproduces exactly from a fetch today.
- The listing fields and values the page cites for Synthetic,
  OpenCode and Neuralwatt exist as quoted,
  and so do the quoted Neuralwatt documentation sentences on what `max_context_length` counts and the `scope` field,
  Alibaba's 393216 and tier ranges,
  Pi's documented defaults,
  the OpenCode usage endpoint,
  and the Synthetic quotas page with no concurrency field.
- The driver's pool table rows,
  their provenance statements (the 5 taken from a sibling model,
  the 20 as 22 minus 2,
  the closed rows) match `pool-limits.ts`.
- The cited Pi sources match (`provider-composer.js` 110 to 111 and 380 to 383,
  `main.js` 326 and 810 to 813,
  `list-models.js` 24 to 47,
  `overflow.js` has no pattern for "Context limit exceeded",
  the Synthetic package's lines 265 and 266 and its fallback row).
- The page is candid about what it did not verify (the Alibaba host,
  the plan tier) and marks itself unapproved and not final.
- Its central diagnosis,
  that reading a number is necessary but not sufficient and the refusal path has to carry the run,
  agrees with the record and was the right frame.
- The test-literal triage (boundary values that cannot be confused with a real window,
  small windows that reach a clamp) is reasonable;
  I spot-checked the openai-fast literals and the `contextWindow: 512` line.

## What I did not check, and why

- No authenticated provider call,
  and no Alibaba `model_info` call:
  I used no credentials.
  What a read would put in the pool table for this account is therefore unknown (finding 4),
  as is whether the Token Plan key can call Model Studio's list.
- I ran no Pi (`--list-models`,
  command-line sessions),
  no tests,
  no builds and no `mise` task,
  by the limits set on this read.
  Statements about what Pi does at load rest on the repository's own comments and controls and on the installed `dist`
  sources,
  not on a run.
- I did not rerun the page author's inventory script.
  I read it and its output file and summed the shipping rows to the page's 108 in 14 files;
  I did not reproduce the page's 626 lines in 104 files (my regex at this HEAD gives 586 in 103).
- I read the cited test and fixture lines,
  not all 128 test and 63 fixture literals.
- I diffed only the plugin files the page cites across merge `d4d72a0c5a`;
  other files that merge changed (`rate-limit-evidence.ts`,
  `member-capacity.ts`,
  `member-admission.ts`) were read for the points in the findings only.
- I did not open the Pi source repository on GitHub,
  only the installed 1.7.0 `dist` (the Qwen table's header names pi-ai 1.5.2,
  which I did not read).
- I did not establish whether the driver can read the Neuralwatt key.
  I did read `applyExtension` (`provider-composer.js` lines 189 to 196),
  which shows an extension's `models` replace the provider's whole list,
  but I did not run a plugin that does it.
- I fetched `docs.synthetic.new/docs/openai/models` neither directly nor through a search engine;
  the Synthetic listing endpoint itself I did fetch.
- Pi's account configuration was queried by line count only (finding 15);
  no value was printed or copied.
- No rendered check of this Markdown,
  and no linter run:
  the review is unrendered text.
- The main checkout moved while I read (merges at 02:38 to 02:43 and later);
  the line numbers for the page's own text are from the page as committed (unchanged since 2026-11-29T23:36:39-05:00),
  and the others were re-confirmed as the header says.
- Not opened at all:
  `package/pi-shared/model-review/src/attempt.unit.test.ts` (the page's small-window example)
  and the bodies of the openai-fast tests (I checked that their quoted literals exist,
  by count).

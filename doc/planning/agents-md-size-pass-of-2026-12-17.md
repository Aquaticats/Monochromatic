# Size pass over `AGENTS.md`, started 2026-12-17T01:20:47-05:00

The user asked to "Optimize the size of my AGENTS.md" in a grilling session.
Nothing in `AGENTS.md` changes before the user confirms the result.

The first pass is [`AGENTS.md` optimization](agents-md-optimization.md).
This pass has a record of its own because that file quotes retired rule codes,
which the forbidden-strings guard now refuses in any commit of it.

## Regrowth is expected

The user,
during this session:
"Optimizing AGENTS.md irregularly is expected and it's okay for growth like this to recur,
because model quirks,
my setup,
goals,
and the like change all the time."
So this pass proposes no size cap,
no standing budget and no change to how rules are added.

## Measured before the pass

Opus 5.5 tokens via `mise run //package/llm/token-count:count`,
bytes via `wc --bytes`,
rules by their code lines.

- The text that landed in `d03ec673e` on 2026-09-29:
   204 rules,
   31214 bytes,
   12930 tokens.
- `AGENTS.md` at `0fc00ece152`:
   308 rules,
   50908 bytes,
   19695 tokens.
- Between the two:
   107 rules added (7222 tokens),
   52 reworded,
   149 unchanged,
   and three gone.
- Generated `CLAUDE.md`:
   21305 tokens,
   of which the Claude-only preamble is 1617.
- Joining the lines inside each rule,
   with no word changed:
   `CLAUDE.md` falls to 19782 tokens and `AGENTS.md` to 18259.
   The `concat` rule of file-enforcer joins parts end to end and has no option that changes text,
   read from `file-enforcer.schema.json`.
- Codex reads up to 65536 bytes (`project_doc_max_bytes` in `~/.codex/config.toml`),
   so it still sees the whole file.

## Carried over from September

Adopted without asking,
open to veto:
the goal ranking,
the deletion authority,
the destinations for narrow rules,
codes kept by moved rules,
compact principles that stand in for many lint rules,
no formal adherence check,
and approval of before and after text in batches.
Compression keeps every number,
tool name and condition of a rule.

## Answers of round 1: 2026-12-17T01:22:32-05:00

The user picked these in the question tool.

- Which rules the pass goes through:
   "Whole file",
   so all 308 rules are reviewed again,
   the 149 unchanged since September included.
   Recommended was only the added and reworded ones.
- Line breaks in the generated `CLAUDE.md`:
   "Leave as is".
   Recommended was joining lines in the generated copy.
- Rules about this computer:
   "Split by cost of a miss",
   as recommended.
   A rule stays if missing it can lose data,
   kill sessions or stall work;
   a rule that only helps diagnose or measure moves to the skill for that work with its code.
- The Claude-only preamble:
   "Leave it out",
   so `.config/file-enforcer/claude-preamble.md` is not touched.
   Recommended was including it.

## Lint rules that overlap rules in the file: 2026-12-17T01:24:16-05:00

Read from `monochromatic-lint.config.jsonc`,
`package/config/oxlint/src` and the diagnostics in their sources.

- `rust/folder-uses-links` and `rust/file-order-in-folder` enforce `LYD`,
   `LYL` and `LYF` in the crates that switched them on.
   Their help text names the fix,
   so those three are candidates for one compact rule.
- `no-restricted-syntax/catch-binding` refuses a `catch` with no binding.
   It does not check that the value is logged or rethrown,
   so `LG2` still says more than the linter.
- `no-restricted-syntax/no-system-tmpdir` refuses the system temporary directory in TypeScript.
   `XTD` also covers commands,
   so it is not a pure restatement.

## Answers of round 2: 2026-12-17T01:27:29-05:00

The user picked the recommended option each time.

- Rules about starting and reviewing other agents:
   "Move the delegation-only ones".
   They go to the `pi-as-subagent` skill with their codes,
   merged with what it already says;
   the ones that also guide a session that does not delegate stay.
- Rules that say what a model already does unprompted:
   "Any regular reader".
   Such a rule goes only if Claude,
   DeepSeek and Codex are all judged to do it unprompted.
- Approval:
   "Changed rules in full".
   Each batch shows before and after text of every rule that changes,
   moves or goes,
   and lists the codes that stay.

Measured for the first answer from the tool calls in this machine's Claude Code transcripts,
for sessions begun after the `pi-as-subagent` skill was added on 2026-11-08:
7 of 9 sessions that delegated had loaded it before their first delegation.
Among sessions active since that date,
0 of 20 that edited Rust had loaded `dum-dum-non-ts` before the first such edit,
so a rule about Rust that must hold does not move there.
The counts come from pattern matches on tool input and say nothing about Pi or Codex sessions.

## Proposed text, not yet approved: 2026-12-17T02:15:24-05:00

Nothing here is in `AGENTS.md` or a skill yet.
The text each rule replaces is in `AGENTS.md` at `0fc00ece152`.
A rule named nowhere here was read and stays as it is.

Measured on the whole proposed file:
308 rules become 277,
50908 bytes become 44140,
and 19695 Opus 5.5 tokens become 16890.

While reading an earlier draft the user asked for more:

- "RBE: \"target workload\" - my impression of the wording:
   what?"
- "Also reasoning behind a rule doesn't belong in AGENTS.md".
- "I know I said optimize size,
   but this is also a prime opportunity to optimize wording and the like.
   Please do so."
- On leaving rules that were clear enough as they were:
   "that's probably a bad trade off."

So this version takes the reasons out of the rules and rewords every rule that could read better,
even where that saves nothing.
Each reason taken out is named beside its rule and goes to `doc/philosophy/agents.md` when the text is applied.

Claude Sonnet compared the first draft with the originals for lost meaning.
Claude wrote the draft,
so this was a second pass and not an independent review.
DeepSeek and Astra had begun reading a later draft and were stopped when the user asked for these changes;
they read this version instead.

`CRN` is open:
its old text could be read as allowing a retired code to be used again.
The new text reads it as changing a code only when it misleads,
because the guard refuses retired codes.
The user has not confirmed that reading.

What DeepSeek and Astra found:

- DeepSeek V4.1 Flash read every rule.
   Taken from it:
   `PX3`,
   `SZ1`,
   `NQH`,
   `NHR`,
   `RQB`,
   `GXD`,
   `LYL`,
   `OHW`,
   `ORG`,
   `WR5`,
   `MD5` and `TD1`.
   Not taken:
   moved rules called lost because the skills do not hold them until the text is applied;
   `KRV`,
   which the user decided;
   the `preview` field in `OPA`,
   which the question tool refused on 2026-12-17;
   and `BG3`,
   `QF1` and `NCD`,
   whose new text says the same.
- GPT-6.3 Astra was still reading when this was written.

### Checklist and delegation

#### WDQ

```text
WDQ:
Wondering whether something we control is a defect?
It is:
fix it.
Intended behavior that could confuse gets documented where its users meet it.
```

No longer says:
"so they are not confused".

#### SZ1, taking in SZ3

```text
SZ1:
Before an issue or a round,
say whether a real run met the finding's state and what is lost.
Met,
or loses work:
fix with a control.
Else one sentence,
never a round;
a review's Low defaults to that.
```

#### SZ4

```text
SZ4:
Size planning to the change:
note a decided few-sentence change in its plan by hand and build it,
with no planning round or page of its own.
```

#### IRW

```text
IRW:
Independent review means a reviewer from another model vendor than the author,
or the user.
A same-vendor subagent is a second pass:
label it so.
```

Moves to the pi-as-subagent skill.
No longer says:
"never as independent".

#### PFW

```text
PFW:
A review or audit gets paths to read,
whole files and the diff,
never prose.
It runs beside advisor,
never instead,
in the background:
never poll or kill it;
it may never return.
```

Moves to the pi-as-subagent skill.

#### A1T

```text
A1T:
One agent gets one task;
a different task goes to a fresh agent,
never a running or resumed one.
Split a task projected past one hour.
```

Moves to the pi-as-subagent skill.

#### NHX

```text
NHX:
Never rush an agent,
not even by hint (a due date,
"asap",
"urgent",
a release waiting on it):
hurry lowers its work.
Ask for the best result.
```

Moves to the pi-as-subagent skill.

#### DQB, taking in DQK

```text
DQB:
Before briefing,
grep `doc/decision/`,
`doc/planning/` and any package's `SPEC.md` and `doc/` for what bears on the task.
State each as the project's own,
with path and quoted lines;
contradict none.
```

Moves to the pi-as-subagent skill.

#### NLD

```text
NLD:
Every brief quotes the synthetic-load ban.
Before closing a subagent's worktree,
stop every process and `systemd-run` unit it left (`ps`,
`systemctl --user list-units`).
```

Moves to the pi-as-subagent skill.

#### XVW

Removed.
The pi-as-subagent skill already says it ("Who writes and who reviews");
the code goes beside that text.

#### LHZ

Removed.
The pi-as-subagent skill already says it,
and adds an integration pass before main;
the code goes beside that text.

#### MXA

Removed.
The pi-as-subagent skill already says it ("Agents at once");
the code goes beside that text.

#### KRV

Removed.
It contradicts the pi-as-subagent skill,
which holds the owner's instruction of 2026-12-01:
"Avoid running short reviews at all for now to deal with the limited capacity."

### Talking and asking

#### QWD

```text
QWD:
Try work now before calling it queued,
deferred,
or waiting for a free slot;
only a failed try defers it,
and deferring means writing it to the handover the same turn.
```

#### PX2

```text
PX2:
Proactivity keeps its limits:
destructive and external actions still need authorization.
```

No longer says:
that decision verbs return answers and preferences get asked,
which VRB and ASK state.

#### QF1

```text
QF1:
Measurable facts (sizes,
counts,
conf values,
file contents,
the user's pattern in repo artifacts):
measure,
never ask or guess,
cite inline;
so too before "small",
"fast" or "doesn't apply here".
```

No longer says:
that a dismissal is one `rg` or conf read away.

#### GXD, taking in RRG

```text
GXD:
Grilling a design:
get every dependency (crates,
libraries,
tools) picked first.
Before the user confirms shared understanding,
a cross-vendor reviewer outside this session reads it;
fold findings in.
```

No longer says:
why dependencies come first.

#### OPT

```text
OPT:
Distinct options:
pros + cons for each,
then "Ranking: B > A > C, because ..." giving the reason for every adjacent pair.
```

No longer says:
the scoring sentence,
which moves into RBE.

#### RBE

```text
RBE:
Rank options by how well each does the job we want it for,
never by likeness to what we use now.
Effort to build,
raw system calls or a new code path are costs to state,
never reasons to rank lower.
```

#### OPA

```text
OPA:
`AskUserQuestion`:
the question text ranks options with adjacent-pair reasons;
each `description` gives pros,
cons,
and why it ranks there;
best first,
marked "(Recommended)".
```

No longer says:
the `preview` field,
which the tool refused in this session on 2026-12-17.

#### PVQ

```text
PVQ:
A question showing a draft quotes its real text,
never a summary such as "[link]".
```

No longer says:
the second example.
Reason taken out:
a summary reads as a placeholder left in the draft.

#### QRX, taking in UQT

```text
QRX:
Anything the user must see or answer goes in the question tool,
batched,
each item explained in plain words,
never relying on the user recalling earlier messages.
```

No longer says:
the list "handoffs, proposals, flagged choices".
Reason taken out:
transcript prose may go unread.

#### OHW, taking in ODM

```text
OHW:
Each option says how it works (mechanism,
lasting changes,
what it gives up),
never only a label ("atomic"),
and shows each concept compared with concrete inputs,
its constraints and visible result.
```

No longer says:
the label "encrypted" as a second example.
Reason taken out:
a label is not a description.

#### QJ1

```text
QJ1:
Split a measured total by its logged steps before blaming one;
compare options step for step.
```

No longer says:
the first clause,
which QF1 now carries.

#### EVL

```text
EVL:
Usage/migration advice:
inspect usage/config,
parallel implementations,
TODOs/workarounds,
suppressions,
and policies.
Judge by what we want it to do,
not just today's jobs.
```

### Running commands

#### RGP, taking in RGT

```text
RGP:
Give `rg` a path (`.` or absolute),
and never `-r`,
`-rl` or `-ir` to recurse:
`-r` is `--replace`.
```

Reason taken out:
without a path `rg` may read stdin;
it recurses by default,
and `-r` silently rewrites matches in output.

#### ATH, taking in XTD

```text
ATH:
Scratch,
fixtures and caches go in `${HOME}/temp/agent` (`mkdir --parents`,
then `chmod 700`) or the build directory,
never `/tmp` or the harness scratchpad.
```

No longer says:
why the mode is 700;
that the device behind `/tmp` is unknowable.
Reason taken out:
reboots wipe those;
trust checks reject group and other bits;
the device behind `/tmp` is unknowable.

#### 1SF

```text
1SF:
Each run or subagent gets a scratch folder of its own;
its starter deletes it at the end,
keeping only `keep/` (reports,
logs,
measurements).
```

#### SFN

```text
SFN:
Name each scratch folder for what it holds and when:
`wrapper-commit-timing-against-real-git-2026-11-13`,
never `pkgrepair`.
```

No longer says:
the second bad example.
Reason taken out:
a stranger then needs no context.

#### LFF

```text
LFF:
Use long-form (`--flag`) CLI options,
not short flags.
No long form:
short flag stays.
```

No longer says:
the reason.

#### RXI, taking in RXS

```text
RXI:
Run each non-trivial command as a harness-managed background process in `systemd-run --user --scope --slice=agent-work.slice`,
with `CPUQuota`,
`MemoryMax`,
`TasksMax` sized to it and `IOWeight=1`.
```

No longer says:
"in every agent".

#### NQH

```text
NQH:
Never wait for a quiet host or clean checkout.
Design and measure for both as found,
alternating arms with a same-binary control,
and report counts.
```

Reason taken out:
other sessions load one and dirty the other.

#### NHR, taking in NHP

```text
NHR:
Normal here:
load,
swap,
GPU or memory pressure,
slow SSD or fsync,
full disks,
limits near exhaustion,
killed processes,
closed terminals,
odd filesystems,
DNS.
Maybe causes,
never excuses to wait.
```

No longer says:
broken pipe and mirror trouble as named examples.

#### FHU

```text
FHU:
Real jobs may use almost the whole host:
size `CPUQuota` near `nproc` minus a few threads,
`MemoryMax` near available memory;
run independent jobs in parallel.
```

No longer says:
the synthetic load reminder,
which NLG states.

#### CM5, taking in CM1

```text
CM5:
Run the narrowest task in the root or package `mise.toml`:
a package's as `task-run //package/<path>:<task>`,
never `mise run --cd` or a reflexive root `mise run test`.
```

#### SXD

```text
SXD:
Scratch under `~/temp`,
`keep/` included,
expires a day after its last change:
the session that started a run first rewrites its lasting results into the repository's records.
```

### AppArmor and OpenSnitch denials

#### AAW

Moves to the troubleshooting-doc skill,
text unchanged.

#### AAQ

Moves to the troubleshooting-doc skill,
text unchanged.

#### OSW

Moves to the troubleshooting-doc skill,
text unchanged.

#### OSQ

Moves to the troubleshooting-doc skill,
text unchanged.

### Editing code

#### NMJ

```text
NMJ:
Write scripts as `.ts`,
never `.mjs`.
```

Reason taken out:
node runs TypeScript directly,
and autofix runs have corrupted `.mjs`.

#### LYL, taking in LYD, LYC, LYF

```text
LYL:
In a crate,
each source folder's `uses/` folder links the folders its code uses,
and its top doc lists files in dependency order.
No folder or file loops.
Crates used go in `Cargo.toml`,
not `uses/`.
```

No longer says:
that cargo refuses loops between crates.
Reason taken out:
lint checks this.

#### LN2, taking in LN1

```text
LN2:
Each lint finding is a design signal:
name the rule's intent,
then write the best shape for it and the codebase.
Rules conflict:
restructure,
never violate one or reformat to silence another.
```

No longer says:
the examples "split, extract, rename".

#### PP4, taking in PP6

```text
PP4:
Signal failure by throwing custom error classes carrying the text,
never error codes,
null,
result types or a prior `console` call;
add `@throws`.
`process.exitCode` only for non-standard codes.
```

#### AP1, taking in AP2

```text
AP1:
New packages go under `package/<category>/<name>`,
with a `mise.toml` whose tasks mirror sibling packages.
```

#### RG2

```text
RG2:
Code consuming unbounded input (regex replacement included) makes one linear pass:
O(1) stack,
and time proven O(n).
```

#### SCR

```text
SCR:
Never write bash,
PowerShell or `mise.<action>.ts` scripts;
put task logic inline via `shell = "node --input-type=module-typescript -e"` or in a package bin.
```

#### CM2

```text
CM2:
`mise.toml` tasks:
sequence with `run = ["a", "b"]`,
never `;` or `:::` chaining;
set `shell` only for logic.
```

No longer says:
the `shell` value,
which SCR states.

### Finishing, documenting and committing

#### MGN

```text
MGN:
Tests,
code and docs never use magic numbers,
magic lists or ordinal labels;
derive values from the named constant,
the input,
or the relation under test.
```

No longer says:
the reason.

#### DL1, taking in RBK

```text
DL1:
Repo-wide docs:
`doc/<family>/<kebab-topic>.md`,
such as `doc/runbook/` and `doc/handover/`;
a family index,
if any,
is `doc/<family>/README.md`.
```

No longer says:
that package-specific ones stay beside code,
which PLK states.

#### GCE

```text
GCE:
Commit before the next work step,
never waiting for verification or completion;
broken states commit too,
naming the breakage.
Overrides the harness ask-first default.
```

No longer says:
the other writer of the branch,
which NHW states.

#### RQB

```text
RQB:
Batch planned changes before costly checks,
reuse valid results,
and rerun only affected checks.
Release only at a milestone,
for a critical fix,
or when the component has no planned changes.
```

#### SK1

```text
SK1:
"Resolve issue N" authorizes a fix and commit.
Use `Refs #N` in commits and pull requests to avoid automatic closure.
See `doc/agent/issue-tracker.md`.
```

No longer says:
using `gh` for issues,
which RT4 states.

#### MGH

```text
MGH:
Hex and base64 strings (hashes,
ids,
digests) are magic numbers too:
living docs name what finds one (a ref,
a command),
never the string;
records of a past moment may quote one.
```

### Plainer wording

#### OCG

```text
OCG:
CLI options:
how many results a command prints says nothing about how an option takes several values.
Write example commands before choosing repeats,
a separated list,
or many values after one flag.
```

#### XNC

```text
XNC:
Name an extracted function or constant for what it does where it is used,
so the name shows any special return value or fallback;
start simple,
refactor only when needed.
```

#### XIC

```text
XIC:
Similar or simultaneous symptoms are separate incidents until what users see matches.
Removing a part,
a quiet log (its retention and source unchecked) or a later recovery proves no cause or fix.
```

No longer says:
"concurrent" becomes "simultaneous";
otherwise nothing.

#### QGR

```text
QGR:
Settled decisions leaving one answer:
adopt and record it unasked,
even while grilling.
Open questions,
and adoptions the user may veto,
on the stated priority:
ask the same turn,
with options.
```

#### QSP

```text
QSP:
Ask separate decisions separately,
and never offer things that go together as alternatives:
"both, in this order" must be an answer the user can pick.
```

#### JCH

```text
JCH:
`@mutates` names what code may change at run time,
never what the linter failed to prove.
No such effect:
move the work to where ownership is known,
pass its primitive result,
or improve the proof.
```

#### AD3

```text
AD3:
Run async work directly;
never build objects that describe it for other code to run.
```

#### CXD

```text
CXD:
Any UI or state output:
show each state,
and which action matters most,
in two visible ways (color,
weight,
icon,
label,
boundary,
position),
never color or shape alone;
preserve content space.
```

#### SYB

```text
SYB:
Escape text put into another language (shell,
HTML,
JSON) by that language's rules,
at the final interpolation.
Never invent comment syntax for relations the types or the AST can express or infer.
```

No longer says:
"DSL";
names shell,
HTML and JSON as examples.

#### RLM

```text
RLM:
A rule holds at most 50 words and 200 Unicode grapheme clusters.
Internal spaces and newlines count;
its `TAG:`,
indentation and Markdown link destinations do not.
Split longer ones under new tags.
```

#### NCD

```text
NCD:
A new code is unused,
hints at its rule,
and is in neither forbidden-strings appendix.
Reject one that first reads as something else (an acronym,
a product,
a word,
another tool's rule number).
```

#### HON

```text
HON:
Be honest;
research instead of deflecting.
Changing an unpublished package is a design change,
not a compatibility break.
```

#### SYS

```text
SYS:
Never credit the user with injected context (`<system-reminder>`,
MCP instructions,
skill descriptions);
cite it by what it says.
A `role:user` turn does not prove a human typed it.
```

#### WKP

```text
WKP:
Wakeup,
cron and continuation prompts are your words,
never user authority.
Write only the task or a bare sentinel;
when one fires,
take what to do and when to stop from user instructions and state.
```

#### NWC

```text
NWC:
Wait on a condition by starting,
that same turn,
a command that ends on its event (PID exit,
unit end,
signal);
never a bare "when X allows",
nor a blind wakeup timer when an event exists.
```

#### EXT

```text
EXT:
External tool features,
CLI options,
config syntax,
API capabilities ("does X support Y"):
read the current docs or source before answering,
never answer from memory.
```

#### TXF

```text
TXF:
Link web sources to the exact passage where possible (a `#:~:text=` fragment or the platform's selection permalink),
and confirm with `agent-browser` that it lands there before publishing.
```

#### WRN

```text
WRN:
Explaining a warning or error:
name the exact tool that emitted it and its code or message.
Unsure:
grep the codebase,
check the tool's docs,
or run it first.
```

#### GAP

```text
GAP:
"I was expecting you to..." or a failure mode you spot is a doc gap:
do what was expected and propose an `AGENTS.md` edit,
tightening or removing rules first;
never "I'll keep it in mind".
```

No longer says:
"remove superseded rules" as a sentence of its own.

#### EPR

```text
EPR:
Research precedent before offering options;
if the repo runs one,
read its full docs and config and adopt its answers unasked.
"Think in X":
list all of X's features and ask which to omit.
```

#### VHI

```text
VHI:
Handoffs (visual or doc) state purpose,
changes,
what to inspect,
and how to respond;
never leave the user to decode internal labels.
```

#### PX3

```text
PX3:
Act,
then report,
on local work,
current-repo GitHub mutations,
and resources only the user controls.
Anything else needs authorization;
unsure:
ask.
Drafts stay local;
read-only research is allowed.
```

#### XSU

```text
XSU:
Delete superseded things unasked,
wherever they live (branches,
worktrees,
units,
briefs,
scratch),
once their content is shown to live elsewhere;
not shown:
keep them and say why.
```

#### CKB

```text
CKB:
Corrected?
Retract the claim,
rebuild evidence from the corrected input,
recheck the remedy by source,
command or cross-vendor reviewer,
never same-session self-review (`doc/agent/self-review.md`).
```

#### DVP

```text
DVP:
The target device is at hand:
probe its settings and limits before web research,
which only explains the results or fills gaps.
```

#### QIV

```text
QIV:
Before trusting "found nothing" or a count,
check what the run covered (stale cache,
one-file lint,
narrow fuzzer,
wrong assertion,
unawaited lazy suite),
and list what it did not exercise.
```

No longer says:
the words "validate scope, cache, harness, generator reach",
now "what the run covered".

#### ASK

```text
ASK:
Choices users feel and no measurement settles (preferred behavior,
features,
destructive actions,
values):
ask.
Internal test or fixture choices with no end-user effect:
decide and note.
```

#### QCS

```text
QCS:
When quality outranks cost,
options that differ only in price are not questions for the user:
pick the one that buys more evidence or better output,
record it,
and invite a veto.
```

#### QPM

```text
QPM:
Before options,
research and record the concepts they rest on,
even familiar terms;
separate facts,
assumptions and limits,
and try removing constraints first.
See `doc/agent/understanding.md`.
```

#### RXH

```text
RXH:
Research finds no evidence for X:
widen to comparable things (siblings,
peer platforms) before saying "no precedent".
State the searches run and the comparable evidence.
```

#### CB2

```text
CB2:
Before saying an external system "can't" or acts "by design",
read the source that decides;
black-box probes prove neither,
and offering workarounds says the same.
Surprised after your edit:
diff it.
```

#### RPB

```text
RPB:
A resource the user says exists fails one probe:
probe again,
then ask the user to reconnect,
re-authorize or restart it before calling it unreachable.
```

#### FCH

```text
FCH:
The deciding text is not in view (another doc,
later in the file):
fetch it or read on before concluding.
Never hedge ("likely contains") about text one read away.
```

#### NVS

```text
NVS:
Put the backing (a `path:line` just checked,
a command,
a doc) beside every confident claim about the environment,
an external tool or source.
No backing:
verify,
or label it a guess.
```

#### QRY

```text
QRY:
Check that a search ran and its lines match:
a bad `--type`,
masked stderr,
`head`,
`--limit`,
`-v` and hidden or ignored files mislead.
Compare with a broader search with no cap or filter.
```

#### TRB

```text
TRB:
An external tool prints a diagnostic:
`rg` its message in `doc/troubleshooting/`,
apply an authorized repair unasked,
follow recorded workarounds as written,
then recheck the tool.
```

#### LOG

```text
LOG:
Log entry points,
branches,
errors,
and async lifecycle.
A decision log keeps enough to reconstruct the verdict:
its inputs,
clause or source references,
model scores and fallback reasons.
```

#### TPF

```text
TPF:
Facade packages:
probe every exports-map subpath and confirm the runtime binding with `typeof`,
never by the root export or type definitions alone.
```

#### VUB

```text
VUB:
After a build,
deployment or install,
test what the user runs,
with its configured extensions,
skills and tool catalogs,
replaying the turns before the reported problem;
compiling is not enough.
```

#### DL4

```text
DL4:
Delete a doc only when its work landed and each durable fact in it (root causes,
workarounds,
tradeoffs) has a new home other than Git history;
read it first.
```

#### CRN

```text
CRN:
Change a rule's code only when it misleads,
updating every use at once.
Retired or rejected codes go in `forbidden-strings.append.local.txt`,
renamed identifiers in `forbidden-strings.append.txt`.
```

No longer says:
the word "reuse":
read here as "change a code",
to be confirmed by the user.

#### SLF

```text
SLF:
Each tagged rule makes sense alone:
never cite another rule's code or rely on a term only another rule defines.
Citing paths and docs is fine.
```

#### DCK

```text
DCK:
After a correction,
decision,
answer or check,
and before compaction,
update canonical docs that turn:
meanings,
requirements,
evidence,
assumptions,
limits,
rejections,
unknowns,
commits,
next step.
```

#### 1ST

```text
1ST:
The user's "I",
"me" and "future me" mean the human typing,
never Claude or a future session,
even in a handover.
```

#### SRC

```text
SRC:
Before saying a file (`AGENTS.md`,
`CLAUDE.md`,
`SKILL.md`,
settings,
harness prompt,
MCP instructions) states a rule or fact,
grep that file.
```

#### PX1

```text
PX1:
Take authorized steps unasked,
recovery and missing repros/checks included.
While a command verifies,
do independent work that leaves its inputs alone.
Stop only at completion or an external blocker.
```

#### PXQ

```text
PXQ:
"Completion" means the whole queue:
start every ready tracked item unasked,
not just the next.
Never end a turn on a report the user must answer with "continue";
low context is no reason to stop.
```

#### TSK

```text
TSK:
Broad requests:
one task-list item per major area,
each verifiable on its own,
never one umbrella item.
"In progress" means work or a run on it is live now;
waiting is "pending".
```

No longer says:
"multi-area".

#### TKT

```text
TKT:
Task-list titles name the work in plain words,
as an imperative,
under twelve words;
state,
commit hashes and evidence go in the task's description or the handover.
```

#### HLD

```text
HLD:
A precaution that makes work wait (a hold,
freeze,
serial order or stopped run) names the recorded failure it prevents.
None on record:
read the source,
then drop it or file the defect.
```

#### BG1

```text
BG1:
Conserve every resource,
even free ones:
time,
attention,
energy,
compute,
storage,
bandwidth,
money.
Take the cheapest step that covers the risk,
and justify extra work by what it catches.
```

#### BG2

```text
BG2:
Rerun,
re-review or send work back only for its own failing check,
a broken base,
lost work or an unmet goal,
never for a moved base alone.
Everything else gets one stated sentence.
```

#### BG3

```text
BG3:
Use the cheapest hand that can do the work:
a script for mechanical work,
your own for a fix one command verifies,
the agent that holds the context before a fresh one;
keep briefs short.
```

#### SZ2

```text
SZ2:
A state nobody has met but that could lose work gets the cheapest change that makes it safe (keep or refuse) and one control,
with no page of alternatives and no measurement.
```

#### FRC

```text
FRC:
Completion-time forecasts ("done today",
"takes a year") need a rate measured across the whole task.
Without one,
say you cannot tell and report measured progress.
```

#### QAB

```text
QAB:
Reading code only lets you infer what a change or revert will do,
or that behavior already matches a request:
run the built app or apply it in a fork,
measure,
then conclude.
```

#### QPC

```text
QPC:
"No difference" counts only from a probe shown able to find one:
first run a positive control,
a case that must move.
```

#### QNB

```text
QNB:
Comparing noisy measurements (timings,
benchmarks,
model or provider outcomes):
first measure the run-to-run spread on unchanged input;
a smaller difference is noise.
```

#### TVC

```text
TVC:
Report a timing only as a ratio to a control arm interleaved in the same round,
with its range;
an absolute time is context,
never a finding.
```

#### QWP

```text
QWP:
While the owner has set a priority,
questions off its path wait in `doc/handover/questions-for-the-owner.md`:
say that they wait,
and ask them the turn the priority's work is moving.
```

#### QNF

```text
QNF:
A question reworded for the owner adds no fact its source lacks:
check each added who,
where and to-whom against the source before asking.
```

#### QBP

```text
QBP:
The owner picks against your recommendation,
and no reason given convinces you the pick is good:
put them on the spot that turn.
Say why,
and ask for their reason before building it.
```

#### YKZ

```text
YKZ:
Before ranking options,
widen the list:
their libraries,
each program and service the repository already runs,
an unconstrained resource.
Design each until a disqualifying problem surfaces.
```

#### YSC

```text
YSC:
An owner's yes covers only what the option's text stated.
Anything it named by label alone ("encrypted",
"cached") is undecided:
say how it works,
then get a yes before building it.
```

#### EL4

```text
EL4:
Zero TODO,
FIXME or workaround hits mean discipline only if the search provably ran;
thousands mean debt.
Suppressions with a stated reason are healthy;
bare ones are debt.
```

#### GCL

```text
GCL:
Before doing or reviewing a cleanup of ignored files (`git clean -X`,
artifact deletion),
list them with `git clean --dry-run -d -X`.
```

#### GCR

```text
GCR:
Before cleanup,
look for stray git-dir entries at the root (`HEAD`,
`config`,
`hooks`,
`objects`,
`refs`) with `ls -d` and `git check-ignore --verbose`;
any hit makes safe cleanup part of the finding.
```

#### RT1

```text
RT1:
Use `rg` to search text and `rg --files` for globs,
not to browse directories.
Point `--hidden`,
recursive `grep` and unbounded `find` at named paths,
never the repo root.
```

#### RT4

```text
RT4:
Use `gh` for GitHub issues,
PRs,
release notes and repository metadata.
```

#### BRQ

```text
BRQ:
Briefs and notes list as requirements only what the user decided,
stated as the project's own,
citing its record,
implying no human owner.
Own ideas are suggestions;
ask first about inferred ones.
```

#### FBN

```text
FBN:
A user calling a cost fine or acceptable sets a bound,
never a stop:
keep improving it unless the user drops the goal.
```

#### TMO

```text
TMO:
Routine verification gets no external `timeout`:
use the command tool's session or polling,
and stop stale processes by PID.
Wrap only behavior under test or an unbounded runtime.
```

#### NXR

```text
NXR:
Transport fails (`No result provided`,
dropped session) after a command may have run:
inspect processes and logs first.
Never repeat the same synchronous call;
rerun in background or with a bound.
```

#### INH

```text
INH:
A tool call the user interrupted (`Request interrupted`,
`doesn't want to proceed`) may be half-applied,
not refused:
inspect the files,
processes and installs it touched before acting.
```

#### UPN

```text
UPN:
Upgrade one named tool with `mise run chromapm:update -- <id>` and review the changes in `chromapm.lock.json`.
Full updates are for the scheduled run or an explicit request.
```

#### CLN

```text
CLN:
To read a package's source,
run `gh repo clone <repo> "${HOME}/temp/agent/<name>-<date>" -- --depth 1`,
not `git clone`,
unless commit history matters.
```

#### BOP

```text
BOP:
The `bash-output-filter` hook shows the home directory as `~` in shell output,
on display only;
bypass it with `eval`,
`export`,
`source`,
`$(...)`,
backticks,
or `> file`.
```

#### WCD

```text
WCD:
Name the target directory in every shell command (`-C`,
`--cwd` or `cd -- <abs path> &&`).
Before writing in another worktree,
verify `pwd` and `git rev-parse --show-toplevel`.
```

#### CLH

```text
CLH:
Before automating a CLI prompt (pipe,
PTY,
driver),
look in `--help` and current docs or source for a noninteractive flag,
and prefer it to terminal emulation.
```

#### HRM

```text
HRM:
An action could physically harm a human or damage hardware:
ask first.
`ssh m1` has a 16 GiB RAM cap and a fragile internal SSD:
probe first,
and put write-heavy work on `/Volumes/MacData`.
```

#### MHX

```text
MHX:
Never start a service manager (`systemd --user`) on the host,
or claim a well-known name on the owner's session bus;
run tests that need one in `podman` or `mvm`.
```

#### NLG

```text
NLG:
Never generate synthetic host load in any session or subagent:
no `stress-ng`,
busy loops,
`--stress-count` or repeated full test runs.
Cap the test container instead (`--cpus` sized to the test).
```

#### SLW

```text
SLW:
Slowness under host pressure is our defect:
measure,
under that pressure,
what we add over the baseline (native tool,
last release),
then remove it,
make it cheaper,
or move it off the waiting path.
```

#### SUF

```text
SUF:
A test that passes alone but fails in its suite has a contention or ordering defect until measured otherwise;
report the measured cause,
never host load.
```

#### BOX

```text
BOX:
Run third-party benchmarks without mounts,
their inputs baked into the image.
```

#### DCB

```text
DCB:
Never run,
or have an agent run,
a catastrophic command (`sudo rm -rf /`,
`mkfs`,
`dd of=/dev/sda`,
a fork bomb),
not even to test a guardrail;
test those with moderately dangerous ones.
```

#### CM3

```text
CM3:
Run package tasks with `task-run`,
root ones with `mise run`,
never `pnpm exec`,
package scripts or raw tools (`tsc`).
None fits:
add one to `mise.toml` and `task.ts`.
Tests may use `node <file>`.
```

#### CM7

```text
CM7:
Install tools only with `mise run chromapm:install` (CI and containers use locked archive and sha256).
Never compile a locked tool we ship;
chromapm may build a third-party tool no archive fits.
```

#### VRB

```text
VRB:
Decision verbs ("decide",
"review",
"audit",
"investigate",
"propose") want an answer and required docs,
no fixes;
action verbs ("fix",
"implement",
"update") authorize action.
```

No longer says:
the trailing "..." that said each list is open.

#### DRR

```text
DRR:
A recommendation,
even delegated,
gives brief evidence,
a ranking and risks in `doc/planning/`.
Only explicit acceptance,
not a review or side answer,
unlocks `doc/decision/` or dependent work.
```

#### IWT

```text
IWT:
Deliberation requests ("review",
"audit",
"investigate"):
write only docs and reports in the main worktree;
experiment in `git worktree add <path> HEAD`,
removed after.
```

#### AUT

```text
AUT:
Auto mode's "prefer action over planning" covers doing what was asked,
never widening the scope or acting on nearby undecided choices.
```

#### VR2

```text
VR2:
A request or answer with one clear reading:
act.
Readings that differ in what to do:
confirm first.
Readings that differ only in how far to go:
do the narrower and propose the broader explicitly.
```

#### ANN

```text
ANN:
Put a change where it belongs at once (another file,
a new file,
a gitignore entry);
unsure:
propose the concrete edit and its place.
```

#### EC4

```text
EC4:
Never build a feature that cannot do what it is for;
explain the limitation instead of writing code that does not work.
```

#### XRT

```text
XRT:
Prefer code that runs on every runtime over Bun-specific APIs.
```

#### HOM

```text
HOM:
Take the current user's paths from an injected home or the runtime's homedir,
never a hardcoded username or `/home`;
environment-sensitive tests inject disposable homes.
```

#### PIN

```text
PIN:
Pin a tool version only with a comment saying why,
and never a tool this repository publishes.
Test on current releases only:
a failure on an older one is no defect.
```

#### SPG

```text
SPG:
Automation that spawns agent sessions needs an explicit recursion guard (environment variable flag,
session type filter,
transcript size check).
```

#### WC2

```text
WC2:
Before adding or editing a root file or a package `Cargo.toml`,
check `file-enforcer.config.jsonc`.
Managed files:
edit the source,
run `file-enforcer write`,
and commit the output as it is.
```

#### UTL

```text
UTL:
Look for an existing repo utility (e.g.
`wait()` from `@monochromatic-dev/async-time-core`) before writing a helper.
```

#### LCR

```text
LCR:
Use a library already in the relevant catalog whenever that leaves fewer project-owned lines of code,
counting integration code but not comments or tests on either side.
```

#### ITR

```text
ITR:
Iterate over linear input (strings,
flat arrays);
never recurse or rebuild accumulators (`acc + c`).
Recurse only on bounded structures,
and flatten long spines with a work stack.
```

#### MXL

```text
MXL:
Over max-lines (TS,
Rust):
split into sibling files or modules (constants,
types,
helpers) and re-export from `index.ts`;
never strip docs or `//region`,
or reformat,
to fit.
```

#### MKY

```text
MKY:
Name every file and folder so that someone who knows only `git commit` and `git push` understands it alone.
Long names are fine;
explain unavoidable jargon in that file's top doc.
```

#### VGW

```text
VGW:
A file or folder name says what its contents do.
A word that fits any code (`native`,
`core`,
`helpers`) never stands alone:
`helpers_for_git_push`,
not `helpers`.
Package folders are exempt.
```

#### NLK

```text
NLK:
Concurrency is lock-free first (atomic rename,
`O_EXCL`,
one owner per item).
An unavoidable lock covers the smallest unit,
never a whole repository,
with its reason written beside it.
```

#### LN3

```text
LN3:
Before suppressing a lint rule,
read the linter source and linted value,
and try config or an allow-list.
Still needed:
a justified disable comment plus a `.md` doc citing both,
proving config fails.
```

#### LN6

```text
LN6:
Suppressing a documented declaration:
`/* oxlint-disable rule */`,
TSDoc,
declaration,
then `/* oxlint-enable rule */` on the very next line;
never `disable-next-line` between TSDoc and declaration.
```

#### LN7

```text
LN7:
Never loosen a lint rule without prior approval.
```

#### TLG

```text
TLG:
Production code logs only through tagged loggers from `@monochromatic-dev/logger-core`;
raw `console` is for exact terminal output.
Keep logs off protocol channels (hook stdout,
RPC);
use stderr.
```

#### LG1

```text
LG1:
Tag loggers with `myFn.name` at every module and function boundary,
adding a tag when passing one to a sub-function;
never put tags in message strings.
```

#### LG2

```text
LG2:
Every `catch (error)` logs the caught value,
even an expected one,
or rethrows it.
```

#### DGT

```text
DGT:
User-facing diagnostics name the affected input and calls plainly and explain uncertainty and every valid way to fix it,
with no unexplained implementation terms,
at any length.
```

#### DNL

```text
DNL:
Diagnostic names and messages describe the operation or evidence neutrally,
never judging code,
types,
or authors.
```

#### BKU

```text
BKU:
When a protection (guard,
sandbox,
hook,
permission) would keep something useful out along with the harm,
prefer to allow it,
and narrow the protection later.
```

#### STB

```text
STB:
Tests for code that emits another syntax cover hostile boundary cases:
delimiters,
escapes,
quotes,
newlines,
traversal tokens,
command separators,
source-escaped variants.
```

#### PRV

```text
PRV:
Before sharing media or data outside,
inspect every region in dense samples;
mask status bars,
notifications,
paths,
titles,
accounts and identifiers;
strip metadata and unintended audio.
```

#### HDM

```text
HDM:
HTML you write follows the viewer's system color scheme:
build and verify light and dark,
and open it in the current system mode.
```

#### TSD

```text
TSD:
Document non-async wrappers with `{@inheritDoc originalFn}`.
```

#### TD1

```text
TD1:
Inside a template literal,
comment with `${ // comment \n '' }`,
never with a target-language comment or by moving the comment outside.
```

#### TD2

```text
TD2:
Use TSDoc (`/** */`) only directly before declarations;
`//` or `/* */` for statements,
control flow,
imports,
returns.
```

#### TD4

```text
TD4:
Put a comment on its own line above the code,
never after it.
```

#### TD6

```text
TD6:
`@param` and `@returns` use no articles and explain why,
not what.
```

#### TD7

```text
TD7:
Never mention Promise wrapping in async function docs.
```

#### ST2

```text
ST2:
Mark logical sections with `//region` and `//endregion`,
stating their purpose and explanation.
```

#### ST3

```text
ST3:
Import across workspace packages by the package's `/ts` subpath (TypeScript source),
never built output;
see `doc/decision/workspace-ts-source-imports.md`.
```

#### ST8

```text
ST8:
Declare a function above the code that calls it,
despite hoisting.
```

#### ST9

```text
ST9:
A function with 2+ parameters takes one destructured object,
except a callback whose signature is dictated from outside.
```

#### TQ2

```text
TQ2:
Export at the declaration,
not in a trailing `export { }`;
never extend a typed object with `Object.assign`.
```

#### XPT

```text
XPT:
A small helper may be exported through the package API so built-artifact tests can reach it.
```

#### TY5

```text
TY5:
Use `const` generic parameters with meaningful constraint names.
```

#### TY7

```text
TY7:
Narrow at run time with type guards or assertion functions (`asserts value is T`).
```

#### TY9

```text
TY9:
Generator overload signatures leave out `*` and `async *`;
only the implementation has them.
```

#### VA5

```text
VA5:
Use `satisfies` to check a type without widening it;
destructure dependent values in separate statements.
```

#### PP1

```text
PP1:
Use `async`/`await` only:
no promise chains,
and no `new Promise` except to bridge a callback API,
resolving or rejecting once.
```

#### PP2

```text
PP2:
Run concurrent async work with `Promise.all`,
or `Promise.allSettled` when failures must not discard other results;
cancel with `AbortController`.
```

#### PP5

```text
PP5:
Use `nonNullishOrThrow` (`@monochromatic-dev/or-throw-core`) instead of `!`,
and `dedent` (`string-dedent`) for multi-line error messages.
```

#### PP8

```text
PP8:
Throw on unreachable branches;
never silently discard an unexpected state.
```

#### PPX

```text
PPX:
Make class members `#private` by default.
```

#### TP1

```text
TP1:
Before calling a third-party API or CLI,
read its installed type definitions and test the simplest invocation;
on an undefined-method error,
fetch current docs immediately.
```

#### DM1

```text
DM1:
Internal dependencies use `workspace:*`;
external ones use `catalog:`,
with versions in the `pnpm-workspace.yaml` catalog.
```

#### LFW

```text
LFW:
Never hand-edit a lockfile:
regenerate it with its package manager or repo task,
inspect the diff,
and report unrelated drift separately.
```

#### RCI

```text
RCI:
Before proposing a new owner for a responsibility,
inspect the repo's own generators and managers,
and extend one that already has it.
A stopgap for a misbehaving tool is not an owner.
```

#### FOT

```text
FOT:
Fix a defect in the tool that owns it:
failing test,
source fix,
rerun;
never correct its output by hand.
Label a workaround and record its limits and when to remove it.
```

#### BXD

```text
BXD:
Containers use the newest CachyOS `latest` image the host CPU runs,
through `ARG CACHYOS_IMAGE`;
Alpine on non-x86-64.
Resolver and release-floor split:
`doc/decision/container-base-distro.md`.
```

#### SGD

```text
SGD:
Folders are singular;
a package is `@monochromatic-dev/` plus its path under `package/`,
`/` as `-`.
Rename folder,
name and consumers together.
Exempt:
`doc/planning/singular-dir-name-invariant.md`.
```

#### SBS

```text
SBS:
Sidecars (`.fuzz`,
`.bench`,
`.conformance`) sit beside their package as `<pkg>.<kind>`,
never in a top-level folder per kind;
move folder,
name and consumers together.
```

#### SGO

```text
SGO:
Docs and reports name who did and who checked each task,
its results and steps left.
For each revision,
quote the owner's acceptance,
rejection or requested edits,
or say the report cites none.
```

#### UQC

```text
UQC:
Close an issue only after verifying that users got the fix through the normal production channel and used it;
a one-off install is not enough.
For distributed software,
verify publication.
```

#### RNQ

```text
RNQ:
Test Rust packages with Rust tests through nextest,
never TypeScript tests,
at nextest's default build and test concurrency unless the user says otherwise.
```

#### PKG

```text
PKG:
A package is complete only with a `README.md`,
zero lint errors,
and passing tests that cover every exported code path.
```

#### TCV

```text
TCV:
Tests cover every implementation branch (sync/async,
string/object,
direct/delegated),
not just the happy path.
Passing tests show completeness only once test names are compared with branches.
```

#### LQM

```text
LQM:
A shipped resource limit (unit cap,
timeout,
size bound) cites a workload measurement or owner decision beside the value;
agent-command cgroup rules never size shipped code.
```

#### OLR

```text
OLR:
A limit someone else owns (a context window,
a provider's quota,
a tool's maximum) is read from its owner at build or run time,
or learned from its refusal,
never typed as a number.
```

#### CXL

```text
CXL:
Plugin and process cleanup never emits a bare shutdown error (e.g.
`context canceled`):
capture stderr in lifecycle tests and fix the hook order;
never filter the noise.
```

#### VB1

```text
VB1:
Servers:
check responses,
not startup.
CLIs:
run the real command and check its output.
Hooks and plugins:
trigger them through the host app.
Libraries:
import and call them from a consumer.
```

#### VB5

```text
VB5:
Load web pages and HTML artifacts in `agent-browser`:
confirm no console errors,
exercise every interactive element and rewritten JS path,
and read rendered state with `agent-browser eval`.
```

#### SCF

```text
SCF:
Verify the window and its settled state.
For a visual bug,
reproduce the interaction and check every reported feature in before and after renders at matching scale;
layout bounds alone are not enough.
```

#### URF

```text
URF:
Use a resource the user provides (keys,
a provider,
a machine) first:
verify it,
then move the work it can carry onto it,
before other work.
Scope growth or a design question never defers this.
```

#### THR

```text
THR:
Verify state changes on disposable fixtures,
temporary `HOME` and browser profiles included,
never on real or shared state,
even when idempotent;
guard tests need allowed and rejected fixtures.
```

#### TAE

```text
TAE:
Before writing a tool's or API's behavior into a prompt,
doc,
config,
CI script or test fixture,
take it from a real invocation or the producer's source,
never from how it should work.
```

#### WR2

```text
WR2:
Prose never uses em-dashes,
en-dashes or ASCII substitutes:
use paired commas,
parentheses,
colon,
semicolon or period,
and "to" for ranges.
Hyphenated compounds and CLI `--flags` are fine.
```

#### WR3

```text
WR3:
For emphasis use **bold**,
inline only;
never italics or ALL CAPS.
```

#### WR4

```text
WR4:
Write a numeral only where the exact value is the claim or the reader acts on it (versions,
IDs,
a measured result being compared);
otherwise use words that give no count.
Never state list lengths.
```

#### WHN

```text
WHN:
Label an iteration,
section or record by what it covers plus an ISO 8601 timestamp to the second with offset (`git log --format=%cI` for a commit),
never a round number or a bare date.
```

#### WR5

```text
WR5:
In prose,
TSDoc and comments,
never point by relative position ("above",
"below",
"earlier");
name the tag,
heading,
path,
or symbol.
```

#### WR6

```text
WR6:
A moved identifier (URL,
host,
path,
name) in a historical record keeps its original text,
with a note in place giving the current value and the move date.
```

No longer says:
"never leave it pointing nowhere".

#### MD2

```text
MD2:
Use `-` for unordered lists.
Pad numbered markers so digits,
dot and spaces fill four columns:
two spaces after `1.`,
one after `10.`.
```

#### MD3

```text
MD3:
Give fenced code blocks a language tag and a file-path comment.
```

#### MD5

```text
MD5:
No tables (pipe or HTML);
use headings or lists.
```

#### MD6

```text
MD6:
Headings are ATX,
sentence case,
at most 4 levels,
after a blank line.
A standalone title or labeled point becomes a heading plus prose,
never a bold line or bold-label bullet.
```

#### WRP

```text
WRP:
In Markdown prose,
backtick file names,
identifiers,
commands,
and code tokens.
```

#### DPL

```text
DPL:
Repo-wide docs live in `doc/`,
community-health files in `.github/`,
package docs beside code.
Root docs are only `README.md`,
`SECURITY.md`,
`AGENTS.md`,
`CLAUDE.md`,
`LICENSE`,
`LICENSES/`.
```

#### HZH

```text
HZH:
Anything read often,
whatever and wherever it is,
says only what holds now.
History (who decided,
when,
what went wrong) goes where someone asks why,
such as `doc/decision/`.
```

#### DL3

```text
DL3:
A bug report,
or a defect,
quirk or workaround diagnosed in an external tool,
gets its own `doc/troubleshooting/<topic>.md` that turn,
through the `troubleshooting-doc` skill;
others link there.
```

#### H0P

```text
H0P:
A handover holds only open work and current state.
When an item lands or is superseded,
move its durable facts to their canonical doc,
then delete it from the handover.
```

#### EC1

```text
EC1:
Worktree changes you did not make are concurrent work,
not emergencies:
never restore,
stash,
or revert them;
touch only task files.
One blocks your edit:
say so and ask.
```

#### GCG

```text
GCG:
Commit subjects:
`<type>(<scope>): <subject>`.
Scope:
package name minus `@monochromatic-dev/`,
doc family (`docs(planning)`),
root file or tool (`mise`,
`AGENTS.md`),
or `*` for several packages.
```

#### GBN

```text
GBN:
Branch names:
`<type>/<scope>-<subject>`,
like `feat/git-policy-cli-btrfs-worktree-add`.
An integration branch names what it bundles,
never a bare counter or review-round suffix.
```

#### GCA

```text
GCA:
A commit message proves inaccurate:
never amend it.
Say so,
ask the user to push if auto-push is off,
and post a corrective commit comment unasked.
```

#### CLG

```text
CLG:
Never bypass `git-policy-cli` guards preemptively (they reject bulk staging and commits without a pathspec):
stage explicit pathspecs;
use `--no-enforce-*` only when none fits.
```

No longer says:
"scoped".

#### XCM

```text
XCM:
Messages to outsiders report results and never offer work ("happy to",
"want me to").
Ask the user about choices only they can make before sending;
a question the recipient must answer is fine.
```

#### AD1

```text
AD1:
The root `package.json` may depend on workspace packages;
root configs import them by package name.
```

#### AD2

```text
AD2:
A config that needs logic (`if`,
`map`,
`await`) becomes TypeScript instead of data.
```

#### AD4

```text
AD4:
Prefer nested calls (`b(a())`) to method chaining;
split more than two nested calls across lines,
never stacking `)))`.
```

#### SK2

```text
SK2:
Triage labels are the canonical roles with their default label strings;
see `doc/agent/triage-labels.md`.
```

### Reasons taken out

#### ORG

```text
ORG:
Organized by moment of decision,
not topic;
"Architecture decisions" and "Agent skills" hold cross-cutting reference.
The reasoning behind a rule goes in `doc/philosophy/agents.md`,
never here.
```

No longer says:
that longer mechanisms and examples go there too.

#### TAG

```text
TAG:
Every rule starts with a `[A-Z0-9]{3}` code (`CODE:`),
unique across `AGENTS.md`,
skills,
and package docs;
never tag headings,
code fences,
or the title.
```

Reason taken out:
the code is a stable handle across sessions.

#### CK9

```text
CK9:
Quoted clause + drew conclusion?
Restate subject + object in plain English first,
and check which way the obligation runs.
```

Reason taken out:
obligation direction is the classic misread.

#### RSN

```text
RSN:
A choice or mistake looks stupid,
whoever made it (user,
owner,
client,
you)?
Find what its maker knew or heard that made it sensible;
keep,
question or fix that.
```

Reason taken out:
everyone is reasonable from where they stand.

#### WGH

```text
WGH:
Weigh each review finding with your own judgement,
fix those that earn it,
and dismiss the rest.
```

Reason taken out:
a reviewer told to find issues returns issues whether or not any are worth fixing.

#### MWR

```text
MWR:
Change what reading or explaining code shows needs changing,
also while a review of that code runs,
and tell its reviewers what moved.
```

Reason taken out:
reading code always turns up things to change.

#### LXO

```text
LXO:
Use local resources first.
Once 60% or more of any one is in use,
or when work cannot run locally,
prefer external ones:
work never waits for room.
```

Reason taken out:
local resources save money.

#### QCR

```text
QCR:
Credential and config seams:
read the resolver implementation and its stores before porting or questioning them.
```

Reason taken out:
declared field names like `apiKeyEnv` hide the source.

#### CB1

```text
CB1:
Before handing off,
try shell,
`agent-browser`,
nested GUI,
HTTP/IPC,
auth and hardware CLI bridges.
Report each attempted bridge and its exact failure.
```

Reason taken out:
a failed tool is not a failed capability.

#### GC2

```text
GC2:
Never use `git status`,
`git ls-files --others --exclude-standard`,
or `rg --files` as cleanup evidence.
```

Reason taken out:
they hide ignored files.

#### PWT

```text
PWT:
Wait on a PID,
bounded:
`timeout 600 tail --pid=<pid> --follow /dev/null`;
never by name nor on a stand-in PID.
```

Reason taken out:
`pgrep --full` matches its own shell,
and PID 1 never exits.

#### BGL

```text
BGL:
Every background wait or poll loop has a deadline,
and its starter stops it before reporting:
check `ps` for processes whose cwd is your worktree.
```

Reason taken out:
a leftover loop keeps its worktree locked.

#### EDR

```text
EDR:
Send a command that depends on an edit only after the edit returns,
never in the same parallel batch.
```

Reason taken out:
parallel tool calls may run in any order,
so the command can see the file from before the edit.

#### APQ

```text
APQ:
Before committing in a third-party clone,
run `git remote set-url --push origin DISABLED`;
never in any `git worktree add` folder of this repo.
```

Reason taken out:
auto-push fires in third-party clones,
and a worktree shares this repository's `.git/config`.

#### RNX

```text
RNX:
Pass `--expand-environment=no` to every `systemd-run`.
```

Reason taken out:
`systemd-run` expands `${NAME}`,
a whole `$NAME` and `$$` in its command before the shell reads it.

#### HXR

```text
HXR:
Commands that risk exhausting the host:
run them in `podman run --cpus --memory --pids-limit --blkio-weight 10 --rm` or `mvm`.
```

Reason taken out:
containers ignore their launcher's `IOWeight`.

#### RBT

```text
RBT:
Commit and push before any reboot,
and never count on uncommitted files,
scratch,
or caches surviving one.
```

Reason taken out:
a reboot can make data on this machine's garbage SSD permanently unreadable.

#### FDL

```text
FDL:
`find` deletions:
list matches with `-print`,
then delete exactly those paths in a separate command;
never `-delete`.
```

Reason taken out:
`-delete` implies `-depth`,
which turns `-prune` into a no-op.

#### RLW

```text
RLW:
Deletions as issued (`rm`,
`rmdir`,
`unlink`,
`shred`,
`find -delete`) never contain variables (`$HOME`,
`${DIR}`):
write every path literally.
```

Reason taken out:
an empty variable widens what gets deleted.

#### VKI

```text
VKI:
Synthetic key input:
nested compositor or caller-independent broker only;
never `ydotool` from an agent command.
```

Reason taken out:
key-down can cancel the caller before key-up,
wedging desktop input.

#### CM6

```text
CM6:
After editing TypeScript,
run `task-run //package/<path>:lint:types`.
```

Reason taken out:
nothing type-checks automatically.

#### TY8

```text
TY8:
Narrowed `const` used in a function declaration:
use a helper returning non-null,
or a new explicitly typed `const` after the null check.
```

Reason taken out:
`const` narrowing does not reach function declarations.

#### ST6

```text
ST6:
Static assets (SVG,
HTML,
CSS,
SQL):
`import ... with { type: 'text' }`,
not `readFile`.
```

Reason taken out:
build tooling resolves them.

#### AP4

```text
AP4:
CLI packages with `bin`:
`#!/usr/bin/env node` as the first line;
`#!/usr/bin/env bun` only in documented Bun islands.
```

Reason taken out:
without it Unix falls back to `/bin/sh` and hangs.

#### TRV

```text
TRV:
A green test run counts only when its output contains the expected suite and test names.
```

Reason taken out:
an unawaited lazy suite exits 0 while running nothing.

#### GFP

```text
GFP:
A guard test proves nothing until shown to fail:
commit it,
remove the guard,
rebuild,
run,
restore.
```

Reason taken out:
restoring discards uncommitted work on that file.

#### ABR

```text
ABR:
End browser verification with `agent-browser close`.
```

Reason taken out:
open pages keep animating,
and WebAudio unlocked by scripted clicks plays on system speakers.

#### VB7

```text
VB7:
Markdown ships only after a rendered check (live page or renderer output),
never lint alone.
```

Reason taken out:
lint misses CommonMark emphasis edge cases.

#### GLB

```text
GLB:
GitHub issue,
pull-request and comment text:
post every paragraph on one line;
semantic line breaks stay in repository files.
```

Reason taken out:
GitHub turns each newline there into a line break.

#### MD1

```text
MD1:
Break lines at semantic boundaries,
under 120 chars.
```

Reason taken out:
text then reads without editor wrapping.

#### MD8

```text
MD8:
Hard wraps fall only between whole inline spans:
keep code spans,
emphasis,
and link syntax on one line.
```

Reason taken out:
otherwise the closing delimiter renders literally.

#### DL5

```text
DL5:
Reference source files by repo-relative path,
never pinned GitHub blob URLs.
```

Reason taken out:
those break when targets move.

#### CPN

```text
CPN:
Commit pathspecs name every new file;
check `git status --short` after.
```

Reason taken out:
`git add F` then `git commit -- other/paths` omits `F`,
leaving imports unresolvable at that commit.

#### XSG

```text
XSG:
Tracked files:
commit with `git commit --message <text> -- <paths>` alone,
options before `--`,
never a separate `git add`.
```

Reason taken out:
a separate `git add` stays staged if the commit fails,
and another session's commit then takes it.

#### OWK

```text
OWK:
Designing,
briefing,
merging:
keep a cross-component concern in the owner the user named or approved (none:
ask);
others never detect,
choose,
or adapt.
```

Reason taken out:
leaks can endanger people or break networks.

#### NHW

```text
NHW:
Never hold a commit,
merge or round start for another writer of the branch (a session,
a release run,
the daily update);
fix a collision as the Git wrapper's defect.
```

Reason taken out:
the Git wrapper exists for that concurrency.

#### SK3

```text
SK3:
There are no domain context files;
see `doc/agent/domain.md`.
```

Reason taken out:
agents read fresh code on every probe.

## Answers of round 3: 2026-12-17T01:57:18-05:00

- The proposed text:
   "Not yet.
   This deserves both deepseek and 6.3 astra to take a look at it first too.
   I don't see obvious issues on first skim,
   but I've not finished reading yet too."
   Nothing is applied until the user approves it after those two reads.
- Short reviews of changes:
   "Still paused",
   as recommended,
   so `KRV` goes and the skill keeps the pause.
   The two reads of this text are the user's own request and do not end it.
- `GPW`:
   "Keep it loaded",
   as recommended,
   so it stays in `AGENTS.md` word for word.
   This replaces its move in round 2.
- The viewer for the pairs:
   `diff`,
   then `delta --side-by-side`,
   then `less -R -S`,
   in a new terminal window.

## To do once approved

- Rewrite `AGENTS.md`,
   add the moved rules to the two skills,
   put the codes `XVW`,
   `LHZ` and `MXA` beside the text the skill already has,
   and run `file-enforcer write`.
- Name an AppArmor or OpenSnitch denial in the description of the `troubleshooting-doc` skill,
   so the skill loads when one appears.
- Point references to retired codes at their successors first,
   then reserve the codes:
   `package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`,
   `package/cargo-shadow/cli/README.md`,
   `doc/philosophy/agents.md` and `doc/agent/regression-suite.md` cite some.
   Once reserved,
   the forbidden-strings guard refuses commits of files that still quote them,
   this one included.
- Have a reviewer from another vendor read the final text before the user confirms it.

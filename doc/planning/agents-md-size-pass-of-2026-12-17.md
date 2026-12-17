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

## Proposed text, not yet approved: 2026-12-17T02:55:38-05:00

Nothing here is in `AGENTS.md` or a skill yet.
The text each rule replaces is in `AGENTS.md` at `0fc00ece152`.
A rule named nowhere here was read and stays as it is.

Measured on the whole proposed file:
308 rules become 283,
50908 bytes become 45037,
and 19695 Opus 5.5 tokens become 17143.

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

What DeepSeek and Astra found:

- DeepSeek V4.1 Flash read every rule and had 12 of its findings taken.
- GPT-6.3 Astra read every rule too,
   in far more detail,
   and most of its findings and wordings were taken.
   The merges of `GXD` with `RRG`,
   `NHR` with `NHP`,
   `PP4` with `PP6`,
   `DQB` with `DQK` and the four crate layout rules are undone because of it.
- Not taken:
   moved rules called lost because the skills do not hold them until the text is applied;
   `KRV`,
   which the user decided;
   the `preview` field in `OPA`,
   which the question tool refused on 2026-12-17;
   "target workload" in `EVL`,
   which the user found unclear;
   splitting `QRX`,
   `ATH` and `RXI` again,
   whose merged text now keeps what was missing;
   and rewording `GPW`,
   which the user kept word for word.
- Both readers are from other vendors than Claude,
   which wrote the text,
   so these two reads were independent.
   The wordings taken from them have had no second reader,
   and the user wants none:
   "No need another review pass from anyone else."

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
Else only one sentence;
a review's Low defaults to that.
```

No longer says:
the "never" half,
which the rest already says.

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

#### A1T

```text
A1T:
One agent gets one task;
a different task goes to a fresh agent,
never a running or resumed one.
Split a task projected past one hour.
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

#### PFW

```text
PFW:
Run reviews and audits in the background beside the `advisor` tool,
never instead.
Reviewers read whole files named in the prompt and the diff,
never prose.
Never poll or kill it;
it may never return.
```

Moves to the pi-as-subagent skill.

#### DQB

```text
DQB:
Before briefing component work,
grep [`doc/decision/`](../../../doc/decision/) and [`doc/planning/`](../../../doc/planning/).
State each decision and amendment bearing on it as the project's own,
with its path and lines.
```

Moves to the pi-as-subagent skill.

#### DQK

```text
DQK:
Before briefing package work,
grep that package's `SPEC.md` and `doc/` for the behavior involved.
Quote the deciding lines and never contradict them.
```

Moves to the pi-as-subagent skill.

#### NHX

```text
NHX:
Ask agents for their best work.
Never give a due date,
rush them or hint at urgency ("asap",
"urgent"),
not even by mentioning a release waiting on them.
```

Moves to the pi-as-subagent skill.
Reason taken out:
any sense of hurry lowers the work.

#### NLD

```text
NLD:
Quote the ban on synthetic host load in every subagent brief.
Before closing its worktree,
check `ps` and `systemctl --user list-units`,
and stop every process and `systemd-run` unit it left.
```

Moves to the pi-as-subagent skill.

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
A question showing a draft quotes its real text.
```

No longer says:
the second example;
the "never" half,
which the rest already says.
Reason taken out:
a summary reads as a placeholder left in the draft.

#### QF1

```text
QF1:
Measure facts and cite results inline,
including sizes,
counts,
settings,
file contents and working patterns in repo records.
Before ruling anything out,
use `rg` or read the config.
```

#### QJ1

```text
QJ1:
Measure for yourself before any quantitative claim or adjective,
even "trivial".
Split totals by logged steps before blaming one.
Compare options step by step.
```

#### GXD

```text
GXD:
When grilling a design,
first list every dependency,
including crates,
libraries and tools.
Get each chosen before addressing other design questions.
```

#### RRG

```text
RRG:
When grilling,
have another model vendor's reviewer review the current design in a separate session.
Incorporate the findings before asking the user to confirm shared understanding.
```

#### QRX, taking in UQT

```text
QRX:
Anything the user must see or answer goes in the question tool.
Batch decisions,
and explain each item in plain words without relying on the user recalling earlier messages.
```

No longer says:
the list "handoffs, proposals, flagged choices".
Reason taken out:
transcript prose may go unread.

#### OHW, taking in ODM

```text
OHW:
Explain how each option works,
what it stores or changes permanently and what it gives up.
Show every concept compared with concrete inputs,
relevant constraints and each option's visible result.
```

No longer says:
that a label is a name and not a description,
which YSC also acts on.

#### EVL

```text
EVL:
Usage/migration advice:
inspect usage/config,
parallel implementations,
TODOs/workarounds,
suppressions,
and policies.
Judge by what we want it to do and carry,
not just today's jobs.
```

#### PX2

```text
PX2:
Even when being proactive,
get authorization for any destructive or external action.
```

No longer says:
that decision verbs return answers and preferences get asked,
which VRB and ASK state.

### Running commands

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

#### RGP, taking in RGT

```text
RGP:
Give `rg` a path,
either `.` or an absolute one.
It recurses by default;
never use `-r`,
`-rl` or `-ir` to recurse,
as `-r` means `--replace`.
```

Reason taken out:
`-r` silently rewrites matches in output;
without a path `rg` may read stdin.

#### ATH, taking in XTD

```text
ATH:
Scratch goes in `${HOME}/temp/agent` (first `mkdir --parents`,
then `chmod 700`),
fixtures and caches there or in the build directory;
none of them in `/tmp` or the harness scratchpad.
```

Reason taken out:
reboots wipe `/tmp` and the scratchpad;
trust checks reject group and other bits;
the device behind `/tmp` is unknowable.

#### SXD

```text
SXD:
Scratch under `~/temp`,
`keep/` included,
expires a day after its last change.
The starting session copies lasting reports,
logs and measurements into the repo's records and lets the rest expire.
```

#### 1SF

```text
1SF:
Give each run or subagent one scratch folder of its own.
Its starter deletes it at the end except for `keep/`,
which holds reports,
logs and measurements.
```

#### SFN

```text
SFN:
Name each scratch folder so a stranger knows what it holds and when:
`wrapper-commit-timing-against-real-git-2026-11-13`.
```

No longer says:
the second bad example;
the "never" half,
which the rest already says.

#### RXI, taking in RXS

```text
RXI:
Every agent runs each non-trivial command in the harness's background,
in its own `systemd-run --user --scope --slice=agent-work.slice`,
sizing `CPUQuota`,
`MemoryMax`,
`TasksMax`;
`IOWeight=1`.
```

#### NHR

```text
NHR:
High CPU load,
memory pressure,
swap,
slow SSD or I/O,
near-full disk or GPU memory and nearly exhausted process or descriptor limits are normal.
Possible causes,
never excuses or reasons to wait.
```

#### NHP

```text
NHP:
Expect processes to die at any instruction,
terminals to close and pipes to break.
Slow fsync,
unusual filesystems and DNS or mirror trouble are also normal.
None is an excuse.
```

#### CM5, taking in CM1

```text
CM5:
Find tasks in the root and package `mise.toml`.
For one package's work run its own task,
`task-run //package/<path>:<task>`,
never `mise run --cd` or a reflexive root `mise run test`.
```

### AppArmor and OpenSnitch denials

#### AAW

```text
AAW:
For an AppArmor denial,
widen the profile's `local/` file and reload the profile.
Never move the work.
Log the rule in the [AppArmor tuning record](../../../doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md).
```

Moves to the troubleshooting-doc skill.

#### AAQ

```text
AAQ:
Before saying AppArmor denied nothing on this machine,
read `/var/log/audit/audit.log`,
where its denials go,
never the kernel log.
```

Moves to the troubleshooting-doc skill.

#### OSW

```text
OSW:
For an OpenSnitch deny,
add an allow rule for the program its log names.
Never move the work.
Log the rule and its saved copy in [`doc/troubleshooting/`](../../../doc/troubleshooting/).
```

Moves to the troubleshooting-doc skill.

#### OSQ

```text
OSQ:
Before saying the firewall blocked nothing,
check `/var/log/opensnitchd.log` for `Added new rule: deny`;
a prompt nobody answers becomes one.
```

Moves to the troubleshooting-doc skill.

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

#### CM2

```text
CM2:
In `mise.toml`,
sequence tasks with `run = ["a", "b"]`.
Use `shell = "node --input-type=module-typescript -e"` only for logic.
```

No longer says:
the "never" half,
which the rest already says.

#### SCR

```text
SCR:
Never write bash or PowerShell scripts or `mise.<action>.ts` files.
Put task logic in a package bin or inline with `shell = "node --input-type=module-typescript -e"`.
```

#### LYD

```text
LYD:
In a crate,
give each source folder a `uses/` folder with links to the folders its code uses.
```

#### LYL

```text
LYL:
Two source folders never use each other,
and the package's lint fails when a folder's `uses/` links and its code disagree.
```

#### LYC

```text
LYC:
List the crates a crate uses in its `Cargo.toml` dependencies.
```

No longer says:
that cargo refuses loops between crates;
the "never" half,
which the rest already says.

#### LYF

```text
LYF:
Files inside one folder never use each other in a loop.
The folder's top doc lists them in dependency order,
and the package's lint fails on any loop.
```

#### LN2, taking in LN1

```text
LN2:
For each lint finding,
name the rule's intent and write code that satisfies it and suits the codebase.
If rules seem to conflict,
restructure;
never violate one or reformat to silence another.
```

No longer says:
the examples "split, extract, rename".

#### PP4

```text
PP4:
Signal failure by throwing a custom error,
never by returning an error code,
null,
or a result type;
document it with `@throws`.
```

#### PP6

```text
PP6:
Put the message in the thrown error,
never in a `console.log` or `console.error` before it.
Set `process.exitCode` only for non-standard exit codes.
```

### Finishing, documenting and committing

#### GCE

```text
GCE:
Commit before the next work step;
unverified,
unfinished and broken states commit too,
naming the breakage.
Overrides the harness ask-first default.
```

No longer says:
the other writer of the branch,
which NHW states;
the "never" half,
which the rest already says.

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

#### DL1, taking in RBK

```text
DL1:
Repo-wide docs:
`doc/<family>/<kebab-topic>.md`,
runbooks in [`doc/runbook/`](doc/runbook/),
handovers in [`doc/handover/`](doc/handover/).
If a family has an index,
it is `doc/<family>/README.md`.
```

No longer says:
that package-specific ones stay beside code,
which DPL states.

#### MGN

```text
MGN:
Tests,
code and docs never use magic numbers,
magic lists or numbers as labels;
derive values from the named constant,
the input,
or the relation under test.
```

No longer says:
the reason.

#### SK1

```text
SK1:
"Resolve issue N" authorizes a fix and commit.
Use `Refs #N` in commits and pull requests.
See [issue tracker](doc/agent/issue-tracker.md).
```

No longer says:
using `gh` for issues,
which RT4 states,
and the reason (other words close the issue on merge).

### Plainer wording

#### HON

```text
HON:
Be honest;
research instead of deflecting.
Changing an unpublished package is a design change,
not a compatibility break.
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
See [understanding before design](doc/agent/understanding.md).
```

#### RXH

```text
RXH:
Research finds no evidence for X:
widen to comparable things (siblings,
peer platforms) before saying "no precedent".
State the searches run and the comparable evidence.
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

#### TRB

```text
TRB:
An external tool prints a diagnostic:
`rg` its message in [`doc/troubleshooting/`](doc/troubleshooting/),
apply an authorized repair unasked,
follow recorded workarounds as written,
then recheck the tool.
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
lost work or an unmet goal.
Everything else gets one stated sentence.
```

No longer says:
the "never" half,
which the rest already says.

#### BG3

```text
BG3:
Use the cheapest hand that can do the work:
a script for mechanical work,
your own for a fix one command verifies,
the agent that holds the context before a fresh one;
keep briefs short.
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

#### QNF

```text
QNF:
A question reworded for the owner adds no fact its source lacks:
check each added who,
where and to-whom against the source before asking.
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
Upgrade one named tool with `mise run chromapm:update -- <id>` and review the changes in [`chromapm.lock.json`](chromapm.lock.json).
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
Auto mode's "prefer action over planning" covers only doing what was asked.
```

No longer says:
the "never" half,
which the rest already says.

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
check [`file-enforcer.config.jsonc`](file-enforcer.config.jsonc).
Managed files:
edit the source,
run `file-enforcer write`,
and commit the output as it is.
```

#### LCR

```text
LCR:
Use a library already in the relevant catalog whenever that leaves fewer project-owned lines of code,
counting integration code but not comments or tests on either side.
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
with its reason written beside it.
```

No longer says:
the "never" half,
which the rest already says.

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
Import across workspace packages by the package's [`/ts` subpath](doc/decision/workspace-ts-source-imports.md) (TypeScript source).
```

No longer says:
the "never" half,
which the rest already says.

#### ST8

```text
ST8:
Declare a function above the code that calls it,
despite hoisting.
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

#### DM1

```text
DM1:
Internal dependencies use `workspace:*`;
external ones use `catalog:`,
with versions in the [`pnpm-workspace.yaml`](pnpm-workspace.yaml) catalog.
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
Fix a defect in the tool that owns it,
not in its output:
failing test,
source fix,
rerun.
Label a workaround and record its limits and when to remove it.
```

No longer says:
the "never" half,
which the rest already says.

#### SBS

```text
SBS:
Sidecars (`.fuzz`,
`.bench`,
`.conformance`) sit beside their package as `<pkg>.<kind>`;
move folder,
name and consumers together.
```

No longer says:
the "never" half,
which the rest already says.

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
For emphasis use only **bold**,
inline.
```

No longer says:
the "never" half,
which the rest already says.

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
section or record by what it covers plus an ISO 8601 timestamp to the second with offset (`git log --format=%cI` for a commit).
```

No longer says:
the "never" half,
which the rest already says.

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
such as [`doc/decision/`](doc/decision/).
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

#### GCA

```text
GCA:
A commit message proves inaccurate:
never amend it.
Say so,
ask the user to push if auto-push is off,
and post a corrective commit comment unasked.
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

#### TAG

```text
TAG:
Every rule starts with a stable `[A-Z0-9]{3}` code and a colon,
unique across `AGENTS.md`,
skills,
and package docs;
never tag headings,
code fences,
or the title.
```

Reason taken out:
the code is a stable handle across sessions.

#### CRN

```text
CRN:
Keep codes with their rules.
Rename only misleading ones,
updating all uses.
Retired/rejected codes go in `forbidden-strings.append.local.txt`,
renamed IDs in [`forbidden-strings.append.txt`](forbidden-strings.append.txt).
```

#### NCD

```text
NCD:
Check both forbidden-strings appendixes.
Choose an unused code that hints at its rule.
Reject unrelated first readings like acronyms,
products,
words or an external prefix followed by digits.
```

#### 1ST

```text
1ST:
Read all user first-person wording,
including "I",
"me" and "future me",
as the human typing,
even in handovers.
```

No longer says:
the "never" half,
which the rest already says.

#### GAP

```text
GAP:
Treat "I was expecting you to..." or a failure mode as a doc gap.
Act as expected.
Propose an `AGENTS.md` edit,
tightening rules first.
Remove superseded rules.
Never say "I'll keep it in mind".
```

#### TSK

```text
TSK:
For broad requests spanning several areas,
make one independently verifiable task per major area.
Only live work or runs are in progress;
waiting tasks are pending.
```

No longer says:
the "never" half,
which the rest already says.

#### XIC

```text
XIC:
Keep similar or overlapping symptoms separate until their user-visible scope matches.
Component removal,
recovery or log silence with retention and emitter unchecked proves neither cause nor fix.
```

#### DVP

```text
DVP:
If the target device is available,
probe its settings and limits before web research.
Use external sources only to explain what you observed or fill gaps.
```

#### QIV

```text
QIV:
Before trusting a null result or count,
check the scope,
cache freshness,
test setup and assertions,
and what inputs the generator reaches.
List what the run missed.
```

No longer says:
the examples in parentheses.

#### QBP

```text
QBP:
The owner chooses against your recommendation,
you judge the choice bad,
and their reasons do not persuade you:
say why and ask for their reason that turn,
before building it.
```

No longer says:
"put them on the spot".

#### FDL

```text
FDL:
`find` deletions:
list matches with `-print`,
then delete exactly those paths in a separate command;
never combine `-delete` with `-prune`.
```

#### DRR

```text
DRR:
Give brief evidence,
ranking and risks,
even if delegated;
propose in [`doc/planning/`](doc/planning/).
Only explicit acceptance,
not review or partial answers,
unlocks [`doc/decision/`](doc/decision/) or dependent work.
```

#### XRT

```text
XRT:
Prefer patterns shared across runtimes to Bun-specific APIs.
```

#### UTL

```text
UTL:
Reuse an existing repo utility,
such as `wait()` from `@monochromatic-dev/async-time-core`,
before writing a helper.
```

#### XNC

```text
XNC:
Name an extracted piece of code for its role and how it behaves at its edges,
so special values and fallbacks show.
Start simple;
refactor only when needed.
```

#### ITR

```text
ITR:
Iterate over linear input,
including strings and flat arrays.
Never recurse over it or rebuild accumulators (`acc + c`).
Bound recursive walks.
Flatten chains of nested nodes with a work stack.
```

#### LG1

```text
LG1:
Tag loggers with `myFn.name` at module and function boundaries.
When passing a logger to a sub-function,
wrap it again with an added tag.
Never put tags in message strings.
```

#### DNL

```text
DNL:
Describe operations or evidence neutrally in diagnostic names and messages.
Never make moral judgments about code,
types,
or authors.
```

#### SYB

```text
SYB:
When text crosses a syntax boundary (into a shell,
HTML or a string literal),
encode it for the destination at final interpolation.
Never invent comment syntax for what types or the AST can express.
```

#### CXD

```text
CXD:
Show each state and the relative prominence of actions in two visible ways (color,
weight,
icon,
label,
boundary,
position),
never color or shape alone;
preserve content space.
```

#### TD4

```text
TD4:
Put a comment on its own line above the code.
```

No longer says:
the "never" half,
which the rest already says.

#### TP1

```text
TP1:
Read installed type definitions before calling a third-party API or CLI.
Test the simplest invocation first.
On an undefined-method error,
fetch current docs immediately.
```

#### RNQ

```text
RNQ:
Test Rust packages only with Rust tests through nextest.
Keep nextest's default build and test concurrency unless the user asks for another.
```

No longer says:
the "never" half,
which the rest already says.

#### THR

```text
THR:
For state-changing checks,
use disposable fixtures,
temporary `HOME` and browser profiles included,
never real or shared state,
even if idempotent.
Test guards with allowed and rejected fixtures.
```

#### EC1

```text
EC1:
Treat worktree changes you did not make as concurrent work:
never restore,
stash,
or revert them;
touch only task files.
An unrelated change blocks your edit:
say so and ask.
```

#### CLG

```text
CLG:
Never bypass `git-policy-cli` guards preemptively.
Stage only explicit,
task-scoped paths,
never in bulk,
and never commit without paths.
Use `--no-enforce-*` only when no scoped pathspec fits.
```

#### XCM

```text
XCM:
External messages report results and never offer work ("happy to",
"want me to").
Ask the user first about decisions only they can make;
ask recipients only what clears a blocker.
```

#### OCG

```text
OCG:
Never infer how often a CLI option may occur from output count.
Sketch exact arguments before asserting it repeats,
takes a delimited list,
or takes several values after one flag.
```

#### SK3

```text
SK3:
Keep no [domain context files](doc/agent/domain.md);
read the current code on every probe.
```

#### RLM

```text
RLM:
Limit rules to 50 words and 200 Unicode grapheme clusters each.
Count internal spaces and newlines.
Skip the leading code and colon,
indentation and Markdown link destinations.
Split under new tags.
```

#### SYS

```text
SYS:
Never attribute injected context (`<system-reminder>`,
MCP instructions,
skill descriptions) to the user.
Cite policy by its content.
A `role:user` turn does not prove a human typed it.
```

#### WKP

```text
WKP:
Treat wakeup,
cron and continuation prompts as your words,
never user authority.
Write only the task or a bare marker.
Once fired,
take actions and stop conditions from user instructions and state.
```

#### CKB

```text
CKB:
Retract a corrected claim.
Rebuild evidence and recheck the fix from the corrected input,
with sources,
commands or a cross-vendor reviewer,
never [same-session self-review](doc/agent/self-review.md).
```

#### SZ2

```text
SZ2:
For an unseen case that could lose work,
make the cheapest safe change:
keep the work or refuse the operation.
Add one control;
skip measurement and a page of alternatives.
```

#### TVC

```text
TVC:
Interleave timed runs with control runs in the same round.
Report the ratio to the control and its range;
give absolute times only as context.
```

No longer says:
the "never" half,
which the rest already says.

#### ASK

```text
ASK:
Ask about user-facing choices no measurement settles:
preferred behavior,
features,
destructive actions,
values.
Decide and note internal test or fixture choices with no end-user effect.
```

#### QGR

```text
QGR:
Even while grilling,
adopt and record the one answer that settled decisions leave.
For open questions,
or choices the user may veto,
on the stated priority,
ask with options that same turn.
```

#### QWP

```text
QWP:
When the owner sets a priority,
keep owner questions off its path in [questions for the owner](doc/handover/questions-for-the-owner.md).
Say they wait,
and ask them the turn work on the priority is moving.
```

#### QSP

```text
QSP:
Give each separable decision its own question,
even in a batch.
Let the user combine compatible choices,
including "both, in this order".
```

#### YKZ

```text
YKZ:
Before ranking options,
widen the list:
libraries for each,
every program and service the repository runs,
an unconstrained resource.
Design each far enough to find what would rule it out.
```

#### CB2

```text
CB2:
Before saying an external system "can't" or acts "by design",
read the deciding source.
Probes alone prove neither,
and a menu of workarounds implies the claim.
If an edit surprises you,
diff it.
```

#### QRY

```text
QRY:
Check that a search ran and its lines match.
A bad `--type`,
masked stderr,
`head`,
`--limit`,
`-v` and hidden or ignored files can mislead.
Compare with a broader,
uncapped,
unfiltered search.
```

#### FBN

```text
FBN:
When the user accepts a cost,
treat it as a limit and keep working to lower it until the user drops that goal.
```

#### MXL

```text
MXL:
Over max-lines (TS,
Rust),
split into sibling files or modules (constants,
types,
helpers),
re-exporting TypeScript from `index.ts`.
Never strip docs or `//region`,
or reformat,
to fit.
```

#### LN3

```text
LN3:
Before suppressing a lint rule,
inspect the linter source and linted value,
and try config or an allow-list.
Still needed:
a justified disable comment and a `.md` citing both,
proving config fails.
```

#### LOG

```text
LOG:
Log entry points,
branches,
errors,
and async lifecycle.
To let a verdict be reconstructed,
link it to its inputs,
clause or source references,
model scores,
and fallback reasons.
```

#### TLG

```text
TLG:
Production code logs only via tagged loggers from `@monochromatic-dev/logger-core`;
raw `console` only for exact terminal output.
Keep logs off protocol channels (hook stdout,
RPC);
use stderr.
```

#### BKU

```text
BKU:
If a protection (guard,
sandbox,
hook,
permission) blocks a useful action along with the harm it prevents,
prefer allowing the useful action.
Narrow the protection later.
```

#### JCH

```text
JCH:
`@mutates` describes possible runtime effects.
Never add it just to satisfy the linter.
If the effect is absent,
move work to where ownership is known,
pass its primitive result,
or improve the proof.
```

#### ST9

```text
ST9:
For two or more inputs,
take one destructured object,
except in callbacks whose signature is dictated from outside.
```

#### VA5

```text
VA5:
`satisfies` checks a type without widening the value;
destructure dependent values in separate statements.
```

#### PP5

```text
PP5:
Replace non-null `!` with `nonNullishOrThrow` from `@monochromatic-dev/or-throw-core`.
Build multi-line error messages with `dedent` from `string-dedent`.
```

#### BXD

```text
BXD:
Containers use the newest CachyOS `latest` image the host CPU runs,
via `ARG CACHYOS_IMAGE`;
Alpine on non-x86-64.
Image choice and minimum release:
[container base distro](doc/decision/container-base-distro.md).
```

#### SGD

```text
SGD:
Use singular folder names.
A package is `@monochromatic-dev/` plus its path under `package/`,
`/` as `-`.
Rename both and consumers together.
See the [exceptions](doc/planning/singular-dir-name-invariant.md).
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
the "never" half,
which the rest already says.

#### MD6

```text
MD6:
Headings are ATX (`#`),
sentence case,
at most 4 levels,
after a blank line.
Standalone titles and labeled points become headings with prose.
```

No longer says:
the "never" half,
which the rest already says.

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
or `*` for multi-package.
```

#### GBN

```text
GBN:
Name branches `<type>/<scope>-<subject>`,
like `feat/git-policy-cli-btrfs-worktree-add`,
and integration branches for what they bundle.
Never use a bare counter or review-round suffix.
```

#### AD3

```text
AD3:
Run async work directly;
never describe operations as data for another part of the program to interpret and run.
```

#### SK2

```text
SK2:
Use the canonical roles and default label strings in [triage labels](doc/agent/triage-labels.md).
```

#### WTU

```text
WTU:
Keep every worktree of this repository,
Git's own or a Btrfs or ZFS clone,
under `.claude/worktrees/` in the main checkout,
and name that place in designs and briefs.
```

#### TQ3

```text
TQ3:
Throw or return early.
```

#### TY2

```text
TY2:
Use `Generator<T>` and `AsyncGenerator<T>`;
omit unused or optional type arguments.
```

#### TY3

```text
TY3:
Use `as const` for literals and branded types for domain primitives.
```

#### GCB

```text
GCB:
Multi-package commit bodies have one section per package,
in package order:
`<type>(<package>): <what>`,
a blank line,
then `<why>`.
```

#### PLK

```text
PLK:
A rule or fact about one package goes in that package's docs.
```

No longer says:
the "never" half,
which the rest already says.

### Reasons taken out

#### ORG

```text
ORG:
Organized by moment of decision,
not topic;
"Architecture decisions" and "Agent skills" hold cross-cutting reference.
The reasoning behind a rule goes in [`AGENTS.md` philosophy](doc/philosophy/agents.md).
```

No longer says:
that longer mechanisms and examples go there too;
the "never" half,
which the rest already says.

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
Send a command that depends on an edit only after the edit returns.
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

#### TRV

```text
TRV:
A green test run counts only when its output contains the expected suite and test names.
```

Reason taken out:
an unawaited lazy suite exits 0 while running nothing.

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
Markdown ships only after a rendered check (live page or renderer output).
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
Reference source files by repo-relative path.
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
options before `--`.
```

Reason taken out:
a separate `git add` stays staged if the commit fails,
and another session's commit then takes it.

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

#### QCR

```text
QCR:
Before porting or questioning credential or configuration handling,
read the code that resolves each value and the stores it reads.
```

Reason taken out:
declared field names like `apiKeyEnv` hide the source.

#### CB1

```text
CB1:
Before handing off,
try shell,
`agent-browser`,
a nested GUI session,
HTTP or IPC,
and command-line tools for login and hardware.
Report each one tried and exactly how it failed.
```

Reason taken out:
a failed tool is not a failed capability.

#### TY8

```text
TY8:
When a function declaration uses an outer `const` narrowed by a null check,
use a helper returning non-null,
or a new explicitly typed `const` after the check.
```

Reason taken out:
`const` narrowing does not reach function declarations.

#### AP4

```text
AP4:
Start CLI `bin` files with `#!/usr/bin/env node`.
Use `#!/usr/bin/env bun` only in places documented as Bun-only.
```

Reason taken out:
without it Unix falls back to `/bin/sh` and hangs.

#### GFP

```text
GFP:
A guard test proves nothing until shown to fail:
commit it,
remove the guard,
rebuild,
and run.
Then restore only the guard,
keeping other uncommitted edits in that file.
```

#### OWK

```text
OWK:
When designing,
briefing or merging,
keep shared behavior in the component the user named or approved (none:
ask).
No other component detects,
decides,
or adapts it.
```

Reason taken out:
leaks can endanger people or break networks.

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

## Answers of round 4: 2026-12-17T02:50:44-05:00

- The proposed text:
   "NOt yet.
   Links like "doc/philosophy/agents.md" should be actual links."
   A file or folder in Git that a rule sends the reader to is now a link,
   as `MD4` already asks.
   Names that point nowhere,
   path patterns and paths Git does not track stay code.
- `CRN`:
   "Codes stay put",
   as recommended.
   A rule keeps its code,
   which changes only when it misleads,
   and a retired code is never used again.
- More readers:
   "No need another review pass from anyone else."

## Answers of round 5: 2026-12-17T02:55:26-05:00

- The user asked,
   in place of an approval:
   "Should we eliminate `never` too?"
- What should happen to "never":
   "Drop the redundant ones",
   as recommended.
   "Negative prompts" in `doc/philosophy/agents.md` already asks for it.
   A "never" stays where the ban is the rule or where it names a wrong habit.
   `NMJ` and `NHR` were counted among the redundant ones when the question was asked and keep theirs:
   the `pi-as-subagent` skill records DeepSeek writing `.mjs` files,
   and "never excuses" is what `NHR` is for.

## To do once approved

- Rewrite `AGENTS.md`,
   add the moved rules to the two skills,
   put the codes `XVW`,
   `LHZ` and `MXA` beside the text the skill already has,
   and run `file-enforcer write`.
- Add the reasons taken out to `doc/philosophy/agents.md`.
- Widen when the two skills load.
   The description of `troubleshooting-doc` names an AppArmor or OpenSnitch denial;
   that of `pi-as-subagent` names starting a Pi run,
   arranging a review or audit and calling a review independent.
- Make the `pi-as-subagent` skill agree with itself:
   it says reviewers run on DeepSeek V4.1 Flash in one place and on `qwen4-max` in another.
- Point references to retired codes at their successors first,
   then reserve the codes:
   `package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`,
   `package/pi-shared/subagent-driver/README.md`,
   `doc/philosophy/agents.md` and `doc/agent/regression-suite.md` cite some.
   Once reserved,
   the forbidden-strings guard refuses commits of files that still quote them,
   this one included.
- Let the repository's Markdown linter wrap the final text,
   since a few lines pass its width.

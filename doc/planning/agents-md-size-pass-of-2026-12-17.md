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

## Proposed text, not yet approved: 2026-12-17T01:32:44-05:00

Drafted while the user was away,
after they said "if I don't respond fast,
just keep working."
Nothing here is in `AGENTS.md` or a skill yet.
The text each rule replaces is in `AGENTS.md` at `0fc00ece152`.
A rule named nowhere here stays as it is.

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

#### WGH

```text
WGH:
Weigh each review finding with your own judgement:
fix those that earn it,
dismiss the rest.
A reviewer told to find issues returns some whether or not any are worth fixing.
```

No longer says:
nothing.

#### SZ1, taking in SZ2, SZ3

```text
SZ1:
Before acting on a finding,
say whether a real run met its state and what is lost.
Met:
fix with a control.
Unmet but could lose work:
cheapest safe change and one control.
Neither:
one sentence.
```

No longer says:
that a review's Low defaults to one sentence;
"keep or refuse";
"no page of alternatives, no measurement".

#### SZ4

```text
SZ4:
Size planning to the change:
note a decided few-sentence change in its plan by hand and build it,
with no planning round or page of its own.
```

No longer says:
nothing.

#### IRW, moved to the pi-as-subagent skill

```text
IRW:
Independent review means a reviewer from another model vendor than the author,
or the user.
A same-vendor subagent is a second pass:
label it so.
```

No longer says:
"never as independent".

#### PFW, moved to the pi-as-subagent skill

```text
PFW:
A review or audit prompt names the paths to read,
whole files and the diff,
never prose.
It runs beside advisor,
never instead,
in the background:
never poll or kill it;
it may never return.
```

No longer says:
nothing.

#### A1T, moved to the pi-as-subagent skill

```text
A1T:
One agent gets one task;
a different task goes to a fresh agent,
never a running or resumed one.
Split a task projected past one hour.
```

No longer says:
nothing.

#### NHX, moved to the pi-as-subagent skill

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

No longer says:
nothing.

#### DQB, taking in DQK, moved to the pi-as-subagent skill

```text
DQB:
Before briefing,
grep `doc/decision/`,
`doc/planning/` and the package's `SPEC.md` and `doc/` for what bears on the task.
State it as the project's own,
with path and lines;
never contradict it.
```

No longer says:
that a brief quotes the deciding lines (it gives path and lines).

#### NLD, moved to the pi-as-subagent skill

```text
NLD:
Every brief quotes the synthetic-load ban.
Before closing a subagent's worktree,
stop every process and `systemd-run` unit it left (`ps`,
`systemctl --user list-units`).
```

No longer says:
nothing.

#### GPW, moved to the pi-as-subagent skill

The text moves unchanged.

#### XVW, removed

The pi-as-subagent skill already says it ("Who writes and who reviews");
the code goes beside that text.

#### LHZ, removed

The pi-as-subagent skill already says it,
and adds an integration pass before main;
the code goes beside that text.

#### MXA, removed

The pi-as-subagent skill already says it ("Agents at once");
the code goes beside that text.

#### KRV, removed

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

No longer says:
nothing.

#### PX2, removed

PX3 already sends everything outside local and user-controlled work to authorization,
ASK asks about destructive actions and preferences,
and VRB says decision verbs return answers.

#### QF1, taking in QJ1

```text
QF1:
Measure,
never ask or guess,
before any quantitative claim,
adjective ("small",
"fast") or categorical dismissal;
cite the result inline.
Split a total by its logged steps before blaming one.
```

No longer says:
the examples of measurable facts;
"compare options step for step".

#### QIV

```text
QIV:
Before trusting a null or count,
validate scope,
cache,
harness,
generator reach (stale cache,
one-file lint,
narrow fuzzer,
wrong assertion);
list unexercised surfaces.
```

No longer says:
the unawaited suite example,
which TRV states.

#### GXD, taking in RRG

```text
GXD:
Grilling a design:
first get every dependency (crates,
libraries,
tools) picked.
Before asking to confirm shared understanding,
have a cross-vendor reviewer re-review it and fold in the findings.
```

No longer says:
"never the same session",
which CKB states;
the reason for picking dependencies first.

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
Rank options by what each delivers for the target workload,
never by likeness to the incumbent;
effort to build,
raw system calls or a new code path are costs to state,
never reasons to rank lower.
```

No longer says:
nothing;
gains the sentence from OPT.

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
A question showing a draft quotes its real text;
a summary such as "[link]" reads as a placeholder left in the draft.
```

No longer says:
the second example.

#### QRX, taking in UQT

```text
QRX:
Anything the user must see or answer goes in the question tool,
batched,
each item re-explained in plain words:
transcript prose may go unread,
and earlier messages may not be recalled.
```

No longer says:
the list "handoffs, proposals, flagged choices".

#### OHW, taking in ODM

```text
OHW:
Each option says how it works (mechanism,
what it changes for good,
what it gives up) and shows a concrete input with its visible result;
a label ("encrypted",
"atomic") is not a description.
```

No longer says:
"relevant constraints";
"demonstrate every concept being compared".

### Running commands

#### RGP, taking in RGT

```text
RGP:
`rg` always gets a path (`.` or absolute),
or it may read stdin.
It recurses by default;
its `-r` means `--replace`,
so `rg -rl` or `-ir` silently rewrites matches in output.
```

No longer says:
nothing.

#### NXR, taking in INH

```text
NXR:
A tool call lost in transport (`No result provided`) or interrupted by the user may have half-run:
inspect files,
processes,
logs.
Never repeat the same synchronous call;
rerun in background or bounded.
```

No longer says:
the interruption message texts;
"installs" as a thing to inspect.

#### ATH, taking in XTD

```text
ATH:
Scratch,
fixtures and caches go in `${HOME}/temp/agent` (`mkdir --parents`,
then `chmod 700`) or the build directory,
never `/tmp` or the harness scratchpad:
reboots wipe them.
```

No longer says:
why the mode is 700;
that the device behind `/tmp` is unknowable.

#### 1SF, taking in SXD

```text
1SF:
Each run or subagent gets its own scratch folder,
deleted by its starter at the end except `keep/`.
Scratch expires a day after its last change:
rewrite lasting results into the repository's records.
```

No longer says:
the list "reports, logs and measurements".

#### SFN

```text
SFN:
Name each scratch folder for what it holds and when,
so a stranger needs no context:
`wrapper-commit-timing-against-real-git-2026-11-13`,
never `pkgrepair`.
```

No longer says:
the second bad example.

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

#### RXI, taking in RXS, RNX

```text
RXI:
Run each non-trivial command in the background:
`systemd-run --user --scope --slice=agent-work.slice --expand-environment=no` with `CPUQuota`,
`MemoryMax`,
`TasksMax` sized to it and `IOWeight=1`.
```

No longer says:
what `systemd-run` expands without the flag;
"harness-managed".

#### NQH

```text
NQH:
Never wait for a quiet host or clean checkout:
other sessions load one and dirty the other.
Design and measure for both as found,
with a same-binary control.
```

No longer says:
"report counts";
"alternating arms",
which TVC states.

#### NHR, taking in NHP

```text
NHR:
Normal here,
never an excuse or a reason to wait:
load,
memory pressure,
slow or full disks,
limits near exhaustion,
a process killed at any instruction,
a closed terminal,
DNS or mirror trouble.
```

No longer says:
swap,
GPU memory,
broken pipe,
slow fsync and unusual filesystems as named examples.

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
Run the narrowest task:
a package's as `task-run //package/<path>:<task>`,
listed in its `mise.toml`;
never `mise run --cd` or a reflexive root `mise run test`.
```

No longer says:
nothing.

### AppArmor and OpenSnitch denials

#### AAW, moved to the troubleshooting-doc skill

The text moves unchanged.

#### AAQ, moved to the troubleshooting-doc skill

The text moves unchanged.

#### OSW, moved to the troubleshooting-doc skill

The text moves unchanged.

#### OSQ, moved to the troubleshooting-doc skill

The text moves unchanged.

### Editing code

#### NMJ

```text
NMJ:
Write scripts as `.ts`,
never `.mjs`:
node runs TypeScript directly,
and autofix runs have corrupted `.mjs`.
```

No longer says:
nothing.

#### CM2, taking in SCR

```text
CM2:
`mise.toml` tasks:
sequence with `run = ["a", "b"]`,
never `;` or `:::`.
Logic goes inline (`shell = "node --input-type=module-typescript -e"`) or in a package bin,
never bash or `mise.<action>.ts`.
```

No longer says:
PowerShell as a named case.

#### ITR, taking in RG2

```text
ITR:
Linear or unbounded input (strings,
flat arrays,
regex replacement):
one O(n) pass,
O(1) stack;
never recurse or rebuild (`acc + c`).
Recurse only bounded walks;
flatten spines with a work stack.
```

No longer says:
nothing.

#### LYL, taking in LYD, LYC, LYF

```text
LYL:
In a Rust crate,
neither files in a folder nor source folders use each other in a loop;
each folder's `uses/` links and its top doc's dependency-ordered file list show the direction.
```

No longer says:
that the lint fails on a breach;
that crates are listed in `Cargo.toml`,
where cargo refuses loops itself.

#### LN2, taking in LN1

```text
LN2:
Each lint finding is a design signal:
name the rule's intent,
then write the best shape satisfying it.
Rules seem to conflict:
restructure (split,
extract,
rename),
never violate or reformat.
```

No longer says:
nothing.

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

No longer says:
nothing.

#### AP1, taking in AP2

```text
AP1:
New packages go under `package/<category>/<name>`,
with a `mise.toml` whose tasks mirror sibling packages.
```

No longer says:
nothing.

### Finishing, documenting and committing

#### MGN, taking in MGH

```text
MGN:
Tests,
code and living docs never use magic numbers,
lists,
ordinals,
hashes or ids:
derive them from the constant,
input or relation under test,
or name what finds one.
Past records may quote them.
```

No longer says:
"so a legitimate change breaks nothing";
base64 as a named case.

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
Batch planned changes before costly checks and reuse valid results.
Release only at a milestone,
for a critical fix,
or when the component has no planned changes.
```

No longer says:
"rerun only affected checks",
which BG2 states.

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

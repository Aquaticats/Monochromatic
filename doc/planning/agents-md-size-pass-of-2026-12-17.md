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

## Proposed text, not yet approved: 2026-12-17T01:50:33-05:00

Drafted while the user was away,
after they said "if I don't respond fast,
just keep working."
Nothing here is in `AGENTS.md` or a skill yet.
The text each rule replaces is in `AGENTS.md` at `0fc00ece152`.
A rule named nowhere here stays as it is.

Measured on the whole proposed file:
308 rules become 277,
50908 bytes become 45657,
and 19695 Opus 5.5 tokens become 17621.

Claude Sonnet compared a first draft with the originals for lost meaning.
Claude wrote the draft,
so this was a second pass and not an independent review.
Its findings put `PX2` back in short form,
left `NXR`,
`INH`,
`RNX`,
`ITR` and `WGH` as they are,
and kept `SCR`,
`RG2`,
`MGH`,
`SXD`,
`QJ1` and `SZ2` as rules of their own.
That first draft measured 17182 tokens.

Every path,
package and task named by the remaining rules was checked and exists.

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
Before a finding becomes an issue or a round,
say whether a real run met its state and what is lost.
Met,
or loses work:
fix with a control.
Neither,
and a review's Low by default:
one sentence.
```

No longer says:
nothing.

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
A review or audit gets paths to read,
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
`doc/planning/` and any package's `SPEC.md` and `doc/` for what bears on the task.
State each as the project's own,
with path and quoted lines;
contradict none.
```

No longer says:
nothing.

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
get every dependency (crates,
libraries,
tools) picked first.
Before the user confirms shared understanding,
have a cross-vendor reviewer re-review the design;
fold the findings in.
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

No longer says:
nothing;
gains the sentence from OPT,
and says "the job we want it for" where it said "target workload",
which the user found unclear.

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

No longer says:
nothing;
says "what we want it to do" where it said "desired capabilities and target workload".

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

#### QJ1

```text
QJ1:
Split a measured total by its logged steps before blaming one;
compare options step for step.
```

No longer says:
the first clause,
which QF1 now carries.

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

#### 1SF

```text
1SF:
Each run or subagent gets a scratch folder of its own;
its starter deletes it at the end,
keeping only `keep/` (reports,
logs,
measurements).
```

No longer says:
nothing.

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
Normal here:
load,
swap,
memory pressure,
slow fsync,
full disks,
limits near exhaustion,
a process killed at any instruction,
a broken pipe,
DNS.
Possible causes,
never excuses or reasons to wait.
```

No longer says:
GPU memory,
unusual filesystems and mirror trouble as named examples.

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

No longer says:
nothing.

#### SXD

```text
SXD:
Scratch under `~/temp`,
`keep/` included,
expires a day after its last change:
the session that started a run first rewrites its lasting results into the repository's records.
```

No longer says:
nothing;
now says that `keep/` expires too.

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

#### LYL, taking in LYD, LYC, LYF

```text
LYL:
In a crate,
each source folder holds a `uses/` folder of links to the folders its code uses,
and its top doc lists its files in dependency order.
Neither folders nor files loop;
lint checks this.
```

No longer says:
that crates are listed in `Cargo.toml` and not in `uses/`,
where cargo refuses loops itself.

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

#### RG2

```text
RG2:
Code consuming unbounded input (regex replacement included) makes one linear pass:
O(1) stack,
and time proven O(n).
```

No longer says:
nothing.

#### SCR

```text
SCR:
Never write bash,
PowerShell or `mise.<action>.ts` scripts;
put task logic inline via `shell = "node --input-type=module-typescript -e"` or in a package bin.
```

No longer says:
nothing.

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

No longer says:
nothing.

### Plainer wording for rules that were otherwise fine

Added 2026-12-17T02:00:55-05:00,
after the user read "target workload" in `RBE` and answered "what?".
These make the file easier to read and not smaller.

#### OCG

```text
OCG:
CLI options:
how many results a command prints says nothing about how an option takes several values.
Write example commands before choosing repeats,
a separated list,
or many values after one flag.
```

No longer says:
nothing.

#### XNC

```text
XNC:
Name an extracted function or constant for what it does where it is used,
so the name shows any special return value or fallback;
start simple,
refactor only when needed.
```

No longer says:
nothing.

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

No longer says:
nothing.

#### QSP

```text
QSP:
Ask separate decisions separately,
and never offer things that go together as alternatives:
"both, in this order" must be an answer the user can pick.
```

No longer says:
nothing.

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

No longer says:
nothing.

#### AD3

```text
AD3:
Run async work directly;
never build objects that describe it for other code to run.
```

No longer says:
nothing.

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

No longer says:
nothing.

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

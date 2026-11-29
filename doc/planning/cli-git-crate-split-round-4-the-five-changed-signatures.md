# The crate split's fourth round: the five changed signatures, proposed for the owner

Status:
unapproved and non-final.
Only the owner declares this record complete.
Prepared by a Pi run on 2026-11-28 and revised in place the same day twice,
against this worktree's `main` at `b6fc11da64`
(`git log --format=%cI -1`:
2026-11-28T08:18:51-05:00),
and merged with `origin/main` at `450b2b9322`
(`git log --format=%cI -1`:
2026-11-28T16:57:52-05:00).
Every source file,
plan file,
decision record and allow list this proposal cites is unchanged between those two commits,
by `git diff --numstat` over each cited path;
three files did change,
and the citations into them are re-resolved here:
the source guard's items list,
the guide's reach rule,
and the handover entry.
No shipped code changed on this branch:
the proposal and one folder of the evidence beside it are committed here,
and every drawing put into a working tree was taken out again.

Gate reads of this proposal:
three,
all of them same-vendor second passes
(Claude Sonnet,
the vendor of part of the work),
none of them an independent review (`AGENTS.md` rule `IRW`).

- The first read found five High,
  eleven Medium and five Low findings.
- The second read,
  of 2026-11-28,
  found four High,
  eleven Medium and eight Low findings.
- The third read,
  of 2026-11-28,
  found five High,
  eight Medium and six Low findings,
  counted nine of the second read's twenty-three findings closed,
  thirteen closed in part and one not closed,
  and its verdict was "not ready to put to the owner as written".
  Its five Highs were:
  the settings-path question's entry count contradicted the same section's own detail,
  and its two options were one mechanism;
  "every drawing compiled" was false;
  the after-stop question could not be decided as offered,
  because both options carry findings that cannot merge and the one clean placement was undrawn;
  the after-stop question's worked case was a step the code never stops;
  and the step-record question's "no builder can forget" failed at the service's shared context.
  Every finding of every read is answered in the round's report,
  with the line or the run that settles it,
  and this revision changes what the third read named and nothing else.

No review from a vendor other than the authors' has read any revision of this file.

## The first screen

### What you are asked

Seven questions,
each one decision,
each answerable alone.
The recommended option is first in each set,
and the declined one is named beside it,
because a question whose other option is unseen cannot be declined.
The reason given here is the delivered one,
and each question later states its mechanism,
its cost and what a yes leaves undecided.
The numbering is one numbering:
question 1 is section 1,
and so on to question 7,
and section 8 asks nothing.

1.  Where the value of a command that only finishes lives.
    Recommended:
    `Finished` in `foundation`,
    the plan's own words ("from a low file").
    Declined:
    `Finished` in `invocation`,
    beside `Action`,
    the target tree's signature.
    Reason:
    it is the placement that lets `subvolume`,
    `health` and `worktree` stop naming the decision folder at step 7,
    which the other placement does not.
    Read:
    the two allow-list lines it is said to remove die only with question 2's move,
    which is a read of the imports and not a run.
    A yes leaves undecided:
    nothing this file can see.
2.  Whether the exit code leaves `action.rs` in this round.
    Recommended:
    it moves.
    Declined:
    it stays,
    and question 1's option A then delivers the type alone.
    Reason:
    it is the only outcome that removes the two allow-list lines now.
    Measured:
    `ENGINE_FAILURE_EXIT_CODE` is named on 52 release lines of 18 files in 9 folders.
    A yes leaves undecided:
    whether `REFUSED_EXIT_CODE`,
    a different constant in another file,
    moves too.
3.  How far the system settings path is threaded.
    Recommended:
    to every caller that builds a scope,
    the three reader files included (option A).
    Declined:
    the parameter as an override,
    where the reader goes on asking whenever it is handed nothing (option B).
    Reason:
    only A makes the reader stop starting Git,
    which is the plan's sentence.
    Read from the target tree's rows:
    A removes one `uses/` entry and adds one;
    B removes none and adds none.
    A yes leaves undecided:
    nothing this file can see.
    This recommendation changed in this revision:
    the one before recommended the ten-builders-only shape,
    because it counted two entries removed that its own section showed staying.
4.  Who sweeps the locks a stopped step left.
    Recommended:
    a `push/` sweeper the caller builds and the watch runs (option C).
    Declined:
    the watcher's callback named by the caller (option A),
    and the caller's own sweep (option B).
    Reason:
    C delivers what A delivers,
    keeps the sweep in the watch's task,
    and adds no folder use,
    where A and B each add two uses no allow-list line can record.
    Measured:
    the linter on C's tree and on the unedited tree prints the same 26 findings,
    none of them in a file C changes,
    and C's drawing compiled with no warning (`Finished ... in 31.66s`).
    A yes leaves undecided:
    which target folder the sweeper's own file lands in at step 7.
    This recommendation changed in this revision:
    the one before recommended the callback,
    ranked on a window that the callers turn out not to be in.
5.  How the current step record is carried.
    Recommended:
    on the run's `GitContext` (option A).
    Declined:
    the task-carried record moved to a program file (option B).
    Not offered:
    a field on `GitRequest` (option C).
    Reason:
    it is the only carrier the folder rule can see,
    and the compiler refuses every release initializer that spells its fields.
    Measured:
    the compiler refuses 63 initializers (22 in release code,
    41 in controls),
    and 19 more release sites inherit the record by `..` with no error to mark them,
    which is what a yes still has to answer by hand.
    A yes leaves undecided:
    how the service's after-commit handlers are kept off a landing's answer.
6.  Whether the attributes path changes in this round.
    Recommended:
    it changes (option B).
    Declined:
    it goes on asking (option A).
    Reason:
    it is the only one of the two that stops the conversion builder starting Git.
    Read:
    the ask sits inside `ConversionEnvironment::from_variables`,
    and the four release callers that would take it are named in section 6.
    A yes leaves undecided:
    the parameter's shape,
    and whether the plan's own list of call changes takes it.
7.  Whether "Merge red,
    untangle later" covers the uses question 4's options A and B add.
    Recommended:
    it does not,
    so those two options must untangle them before the branch merges.
    Declined:
    it does,
    and the branch merges with the findings kept on the handover's list.
    Reason:
    the owner's answer of 2026-11-28 covers the wiring of a built ZFS piece,
    and the coordinating session's reading keeps the veto open for every other use.
    Read:
    the decision record's lines 162 to 165.
    A yes leaves undecided:
    which findings the handover's list takes;
    here it decides only what question 4's options A and B cost.

### What binds one answer to another

- Question 1's option A delivers the two allow-list lines only with question 2's move.
  Without it the round is buildable and delivers the type alone.
  Reason:
  read of the imports.
- Question 4's options A and B land two folder uses that no line of the allow list can record,
  so the round that answers either of them either merges red (question 7) or untangles them first.
  Reason:
  the linter,
  on a drawing of each option;
  option C adds none.
- Question 5's option A cannot be done one build site at a time:
  the compiler refuses every `GitContext` initializer that spells its fields.
  Reason:
  the compiler.
- Questions 4 and 5 cannot land in two branches,
  because both edit `transaction/transaction_git.rs` and the two watched-run files.
  Reason:
  read.
- Question 6's option B edits `ConversionEnvironment::from_variables`,
  which question 3's option A also edits,
  so the two must land in one order.
  Reason:
  read.

Inferred,
and said so where it is used:
how often a step is in the stop-under-way window,
the shape of run this next once it holds together,
and that the exit code can leave `action.rs` without a loop.

### What is told, not asked

- The system settings value becomes a parameter,
  not a field on `ScopeEnvironment`.
  The struct already holds that fact as `system_default`
  (`repo_read/repo_read_config_scan.rs:214`),
  and the owner's own words are "the system settings path passed to the reader".
  Question 3 asks how far it is threaded,
  not whether.
- The merge half of run this next is in this round.
  The owner settled that both in-process recursions are one change
  ("A:
  hand back 'run this next' (Recommended)",
  `doc/planning/cli-git-source-layout.md:111-115`).
- The branch shape is the plan's:
  one branch,
  one commit per call change
  (`doc/planning/cli-git-source-layout-target-tree.md:8185-8191`).
  It changes nothing that lands,
  only what the round costs,
  so it is recorded and not put to you.

### What no drawing has shown

Three of this file's drawings met the compiler,
and one of those three is an option this file does not offer.
What ran for each of them,
and for the fourth,
which is the recommended drawing of question 4,
is named here one drawing at a time.
Each compile was one
`cargo check --locked --offline --all-targets` in `package/git-policy/cli`,
and each linter run read the package the same way,
in a capped scope of its own.
The compiler and the linter said:

- The after-stop option A's machinery (the watcher calls back,
  the trait in the library) compiled with no error:
  `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 33.89s`.
  Its linter run printed 16 `rust/folder-uses-links` findings against 12 on the unedited tree,
  and one `rust/file-order-in-folder` error:
  the trait sat in `child_watch.rs`,
  and the two files below it named it,
  so the three used each other in a loop.
  This revision draws the trait in the lowest of the three files instead,
  and that placement is compiled in option C's tree below.
- The after-stop option B's plumbing (the caller sweeps,
  the five one-shot functions answering
  `WatchedOutput`) compiled with no error:
  `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 27.89s`.
  It is the plumbing only:
  the tree that compiled left the watcher's own ledger in place,
  so it builds a ledger twice and sweeps twice.
  Option B as described here also removes `locks` from the watcher's four functions,
  which that tree did not do;
  only option A's tree compiled that removal.
- The step-record option C on `GitRequest`,
  with today's guard kept,
  compiled:
  `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 27.44s`,
  with two warnings (an import and a record field the drawing does not read).
  Option C is the option that is not offered.
- The after-stop option C (the `push/` sweeper) compiled with no error and no warning:
  `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 31.66s`.
  Its linter run and the unedited tree's print the same 26 findings,
  and none of them names a file this drawing changes.
  Its patch,
  its file,
  and both transcripts are committed beside this file,
  in `doc/planning/cli-git-crate-split-round-4-option-c-the-push-sweeper/`.
- One refusal run added a field to `GitContext` and nothing else,
  to read what the compiler says:
  one `E0063` for each initializer that spells its fields,
  82 errors and 63 distinct sites.
- Three combinations are refused by the compiler,
  and the texts are quoted where they are named.

Never compiled:
question 1's `Finished` in `foundation` with `migrate_action`,
`convert_action` and `run_migrate`
(the doctor path is not drawn at all);
question 5's option A,
which is the recommended carrier,
because answering 22 release and 41 control initializers is the round itself;
question 5's option B,
which is not drawn;
question 3's option B,
which is not drawn;
question 6's option B,
which is not drawn;
and run this next,
which section 8 says compiled nothing.

What no compile shows:
any behaviour.
No test ran in this round,
no nextest,
no container and no guest.
The landing's own steps,
the sweep's timing,
and the dropped-watch window are read from the code and named as read,
and no control in the crate pins the watcher's sweep today:
the only ledger a watch control passes is `LockLedger::none()`
(`package/git-policy/cli/src/native/push/child_watch_tests.rs:2262`).

## What this record is for

The owner's answer of 2026-11-28 on the crate split's step 4 was
"Read the signatures first (Recommended)"
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"The crate split's fourth round"),
and what follows it is that
"the five signatures of round 4 are prepared as a proposal,
read by a gate reader,
and then put to the owner",
and that
"Round 4 does not run before that".

This is that proposal.
The question it answers is
"Open:
does the crate split's step 4 run now?"
(`doc/handover/questions-for-the-owner.md`),
which names the five as finished results,
system settings path,
after-stop action,
current step record and run this next.

For each of the five call changes,
and for the two decisions this revision found inside them
(the exit code's move and the merge-red reading),
it states where the call is today,
what the plan says it becomes,
two or three shapes that would do it,
what each delivers for the split and what each costs,
what was run to find out whether it works,
and a ranking with a stated measure.
It also states the combinations of answers that cannot be built,
and the order the changes can land in.

## The words these pages use

Read this once;
each question later repeats the words it needs.

- The crate split is the owner's decision of 2026-11-04
  to break the wrapper into reusable crates
  (`doc/planning/cli-git-source-layout.md`,
  "Splitting into crates (owner,
  2026-11-04)").
  Its **step 7** is the move of the files into the target folders,
  after the call changes.
- The target tree is `doc/planning/cli-git-source-layout-target-tree.md` and
  `doc/planning/cli-git-source-layout-target-tree-files.md`,
  which lists the target folders file by file with each folder's `uses/` line.
- A folder's **`uses/` list** is the list of folders whose code it uses,
  written as links in a `uses/` folder inside it (`AGENTS.md` rule `LYD`).
  Two folders that use each other are a **loop**,
  and no loop is allowed (`AGENTS.md` rule `LYL`).
- The **allow list** is `package/git-policy/cli/layout-allow-list/folder-rule.txt`,
  whose lines tolerate the loops and uses `main` still has.
  It may only shrink
  (`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`),
  and a linter finding for a use that joins a loop the list already tolerates has no key,
  so no line of the list can record it
  (that decision's lines 115 to 119).
- `Action` is the value the top level runs
  (`package/git-policy/cli/src/native/invocation/action.rs`):
  a command's exit status and its two streams,
  or a forwarded or planned run.
- `Finished` is the value this proposal would put in a command that only finishes:
  an exit status and each stream's bytes.
- `GitRequest` is what one step of a transaction asks for
  (`package/git-policy/cli/src/native/transaction/transaction_git_request_and_reply_types.rs:89`):
  its arguments,
  its directory,
  its environment adjustments,
  its input and its child cell.
  It is not a class and not a set of watch terms;
  those come from the arguments and from `WatchTerms`.
- `GitContext` is the run a request belongs to
  (`package/git-policy/cli/src/native/transaction/transaction_git_request_and_reply_types.rs:57`):
  the real Git,
  the overlay,
  the global prefix and the common Git directory.
  It is built once per operation and passed down;
  it has no `Default`.
- `LockLedger` is the record of where a command's Git child can leave reference locks,
  taken before the child starts (`package/git-policy/cli/src/native/lock/stopped_git_locks.rs:96`).
  Its `sweep` judges each lock and removes only one it can prove stale.
- `ScopeEnvironment` is the configuration scopes a reader may read,
  settled from a list of environment variables
  (`package/git-policy/cli/src/native/repo_read/repo_read_config_scan.rs:274`).
- `WatchTerms` is what a watch runs under
  (`package/git-policy/cli/src/native/push/child_watch_clock_marks_and_stopping.rs:80`):
  the quiet window,
  the notice cadence and where notices go.
- `AfterTheStop` is the behaviour this proposal would hand the watcher:
  what to do once the watch has ended the child and the processes below it.
- the **landing** is the one operation that writes a commit in the service,
  the only place a step is never ended
  (`package/git-policy/cli/src/native/landing/landing_state_carried_by_its_task.rs`).
- `foundation` is today's `src/native/foundation/`,
  the folder of small helpers at the bottom,
  which step 7 splits among three libraries and six program folders.

## How every claim here was checked

Every `path:line` citation in this file was resolved by a script against the commit this file names,
which prints the cited line beside the citation.
That is all the script checks:
it does not judge whether the line carries the claim,
and it does not reach the bare citations
("(line 483)",
"lines 372 to 383"),
of which this file holds 67 beside 132 `path:line` ones.
The bare ones were read by hand against their files in this revision,
and the citations this revision corrects are named in the round's report.
The compiler runs and the linter runs are named where their output is used,
and the transcript of each is either committed beside this file (option C of question 4)
or quoted from the revision that made it,
which is said where it is quoted.

Run on 2026-11-28 in this worktree,
each in its own
`systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax`,
`CPUQuota`,
`TasksMax`,
`IOWeight` and `RuntimeMaxSec`:

- `cargo check --locked --offline --all-targets` in `package/git-policy/cli`,
  four times by the revision before this one:
  once on the unedited tree (a baseline,
  `Finished \`dev\` profile ... in 1m 05s`),
  once with each after-stop drawing in place,
  and once with the step-record drawing in place.
  Three further runs of that revision were made only to read a refusal,
  and their errors are quoted below.
  This revision ran it twice more,
  both on the option C drawing of question 4:
  `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 31.66s`,
  with no warning.
  The transcripts of the four earlier runs were not kept,
  so the four values quoted from them above and below rest on that revision's report,
  which the third gate read checked against them.
- `/home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint`,
  three times by the revision before this one
  (on the unedited tree and once with each after-stop drawing)
  and twice by this one,
  on the unedited tree and on the option C tree,
  each over `package/git-policy/cli`.
  Both of this revision's runs printed the same 26 findings:
  12 `rust/folder-uses-links`,
  13 `rust/max-lines`,
  and one `rust/avoidable-closure` warning,
  and none of them names a file the option C drawing touches.
  Both transcripts are committed beside this file.
  The linter reports one rule it could not run
  (`rust/avoidable-closure`:
  the Dylint driver for this toolchain is absent and would have to be downloaded),
  so this round says nothing about closures.

Not run:
no test suite,
no nextest run,
no container,
no guest,
no `mise` task,
no editor,
nothing on ZFS,
no network call,
no release,
no workflow.

## Which record governs where they disagree

Where records disagree this proposal follows the owner's recorded answers first,
the plan's prose second,
the target tree's signatures third
and the handover entry last.
Each disagreement is stated where it bites.

1.  The handover makes run this next a single call change in `stacked_merge_push`.
    The plan's run this next replaces two in-process recursions,
    `entry::plan_invocation` called from `stacked_merge_push`
    and `entry::run_process` called from `merge_second_pass_finish`
    (`doc/planning/cli-git-source-layout-target-tree.md:6434-6454`).
    The plan governs:
    this proposal describes the whole call change.
2.  Commands that only finish:
    the plan's prose asks for
    "a small \"finished with this code and output\" value from a low file"
    (`doc/planning/cli-git-source-layout.md:470`),
    while the target tree's signature puts the new file `what_a_command_hands_back`
    in the program folder `starting_git_and_describing_a_run`
    (`doc/planning/cli-git-source-layout-target-tree.md:6436`),
    which is not a low file.
    The two placements deliver different things,
    so the departure is the owner's to make:
    question 1.
3.  After-stop action:
    the plan's prose says "its caller hands it what to do after a stop"
    (`doc/planning/cli-git-source-layout.md:458`),
    which is signature A of section 4,
    while the target tree's signature says
    "The watcher returns the `StopReport` it already has;
    the caller in `bounded_push` and `transaction_git` builds the
    `LockLedger` before the start and sweeps after the stop"
    (`doc/planning/cli-git-source-layout-target-tree.md:6473-6477`),
    which is signature B.
    `StopReport` is not a type the watcher has:
    it is the push's progress clock
    (`package/git-policy/cli/src/native/push/stop_cause_and_words.rs:61`),
    so the tree's sentence also names a type that would not travel.
    Question 4 puts the departure to the owner.
4.  Current step record:
    the plan's prose says
    "a small \"current step\" record in the basic tools that the runner writes and the service reads"
    (`doc/planning/cli-git-source-layout.md:455`),
    the target tree puts it in the program file `current_step_record`
    in `how_long_the_program_waits_for_git_steps`
    (`doc/planning/cli-git-source-layout-target-tree.md:6457-6459`),
    and the code carries it in a `tokio::task_local!`,
    not in a thread-local as the tree's sentence says
    (`package/git-policy/cli/src/native/landing/landing_state_carried_by_its_task.rs:44-48`,
    and the owner's choice 4 in
    `doc/planning/git-policy-cli-full-tokio.md:1655-1657`).
    Question 5 puts the departure to the owner.
5.  System settings path:
    the tree says `ScopeEnvironment` "gains the field `system_config: Option<PathBuf>`"
    (`doc/planning/cli-git-source-layout-target-tree.md:6479`),
    but the struct already holds that fact as `system_default`
    (`package/git-policy/cli/src/native/repo_read/repo_read_config_scan.rs:214`),
    filled at line 296,
    and its meaning today (unknown,
    which makes the scope unresolvable)
    is the one a parameter must keep.
    The change is a parameter,
    not a field,
    and that is the owner's own wording:
    "the system settings path passed to the reader"
    (`doc/planning/cli-git-source-layout.md:118`).
6.  The tree says the line that calls `LockLedger::before_start(command)` "in `child_watch`" moves out
    (`doc/planning/cli-git-source-layout-target-tree.md:6470`).
    On `main` there are two such lines,
    in two sibling files,
    `package/git-policy/cli/src/native/push/child_watch_one_shot_run.rs:238` and
    `package/git-policy/cli/src/native/push/child_watch_output_watched_on_the_runtime.rs:243`,
    because round 2 of the split cut them out of `child_watch.rs` after the plan was written.
    The sentence also does not name the sweep inside
    `child_watch_clock_marks_and_stopping::stop_process`
    (`package/git-policy/cli/src/native/push/child_watch_clock_marks_and_stopping.rs:372-383`),
    which is the half the change has to move.
7.  The tree names `transaction_git` alone for the current step record
    (`doc/planning/cli-git-source-layout-target-tree.md:6456`),
    but `on_landing_thread` is also called by the two watched-run files named in item 6
    (lines 231 and 236),
    and the watcher library's `uses/` line names the folder those files would name
    (`doc/planning/cli-git-source-layout-target-tree-files.md:322`).
    A change that stops at `transaction_git` delivers nothing to that line.
8.  Run this next:
    the tree says "A depth guard replaces the counter"
    (`doc/planning/cli-git-source-layout-target-tree.md:6454`),
    while the code has a depth read from the todo list
    (`package/git-policy/cli/src/native/merge/merge_second_pass_finish_nesting.rs`,
    `FINISH_BUDGET` and `finish_budget`).
    A guard of eight is not a replacement of one kind for another;
    section 8 keeps the budget.
9.  The plan's order has the system settings change second,
    not third (`doc/planning/cli-git-source-layout-target-tree.md:8185-8191`).
10. What the owner has already answered about the split:
    the plan records a question-tool answer of 2026-11-04 that put four of these changes to the owner
    ("Make all four (Recommended)" for the current-step record,
    the after-stop action,
    the system settings path and the finished results,
    and "A:
    hand back 'run this next' (Recommended)" for the two recursions,
    `doc/planning/cli-git-source-layout.md:105-120`),
    while the handover entry this proposal answers says
    "the only recorded answer about the split is when to cut the crate"
    and that the plan "calls itself a draft for the owner's review"
    (`doc/handover/questions-for-the-owner.md:401-440`,
    the sentences at 434 to 440).
    This file decides nothing about which of the two holds;
    it follows the plan's answers for the three items under "What is told,
    not asked",
    and it asks the owner about the ones the plan leaves open,
    which is why every question below remains a question.

## 1. Commands that only finish

### Where the call is today

- `package/git-policy/cli/src/native/subvolume/subvolume_command.rs:353`:
  `pub fn migrate_action(arguments: &MigrateArguments, cwd: &Path) -> Action`,
  which returns `Action::Exit` with `stdout: String::from(MIGRATE_HELP)` for `--help` (line 358),
  `Action::Exit` with the refusal in `stderr` (lines 366 to 376),
  and `Action::Exit { code, stdout: String::new(), stderr: String::new() }` for the run (line 383).
- `package/git-policy/cli/src/native/health/doctor.rs:607`:
  `pub async fn doctor_action_with_section(...) -> Action`,
  which returns `Action::Exit` with the explanation in `stderr` (lines 662 to 666)
  and `Action::ExitBytes` (lines 676 and 698);
  `doctor_failure(message: &str) -> Action` at line 718.
  Its synchronous face `doctor_action` (line 441) has no release caller:
  the only caller is `package/git-policy/cli/src/native/invocation/management.rs:527`,
  which calls the async one.
- `package/git-policy/cli/src/native/worktree/worktree_convert_command.rs:147`:
  `pub fn convert_action(...) -> Action`,
  returning `Action::Exit` for `--help` (line 154) and for the run (line 171).
- The consumers that build the `Action` instead:
  `package/git-policy/cli/src/native/invocation/management.rs:479`,
  `:385` and `:527`.

### What the plan says it becomes

The target tree's signature:
"Commands that only finish:
`subvolume_command`,
`doctor`,
`worktree_convert_command` and `stacked_merge_push` return
`Finished` and only the program crate's `entry` and `management` files build `Action`"
(`doc/planning/cli-git-source-layout-target-tree.md:6482-6486`).

The plan's prose:
"they return a small \"finished with this code and output\" value from a low file;
only the top level builds `Action`"
(`doc/planning/cli-git-source-layout.md:470-471`).

Which folder stops depending on which,
in the target tree:
`converting_the_main_checkout` (target-tree-files:853,
its `uses/` at 855),
`converting_a_linked_worktree` (line 828,
`uses/` at 830) and
`checking_that_your_setup_works` (line 731,
`uses/` at 733)
name `what_happens_when_you_type_a_command` in their `uses/` lists today,
where `action.rs` goes (`the_decision_one_command_ends_in.rs`,
line 3700,
in the folder at 3649).
The change takes that name out of all three.

Which line of the allow list it removes,
and when:
`uses src/native/subvolume -> src/native/invocation`
(`package/git-policy/cli/layout-allow-list/folder-rule.txt:943`)
and `names-group src/native/subvolume src/native/invocation` (line 538).
Neither dies on the type change alone.
`subvolume_command.rs` names two things from `invocation`:
`Action` (line 31) and
`ENGINE_FAILURE_EXIT_CODE` (lines 30 to 33,
used at 240).
Taking `Action` out of the file leaves the exit code,
and the linter keeps a `uses` line alive for as long as any name of that folder is used,
which is the rule the two after-stop linter runs showed from the other side.
So option A's two lines are question 2's to deliver,
not this question's,
and this question's answer decides only where the type lives.
`health` and `worktree` keep using `invocation` for other files,
so their lines stay.

One name is drawn twice in this file:
this section's `Finished` carries `code`,
`standard_output` and `standard_error` in `foundation`,
and section 8's plan signature puts `Finished { code, stdout, stderr }`
in `starting_git_and_describing_a_run`.
The two are the same value with different field names,
and the round that lands both must keep one name and one set of fields;
neither section decides which,
so that is named in the combinations below.

### Signature A: `Finished` in `foundation`, one constructor per stream

New file `package/git-policy/cli/src/native/foundation/a_finished_command.rs`:

```rust
//! package/git-policy/cli/src/native/foundation/a_finished_command.rs
/// What a command that only finishes hands back:
/// the exit status and the bytes of each stream.
pub(crate) struct Finished {
    /// The status the process ends with.
    pub(crate) code: i32,
    /// What the command answers,
    /// as bytes because a report may name a path that is not text.
    pub(crate) standard_output: Vec<u8>,
    /// What it explains,
    /// as bytes for the same reason.
    pub(crate) standard_error: Vec<u8>,
}

/// The three shapes a caller's answer takes.
impl Finished {
    /// A command that printed `text` on standard output and ended with `code`.
    pub(crate) fn saying(code: i32, text: &str) -> Finished {
        return Finished {
            code,
            standard_output: text.as_bytes().to_vec(),
            standard_error: Vec::new(),
        };
    }

    /// A command that explained itself on standard error and ended with `code`.
    pub(crate) fn explaining(code: i32, text: &str) -> Finished {
        return Finished {
            code,
            standard_output: Vec::new(),
            standard_error: text.as_bytes().to_vec(),
        };
    }

    /// A command whose progress went to the terminal as it ran and ended with `code`.
    pub(crate) fn quietly(code: i32) -> Finished {
        return Finished {
            code,
            standard_output: Vec::new(),
            standard_error: Vec::new(),
        };
    }
}
```

The three constructors are the correction to an earlier draft that had two,
and so could not build either of the two refusals the code writes on standard error.

`migrate_action`,
`convert_action` and `doctor_action_with_section` return it,
and the refusal keeps its stream:

```rust
//! package/git-policy/cli/src/native/subvolume/subvolume_command.rs
/// The migration's answer.
pub(crate) fn migrate_action(arguments: &MigrateArguments, cwd: &Path) -> Finished {
    if arguments.help {
        return Finished::saying(0, MIGRATE_HELP);
    }
    let root: PathBuf = match main_checkout_root(cwd) {
        Ok(found) => found,
        // Today this branch is `Action::Exit { code: REFUSED_EXIT_CODE, stdout: String::new(),
        // stderr: format!(...) }` at lines 366 to 376, so the words stay on standard error.
        Err(message) => {
            return Finished::explaining(
                REFUSED_EXIT_CODE,
                format!(
                    "git monochromatic-git-policy-cli migrate-to-subvolume: refused: {message}\n  What to do: run the command inside the repository whose main checkout you want to convert.\nNothing was changed.\n"
                )
                .as_str(),
            );
        }
    };
    let code: i32 = execute(
        &LinuxPlatform::default(),
        arguments,
        root.as_path(),
        &Interrupt::never(),
        &mut say_on_standard_error,
    );
    return Finished::quietly(code);
}
```

and one real call site,
where `run_migrate` builds the `Action` today (lines 476 to 481):

```rust
//! package/git-policy/cli/src/native/invocation/management.rs
/// Run the migration command on the platform that has btrfs subvolumes.
fn run_migrate(arguments: &MigrateArguments, cwd: &Path) -> Action {
    let finished: Finished = migrate_action(arguments, cwd);
    return Action::ExitBytes {
        code: finished.code,
        stdout: finished.standard_output,
        stderr: finished.standard_error,
    };
}
```

What it delivers:
the two allow-list lines,
**if** question 2 moves the exit code,
and no new folder use:
`subvolume` already uses `foundation`
(`uses src/native/subvolume -> src/native/foundation`,
`folder-rule.txt:942`).
At step 7 it takes `what_happens_when_you_type_a_command` out of those three folders' `uses/` lists.

What it costs:
one value to build from the answer;
`entry.rs`'s `write_exit` stays the one place that writes a report,
so the order the wrapper has today (plan,
then write) is unchanged;
the type moves again at step 7 into whichever library `foundation` becomes;
and the four functions that return it keep a `pub fn` face until the library's own list changes,
which the guide's reach rule decides (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md:833-840`),
not this question.

Worked case:
`git monochromatic-git-policy-cli migrate-to-subvolume --help`
builds `Finished::saying(0, MIGRATE_HELP)`,
`run_migrate` turns it into `Action::ExitBytes { code: 0, stdout: <the help text as bytes>, stderr: [] }`,
and the person sees the same help on standard output and exit 0 as today.
A refusal outside a repository builds `Finished::explaining(REFUSED_EXIT_CODE, <the sentence>)`,
and the sentence stays on standard error.

A yes leaves undecided:
nothing.
The exit code is question 2's,
the four names' reach is the guide's,
and `REFUSED_EXIT_CODE` is a separate constant in `subvolume_command.rs`
(`items_nameable_from_outside_release.txt:8382`)
that this question does not touch.

### Signature B: the target tree's placement, beside `Action`

New file `package/git-policy/cli/src/native/invocation/what_a_command_hands_back.rs`,
next to `action.rs`,
with `Finished` (text streams) and `FinishedBytes` (byte streams)
as the target tree draws them.

What it delivers:
nothing to the allow list in this round.
The type sits in the folder `subvolume` already names for `Action`,
so `subvolume`,
`health` and `worktree` go on using `invocation`
and the linter reports no dead line.
At step 7 it delivers less than the plan's prose:
of the three folders,
`converting_the_main_checkout` names `starting_git_and_describing_a_run` today
(`doc/planning/cli-git-source-layout-target-tree-files.md:855`),
but `checking_that_your_setup_works` (line 733) and `converting_a_linked_worktree` (line 830) do not,
so under this placement those two gain a use of the program folder when they stop naming the decision folder.

What it costs:
two types for one idea,
or one bytes type every text caller converts with `into_bytes`;
and the whole delivery waits for step 7.

Worked case:
the same command,
the same help text,
with the value built as `invocation::Finished { code: 0, stdout: MIGRATE_HELP.to_string(), stderr: String::new() }`;
the allow list is byte-for-byte what it was before the round.

A yes leaves undecided:
nothing;
question 2 decides what A delivers,
and B delivers nothing in this round either way.

### Signature C, not offered: no value, the command writes

Each command writes its own answer to two writers and returns a status.
It removes the same lines as A,
but it loses the one place that writes a report
(`entry.rs`'s `write_exit`),
so a later recheck that covers exits would not see these commands.
It is named here because it is the shape a reader reaches for first.

### Ranking

A > B.

The measure:
what each delivers to the split,
which is the target tree's `uses/` lists at step 7,
against what it changes for a person running the command.

- A over B:
  both take `what_happens_when_you_type_a_command` out of `converting_the_main_checkout`;
  A also does so for `checking_that_your_setup_works` and `converting_a_linked_worktree`,
  which keep `Action`'s folder under B;
  and a yes to A is what makes question 2's two lines worth moving,
  where under B they die only if every use of `invocation` in `subvolume` does.
  B's advantage is that the type sits beside `Action` and moves no file at step 7,
  which is effort and a smaller diff,
  and A's extra cost is the second move of the type into whichever library `foundation` becomes.

## 2. Whether the exit code leaves `action.rs` in this round

### Where the call is today

- `ENGINE_FAILURE_EXIT_CODE` is defined at
  `package/git-policy/cli/src/native/invocation/action.rs:45`,
  used at `package/git-policy/cli/src/native/subvolume/subvolume_command.rs:240`
  and `package/git-policy/cli/src/native/health/doctor.rs:720`,
  and named on 52 release lines of 18 files in 9 folders
  (`rg -n "ENGINE_FAILURE_EXIT_CODE" -g '*.rs' -g '!*_tests.rs'`,
  counted by `wc -l` and by `xargs -n1 dirname | sort -u`).
  Its published line is `invocation::action const ENGINE_FAILURE_EXIT_CODE`
  (`package/git-policy/cli/src/native/source_guard/items_nameable_from_outside_release.txt:3278`).
- The other exit code of the same name is a different constant:
  `subvolume::subvolume_command const REFUSED_EXIT_CODE`
  (`package/git-policy/cli/src/native/subvolume/subvolume_command.rs:75`,
  list line 8382),
  with a second one in `worktree::worktree_convert_run_awaiting` (list line 9148).
  `subvolume_command.rs:240` uses the engine failure code;
  its refusals use `REFUSED_EXIT_CODE`.
- `subvolume_command.rs` names two things from `invocation`:
  `Action` (line 31) and `ENGINE_FAILURE_EXIT_CODE` (lines 30 to 33).
  Question 1's option A stops naming `Action`;
  the exit code keeps the use alive.

### What the plan says it becomes

The plan's own list of items that move down names it:
"Small helpers to the basic tools:
...
`ENGINE_FAILURE_EXIT_CODE`"
(`doc/planning/cli-git-source-layout.md:426-428`),
and the target tree names both ends:
from `the_decision_one_command_ends_in` in `what_happens_when_you_type_a_command`
to `kinds_of_git_step` in `how_long_the_program_waits_for_git_steps`
(`doc/planning/cli-git-source-layout-target-tree.md:6667-6669`).
So where it goes is the project's,
and the only open question is whether it goes in this round,
which is what decides whether question 1's option A delivers its two lines now.

### Signature A: the constant moves, in this round

The constant moves to `kinds_of_git_step` in `how_long_the_program_waits_for_git_steps`,
as the plan's item list says,
its 18 files' imports change,
and the source guard's line `invocation::action const ENGINE_FAILURE_EXIT_CODE`
becomes `how_long_the_program_waits_for_git_steps::kinds_of_git_step const ENGINE_FAILURE_EXIT_CODE`.

What it delivers:
the two allow-list lines
(`uses src/native/subvolume -> src/native/invocation`,
`folder-rule.txt:943`,
and its `names-group` at 538)
when question 1's option A is also chosen,
because `subvolume_command.rs` then names nothing from `invocation`.
At step 7 it also adds one use:
`converting_the_main_checkout` names `how_long_the_program_waits_for_git_steps`
where its list at `target-tree-files:855` does not name it today.

What it costs:
18 release files in one branch or in a second commit of it;
`health` and `worktree` go on naming `invocation` for their other uses;
and one folder use arrives at step 7 in place of the one that leaves.

Worked case:
a refused migration outside a repository
reads `ENGINE_FAILURE_EXIT_CODE` from `kinds_of_git_step`,
and the person sees the same exit status as today.

A yes leaves undecided:
whether `REFUSED_EXIT_CODE` moves too;
that is a separate constant,
and it does not touch either allow-list line.

### Signature B: the constant stays, and question 1 delivers the type alone

The constant stays in `action.rs`.
Question 1's type still moves,
and `subvolume_command.rs` goes on naming `invocation` for the exit code.

What it delivers:
nothing to the allow list in this round;
the type and the two `uses/` lists it changes arrive at step 7.

What it costs:
question 1's option A delivers none of what its first line promises,
and a later round carries the same 18 files.

Worked case:
the same refusal,
the same exit status,
with `invocation::action` still the constant's home.

A yes leaves undecided:
the same item as A.

### Ranking

A > B.

The measure:
what each delivers to the split,
which here is whether the two allow-list lines die in this round.

- A over B:
  A removes both,
  and B removes neither;
  B's advantage is that the branch carries no extra file and no line of the source guard's list changes,
  which is effort and a smaller diff.

## 3. System settings path

### Where the call is today

- `package/git-policy/cli/src/native/repo_read/repo_read_config_scan.rs:296`:
  `scope.system_default = crate::git_system_config::system_config_for(variables);`,
  inside `ScopeEnvironment::from_variables` (line 274),
  and the value decides `scope.unresolvable` on the next line.
  The ask is gated:
  it happens only inside
  `if boolean_ok && !scope.no_system && scope.system.is_none()` (lines 295 to 298),
  and a path that is not absolute makes the scope unresolvable (lines 299 to 307).
- The definition it calls:
  `package/git-policy/cli/src/native/repo_read/git_system_config.rs:215`,
  `pub fn system_config_for(variables: &[(OsString, OsString)]) -> Option<PathBuf>`,
  which reads the forward-target variable and asks that Git.
- The builders of a `ScopeEnvironment`,
  all ten (`rg -n "ScopeEnvironment::from_variables" -g '*.rs' -g '!*_tests.rs'`):
  `index/index_reset_file_surroundings.rs:114`,
  `repo_read/repo_read_query.rs:90`,
  `repo_read/repo_read_layout.rs:264`,
  `:310`,
  `:353`,
  `:411`,
  `repo_read/repo_read_hook.rs:105`,
  `push/auto_push_trigger_ahead_of_upstream.rs:113`,
  `merge/merge_second_pass_tree_attributes.rs:84`,
  and `worktree/worktree_clean_content_attribute_sources.rs:93`.
  An eleventh the earlier draft counted,
  `subvolume/subvolume_platform.rs:133`,
  is a `ConversionEnvironment::from_variables`,
  a different type.

### What the plan says it becomes

The target tree's signature:
"`ScopeEnvironment` ... stops calling `git_system_config::system_config_for`;
the callers that build a `ScopeEnvironment` pass the result"
(`doc/planning/cli-git-source-layout-target-tree.md:6478-6481`).
The plan's prose:
"the caller passes the path in,
so a reader never starts Git"
(`doc/planning/cli-git-source-layout.md:462-463`),
and the owner's own words:
"the system settings path passed to the reader" (line 118).

Which folder stops depending on which:
none today,
because the asker and the reader are two files of one folder.
At step 7 the reader is `configuration_scopes_scan.rs` in `reading_git_settings_from_files`
(target-tree-files:1943),
and the asker is `system_settings_file_of_git.rs` in `starting_git_and_describing_a_run`
(target-tree-files:2602).
Seven release files name `git_system_config` today
(`rg -ln "git_system_config" src/native/repo_read -g '!*_tests.rs'`),
and of the five files of the target reader folder
only `repo_read_config_scan.rs` names it.

The three entries this question is about,
recounted from the target tree's rows,
because an earlier revision of this section counted two that die and one that arrives:

- `reading_git_settings_from_files` names `starting_git_and_describing_a_run`
  today (`target-tree-files:1938`),
  because `repo_read_config_scan.rs` calls the asker.
  Under either option that file stops calling it,
  so this entry dies,
  which is one entry removed.
- `answering_questions_without_starting_git` already names that folder
  (`target-tree-files:605`),
  and it goes on naming it under both options:
  `repo_read_hook.rs:36` names `transaction_git_request_and_reply_types`,
  which lands there (`target-tree-files:2606`),
  and nothing in this question touches that use.
  No entry changes here.
- `finding_the_git_folders` does not name that folder today (`target-tree-files:1038`).
  `repo_read_layout.rs` lands there (row 1043),
  and its four scope builders are the ones that decide:
  they ask under option A and hand nothing under option B.
  So option A adds one entry,
  and option B adds none.

So option A removes one entry and adds one,
and option B removes none and adds none.
That is the count both rankings below rest on,
and it replaces "two entries instead of one".

### Signature A: the parameter, at every caller that builds a scope

The builder takes the path,
and one helper in the asker's own file keeps the gate:

```rust
//! package/git-policy/cli/src/native/repo_read/git_system_config.rs
/// What:
///  The system configuration file the Git behind these variables reads,
///  or nothing when they say it reads none,
///  or when that Git gave no answer.
/// Why:
///   The gate decides whether a real Git starts at all,
/// so it sits beside the ask and not at each of the ten callers,
///  and a caller that cannot ask passes `None` without a start.
pub fn system_default_for(variables: &[(OsString, OsString)]) -> Option<PathBuf> {
    if !reads_the_compiled_in_system_file(variables) {
        return None;
    }
    return system_config_for(variables);
}

/// What:
///  Whether Git reads its compiled-in system file under these variables.
/// Why:
///   `GIT_CONFIG_NOSYSTEM` is a boolean whose bad value also closes the gate,
///  and `GIT_CONFIG_SYSTEM` replaces the compiled-in file rather than being it.
pub fn reads_the_compiled_in_system_file(variables: &[(OsString, OsString)]) -> bool {
    let (no_system, boolean_ok): (bool, bool) = /* today's four-arm read of GIT_CONFIG_NOSYSTEM */;
    return boolean_ok
        && !no_system
        && path_variable(variables, "GIT_CONFIG_SYSTEM").is_none();
}
```

and the reader,
which now takes the value and reads the gate a second time
for what an unknown path means:

```rust
//! package/git-policy/cli/src/native/repo_read/repo_read_config_scan.rs
/// The facts a reader settles before it reads a file.
impl ScopeEnvironment {
    /// The facts of a scope,
    /// settled from variables and the system file's path,
    /// which the caller learned from that Git.
    pub(crate) fn from_variables(
        variables: &[(OsString, OsString)],
        system_default: Option<PathBuf>,
    ) -> ScopeEnvironment {
        let (no_system, boolean_ok): (bool, bool) = /* today's four-arm read */;
        let mut scope: ScopeEnvironment = ScopeEnvironment {
            home: nonempty_variable(variables, "HOME"),
            xdg: nonempty_variable(variables, "XDG_CONFIG_HOME"),
            no_system,
            system: path_variable(variables, "GIT_CONFIG_SYSTEM"),
            system_default,
            global: path_variable(variables, "GIT_CONFIG_GLOBAL"),
            unresolvable: !boolean_ok,
        };
        // Today's line 297, with the field in place of the call.
        if boolean_ok && !scope.no_system && scope.system.is_none() {
            scope.unresolvable = scope.system_default.is_none();
        }
        let mut relative: bool = false;
        for path in [&scope.home, &scope.xdg, &scope.system, &scope.global] {
            if let Some(found) = path.as_ref()
                && !found.is_absolute()
            {
                relative = true;
            }
        }
        scope.unresolvable = scope.unresolvable || relative;
        return scope;
    }
}
```

and each of the ten builders,
here `repo_read/repo_read_layout.rs:264`:

```rust
//! package/git-policy/cli/src/native/repo_read/repo_read_layout.rs
let scope: ScopeEnvironment = ScopeEnvironment::from_variables(
    variables.as_slice(),
    crate::git_system_config::system_default_for(variables.as_slice()),
);
```

That is a correction to the draft this section carried before:
that draft's call site asked unconditionally,
so a builder would have started Git with `GIT_CONFIG_NOSYSTEM=1`
or with `GIT_CONFIG_SYSTEM` set,
which is the ask this question exists to gate;
and its body used `no_system` and `boolean_ok` it never computed.
Now the gate is read in one helper that owns the ask,
and read again by the reader,
which is two reads of the variable list and no read of a disk.

What it delivers:
one entry dies at step 7
(`target-tree-files:1938`),
the reader stops starting Git,
and the ask moves to every caller that builds a scope,
including the four scope builders of `repo_read_layout.rs`,
which adds `starting_git_and_describing_a_run` to `finding_the_git_folders`' list
(`target-tree-files:1038` does not name it today).
No allow-list line changes in this round.

What it costs:
one line at each of the ten builders,
so ten lines;
and one new use in a folder named for finding Git folders without Git,
which is a cost to state and not a reason to rank A lower.

Worked case:
`git config --get core.hooksPath` runs on a path that builds a scope in
`repo_read_layout.rs`;
the builder calls `system_default_for(variables)`,
which answers `Some("/etc/gitconfig")` from the forward-target Git,
and `configuration_scopes_scan.rs` resolves the scopes without starting a Git of its own.
The person sees the same value as today,
and with `GIT_CONFIG_NOSYSTEM=1` the builder starts no Git at all.

A yes leaves undecided:
nothing this file can see.

### Signature B: the parameter as an override, and the reader keeps its own ask

The same parameter,
and `from_variables` asks the gated helper itself whenever it is handed `None`:

```rust
//! package/git-policy/cli/src/native/repo_read/repo_read_config_scan.rs
/// The facts a reader settles before it reads a file.
impl ScopeEnvironment {
    /// The facts of a scope,
    /// with the system file's path when the caller already learned it.
    pub(crate) fn from_variables(
        variables: &[(OsString, OsString)],
        handed: Option<PathBuf>,
    ) -> ScopeEnvironment {
        // ... the gates and the relative-path check, as today ...
        if boolean_ok && !scope.no_system && scope.system.is_none() {
            scope.system_default = match handed {
                Some(path) => Some(path),
                None => crate::git_system_config::system_default_for(variables),
            };
            scope.unresolvable = scope.system_default.is_none();
        }
        // ...
    }
}
```

The four builders outside the reader folder hand the value
(`index/index_reset_file_surroundings.rs:114`,
`push/auto_push_trigger_ahead_of_upstream.rs:113`,
`merge/merge_second_pass_tree_attributes.rs:84`
and `worktree/worktree_clean_content_attribute_sources.rs:93`),
and the six inside it hand nothing:
`repo_read_query.rs:90`,
`repo_read_hook.rs:105`
and the four calls in `repo_read_layout.rs`.
That is what makes it a different mechanism from A and not the same words:
A never asks where it has no value,
and B always asks when it has none.

What it delivers:
nothing.
`reading_git_settings_from_files` goes on naming the asker,
because the reader still calls it,
so the entry at `target-tree-files:1938` stays;
`finding_the_git_folders` gains nothing;
and `answering_questions_without_starting_git` keeps what it has.

What it costs:
ten lines changed,
six of them passing `None`;
and the reader goes on starting Git for the six calls in its own files,
so the promise in the folder's name holds only where a value was handed over.

Worked case:
the same command,
the same value;
the difference is which file runs the ask,
and the person sees the same answer either way.
The folder lists do not change,
which is what the question was about.

A yes leaves undecided:
nothing this file can see.

### Signature C, not offered: one answer per process, learned once

A `OnceLock` in `git_system_config.rs`,
learned once at the service's start and read by every reader.
It delivers nothing to the folder lists (the reader still names the file that remembers),
it fails the guide's rule for anything a test reads
(`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
section "Nothing a test changes may be process-wide",
which names the current directory,
the environment,
the umask,
a signal's disposition and a resource limit,
and which a `OnceLock` set by a test would join in spirit though it names no static),
it remembers a failed ask as `None` for good,
and the ask blocks its caller,
so inside a `OnceLock` closure it would block every other reader.
It is not a pass of the owner's words either:
a process-wide value is not something a caller passes.

### Ranking

A > B.

The measure:
what each delivers to the split,
which here is how many target folders stop naming the asker at step 7,
against what each changes for the files whose names promise no Git start.

- A over B:
  A is the only one of the two that makes the reader stop asking,
  which is the plan's own sentence,
  so it is the one that removes the entry at `target-tree-files:1938`;
  B removes nothing and leaves six calls inside the reader's own files starting Git.
  A's cost is one new use in `finding_the_git_folders` at step 7 and ten call-site lines;
  B's advantage is that no folder gains a use and no ask moves out of the reader,
  which is a smaller diff and no new use.

## 4. After-stop action

### Where the call is today

- `package/git-policy/cli/src/native/push/child_watch.rs:190`:
  `start` hands `LockLedger::none()` to `start_with_locks` (line 206),
  which hands it to `start_under_stop` (line 227),
  which hands it to `start_when_a_task_may_run` (line 260),
  which hands it to `watch_loop` (line 302).
  `impl Drop for ChildWatch` is at line 474.
- `package/git-policy/cli/src/native/push/child_watch_task_loop_and_notice.rs:70`:
  `watch_loop`,
  whose `locks: LockLedger` (line 76) goes to `stop_process` (lines 162 and 180)
  and to `end_for_the_stop` (lines 123 and 197),
  which passes it on at line 324.
- `package/git-policy/cli/src/native/push/child_watch_clock_marks_and_stopping.rs:308`:
  `stop_process(pid, locks, incoming, root_pin)`,
  whose sweep is at lines 372 to 383,
  inside `crate::blocking_job::run_blocking_job`.
  Its own comment says the locks are "swept then,
  or when the watch is dropped,
  whichever comes first".
- The two ledger builds inside the watcher:
  `package/git-policy/cli/src/native/push/child_watch_one_shot_run.rs:238` and
  `package/git-policy/cli/src/native/push/child_watch_output_watched_on_the_runtime.rs:243`.
- The five one-shot run functions:
  `output_watched` (line 99),
  `output_watched_stopping` (121),
  `output_watched_within` (160),
  `output_watched_within_for_a_stop` (196),
  and the awaited `output_watched_within_for_a_stop_awaiting`
  (`push/child_watch_output_watched_on_the_runtime.rs:202`).
  All five return `std::io::Result<Output>` today.
- The three release call sites of those five:
  `package/git-policy/cli/src/native/transaction/transaction_git.rs:386` (the synchronous face),
  `transaction/transaction_git_awaiting.rs:291` (the awaited face),
  and `package/git-policy/cli/src/native/repo_read/git_metadata.rs:443`,
  which calls `output_watched_within`
  and so reaches `LockLedger::before_start` today.
  An earlier draft said that read passed no ledger;
  that was wrong.
- `child_watch::start_with_locks` is a published name
  (`package/git-policy/cli/src/native/source_guard/items_nameable_from_outside_release.txt:6122`),
  and both options remove it,
  so both edit that list.

### What the sweep is, and the window in which a dropped watch sweeps today

The sweep reads and removes reference lock files a stopped step left.
It runs in one place today:
the end of `stop_process`,
on the blocking pool.
`stop_process` runs from exactly three places in the watcher's loop,
when the ceiling passed (line 162),
when the quiet window passed (line 180),
and when the stop arm fired (`end_for_the_stop`,
line 324).
A watch dropped while none of those is under way sweeps nothing:
`watch_loop` returns on a closed channel at line 98 and at line 193 without a sweep,
and `Drop for ChildWatch` waits for the task and keeps the longest gap.
A watch dropped **while a stop is under way** does sweep today:
the wait after the kill reads the closed channel and breaks out to the sweep
(`package/git-policy/cli/src/native/push/child_watch_clock_marks_and_stopping.rs:362-371`).

How long that window is,
and who can be in it:
the two waits of a stop are each bounded by `STOP_CEILING`,
which is `WORST_CASE_WITH_MARGIN` in `foundation/worst_delay_seen_on_this_host.rs`
(the longest delay measured,
6.03 s,
times the owner's three),
so a whole stop lasts at most about 36 s,
and `Drop for ChildWatch` waits at most `WATCHER_END_BOUND`
(the ceiling plus one second,
about 19.1 s) before it aborts the task
(`push/child_watch_running_task.rs:87-89` and `:117`).
A caller cannot drop a watch "40 seconds into a stop" for either reason.

And no release caller holds a watch to drop at that moment either:
the five one-shot functions make the watch,
send the end mark,
read `ended_by_the_stop`,
`ceiling_hit` and `expired` into their answer,
and join the task before they answer
(`push/child_watch_one_shot_run.rs:407-427`,
and the awaited twin),
and the three release callers
(`transaction/transaction_git.rs:386`,
`transaction/transaction_git_awaiting.rs:291` and
`repo_read/git_metadata.rs:443`)
receive an answer after that join.
What option B can still lose is therefore narrow and is named in its own place below,
not the window this section used to describe.

Nothing here measures how often a step is in a stop at all.
The bound is read from those constants,
and no control in the crate pins the watcher's sweep:
the only ledger a watch control passes is `LockLedger::none()`
(`push/child_watch_tests.rs:2262`),
so a regression under either option would pass the suite silently.

### What the plan says it becomes

The target tree's signature:
"`start_with_locks(...)` and `watch_loop(...)` lose the `locks: LockLedger` parameter,
and the line in `child_watch` that calls `LockLedger::before_start(command)` moves out.
The watcher returns the `StopReport` it already has;
the caller in `bounded_push` and `transaction_git` builds the `LockLedger` before the start and sweeps after the stop.
The lock folder is in the program,
above the watcher library,
so the watcher cannot name it"
(`doc/planning/cli-git-source-layout-target-tree.md:6467-6477`).

The plan's prose:
"its caller hands it what to do after a stop"
(`doc/planning/cli-git-source-layout.md:458`),
from the owner's answer
"Make all four (Recommended)" (lines 118 to 120).

Which folder stops depending on which:
no allow-list line,
and the placements differ in what they add.
Measured with one linter run over the package with each drawing applied,
and one on the unedited tree as a control:

- unedited:
  26 findings in all,
  12 of them `rust/folder-uses-links`,
  none about `lock`;
- option A's drawing:
  four new ones on top of the unedited tree's 12,
  being
  `src/native/transaction uses the folder src/native/lock` and
  `src/native/repo_read uses the folder src/native/lock`,
  each reported twice:
  once for a missing `uses/` link,
  and once as
  "both sit inside one loop the allow list tolerates today ... no line of the list records it,
  so a tolerated loop may only lose uses".
  The linter's help line names the link the round would create:
  `mkdir --parents src/native/transaction/uses && ln --symbolic ../../lock src/native/transaction/uses/lock`.
  Its drawing also printed one `rust/file-order-in-folder` error,
  because the trait sat in `child_watch.rs` and the two files below it named it;
  the drawing below puts the trait in the lowest of the three files instead.
- option B's drawing:
  the same four,
  and no file-order error;
- option C's drawing:
  the same 26 findings as the unedited tree,
  and none of them names a file it changes.

What survives every option,
and is not part of it:
both one-shot files call `crate::lock_holder_records::note_child_started(child.id())`
(`package/git-policy/cli/src/native/push/child_watch_one_shot_run.rs:249` and
`package/git-policy/cli/src/native/push/child_watch_output_watched_on_the_runtime.rs:251`),
and the target tree has no row for `lock_holder_records.rs`,
so the watcher library goes on naming the lock area after any of them.
Taking that use out is a second change,
which none of the options makes,
and the library lift needs it as much as it needs this one.

The decision record says such a finding has an empty key,
"so no line of the list can record it"
(`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md:115-119`),
and the owner's "Merge red,
untangle later" covers the wiring of a built ZFS piece only:
"any other new use inside a tolerated loop is still a finding to remove before its branch merges"
is the coordinating session's reading,
with the veto open (lines 162 to 165).
So option A or B lands four findings that must be untangled before it can be lint-clean,
unless the owner says otherwise,
which is question 7,
and option C lands none.

### Signature A: the watcher calls back

The trait sits in the lowest of the three watcher files,
because the two above it name it and a trait in `child_watch.rs` closes a file loop the linter refuses:

```rust
//! package/git-policy/cli/src/native/push/child_watch_clock_marks_and_stopping.rs
/// What a caller wants done once the watch has ended its child.
///  It is `pub` because the program implements it,
/// which the library lift makes a different crate.
pub trait AfterTheStop: Send + Sync {
    /// Run after the child and the processes below it are gone.
    fn after_the_stop(&self);
}
```

and the watcher's own faces take that value:

```rust
//! package/git-policy/cli/src/native/push/child_watch.rs
/// The faces of the watcher.
impl ChildWatch {
    /// Start watching `pid`,
    ///  running `after` once the watch has ended the child and its processes below it.
    pub fn start_after_the_stop(
        waiting_for: &str,
        pid: u32,
        terms: WatchTerms,
        after: Option<std::sync::Arc<dyn AfterTheStop>>,
    ) -> Self;
}
```

`start_with_locks` goes,
and so does the ledger the two one-shot files build;
their callers build the value instead.
The value's one constructor is public inside the crate because three call sites outside it make one:
`transaction_git.rs`,
its awaited twin,
and `repo_read/git_metadata.rs`,
which moves from `output_watched_within` to `output_watched_within_for_a_stop` so it can hand one over.

What it delivers:
the half of the watcher library's lock use that is the ledger,
which is what the library lift needs;
the sweep's moment unchanged,
including the stop-under-way window;
and one new folder use for each of the two callers' folders,
which are the two the linter reports.

What it costs:
a trait in the library whose only implementations are the program's,
which the plan's note disfavours for these changes ("none of the changes below hands a closure;
each hands a value or an enum",
`doc/planning/cli-git-source-layout-target-tree.md:6427-6429`),
and a value per call site;
the published `start_with_locks` line in the source guard's list
(`items_nameable_from_outside_release.txt:6122`) goes and a trait line arrives;
the two folder uses above,
which the decision record's reading says must be untangled before the branch merges;
and one file-order error unless the trait sits in the lowest file,
as drawn here,
which is not the tree that compiled.

Whether `LockLedger` can be the state of a `Send + Sync` implementation is settled by reading,
not by a compile in this round:
option C's tree below compiled the same trait with a ledger behind it,
which settles it for both.

Worked case:
a landing's side-reference write is stopped by the service:
the step is a wrapper write of `refs/cli-git/kept/<n>`,
which is stoppable,
and its `update-ref` is what a stop can end.
The watch ends the child,
the wait after the kill passes,
and the watcher's task calls
`SweepTheLocks::after_the_stop` on the blocking pool,
which removes the two `refs/*.lock` files it can prove stale and leaves one it cannot.
The next step finds no lock it must judge.
A landing's own branch write is **not** this case:
`step_about_to_start` sets `a_stop_lets_it_finish` for an `update-ref` of a branch,
and such a step takes no stop arm and has no ceiling,
so a service stop never ends it.

Compiled:
this shape was put into this worktree by the revision before this one and
`cargo check --locked --offline --all-targets` printed
`Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 33.89s`
with no error and no warning.
Changes:
11 files,
106 insertions and 38 deletions,
including 8 control call lines in two control files and one control's ledger path.
That tree put the trait in `child_watch.rs`;
the placement drawn here is the one option C's tree compiled.

A yes leaves undecided:
nothing this file can see.

### Signature B: the caller sweeps

The five one-shot functions answer `WatchedOutput`:

```rust
//! package/git-policy/cli/src/native/push/child_watch_one_shot_run.rs
/// The answer of a watched step and how the watch ended it.
#[derive(Debug)]
pub struct WatchedOutput {
    /// What the step wrote,
    ///  or why the watch or the start ended it.
    pub output: std::io::Result<Output>,
    /// Whether the watch ended the child,
    ///  which is when its locks must be swept.
    pub ended_by_the_watch: bool,
}
```

where `ended_by_the_watch` is the three endings that ran the stop
(`ended_by_the_stop`,
or `ceiling_hit`/`expired` when the watch could end the step),
and each early return that ends a watch takes `watch.ended_by_the_stop()` with it,
which is exactly the stop-under-way window.
`output` holds the watch-ended error,
so a caller can sweep before it decides to return;
the outer `Result` is the start failure alone,
where no child exists and nothing is swept today.

and the three call sites,
each in a place that can do what it must:

```rust
//! package/git-policy/cli/src/native/transaction/transaction_git.rs:
//!  the synchronous face
let locks: crate::stopped_git_locks::LockLedger =
    crate::stopped_git_locks::LockLedger::before_start(&step.command);
let watched: crate::child_watch_one_shot_run::WatchedOutput = output_watched_within_for_a_stop(
    &mut step.command,
    step.subject.as_str(),
    step.ledger_step.as_str(),
    step.terms,
    step.stoppable,
    step.bound,
    step.a_stop_lets_it_finish,
    request.started_child.as_ref(),
)?;
// This face is on no runtime worker, so the sweep runs here.
if watched.ended_by_the_watch {
    let _swept: Vec<std::path::PathBuf> = locks.sweep();
}
return Ok(step_finished(step.ledger_step.as_str(), request, step.began, watched.output?));

// package/git-policy/cli/src/native/transaction/transaction_git_awaiting.rs, the awaited face
let watched: crate::child_watch_one_shot_run::WatchedOutput = watched?;
if watched.ended_by_the_watch
    && let Err(error) = crate::blocking_job::run_blocking_job(move || {
        locks.sweep();
    })
    .await
{
    crate::diagnostic_log::debug("transactionGit", format!("the lock files of the stopped step were not swept: {error}").as_str());
}

// package/git-policy/cli/src/native/repo_read/git_metadata.rs
let locks: crate::stopped_git_locks::LockLedger =
    crate::stopped_git_locks::LockLedger::before_start(&command);
let watched: crate::child_watch_one_shot_run::WatchedOutput = output_watched_within(
    &mut command, subject.as_str(), subject.as_str(), terms, true, StepBound::EndAt(ceiling),
)?;
if watched.ended_by_the_watch {
    let _swept: Vec<std::path::PathBuf> = locks.sweep();
}
watched.output
```

What it delivers:
the same half of the library's lock use as A,
and the two new folder uses the linter reports.

What it costs:
18 control lines in three files read `WatchedOutput` instead of `Output` (compiler-counted:
the first check of this drawing printed 16 `E0308` and 2 `E0609` in three control files);
the sweep's moment moves from the watcher's ending to the caller's reading;
and the drawing as compiled leaves the ledger the watcher builds in place,
so a stopped step would build two ledgers and sweep twice:
one inside `stop_process`,
as today,
and one in the caller after it reads `ended_by_the_watch`.
The tree that compiled is therefore the plumbing,
not option B;
option B as described also removes `locks` from `start_with_locks`,
`start_when_a_task_may_run`,
`watch_loop`,
`end_for_the_stop` and `stop_process`,
which only option A's tree did.

Worked case:
the same side-reference stop.
The synchronous face sweeps inline after the watch answers;
the awaited face sweeps on the blocking pool.
Both sweep whenever `ended_by_the_watch` is true,
which is set before the child is signalled,
so every stop that ran leaves it true by the time the caller reads it.
What B loses is narrower than a dropped watch:
an awaited future cancelled between the stop starting and its answer,
and a stop that fires after the flag is read and before the task reads the closed channel.
What B gains is one case A does not have:
when the join times out and aborts the task mid-stop,
B's caller still sweeps and A's does not.
Neither case is shown by a test,
and no control in the crate pins the watcher's sweep at all.

Compiled:
this shape was put into this worktree by the revision before this one and
`cargo check --locked --offline --all-targets` printed
`Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 27.89s`,
with no error and no warning. Changes: 8 files, 150 insertions and 45 deletions.
With the awaited face left as it was, the same check prints
`src/native/transaction/transaction_git_awaiting.rs:291:58:
error[E0308]:
mismatched types:
expected \`Result<Output,
Error>\`,
found \`Result<WatchedOutput,
Error>\``,
so that combination cannot be built.
The removal of `locks` from the watcher's five functions was not compiled in this tree.

A yes leaves undecided:
whether the five convenience functions keep answering `WatchedOutput` or map it away for their callers,
which is a shape the round chooses when it edits the 18 control lines.

### Signature C: a `push/` function builds and sweeps the ledger

The watcher keeps the callback,
and the ledger is named only inside the folder that already uses the lock folder:

```rust
//! package/git-policy/cli/src/native/push/sweeping_the_locks_a_stopped_step_left.rs
/// The reference locks the Git child of one step can leave when a stop ends it.
pub(crate) struct SweepTheLocks {
    /// The ledger of the command whose step is watched.
    ledger: crate::stopped_git_locks::LockLedger,
}

/// How the sweep value is made.
impl SweepTheLocks {
    /// The locks `command` can leave if a stop ends it,
    /// taken before it starts.
    pub(crate) fn before_start(command: &std::process::Command) -> SweepTheLocks {
        return SweepTheLocks {
            ledger: crate::stopped_git_locks::LockLedger::before_start(command),
        };
    }
}

/// What the watch runs once a stop has ended the step's child.
impl crate::child_watch_clock_marks_and_stopping::AfterTheStop for SweepTheLocks {
    /// Sweep the lock files the stopped step left.
    fn after_the_stop(&self) {
        let _swept: Vec<std::path::PathBuf> = self.ledger.sweep();
    }
}
```

and the three call sites name that one function instead of the lock folder:

```rust
//! package/git-policy/cli/src/native/transaction/transaction_git.rs
let after: Option<std::sync::Arc<dyn crate::child_watch_clock_marks_and_stopping::AfterTheStop>> =
    Some(std::sync::Arc::new(
        crate::sweeping_the_locks_a_stopped_step_left::SweepTheLocks::before_start(&step.command),
    ));
```

What it delivers:
the same half of the library's lock use as A,
the same sweep moment,
and no new folder use:
`uses src/native/push -> src/native/lock` is already a line
(`folder-rule.txt:867`),
and `transaction` and `repo_read` already name `push`
(lines 954 and 898),
so nothing is added to any folder's list today.
Its half of the library lift is one use fewer than A's.

What it costs:
a second public thing in `push` for a caller to know:
the sweeper's own module,
which `transaction` and `repo_read` name through the watcher's folder they already name;
the same `Arc<dyn AfterTheStop>` per call site as A;
the same published-name change as A;
and at step 7 the file lands in a program folder,
so the two callers name that folder instead of the library's,
which is where it has to go for the watcher library to stop naming the lock folder.

Worked case:
the same side-reference stop,
with the same sweep and the same moment as A;
the person sees nothing either way,
and the branch's folder list is what it was before the round.

Compiled and linted:
this drawing was put into this worktree by this revision,
`cargo check --locked --offline --all-targets` printed
`Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 31.66s`
with no error and no warning,
and the linter printed the same 26 findings as the unedited tree,
none of them in a file the drawing changes.
The patch,
the new file and both transcripts are committed beside this file
(`doc/planning/cli-git-crate-split-round-4-option-c-the-push-sweeper/`).

A yes leaves undecided:
which target folder the sweeper's file lands in at step 7,
which is the placement that decides whether the two program folders name it.

### Ranking

C > A > B.

The measure:
what each delivers to the split,
which here is the same half of the library's lock use for all three,
against what each adds to the folder ledger and what it changes for a stopped step whose locks are swept.

- C over A:
  both keep the sweep in the watch's task and deliver the same library entry,
  and C adds no folder use where A adds two,
  so A needs question 7 answered its way or two rounds of untangling before the branch can merge,
  and C needs neither;
  C also keeps the lock type out of two folders that are named for other work.
  C's cost is one more module in `push` and a step-7 placement that sends two program folders to it,
  which is effort and a placement to choose.
- A over B:
  both add the same two folder uses,
  and A keeps the sweep in the watcher's task,
  so an awaited step cancelled mid-stop still sweeps;
  B moves the sweep to the caller and loses it in that window,
  and B as compiled also sweeps twice unless the watcher's ledger goes.
  B's advantage is a plain answer value instead of a trait object,
  which is closer to the shape the plan's note asks for,
  and that is a cost of A's and C's shape,
  not a reason to rank either lower.

## 5. Current step record

### Where the call is today

- `package/git-policy/cli/src/native/transaction/transaction_git_step_about_to_start.rs:228`:
  `let record: Option<StepGuard> = if matches!(bound, StepBound::Unbounded) { enter_step(...) } else { None };`,
  whose comment says "only such a step is announced" (lines 217 to 226).
  The guard is held in the value the function answers,
  so the record lives as long as the step does.
- `package/git-policy/cli/src/native/transaction/transaction_git_step_bounds.rs:84`:
  `not_ended_bound(class_ceiling)`,
  which asks `crate::service_busy_step_record_on_this_thread::on_landing_thread()` (line 112)
  and answers `StepBound::Unbounded` on a landing,
  else `leave_running_bound(class_ceiling)`.
  `step_bound(request: &GitRequest)` is at line 61 and reaches it at line 80.
- `package/git-policy/cli/src/native/push/child_watch_one_shot_run.rs:231` and
  `push/child_watch_output_watched_on_the_runtime.rs:236`:
  `crate::service_busy_step_record_on_this_thread::on_landing_thread(),`
  as the first argument of `begin_unfinished_work`.
- The record itself:
  `package/git-policy/cli/src/native/service/service_busy_step_record_on_this_thread.rs`
  (`on_landing_thread` at line 109,
  `use_on_this_thread` at 114,
  `enter_step` at 176),
  which reads and writes through `task_local! { static LANDING: LandingState; }`
  (`package/git-policy/cli/src/native/landing/landing_state_carried_by_its_task.rs:47`)
  and writes through `service_busy`'s `LandingBoard`,
  `STEP_FILE` and `now_millis`.
- The landing that registers its board:
  `package/git-policy/cli/src/native/service/service_server.rs:174`,
  and the detail a landing sets:
  `package/git-policy/cli/src/native/landing/service_land_attempt_branch_move.rs:99`.

The owner's choice 4 was "Rewrite per-thread state",
and the plan that records it says each `thread_local!` becomes a task-local or a context value
(`doc/planning/git-policy-cli-full-tokio.md:1655-1657`).
The target tree's word "thread-local" predates that.

### What the plan says it becomes

The target tree's signature:
"`transaction_git` stops calling `service_busy::enter_step` and `on_landing_thread`.
A thread-local record (step file path and detail) moves to the new program file `current_step_record`
in the folder `how_long_the_program_waits_for_git_steps` ...
the runner writes it,
the landing code registers its file path there,
and `LandingBoard` stays in `service_busy`"
(`doc/planning/cli-git-source-layout-target-tree.md:6455-6466`).

The plan's prose:
"a small \"current step\" record in the basic tools that the runner writes and the service reads"
(`doc/planning/cli-git-source-layout.md:455`),
which is a third placement again.

Which folder stops depending on which:
no allow-list line today,
measured by the survivor:
`transaction` keeps `service` through `wait_ceilings`
(`package/git-policy/cli/src/native/transaction/transaction_phase.rs:42`).
The delivery that matters is the watcher library's:
`landing_commits` out of the library's `uses/` line
(`doc/planning/cli-git-source-layout-target-tree-files.md:322`),
which needs the two watched-run sites in this change,
not only `transaction_git`.

Where the record's own file has to live,
which an earlier revision left open and which the folder rule decides:
`GitContext` lives in `starting_git_and_describing_a_run`
(`target-tree-files:2606`),
and the record's writer and `LandingBoard` live in `landing_commits`
(`target-tree-files:1291`),
which already names `starting_git_and_describing_a_run` (row 1248).
A record type defined beside `GitContext` would therefore make
`starting_git_and_describing_a_run` use `landing_commits`,
and the two would be a loop.
The tree's own placement avoids it:
`current_step_record` in `how_long_the_program_waits_for_git_steps`
(`doc/planning/cli-git-source-layout-target-tree.md:6457-6459`),
which `starting_git_and_describing_a_run` already names (row 2591).
So the type lives there,
the writer moves there with it,
and this file no longer lists the writer's place as undecided.

### The fork every option meets: what the service's base context answers

The service builds one `GitContext` at its start
(`package/git-policy/cli/src/native/service/service_main.rs:362-368`),
and the work that runs after a commit gets it whole:
`GitHandlers::new(context.git.clone())` at `service/service_server.rs:165`.
The upkeep that context runs is `git maintenance run --auto`
through `run_git` (`landing/service_work_worktree_upkeep.rs:265-281`,
`landing/maintenance_run.rs:312`),
which is neither rerunnable nor a read,
so its bound is whatever the record says:
`StepBound::Unbounded` on a landing,
and `LeaveRunning` otherwise.
Every landing context is derived from that same base by `..`:
`service_land_context.rs:70-75` builds `GitContext { global_prefix, ..self.git.clone() }`,
and nineteen release initializers inherit the record the same way.

So the fork is:
if the base answers "a landing",
the after-commit upkeep's `git maintenance run --auto` becomes Unbounded,
which is a wait with no ceiling in work nobody is waiting for,
against the owner's rule that nothing waits for good;
and if the base answers "nothing",
every landing context derived from it by `..` loses the answer,
which is option C's failure.
The record at 19 inheriting sites is therefore not something the compiler asks about,
and each of those sites on the landing path has to answer by hand.

What each option does at the fork:

- Option A:
  the base context answers `nothing()`,
  and each landing context sets the record where it is built,
  which is the `..` sites on the landing path and not the 22 that spell their fields.
  `GitHandlers::new(context.git.clone())` then keeps `nothing()`,
  and the upkeep's maintenance step keeps its ceiling.
  The compiler refuses the sites that spell every field and stays silent on the rest,
  so the round counts the nineteen.
- Option B:
  nothing has to answer,
  because the record comes from the task the step runs in,
  and `tokio::spawn` starts a task with no task-local,
  so the after-commit work's task reads "not a landing" without anyone saying so.
  That is the fork answered for free,
  and it is why B's delivery is the safer one at this one point.
- Option C,
  not offered:
  the derive is the failure,
  and the base has to answer something anyway.

The overlapped change:
the target tree's "Plain terms for the watcher"
(`doc/planning/cli-git-source-layout-target-tree.md:6514-6522`) takes
`WatchTerms::for_class` out of `child_watch_clock_marks_and_stopping` at step 5,
and this round adds a field to `WatchTerms` and a parameter to `for_class`.
Both edits land on one function,
in two steps,
and the second is small.

### How many places build the two kinds of value

Measured in this round:

- 27 release functions return a `GitRequest`
  (`rg -n -- "-> GitRequest" src -g '*.rs' -g '!*_tests.rs'`):
  18 in `landing/`,
  4 in `commit/`,
  3 in `worktree/`,
  1 in `config/` and 1 in `shadow/`.
  `GitRequest` derives `Default`
  (`package/git-policy/cli/src/native/transaction/transaction_git_request_and_reply_types.rs:88`),
  so a new field of a defaultable type compiles at all 27 without a word.
  Which of the 27 run on a landing is not enumerated by any read of this round:
  the answer today is ambient,
  so any step started while the landing runs carries it.
- 63 initializers of `GitContext` in the crate,
  22 in release code and 41 in controls,
  counted by the compiler:
  with a field added,
  `cargo check` printed one `E0063` for each
  (41 in release files counting the two builds,
  22 distinct).
  `GitContext` has no `Default`,
  and it derives `Eq` and `PartialEq`,
  so a field on it must itself be `Eq` and `PartialEq`:
  the same run printed
  `error[E0277]: the trait bound \`CurrentStepRecord:
  std::cmp::Eq\` is not satisfied`
  and `error[E0369]:
  binary operation \`==\` cannot be applied to type \`CurrentStepRecord\``.
- 19 release initializers of `GitContext` inherit the record with `..`
  and spell no field of it,
  so no `E0063` names them;
  counted by a script over every `GitContext {` block in files not named `_tests.rs`,
  leaving out inline test modules,
  and printing each block that holds a `..` line
  (the nineteen file and line pairs are in the round's report).
  The compiler's refuse-everything count is the 22 release and 41 control sites above;
  the nineteen are the ones added to that.
- `step_bound` has one release call site
  (`transaction/transaction_git_step_about_to_start.rs:216`)
  and fifteen control lines that build no `GitContext`
  (`rg -n "step_bound\(" src/native/transaction/transaction_git_tests.rs`).
- The `WatchTerms` change either carrier needs:
  20 `WatchTerms {` literals in seven control files
  (`rg -c "WatchTerms \{" -g '*_tests.rs'`)
  and six `for_class` call sites
  (`rg -n "for_class\("`,
  eight lines of which one is the definition
  and one the internal `Self::for_class`).

### Signature A: the record rides the run's `GitContext`

The record lives in the file the tree names,
not beside `GitContext`,
because the folder rule would otherwise make a loop:

```rust
//! package/git-policy/cli/src/native/how_long_the_program_waits_for_git_steps/current_step_record.rs
/// Where the landing a run serves writes the step it is inside.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct CurrentStepRecord {
    /// The folder the step file lives in;
    ///  none when this run is not a landing.
    directory: Option<PathBuf>,
}

/// The record's own steps.
impl CurrentStepRecord {
    /// The record of a run that is not a landing.
    pub(crate) fn nothing() -> CurrentStepRecord;
    /// The record of the landing that writes into `directory`.
    pub(crate) fn in_the_landing_at(directory: PathBuf) -> CurrentStepRecord;
    /// Whether this run is a landing,
    ///  where a step is never ended.
    pub(crate) fn on_a_landing(&self) -> bool;
    /// What:
    ///  Record that this step is inside one that is never ended,
    ///  until the guard is dropped.
    /// Why:
    ///   The detail of the next write is a fact of the task that is writing,
    ///  so it stays a task-local in this file,
    ///  and a `&GitContext` never has to be written to.
    pub(crate) fn enter(&self, command: &str) -> Option<StepGuard>;
}
```

and `GitContext` gains that field,
beside the fields it has today
(`transaction/transaction_git_request_and_reply_types.rs:57`):

```rust
//! package/git-policy/cli/src/native/transaction/transaction_git_request_and_reply_types.rs
/// What:
///  The run a request belongs to.
/// Why:
///   It is built once per operation and passed down,
/// so a fact of the run belongs here and not on a request.
pub struct GitContext {
    // ... the real Git, the overlay, the global prefix and the common Git directory, as today ...
    /// Where the landing this run serves writes the step it is inside.
    pub step_record: CurrentStepRecord,
}
```

and the bound asks the run,
while the guard stays where it is:

```rust
//! package/git-policy/cli/src/native/transaction/transaction_git_step_bounds.rs
/// What:
///  What ends a step:
/// a ceiling,
///  a stop,
///  or nothing.
/// Why:
///   Both faces pass the same bound,
/// so a step cannot be waited for longer on one of them.
pub(crate) fn step_bound(context: &GitContext, request: &GitRequest) -> StepBound {
    // ... the class ceiling, as today ...
    if may_be_ended(request) {
        return StepBound::EndAt(class_ceiling);
    }
    if is_side_ref_write(request) {
        return leave_running_bound(class_ceiling);
    }
    return not_ended_bound(class_ceiling, context.step_record.on_a_landing());
}

/// The bound of a step that is never ended:
///  unbounded on a landing,
///  else left running.
fn not_ended_bound(class_ceiling: Duration, on_a_landing: bool) -> StepBound {
    if on_a_landing {
        return StepBound::Unbounded;
    }
    return leave_running_bound(class_ceiling);
}

//! package/git-policy/cli/src/native/transaction/transaction_git_step_about_to_start.rs
// Only a step that is never ended is announced, as today.
let record: Option<StepGuard> = if matches!(bound, StepBound::Unbounded) {
    context.step_record.enter(
        format!("{} in {}", command_text(&request.arguments), request.cwd.display()).as_str(),
    )
} else {
    None
};
```

where the detail of the next write stays a task-local,
and moves with `enter_step` into `current_step_record`:
the landing sets it there
(`landing/service_land_attempt_branch_move.rs:99` calls `describe_the_next_write(described)`
instead of `service_busy_step_record_on_this_thread::detail`),
the record's `enter` reads it in its own file,
and `transaction` stops calling `service_busy` for either the step or the detail.

What it delivers:
the same library line as the other shapes,
with a use the folder rule can see;
a record every site that spells its fields must answer,
because `GitContext` has no `Default`;
and the writer in the tree's own folder,
so no new folder use and no loop.

What it costs:
a field at the 22 release and 41 control initializers the compiler refuses;
the 19 release sites that inherit by `..` answered by hand on the landing path,
since no error names them;
`Eq` and `PartialEq` on the record;
a `step_bound` that takes the context,
which is one release call site (`step_about_to_start.rs:216`)
and fifteen control lines;
and the `WatchTerms` field below,
which either carrier needs.

Worked case:
a landing runs a side-reference `git update-ref`;
the context the landing built carries `CurrentStepRecord::in_the_landing_at(<the board's folder>)`,
`step_bound` answers `StepBound::Unbounded`,
`step_about_to_start` enters the step because the bound is unbounded,
and the client that reads the step file (`service/service_busy_words_of_a_stuck_write.rs:33`)
sees the step while it runs.
A read started beside it with the same context is **not** unbounded:
`step_bound` asks `may_be_ended` first and answers `EndAt`,
so a read is ended at its class ceiling whatever the record says
(`transaction_git_step_bounds.rs:71-73`).
A command outside the service builds its context with `CurrentStepRecord::nothing()`,
gets `leave_running_bound` for a not-rerunable step,
and no file is written.

A yes leaves undecided:
what the service's base context answers,
because the after-commit handlers inherit it and its `git maintenance run --auto` has no ceiling if it says "a landing";
and how the watcher's `begin_unfinished_work` answer reaches its two call sites,
which is the same `WatchTerms` field under either carrier.

### Signature B: the record stays task-carried, and moves to a program file

The record is today's `task_local!`,
moved out of `service_busy` into
`how_long_the_program_waits_for_git_steps/current_step_record.rs`,
with `enter_step`,
`on_landing_thread`,
`use_on_this_thread` and the file's writer beside it,
and `LandingBoard` left in `service_busy`.
The watcher's answer rides a field on `WatchTerms` (`on_a_landing: bool`),
set by whoever builds the terms.

What it delivers:
the same library line,
and no build site to answer,
because the answer comes from the task.
What it costs:
the record stays state no line records,
which is what the folder rule cannot see;
20 `WatchTerms {` literals in seven control files must set the new field
(`rg -c "WatchTerms \{" -g '*_tests.rs'`),
and six call sites of `for_class` pass the answer;
and the writer's move is the same one A makes,
since the file has to live in `how_long_the_program_waits_for_git_steps` either way.

Worked case:
the same landing step;
the answer comes from the task the landing runs in,
and the step file is written exactly as today.
A command outside the service is in a task with no landing state,
and the after-commit work's task,
which `tokio::spawn` starts,
reads no landing state at all,
so its `git maintenance run --auto` keeps its ceiling.

A yes leaves undecided:
whether the state becomes a value later.

### Signature C, not offered: a field on `GitRequest`

`GitRequest` is the value the runner already has,
and a record of a folder would be a natural field.
It is not offered because its default cannot be made safe:
`GitRequest` derives `Default`,
so a field of a defaultable type compiles at all 27 builders without a word,
and a step built without the field would answer "not a landing",
which is `leave_running_bound`:
the command stops waiting at the class ceiling plus the short extra wait and leaves the write running,
so the step is not recorded while it runs and the client that reads the step file sees nothing.
That is the defect,
and it is not a cut write.
Making the record non-defaultable is refused by the compiler while `GitRequest` derives `Default`:
with the field added and the derive removed from the record,
`cargo check` printed
`src/native/transaction/transaction_git_request_and_reply_types.rs:170:5: error[E0277]:
the trait bound \`CurrentStepRecord:
std::default::Default\` is not satisfied`.
With the derive kept, the same tree compiles green
(`Finished \`dev\` profile ... in 27.44s`,
3 files,
57 insertions) and that silence is exactly the defect.

### Ranking

A > B > C.

The measure:
what each makes visible to the folder rule,
against what each can silently get wrong at the fork above.

- A over B:
  both deliver the library line,
  A puts the use where a line can record it,
  so a program folder cannot reach the record without naming it and the tangle cannot regrow through a name,
  and A forces an answer at the 22 release sites that spell their fields;
  B leaves the use invisible.
  A's costs are the 41 control lines the compiler refuses,
the 19 inheriting sites the owner of the landing path must answer by hand,
and the same `WatchTerms` field B also needs.
  B's advantage is the base-context fork answered for free,
which is why B is safer at that one point.
- B over C:
  B cannot be forgotten at a site that never spells the record,
  because the answer comes from the task,
  and C can be forgotten at all 27 request builders;
  C cannot be made to refuse that by the compiler while `GitRequest` derives `Default`.
  C's advantage is that it is the value the runner already has,
  which is effort and a smaller diff.

## 6. Whether the attributes path changes in this round

### Where the call is today

- `package/git-policy/cli/src/native/repo_read/git_system_config.rs:236`:
  `pub fn system_attributes_for(variables: &[(OsString, OsString)]) -> Option<PathBuf>`,
  the attributes twin of `system_config_for`.
- It is asked from
  `package/git-policy/cli/src/native/worktree/worktree_clean_content_attribute_sources.rs:195`,
  inside `system_attributes_from`,
  which `ConversionEnvironment::from_variables` calls at line 97 of the same file.
  That function is also one of the ten `ScopeEnvironment` builders question 3 changes (line 93),
  so the two questions meet in one function.
- `ConversionEnvironment::from_variables` has four release callers
  (`rg -n "ConversionEnvironment::from_variables" src`):
  `subvolume/subvolume_platform.rs:133`,
  which passes `&[]` and so has no forward target for either ask to answer;
  `subvolume/subvolume_platform.rs:212` and `:225`;
  and `worktree/worktree_clean_content_attribute_sources.rs:139`.
  The earlier revision called `subvolume_platform.rs:133` "the conversion builder";
  it is one caller of it,
  and the one that never asks anything.
- Which folders those land in:
  `is_the_worktree_clean` (its `uses/` at `target-tree-files:1229`),
  which names `starting_git_and_describing_a_run` today,
  and `converting_the_main_checkout` (its `uses/` at 855),
  which names it too.

### What the plan says it becomes

Nothing:
the plan's five call changes do not name the attributes path,
and no owner answer records it.
A change here would be this file's statement alone,
which is what the earlier revision set against it.

### Signature A: it keeps asking in this round

Nothing changes.
The conversion builder goes on asking one Git for the attributes path when
`GIT_ATTR_SOURCE` does not name a source and the variables name a real Git,
and `ConversionEnvironment` keeps one parameter.

What it delivers:
nothing,
and nothing to the split's folders.

What it costs:
the content decision still starts a real Git on the conversion path,
so "a reader never starts Git" holds for the settings path and not for attributes.

Worked case:
`git monochromatic-git-policy-cli` converting a clone asks the attributes file through that Git,
and the person sees the same decision as today.

A yes leaves undecided:
which step takes it.

### Signature B: the ask moves to the four callers

The same shape as question 3's option A,
on `ConversionEnvironment::from_variables`:
it takes `system_attributes: Option<PathBuf>` and `system_attributes_from` takes the path instead of asking,
so the four callers ask with the gate kept,
and the builder starts no Git of its own.

What it delivers:
the behaviour the plan's sentence promises,
for one more path:
the conversion decision starts no Git for either file.
No folder's `uses/` list changes,
because both folders that hold a caller already name the asker's folder.

What it costs:
a parameter at one builder and a line at each of its four callers;
the attributes ask moves out of the file it lives in,
so `system_attributes_from` and `worktree_clean_content_attribute_sources.rs:139`
change together;
and this file becomes the change's only record,
since the plan names no signature for it.

Worked case:
the same conversion,
with both paths learned before the builder runs,
so the decision starts no Git,
and the person sees the same verdict about the file.

A yes leaves undecided:
the parameter's shape (one attributes value,
or an optional path and a kind),
and whether the plan's own list of call changes takes it.

### Ranking

B > A.

The measure:
what each delivers for the round's own sentence,
"so a reader never starts Git".

- B over A:
  B stops the conversion builder starting Git for both of its files,
  and A leaves it starting one;
  B changes no folder's `uses/` list at step 7,
  so its delivery costs the split nothing.
  B's costs are the wider diff,
  one more parameter a caller must supply,
  and a change this file alone records,
  which is a record to write and not a reason to rank it lower.

## 7. Whether "Merge red" covers the uses question 4 adds

### What the record says

The decision record holds the owner's answer of 2026-11-28:
"Merge red,
untangle later",
given when the coordinating session asked how wiring uses get through
(`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`,
"Wiring uses merge with their findings unrecorded (owner,
by 2026-11-28T01:54:18-05:00)").
What the record draws from the answer is narrow:
"A round that wires a built piece of the ZFS route into a command merges with the `rust/folder-uses-links` findings
its wiring adds" (lines 152 to 154),
and the coordinating session's reading keeps the veto open:
"any other new use inside a tolerated loop is still a finding to remove before its branch merges"
(lines 162 to 165).

The question here does not meet that answer:
the two uses question 4's options A and B add are a lock sweep inside `transaction` and `repo_read`,
not the wiring of a built ZFS piece,
so under the reading they must be removed before the branch merges,
and the first screen's "merges with two red findings or untangles them first" asked for an answer the file had not put to the owner.

### Option A (Recommended): it does not cover them

The record is read as written.
Question 4's options A and B must untangle their two uses before the branch merges,
or be replaced by option C,
which adds none.

What it delivers:
a branch that is lint-clean,
so the next round can trust a red finding to be new,
and a list of red findings on `main` that only shrinks,
which is what `doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md` sets out.

What it costs:
question 4's options A and B need the untangling work in the same round,
or they wait,
or the owner picks C and the question does not arise.

A yes leaves undecided:
which of the two uses the untangling moves,
which is a placement the round chooses.

### Option B: it covers them

The record is read to cover any new use this round adds,
not only a ZFS wiring.
Question 4's options A and B merge with the four findings their branches print,
and the handover's list of red findings takes them.

What it delivers:
question 4's A or B without a further round of untangling,
and the branch in the round its changes are ready.

What it costs:
`main`'s lint stays red on those two pairs,
the handover's list grows,
and every later branch reads those four findings as known and must say so.

A yes leaves undecided:
which file keeps the list,
and whether a later round that untangles them may close them without another answer.

### Ranking

A > B.

The measure:
what each delivers to the split's later rounds,
which is a lint that can be read.

- A over B:
  A delivers a clean branch and a list that only shrinks,
  so the next round's red finding is new by definition;
  B delivers the same code sooner,
  at the cost of four findings that every later branch has to be told about.
  B's advantage is that question 4's A or B lands without an untangling round,
  which is effort saved and not a delivery.

## 8. Run this next

Told here and not asked:
both recursions are this change
(`doc/planning/cli-git-source-layout.md:111-115`).
What follows is what the round would write and what this round found out about it.

### Where the call is today

The push half:

- `package/git-policy/cli/src/native/push/stacked_merge_push.rs:36`:
  `use crate::entry::plan_invocation;`,
  and line 40 `run_stacked_push,`;
  `pub fn gated_merge_push(...) -> Result<i32, SingleFlightError>` at line 209,
  whose last two lines are
  `let action: Action = plan_invocation(arguments.as_slice(), environment.as_slice(), &inputs);`
  and `return Ok(run_planned(action));` (lines 226 to 227).
- `fn run_planned(action: Action) -> i32` at line 119,
  whose `Action::ForwardPush` arm calls `run_stacked_push(&forward, &gated_merge_push)` at line 161.
- `package/git-policy/cli/src/native/push/push_stacking.rs:353`:
  `pub fn run_stacked_push(forward: &PushForward, merge_push: MergePush<'_>) -> i32`,
  whose loop state is `StackRequest<'a>` (line 110)
  and whose step is `stack_failed_push(...) -> Option<i32>` (line 195).
- The top level that would run the next command:
  `package/git-policy/cli/src/native/invocation/entry.rs:580`
  and `invocation/entry_run_forwarded_actions.rs`,
  which `package/git-policy/cli/src/native/invocation/entry.rs:543` reaches.

The merge half:

- `package/git-policy/cli/src/native/merge/merge_second_pass_finish.rs:63`:
  `use crate::entry::run_nested_process;`,
  `fn run_nested(...) -> i32` at line 308,
  counting `NESTED_FINISHES` around `run_nested_process` (lines 312 to 314),
  called at lines 340,
  392 and 418.
- `NESTED_FINISHES` and `FINISH_BUDGET`
  (`merge/merge_second_pass_finish_nesting.rs:31` and `:35`,
  with `finish_budget` at 76 and `nesting_allows` at 91),
  and `plan_finish` refusing at `package/git-policy/cli/src/native/merge/merge_second_pass_finish.rs:219`
  when the budget is spent.
  It is a **depth**:
  `NESTED_FINISHES` is added before and subtracted after each nested process,
  and `nesting_allows(running, budget)` compares that depth with the budget.
- `invocation/entry.rs:614`:
  `pub fn run_nested_process(...) -> i32`.
- What runs on the status afterwards:
  inside `finish`,
  the commit step's status decides whether `cherry-pick --continue` runs (line 418);
  after `finish` answers,
  `merge_second_pass_worktree::resolve_after` reads the index when the status is not zero
  (`package/git-policy/cli/src/native/merge/merge_second_pass_worktree.rs:116`);
  and after that,
  `lock/index_writer_forward.rs:346` and `:351` sweep the worktrees a merge landed,
  through `swept_after_a_merge`.
- The path the status travels up:
  `finish` (line 356) is called by `package/git-policy/cli/src/native/merge/merge_second_pass_worktree.rs:267`,
  whose `resolve_after` is called by `lock/index_writer_forward.rs:342` (the call is there;
  the sweep follows at 346 and 351)
  inside `run_coordinated_forward(...) -> CoordinatedRun` (line 202),
  which `entry.rs`'s `ForwardCoordinated` arm runs.
  `second_pass_watch` is a local of that function (line 308),
  not of `entry.rs`.

### What the plan says it becomes

"New file `what_a_command_hands_back` in the program folder `starting_git_and_describing_a_run`
defines `NextCommand { arguments, environment }` and `Finished { code, stdout, stderr }`" ...
"The stacking loop in `push_stacking` becomes a step function:
`StackingStep::{Done(i32), RunThis { command: NextCommand, resume: StackingState }}`" ...
"`merge_second_pass_finish::run_nested` becomes `FinishStep::{Done(i32), RunThis(NextCommand)}`;
the nesting counter `NESTED_FINISHES` moves to the loop" ...
"Consumer:
the top-level loop in the program crate (`entry_run_forwarded_actions`) runs the command with
`entry::run_process`'s planning,
feeds the status back to the step function,
and repeats until `Done`.
A depth guard replaces the counter"
(`doc/planning/cli-git-source-layout-target-tree.md:6434-6454`).

### Which folder stops depending on which

No allow-list line today for the push half.
For the merge half,
`uses src/native/merge -> src/native/invocation`
(`package/git-policy/cli/layout-allow-list/folder-rule.txt:820`) stays alive:
ten release files of `merge/` name `invocation` modules
(`rg -ln "crate::(entry|plan_invocation|run_nested_process|action::|child_environment|forwarded_command|escape_hatch|repository_selection)" src/native/merge -g '*.rs' -g '!*_tests.rs'`),
and only one of them names `run_nested_process`.
So the delivery of this change is the rule the plan wants restored,
"the top level is called only from the top",
not a line.
An earlier draft claimed the line rested on one file;
that was wrong.

At step 7,
the push half takes `what_happens_when_you_type_a_command` out of
`working_out_what_a_typed_push_would_send`'s `uses/` line (target-tree-files:3757)
and out of `rerunning_a_merge_word_by_word`'s (2263).

### What the round would write, and what this round could not settle

The signatures the round would compile first,
each named as new where it is new:

- `NextCommand { arguments, environment }` and `Finished { code, stdout, stderr }` in the new file;
- `StackingState<'a>` (today's `StackRequest` plus the status its decision read) and
  `StackingStep<'a>`;
- `FinishStep` and a resume value per nested finish
  (`EndingTheRebase`,
  `Committing`,
  `ContinuingTheSequence`),
  because a finish hands up two commands
  (the commit,
  then `--continue`) and each needs its own continuation;
- a `Pending` stack in `entry.rs`,
  because a finish's second command can itself stop and hand one up;
- the budget as a depth:
  pushed when a finish is entered,
  popped when it answers,
  with `nesting_allows(running, finish_budget(...))` deciding,
  as `plan_finish` does today.

An earlier draft's drawing of this loop did not hold:
its `Pending::Stacking` held a `StackingState<'static>` that cannot carry the borrows `StackingState<'a>` carries,
`resume` was drawn with two arguments and matched against a type it does not return,
its helper names existed nowhere,
and `Finish` and `Watch` were called private when both are `pub struct`
(`merge/merge_second_pass_finish.rs:151`,
`merge/merge_second_pass_worktree_watch.rs:48`).
Those are corrected here as shapes,
not as compiled code:
this round compiled nothing for run this next,
because the merge half is the round itself.

What no reading settles:
how much of the merge path's own controls assume a status returned rather than a command handed up,
and where `run_coordinated_forward` is cut so the second pass's watch travels with the stack.

## Across the seven: the order they can land in

Which files two of them both touch,
for the recommended options (1A,
2A,
3A,
4C,
5A,
6B,
7A):

- Commands that only finish,
  the exit code's move and run this next share `push/stacked_merge_push.rs`,
  and three more files (`invocation/entry.rs`,
  `invocation/entry_run_forwarded_actions.rs`
  and `lock/index_writer_forward.rs`) only for the exit code's move.
  Without that move question 2 does nothing,
  and question 1 touches none of those three.
- After-stop and current step record share four files:
  `push/child_watch_one_shot_run.rs`,
  `push/child_watch_output_watched_on_the_runtime.rs`
  (the after-stop change takes the ledger out,
  the step-record change hands the landing answer to `WatchTerms`),
  `push/child_watch_clock_marks_and_stopping.rs`,
  and `transaction/transaction_git.rs`
  (the after-stop change builds the sweeper there,
  and the step-record change reads the context there).
- The system settings path touches no file another change touches:
  its ten builders are in `index/`,
  `repo_read/` (four files),
  `push/`,
  `merge/` and `worktree/`.
- The attributes path (option 6B) touches
  `worktree/worktree_clean_content_attribute_sources.rs`,
  which the system settings path also edits,
  so those two land in one order.
- Merge red (question 7) touches no file:
  it decides what question 4's options A and B cost.

So round 4 is at most four units at once,
spelled out rather than numbered alone:
question 4 (after-stop) lands alone;
question 5 (step record) lands before question 4;
questions 1 and 2 land before section 8's run this next;
and question 3 (settings) lands before question 6 (attributes),
because both edit `ConversionEnvironment::from_variables`.
Each pair is ordered inside itself.
The plan's order
(`doc/planning/cli-git-source-layout-target-tree.md:8185-8191`) lists them
finished results,
system settings path,
after-stop action,
current step record,
run this next,
which is compatible with all four units and with the pairs' order changed.
Following it makes a round's commits read like the plan.

## The combinations, and which cannot be built

Which answer of one question fixes another,
and which combinations cannot be built.
Every reason below is a run this round made,
or a line it read,
and each says which.

1.  Question 1,
    option A,
    with question 2's option B (the exit code stays):
    buildable,
    and option A's stated delivery does not happen.
    `subvolume_command.rs` names `invocation` twice,
    for `Action` (line 31) and for
    `ENGINE_FAILURE_EXIT_CODE` (lines 30 to 33,
    used at 240),
    and the linter keeps a `uses` line for as long as any name of the folder is used,
    which is the rule the after-stop drawings showed from the other side.
    So the two allow-list lines die only with question 2's option A.
    The type still moves;
    what a yes to question 1 alone leaves is the round's delivery,
    not the type.
    Reason:
    read of the imports,
    with the linter's own rule behind it.
2.  Question 2,
    either option,
    with question 1's option A or B:
    buildable in either order.
    The constant's move touches 18 release files and no file question 1 touches,
    and the source guard's list takes both lines independently.
    Reason:
    read.
3.  Question 4,
    option A or B,
    with a lint-clean round and question 7's option A:
    cannot be built as drawn.
    Both add `transaction -> lock` and `repo_read -> lock`,
    and the linter gives each of those two a finding twice,
    one of them with no key,
    so no line of the allow list can record them (measured:
    12 `rust/folder-uses-links` findings before,
    16 after,
    the same with either drawing).
    With question 7's option B they are buildable and merge red;
    with option C of question 4 the combination does not arise.
    Reason:
    the linter.
4.  Question 4,
    option A,
    with the trait in `child_watch.rs`:
    buildable,
    and the linter prints one `rust/file-order-in-folder` error,
    because the two files below it name the trait and the three then use each other in a loop.
    The drawing in section 4 puts the trait in the lowest of the three files;
    that placement is the one option C's tree compiled.
    Reason:
    the linter,
    on the tree the earlier revision compiled.
5.  Question 4,
    option B,
    with the awaited face unchanged:
    cannot be built.
    `package/git-policy/cli/src/native/transaction/transaction_git_awaiting.rs:291` prints
    `error[E0308]: mismatched types: expected \`Result<Output,
    Error>\`,
    found \`Result<WatchedOutput,
    Error>\``.
    Reason:
    the compiler.
6.  Question 5,
    option C,
    with a record that cannot be defaulted:
    the compiler refuses it outright while `GitRequest` derives `Default`,
    `error[E0277]: the trait bound \`CurrentStepRecord:
    std::default::Default\` is not satisfied`
    at `package/git-policy/cli/src/native/transaction/transaction_git_request_and_reply_types.rs:170`.
    That is why C is not offered,
    not a combination of answers:
    a round that removed the derive and answered `GitRequest::new`'s own
    `..Self::default()` and the 17 release sites that do the same would build it,
    which is a rewrite and not a build.
    Reason:
    the compiler.
7.  Question 5,
    option A:
    buildable,
    and every release initializer that spells its fields must answer.
    Adding the field printed `E0063` for 63 sites (22 release,
    41 control),
    the 19 release sites that inherit by `..` are not named by any error,
    and the record must also be `Eq` and `PartialEq`
    (`error[E0277] ... \`CurrentStepRecord:
    std::cmp::Eq\` is not satisfied`,
    `error[E0369]`).
    Reason:
    the compiler,
    and the script that counted the inheriting sites.
8.  Question 5,
    either option,
    with question 4's option A or C:
    buildable,
    and the order is fixed.
    Both build the ledger or the record in `transaction/transaction_git.rs`,
    so question 5 lands first and question 4's change reads the context it adds.
    Reason:
    read.
9.  Question 3,
    option A,
    with question 6's option A:
    buildable,
    and "the reader never starts Git" is not delivered for conversions,
    because the conversion builder asks `system_attributes_for` at
    `package/git-policy/cli/src/native/worktree/worktree_clean_content_attribute_sources.rs:195`.
    Reason:
    read.
10. Question 3,
    option A,
    with question 6's option B:
    buildable,
    and the two are one function,
    not two:
    `ConversionEnvironment::from_variables` is one of the ten `ScopeEnvironment` builders
    (`worktree/worktree_clean_content_attribute_sources.rs:93`),
    so its signature takes both parameters at once,
    and the ask for each path moves to its four callers
    (`subvolume/subvolume_platform.rs:133`,
    `:212`,
    `:225`
    and `worktree/worktree_clean_content_attribute_sources.rs:139`).
    Reason:
    read,
    quoted in section 6.
11. Questions 1 and 4,
    landed apart:
    reachable,
    and they share no file.
    `subvolume_command.rs` and the watched-run files are disjoint.
    Reason:
    read.
12. Questions 4 and 5,
    landed apart:
    not reachable.
    Both edit `transaction/transaction_git.rs`,
    and both edit the two watched-run files.
    Reason:
    read.
13. Question 7,
    option A,
    with question 4's option A or B:
    reachable,
    and the after-stop change carries the untangling in the same round,
    which is work this file does not draw.
    Reason:
    read of the decision record.
14. Question 1's option A,
    with question 2's option A:
    buildable,
    and question 1's type and question 2's constant both land,
    so `subvolume_command.rs` names nothing from `invocation`
    and the two allow-list lines die.
    This is the pair the recommendations name.
    Reason:
    read.

## Questions for the owner

Each question is one decision and each is answerable alone.
The recommendation is first,
with its mechanism and its cost,
and each option says what a yes would leave undecided.
The letters are the same letters the sections use.

### Question 1: where the finished value lives

The owner's decision of 2026-11-04 was
"they return a small \"finished with this code and output\" value from a low file;
only the top level builds `Action`" (`doc/planning/cli-git-source-layout.md:470-471`),
and the target tree puts the file in the program folder `starting_git_and_describing_a_run`
(`doc/planning/cli-git-source-layout-target-tree.md:6436`).
Both placements are the project's own words;
they disagree about what the round delivers.

Option A (Recommended):
`Finished` in `foundation`,
the plan's prose.
How it works:
one struct of an exit status and two byte streams,
built by `saying`,
`explaining` and `quietly`;
`migrate_action`,
`convert_action` and `doctor_action_with_section` return it;
`management` turns it into `Action::ExitBytes`,
which is the one place a report is written.
What it changes for good:
at step 7 `what_happens_when_you_type_a_command` leaves three folders' `uses/` lists,
and the two allow-list lines (`folder-rule.txt:943` and its `names-group` at 538) die
when question 2's option A moves the exit code too.
Example:
`git monochromatic-git-policy-cli migrate-to-subvolume --help`
builds `Finished::saying(0, MIGRATE_HELP)`,
prints the same help,
and exits 0.
What it gives up:
the type moves again at step 7 into whichever library `foundation` becomes,
and the four functions that return it keep a `pub fn` face until the library's own list changes.
A yes leaves undecided:
nothing;
question 2 decides what it delivers,
and the guide's reach rule decides the four names' visibility.

Option B:
`Finished` and `FinishedBytes` in `invocation`,
beside `action.rs`,
the target tree's signature.
How it works:
two structs,
text streams for the two text commands and bytes for the doctor;
nothing in the allow list changes,
and `ENGINE_FAILURE_EXIT_CODE` keeps its home either way.
What it changes for good:
nothing this round;
at step 7 the decision folder leaves `converting_the_main_checkout`,
and `checking_that_your_setup_works` and `converting_a_linked_worktree` gain a use of the program folder.
Example:
the same command,
the same help,
with the value built as `invocation::Finished`,
and the allow list byte-for-byte what it was.
What it gives up:
this round delivers nothing to the allow list,
and two folder uses are created at step 7 where A creates none.
A yes leaves undecided:
nothing;
question 2's answer changes nothing here,
because B never touches the exit code's folder.

Ranking:
A > B,
because A takes `what_happens_when_you_type_a_command` out of all three folders at step 7
where B leaves two of them naming it,
and because A is what makes question 2's two lines worth moving.
B's advantages are that the value sits beside `Action`,
that its diff is smaller,
and that it moves no file at step 7,
which are costs of A's shape and not reasons to rank A lower.

### Question 2: whether the exit code leaves `action.rs` in this round

`ENGINE_FAILURE_EXIT_CODE` is defined in `invocation/action.rs`,
named on 52 release lines of 18 files in 9 folders,
and `subvolume_command.rs` needs it after question 1's type leaves that file.
The plan's item list already moves it down,
to `kinds_of_git_step` in `how_long_the_program_waits_for_git_steps`
(`doc/planning/cli-git-source-layout-target-tree.md:6667-6669`),
so this question is only whether it moves now.

Option A (Recommended):
it moves in this round.
How it works:
the constant moves to `kinds_of_git_step`,
its 18 files' imports change,
and the source guard's line
(`items_nameable_from_outside_release.txt:3278`) names the new home.
What it changes for good:
with question 1's option A,
`uses src/native/subvolume -> src/native/invocation` (`folder-rule.txt:943`)
and its `names-group` at 538 die;
at step 7 `converting_the_main_checkout` names `how_long_the_program_waits_for_git_steps`,
which it does not name today (`target-tree-files:855`).
Example:
a migration refused outside a repository ends with the same status,
read from `kinds_of_git_step`,
and the allow list no longer carries the two lines.
What it gives up:
18 release files on the branch,
or a second commit in it,
and one folder use arrives at step 7 in place of the one that leaves.
A yes leaves undecided:
whether `REFUSED_EXIT_CODE`,
a different constant in `subvolume_command.rs`,
moves too.

Option B:
it stays in `action.rs` this round.
How it works:
nothing moves;
question 1's type moves alone,
and `subvolume_command.rs` goes on naming `invocation` for the exit code.
What it changes for good:
nothing;
the two allow-list lines wait for a later round.
Example:
the same refusal,
the same status,
with `invocation::action` still the constant's home and both lines still in the list.
What it gives up:
question 1's option A delivers none of what its first sentence promises.
A yes leaves undecided:
the same item as A,
and when the move happens.

Ranking:
A > B,
because A is the only one that removes the two allow-list lines in this round,
and B removes neither.
B's advantage is that the branch carries no extra file and no line of the source guard's list changes,
which is effort and a smaller diff.
### Question 3: how far the system settings path is threaded

The plan's prose says "the caller passes the path in,
so a reader never starts Git"
(`doc/planning/cli-git-source-layout.md:462-463`).
Today the reader asks,
inside three gates,
and the ask can start real Git.
The two options differ in mechanism,
not in wording:
A takes the ask out of the reader altogether,
and B leaves it in the reader as the fallback.

Option A (Recommended):
every caller that builds a scope learns the path.
How it works:
`ScopeEnvironment::from_variables(variables, system_default)` takes the path,
and a helper beside the ask,
`system_default_for`,
keeps the three gates and starts Git only inside them;
the ten builders call it and pass what it answers;
the reader never calls the asker.
What it changes for good:
at step 7 `reading_git_settings_from_files` drops the asker from its `uses/` line
(target-tree-files:1938),
and `finding_the_git_folders` gains it (1038 does not name it today),
while `answering_questions_without_starting_git` keeps the entry it has at 605,
because `repo_read_hook.rs:36` names the transaction types file whatever this question does.
So one entry dies and one arrives.
Example:
`git config --get core.hooksPath` builds a scope in `repo_read_layout.rs`;
the builder calls `system_default_for(variables)`,
which answers `Some("/etc/gitconfig")` learned from the forward-target Git,
and the reader resolves without starting one;
with `GIT_CONFIG_NOSYSTEM=1` the builder starts no Git at all.
What it gives up:
ten call-site lines,
and one new use in a folder named for finding Git folders without Git.
A yes leaves undecided:
nothing this file can see.

Option B:
the parameter is an override,
and the reader goes on asking when it is handed nothing.
How it works:
`from_variables(variables, handed)` uses `handed` when it has one and calls `system_default_for` when it does not;
the four builders outside the reader folder hand a value
(`index/index_reset_file_surroundings.rs:114`,
`push/auto_push_trigger_ahead_of_upstream.rs:113`,
`merge/merge_second_pass_tree_attributes.rs:84`
and `worktree/worktree_clean_content_attribute_sources.rs:93`),
and the six inside it hand nothing.
What it changes for good:
nothing:
`reading_git_settings_from_files` goes on naming the asker,
`finding_the_git_folders` gains nothing,
and `answering_questions_without_starting_git` keeps what it has.
Example:
the same command,
the same value;
the difference is which file runs the ask,
and the person sees the same answer.
What it gives up:
the reader still starts Git for six of the ten calls,
so the promise in the reader folder's name holds only where a value was handed over,
and the entry at 1938 stays.
A yes leaves undecided:
nothing this file can see.

Ranking:
A > B,
because A is the only one that makes the reader stop asking,
so it is the only one that removes the entry at step 7,
and B removes nothing.
B's advantage is that no folder gains a use and no ask moves out of the reader,
which is a smaller diff.

### Question 4: who sweeps the locks a stopped step left

Today the watcher's own task builds the ledger and sweeps on the blocking pool,
and the sweep also happens when a watch is dropped while a stop is under way.
The plan's prose says "its caller hands it what to do after a stop"
(`doc/planning/cli-git-source-layout.md:458`);
the target tree's signature says the watcher loses the ledger and the caller sweeps.

Option C (Recommended):
a `push/` function builds the ledger and the watch runs its sweep.
How it works:
`trait AfterTheStop: Send + Sync` sits in the lowest watcher file;
a `pub(crate)` sweeper in `push` holds the ledger,
built by `before_start(command)`;
the caller hands an `Arc` of it to the watch,
which runs it inside its task,
on the blocking pool,
where the sweep runs today.
What it changes for good:
the ledger half of the watcher library's use of the lock folder goes,
which is what the library lift needs;
`start_with_locks` leaves the source guard's published list (`items_nameable_from_outside_release.txt:6122`)
and the trait arrives;
no folder's `uses/` list changes today.
Example:
a landing's side-reference write (`refs/cli-git/kept/<n>`) is stopped;
the watch ends the child,
the wait after the kill passes,
and the watcher's task sweeps the two `refs/*.lock` files it can prove stale,
leaving one it cannot;
the branch's folder list is what it was before the round.
What it gives up:
one more module in `push` for two callers to know,
the same trait object per call site as A,
and a step-7 placement in a program folder,
since a file inside the watcher library would keep the library naming the lock folder.
A yes leaves undecided:
which target folder the sweeper's file lands in at step 7.
Measured:
compiled with no warning (`Finished ... in 31.66s`),
and the linter prints the same 26 findings as the unedited tree,
none in a file it changes.

Option A:
the watcher calls back,
and the caller's own type holds the ledger.
How it works:
the same trait and the same `Arc`,
with `SweepTheLocks` in `transaction/transaction_git.rs` and its ledger field `pub(crate)`,
because the awaited face and `repo_read/git_metadata.rs` make one too;
`git_metadata.rs` moves from `output_watched_within` to `output_watched_within_for_a_stop`.
What it changes for good:
the same library entry,
and two new folder uses:
`transaction -> lock` and `repo_read -> lock`,
which no allow-list line can record,
so the branch merges red (question 7) or untangles them first.
Example:
the same stopped side-reference write,
swept by the caller's own type at the same moment,
and a branch that prints four new `rust/folder-uses-links` findings.
What it gives up:
the lint-clean branch,
four new findings,
and one file-order error unless the trait sits in the lowest file.
A yes leaves undecided:
nothing this file can see.
Measured:
compiled with no error and no warning (`Finished ... in 33.89s`) with the trait in `child_watch.rs`,
and its linter run printed 16 `rust/folder-uses-links` findings against 12,
plus one `rust/file-order-in-folder` error.

Option B:
the caller sweeps.
How it works:
the five one-shot functions answer `WatchedOutput { output, ended_by_the_watch }`;
the caller builds the ledger before the start,
reads the flag,
and sweeps,
on the blocking pool where it is a task.
What it changes for good:
the same library entry,
two new folder uses,
and the sweep's moment moves from the watcher's ending to the caller's reading.
Example:
the same stopped step;
the synchronous face sweeps inline,
the awaited face on the blocking pool;
an awaited step cancelled between the stop starting and its answer loses its sweep,
so the lock waits for the next command's stale-lock judgement,
and a join that times out and aborts the task mid-stop now still sweeps.
What it gives up:
the sweep when a caller cancels mid-stop,
and 18 control lines in three files read the new type.
A yes leaves undecided:
whether the five convenience functions keep answering `WatchedOutput` or map it away.
Measured:
the plumbing compiled with no error and no warning (`Finished ... in 27.89s`),
with the awaited face unchanged it prints `E0308`,
and the tree that compiled left the watcher's own ledger in place,
so it builds two ledgers and sweeps twice.

The counts,
which both the earlier revisions got wrong:
A and B each add two folder uses that no allow-list line can record,
reported twice each (measured:
12 `rust/folder-uses-links` findings on the unedited tree,
16 with either drawing);
C adds none,
because `uses src/native/push -> src/native/lock` (`folder-rule.txt:867`)
and `transaction`'s and `repo_read`'s uses of `push` (lines 954 and 898) already stand.
No option changes an allow-list line.

Ranking:
C > A > B,
because C delivers what A delivers with no new folder use and the same sweep moment,
A needs question 7 answered its way or an untangling before the branch can merge,
and B loses the sweep when a caller cancels mid-stop.
B's advantage is a plain answer value instead of a trait object,
which is closer to the plan's note,
and that is a cost of A's and C's shape and not a reason to rank either lower.

### Question 5: how the current step record is carried

Today it is carried by the task,
in a `tokio::task_local!`
(`landing/landing_state_carried_by_its_task.rs:47`),
which is what the owner's choice 4 asked for.
The target tree says a thread-local record in a program file,
and the plan's prose says the basic tools.
The record's own file is settled by the folder rule either way:
`current_step_record` in `how_long_the_program_waits_for_git_steps`,
because a type beside `GitContext` would make `starting_git_and_describing_a_run` use `landing_commits`,
which is a loop.

Option A (Recommended):
on the run's `GitContext`.
How it works:
`CurrentStepRecord` (the folder the step file lives in) is a field of `GitContext`;
the landing builds its contexts with `in_the_landing_at(folder)` and every other run with `nothing()`;
the detail of the next write stays a task-local in the record's own file;
`step_bound` asks the context,
and `step_about_to_start` keeps today's guard.
What it changes for good:
the record becomes a name the folder rule can see,
its writer moves to the tree's own folder,
and the compiler refuses every release initializer that spells its fields.
Example:
the landing's side-reference `git update-ref` gets `StepBound::Unbounded` from the landing's own context,
the step file is written,
and the client that reads it sees the step while it runs;
a read started beside it is still ended at its ceiling,
because `step_bound` asks `may_be_ended` first;
a command outside the service builds `nothing()` and writes no file.
What it gives up:
a field at the 22 release and 41 control initializers the compiler refuses;
19 release sites that inherit by `..` answered by hand on the landing path,
since no error names them;
`Eq`/`PartialEq` on the record;
and the `WatchTerms` field both options need.
A yes leaves undecided:
what the service's base context answers,
because `GitHandlers::new(context.git.clone())` hands the after-commit work's
`git maintenance run --auto` an answer it must not make unbounded.

Option B:
task-carried,
moved to the program file the target tree names.
How it works:
today's `task_local!`,
its writer and the detail move to `current_step_record`;
`LandingBoard` stays in `service_busy`;
the watcher's answer rides a new `WatchTerms` field.
What it changes for good:
the same library line,
nothing to answer at any build site,
and the base-context fork answered for free,
because `tokio::spawn` gives the after-commit work's task no landing state.
Example:
the same landing step,
answered from the task,
with the step file written exactly as today,
and the upkeep's maintenance step keeping its ceiling without anyone saying so.
What it gives up:
the use stays invisible to the folder rule,
so the tangle can regrow through a name;
20 `WatchTerms {` literals in seven control files and six `for_class` call sites take the new answer.
A yes leaves undecided:
whether the state becomes a value later.

Option C,
not offered:
a field on `GitRequest`.
It compiles at all 27 request builders with the answer "not a landing",
which stops the command waiting at the class ceiling and leaves the landing's write running unrecorded,
and it cannot be made to refuse that
(`E0277` at `package/git-policy/cli/src/native/transaction/transaction_git_request_and_reply_types.rs:170`).

Ranking:
A > B > C,
because A makes the use visible and forces an answer at the sites that spell the fields,
B leaves the use invisible though nothing can be forgotten,
and C makes it visible but silently wrong for a landing step.
B's advantage is the fork answered for free and no site to edit,
which is effort saved and a real safety property at that one point.

### Question 6: whether the attributes path changes in this round

`system_attributes_for` is the same shape as the settings path
(`repo_read/git_system_config.rs:236`),
asked from `system_attributes_from` inside
`worktree/worktree_clean_content_attribute_sources.rs`
and reached through `ConversionEnvironment::from_variables` (line 86),
whose four release callers are named in section 6.
The plan names no signature for it,
so a change here is this file's statement alone.

Option B (Recommended):
it changes in this round.
How it works:
`ConversionEnvironment::from_variables` takes `system_attributes: Option<PathBuf>`,
`system_attributes_from` takes the path instead of asking,
and the four callers learn it with the same gated helper question 3 uses.
What it changes for good:
the conversion decision starts no Git for either file,
and no folder's `uses/` list changes,
because `is_the_worktree_clean` and `converting_the_main_checkout`
already name the asker's folder.
Example:
the same conversion,
with both paths learned before the builder runs,
and the person sees the same verdict about the file.
What it gives up:
a second parameter and a wider diff,
a change the plan does not name,
and this file as its only record.
A yes leaves undecided:
the parameter's shape,
and whether the plan's list of call changes takes it.

Option A:
it keeps asking in this round.
How it works:
nothing changes here.
What it changes for good:
nothing.
Example:
`git monochromatic-git-policy-cli` converting a clone still asks the attributes file through one Git,
and the person sees the same decision as today.
What it gives up:
"a reader never starts Git" holds for the settings path and not for attributes.
A yes leaves undecided:
which step takes it.

Ranking:
B > A,
because B is the only one that stops the conversion builder starting Git,
and it changes no folder's `uses/` list.
A's advantages are that the round stays within the plan's five changes
and that this file is not a change's only record,
which are record-keeping reasons and not a delivery.

### Question 7: whether "Merge red" covers the uses question 4 adds

The owner answered "Merge red,
untangle later" on 2026-11-28,
and the record draws a narrow consequence from it:
"a round that wires a built piece of the ZFS route into a command merges with the findings its wiring adds"
(`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md:152-154`),
with the coordinating session's reading keeping the veto open for any other new use
(lines 162 to 165).
Question 4's options A and B add two uses that are a lock sweep,
not a ZFS wiring,
so under that reading the answer does not reach them,
and a yes to question 4's A or B does not cover merging them red.

Option A (Recommended):
it does not cover them.
How it works:
question 4's A and B are read as needing the untangling before their branch merges,
and option C needs nothing.
What it changes for good:
`main`'s lint stays readable,
so the next round's red finding is new by definition,
and the list of tolerated loops only shrinks.
Example:
a branch that answers question 4's A prints four new findings,
and this answer says it may not merge until they are gone,
which is what puts option C first.
What it gives up:
question 4's A and B wait for an untangling or are not chosen.
A yes leaves undecided:
which of the two uses an untangling moves.

Option B:
it covers them.
How it works:
the answer is read to cover any new use this round adds,
so question 4's A or B merges with the four findings its branch prints,
and the handover's list of red findings takes them.
What it changes for good:
question 4's A or B lands in the round its changes are ready.
Example:
the same branch merges with its four findings,
and the handover's list carries them for every later round to read.
What it gives up:
`main`'s lint stays red on those two pairs,
and every later branch has to be told which findings are known.
A yes leaves undecided:
which file keeps the list,
and whether a later round may close them without another answer.

Ranking:
A > B,
because A delivers a lint a later round can read,
which is what makes a red finding mean something;
B delivers the same code sooner,
which is effort saved and not a delivery.

## What was measured, what was read, and what is inferred

Measured in this worktree at `b6fc11da64`,
each with the command that printed it:

- `ENGINE_FAILURE_EXIT_CODE`:
  52 release lines in 18 files in 9 folders
  (`rg -n ... | wc -l`,
  `rg -l ... | wc -l`,
  `rg -l ... | xargs -n1 dirname | sort -u | wc -l`).
- The ten `ScopeEnvironment` builders
  (`rg -n "ScopeEnvironment::from_variables" -g '*.rs' -g '!*_tests.rs'`),
  and seven release files of `repo_read/` naming `git_system_config`.
- The 27 release functions that return a `GitRequest`,
  and their five folders
  (`rg -n -- "-> GitRequest" ...`).
- The 63 `GitContext` initializers (22 release,
  41 control),
  by the compiler's `E0063` count.
- The five one-shot functions' call sites:
  3 release,
  and 18 control lines the compiler refused
  with the answer type changed.
- `WatchTerms {` literals in controls:
  20;
  `for_class` call lines:
  8,
  of which one is the definition
  and one the internal `Self::for_class`.
- `GitRequest`:
  503 lines of 143 files,
  122 of them release files.
- The allow-list pairs:
  `subvolume -> invocation` at 943 and its `names-group` at 538;
  `subvolume -> foundation` at 942;
  `merge -> invocation` at 820;
  `lock -> transaction` at 805;
  and no `transaction -> lock` line at all.
- The `rust/folder-uses-links` findings:
  12 on the unedited tree,
  16 with either after-stop drawing,
  and 12 with the `push/` sweeper,
  whose two other totals (26 findings either way) are in "How every claim here was checked".
- The 19 release `GitContext` initializers that inherit a field with `..`,
  by a script over every `GitContext {` block,
  and the 15 control lines that call `step_bound`
  (`rg -n "step_bound\(" src/native/transaction/transaction_git_tests.rs`).
- The ten `ScopeEnvironment` builders' folders and the three entries question 3 recounts,
  from the target-tree rows at 605,
  1038 and 1938.
- The four release callers of `ConversionEnvironment::from_variables`
  (`rg -n "ConversionEnvironment::from_variables" src`),
  and the two folders those callers land in (rows 855 and 1229).
- Four `cargo check --locked --offline --all-targets` runs and three linter runs by the revision before this one,
  two compiler runs and two linter runs by this one,
  named in "How every claim here was checked".

Read,
and not measured:

- How long a stop lasts,
  from the two constants that bound its waits,
  and the bound on a watch's drop (section 4).
- No control pins the watcher's sweep:
  the only ledger a watch control passes is `LockLedger::none()`.
- The `merge -> invocation` line's survival (section 8).
- Which target folder each source file lands in,
  from the target-tree rows.
- That `Action` is the only other name `subvolume_command.rs` takes from `invocation` besides the exit code.

Inferred,
and said so where it is used:

- How often a landing's or a reader's step is in a stop at all.
  Nothing measured it,
  and the cases option B can lose are read from the code and shown by no test.
- What the five run-this-next signatures will look like when they hold together;
  nothing compiled them.
- That the exit code can leave `action.rs` without a loop.
  The plan's own item list says it moves down;
  this round did not build it.

## What this proposal does not settle

- `doctor_action`'s future:
  it has no release caller and is published
  (`items_nameable_from_outside_release.txt:2587`),
  so the round either rewrites it with the others or deletes it and its line.
- Which red `rust/folder-uses-links` findings `main` prints today
  (`doc/handover/cli-git-rust-implementation.md` keeps that list);
  this file's line numbers are of `b6fc11da64`,
  and a line added or deleted before the round starts moves them.
- The plan's two further call changes found by the moved-item check
  (`copy_file_exclusive`'s error type and the hint functions of `event_hints`) belong to step 5,
  not this round.
- The owner's other open points for the split (target tree,
  "Open points for the owner") hold steps 7 and after,
  except that reading D or E of the library count decides whether `starting-and-watching-programs` is a library at all.
  Both readings keep it,
  so the after-stop and step-record changes are needed under either.
- What the service's base context answers under question 5's option A,
  and the nineteen inheriting sites that answer by hand;
  a control that builds a landing step and an upkeep step from the service's contexts
  and reads their bounds would settle it,
  and no test ran this round.
- Whether `Finished` keeps this file's field names or section 8's,
  which the round that lands both must settle with one name.

## What round 4 built

Written on 2026-11-28 after the round
and unapproved and non-final like the rest of this file,
so it is to be read with it.
The round's branch is `refactor/git-policy-cli-crate-split-round-4-the-changed-signatures-are-built-as-the-proposals-recommended-options-state`,
which was made from this file's own `main`
and which merged `origin/main` at `ee941c530b`.
Its report is the run's own and is not committed here.

The six changes the coordinating session's picks name are built,
each at the recommended option,
and each as a step of its own:

- question 1,
  `Finished` in `foundation` (`8435949845`);
- question 2,
  the exit code moves (`52efaa695f`);
- question 3,
  every caller of a scope learns the settings path (`51c02db623`);
- question 6,
  the attributes path changes too (`d7d979ebcf`);
- question 5,
  the record rides `GitContext` (`0d05febee1`);
- question 4,
  a `push/` sweeper the caller builds and the watch runs (`09873593af`).

Three placements this file proposed were refused while building,
and the record's governing order decided each of them.

`Finished` went to `foundation` as question 1's option A says.
`ENGINE_FAILURE_EXIT_CODE` went to `foundation::an_engine_failure_exit_code`,
because the plan's item list puts it in the basic tools
and because the target tree's `kinds_of_git_step` is refused by the linter.
That refusal is three uses the allow list cannot record:
`health` and `subvolume` and `worktree_copying` naming `push`.

The step record went to `foundation::current_step_record`,
which is the plan's own "basic tools".
The target tree's `how_long_the_program_waits_for_git_steps` is refused today,
because `push/current_step_record.rs` would land in that folder at step 7
and because the linter reports it as two uses inside a tolerated loop.
Those uses are `worktree_clone_add_route` and `worktree_copying` naming `push`,
and no line of the allow list can record either of them.

With question 6's option B,
`ConversionEnvironment::from_variables` takes both paths,
which are the settings one and the attributes one.
The attributes path alone would leave the builder asking for the settings file.

One cost this file's counts did not hold.
The asker of the settings path now uses the reader's folder,
so `starting_git_and_describing_a_run` names `reading_git_settings_from_files` at step 7.
That is one folder use which this file's question 3 did not count.
The alternative was a second copy of the gate,
and that alternative arrives at the same use.

What this file left undecided is decided as follows.

- `REFUSED_EXIT_CODE` does not move with `ENGINE_FAILURE_EXIT_CODE`,
  and it stays in `subvolume_command`.
- The service's base context answers `nothing()` for the step record.
  The landing's own context answers the landing,
  and `serve_in_a_landing` sets it where it makes the board,
  so the after-commit upkeep keeps its ceiling.
- The folder the sweeper's file lands in at step 7 is not decided here,
  and the file is in `push` until that move.
- The attributes path's parameter shape is two optional paths,
  as question 6's section states.
- `doctor_action` is rewritten with the others and returns `Finished`,
  and its published line stays.
- `Finished` keeps this file's `standard_output` and `standard_error`,
  because section 8's `Finished` is not built in this round.
- A control now covers the watcher's sweep,
  which is `a_step_the_watch_ends_runs_the_action_its_caller_handed_it`.

What the round did not build is one thing.
That is run this next,
which is section 8
and which was no question of this file,
so it is the whole of what remains of step 4.
The nineteen inheriting contexts also have no control of their own yet:
each site answers `nothing()` except the landing's own,
and no control reads the bound of an upkeep step.

## What the round after this one built: run this next

Written on 2026-11-29 after the round
and unapproved and non-final like the rest of this file,
so it is to be read with it.
The round's branch is
`refactor/git-policy-cli-crate-split-run-this-next-the-two-recursions-hand-the-next-command-to-the-top-level`,
made from `main`,
and its own record,
with every pick and every cost,
is `doc/planning/cli-git-crate-split-round-5-run-this-next.md`.
Its report is the run's own and is not committed here.

Section 8 is built,
so the whole of step 4 is,
and both in-process recursions are gone.
The two values section 8 named are one command and one name:

- `foundation::a_command_to_run_next::NextCommand` holds `arguments` and
  `environment`,
  and is what a step hands the top level.
  It is in `foundation` beside `Finished`,
  not in the program folder this file's section 8 named,
  because `src/native/invocation` is a group folder
  whose files are allow-listed one by one.
- `Finished` keeps this file's `standard_output` and `standard_error`,
  so section 8's `code`,
  `stdout` and `stderr` are refused,
  and there is one name.

The push half:
`gated_merge_push` answers a `NextCommand` and plans and runs nothing,
`Reconciling` answers `ReconcileStep` one attempt at a time,
and `stacking_step` carries `StackingState` by value.
The thread,
the channel and `BridgedReconcile` are deleted:
the merge push runs between two steps of the run,
on the caller's own thread and outside the runtime.

The merge half:
`resolving_after`
(`merge_second_pass_worktree::resolve_after`) answers `Resolution`:
nothing,
or the finish the operation is ended by.
`finishing_step` hands up the commit and then the continuation,
each with its own way back.
`coordinated_step` carries the second pass's watch,
the branch as a merge found it,
the tip watch and the rules mark,
and runs,
in this order,
the words of a finish that failed,
the sweep after a merge landed,
and the two after-run steps.
`run_coordinated_forward` is cut at the point its own status is known and
answers `BeforeTheSecondPass`.

The budget is a depth the loop carries,
`FinishingDepth`,
entered when a finish is entered and left when it answers,
and `plan_finish` refuses a spent budget exactly as it did.

The top level runs every command a step hands up in one loop,
with a stack for a handed-up command that stops and hands one up.
`run_nested_process` is deleted,
and `plan_invocation` and that loop are named only from
`src/native/invocation/`.

What no reading settled and this round answered:

- how much of the merge path's own controls assumed a status returned:
  eleven controls read `run_coordinated_forward`'s answer,
  and each now reads `BeforeTheSecondPass`;
  the finish as a whole has no direct control,
  and the twenty-three `binary_word_merge_finish_tests` controls run it through
  the built executable.
- where `run_coordinated_forward` is cut:
  after the command ran and before the second pass reads what it left,
  so the watch and the merge window travel with the step.

The cost this round paid is one file:
the loop cannot live in a folder of its own
(see the round-5 record),
so `entry.rs` holds the planner,
the step vocabulary,
the action each invocation performs,
and the loop,
and its `rust/max-lines` finding counts 627 code lines where it counted 404.

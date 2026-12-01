# Second pass of `monochromatic-mpm-shadow` 0.2.7-alpha.30, read on 2026-11-30

Second pass (same vendor),
not an independent review.

Unapproved and non-final.
A Claude Sonnet reader wrote this for the session that released the version;
the session copied it here from scratch that expires,
with one clause about the reading machine's own folders taken out.
A round that mends a finding writes what it did under that finding's own heading and nowhere else in this file.

A `src/toolchain/runner.rs:<line>` or `runner_tests.rs:<line>` below is a line of the release this pass read.
The round of 2026-11-30 split that file (commit `48aa903362`),
and each part now sits in a file of its own under `src/toolchain/runner/`,
the bounds on a wait in `the_bounds_on_a_wait.rs`,
the request and the shapes an answer comes back in in `the_request_and_what_a_program_answers.rs`,
the ending at a deadline in `ending_a_program_at_its_deadline.rs`,
the wait in `waiting_for_a_program.rs`,
the real runner in `the_runner_that_starts_a_real_program.rs`
and the environment a program is given in `the_environment_a_program_gets.rs`,
each with its controls in the `_tests` file beside it.
No line number below moved with them,
and `runner_tests.rs` no longer exists.

A `src/toolchain/install_support.rs:<line>` or `src/toolchain/managed_losers.rs:<line>` below is a line of the release this pass read.
The round of 2026-12-01 split both files (commit `c104fd55d2`),
and each part now sits in a file of its own:
the failure a run becomes in `install_support/the_failure_a_run_becomes.rs`,
the artifact row of this host in `install_support/the_artifact_row_of_this_host.rs`,
the download the lock checks in `install_support/the_download_a_lock_checks.rs`,
the archive an installer unpacks in `install_support/the_archive_an_installer_unpacks.rs`,
the execute bits of an unpacked file in `install_support/the_execute_bits_of_unpacked_files.rs`,
the shapes a plan is made of in `managed_losers/the_shapes_a_plan_is_made_of.rs`,
where a version's copy sits in `managed_losers/where_a_versions_copy_sits_in_a_root.rs`,
the older copies of a root in `managed_losers/the_older_copies_in_a_root.rs`,
why those copies stay in `managed_losers/why_the_older_copies_stay.rs`,
the plan for one root in `managed_losers/the_plan_for_one_root.rs`,
and whether a removal empties the root in `managed_losers/whether_a_removal_empties_the_root.rs`,
each part re-exported by the file it left.
No line number below moved with them.

## The read as its reader wrote it

Status:
**unapproved and non-final**.
Written by one agent of the same vendor as the code's writers.
It is a second pass,
not an independent review,
and the owner declares completion.
Everything below is from reading code,
tests,
README and records at the two tags.
Nothing was compiled,
no test was run,
and no code of the release under read was run.
Programs run:
`git` (read verbs only),
`mpm-shadow --version` (it answered `mpm-shadow 0.2.7-alpha.28`,
so the installed one is not the release under read),
`findmnt` (to see what is mounted under this home,
for L-6),
`node` (to print the ids and routes of the repository's own lock at the newer tag,
for L-1),
`man` (for M-2) and `date`.
Every finding below is marked "read,
not run" on its last line,
because none of them was reproduced.

Finished at the time given in the last line of this file.

## What was read

- Older tag `monochromatic-mpm-shadow-v0.2.7-alpha.29`:
  commit `9b72bcc12e67a23ae7042b6feba9fb68a61442f6`.
- Newer tag `monochromatic-mpm-shadow-v0.2.7-alpha.30`:
  commit `44357ebd702adaf33083059d6b383c53297b3b63`.
- The change set between them,
  `package/mpm-shadow` only:
  ten first-parent entries,
  one hundred and six files changed.
  Oldest first:
  `7bf0ed6b5b` (deadline for the two read-only rustup questions),
  `5939438fd6` (a lock behind an unreachable folder and an unreadable rustup answer remove nothing),
  `2222a88b53` (test-only names narrowed),
  `70d52f333a` (plan insert modules moved into their own folder),
  `102558c2b3` (`prune --toolchain` removes the version directories of every route that installs one),
  `7c85f16143` (`egrep` and `fgrep` through the shadow,
  arrival marker with two new fields),
  `f9c9ad9609` (the copies check over the whole shared folder),
  `f8b344947e` (a start the kernel refuses as busy is tried again inside a budget),
  `0ca3635369` (`list` reads a rustup-components row),
  `44357ebd70` (the release commit:
  the version string in `Cargo.toml` and `Cargo.lock`,
  nothing else).
- Source files read at the newer tag (with `git show <tag>:<path>`;
  the `In TS you'd write (pseudocode)` blocks,
  which restate the code,
  were skipped on screen):
  `runner.rs`,
  the new `prune_cargo/the_version_directories_under_the_toolchain_root.rs`,
  `prune_cargo/the_prune_itself.rs`,
  `prune_cargo/what_the_known_locks_name.rs`,
  `worktrees/the_machine_wide_lock_that_is_not_there.rs`,
  `worktrees/the_locks_this_tool_has_read.rs`,
  `worktrees/the_mounts_this_process_sees.rs`,
  `worktrees/the_state_of_a_lock_that_cannot_be_read.rs`,
  `worktrees.rs` (diff and `known_locks`),
  `shadow_identity/arrival_marker.rs`,
  `start_retry.rs`,
  `observe/what_a_rustup_components_row_holds.rs`,
  `sync/the_parts_step.rs`,
  `install_rust_android/the_parts_a_rust_toolchain_lacks.rs`,
  `manager_installs/the_plan/the_notice_about_a_question_that_could_not_be_read.rs`,
  `tests/shadow_identity_copies.rs`,
  `tests/retry_lines/read_from_a_message.rs`.
  The other changed source files were read as diffs against the older tag:
  `context.rs`,
  `install_support.rs`,
  `install_bin.rs`,
  `install_cargo.rs`,
  `install_managers.rs`,
  `managed_losers.rs`,
  `old_copies.rs`,
  `old_copy_places.rs`,
  `exposure.rs`,
  `exposure/the_postinstall_steps.rs`,
  `observe.rs`,
  `observe/what_a_program_prints.rs`,
  `status_cmd.rs`,
  `sync_report_text.rs`,
  `sync.rs`,
  `sync/*`,
  `update/the_update_itself.rs`,
  `load.rs`,
  `scope.rs`,
  `mod.rs`,
  `shim.rs`,
  `cli.rs`,
  `lib.rs`,
  `shadow_identity.rs`,
  `start_failure/cause_and_remedy.rs`,
  `launcher/starting_it.rs`,
  `fakes/the_fake_runner.rs`,
  `manager_installs/*` and `prune_cargo/the_prune_command.rs`.
  The visibility-only diffs of the narrowing and the module move were read line by line.
  The test-file diffs were read only where a finding rests on them (see "Not verified").
- The README passages each change touches,
  and the record of the alpha.29 read in `package/mpm-shadow/cli/doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md`,
  section "The alpha.29 read".
- There is no `SPEC.md` for this package:
  `package/mpm-shadow/` holds only `cli/`,
  and no `SPEC.md` was ever added there (checked at both tags and in history).
  The only specification a reader has is `package/mpm-shadow/cli/README.md` and the files in its `doc/`.
  The two `SPEC.md` mentions in the source point at `package/git-policy/cli/SPEC.md`,
  which is another package and was not read.

## Findings by rank

No high findings.
Four medium.
Nine low.

### Medium

#### M-1: the new version-directory prune lists the tool folders after the locks are read, which the README says no concurrent install can hit

Where,
at the newer tag:

- `package/mpm-shadow/cli/src/toolchain/prune_cargo/the_prune_itself.rs:204` says "the versions installed now are listed before any lock is read",
  and line 207 does that for the cargo walk (`present_versions`),
  line 212 then reads the locks (`known_locks`).
- The same function calls `prune_version_directories` at line 364,
  after the locks,
  after the cargo deletions and after `prune_archives`.
- `prune_cargo/the_version_directories_under_the_toolchain_root.rs:228` lists the tool folders (`tool_directories(&scope.toolchain_root)?`) and line 270 lists each folder's versions (`version_names`),
  both after the lock snapshot.
- `README.md:2731` to `2733`:
  "A version that arrives after the installed versions are listed,
  which is any concurrent install,
  is never in the plan at all."

Input and state:
a worktree B whose lock names `zig` at one version runs `update` and `install` for a newer `zig` after this prune read the locks and before it reaches the walk.
The new copy is finished (marker and first program),
no lock in the snapshot names it,
and the copy is not hidden.
`the_copy_finished` is true and `fs::remove_dir_all(&path)` (line 297) removes it.
B's install reported success and its links now dangle until the next install puts the copy back.
The window runs from the lock read to the walk and includes the `remove_dir_all` of every cargo and archive version this run deletes first,
so it is as long as those deletions take.
For the cargo walk the code and the README close the "version that arrives after the listing" window;
for the four new routes they do not,
and the README sentence at 2731 to 2733 is now false for them.
`README.md:2726` to `2730` already concedes the neighbouring case (a lock another command replaces between this run's read and its deletions,
so the plan can delete a version the newer lock names,
and "the next `install` puts the version back");
this finding is narrower than that.
The concession covers a version that was already on disk when the run listed.
The sentence at 2731 to 2733,
and the comment at `the_prune_itself.rs:204` to `206`,
cover a version that arrives after the listing,
and listing first is what makes that true for cargo;
the new walk gives up that guarantee without saying so.
The new bullet at `README.md:2679` to `2695` says a copy is judged "only once its own finish shows",
which protects an install still running,
not one that finished after the snapshot.

Mend:
list the tool folders and their versions before reading the locks (as line 207 does for cargo) and hand that listing to the walk,
or say in the README that these routes lack that guarantee.
Likelihood is low (a lock write and a finished install inside one prune) and the cost is one reinstall,
so this is medium for a documented guarantee dropped on a deletion path,
not for the harm.

Read,
not run.

What this round did,
on branch `fix/mpm-shadow-cli-prune-toolchain-removes-a-version-directory-only-when-it-can-show-no-lock-names-it`
(commit `95e9270c0b`):
confirmed,
from the source at the release and here.
`prune_toolchain` listed the `cargo` versions before the locks,
and then called `prune_version_directories`,
which listed the tool directories with `tool_directories` and each folder's versions with `version_names`
after `named_by_all` had read them,
so a copy another install finished inside that window was judged by a snapshot that could not name it.

The mend is the read's first suggestion.
`listed_version_directories` in `the_version_directories_under_the_toolchain_root.rs` lists every tool directory
and the version directories each of them holds,
and `prune_toolchain` calls it directly after `present_versions`,
before `known_locks`.
Both passes that walk those directories judge that one listing,
so neither lists the root a second time,
and the sentence the README states is now true for the four routes as it already was for `cargo`.

The control is `a_copy_that_arrives_while_the_locks_are_read_is_not_in_the_plan`
in `the_version_directories_under_the_toolchain_root_tests.rs`.
The fake runner's effect on the `git worktree list` request plants a finished `archive` copy of a version
no lock names,
which is the read this run makes after its listing and before its deletions,
and the control asks that the plan name no path and that the copy stand.
With the listing moved back below the locks,
which is the guard taken out,
the plan names that copy and the control fails;
with the mend it passes.

What it does not close:
the listing is still a snapshot,
so a version this run lists and another command then replaces or removes is judged as it was listed,
and a copy that arrives after the listing is never judged,
which is the safe direction the README states.

#### M-2: after a deadline the runner waits for the killed program with no bound, so a hung read can still hang the run, silently

Where:
`package/mpm-shadow/cli/src/toolchain/runner.rs:768` and `:778`:

```text
let _ = child.kill();
...
let status: ExitStatus = child.wait()?;
```

State:
`rustup which ...` or `rustup component list ...` blocked in a call that does not return,
on a file system that has stalled (the cause the code's own text names:
"a toolchain folder on a network file system",
`runner.rs:298`;
a failing disk or a hung user-space file system are others).
What I can show from here:
`child.wait()` has no bound,
and nothing is printed while it waits,
because the 2 s notice is never reached (the deadline,
0.5 s,
is smaller) and `end_the_program_at_its_deadline` prints nothing itself.
What I am recalling and did not verify:
a process in uninterruptible sleep (`D` in `ps`,
"Waiting in uninterruptible disk sleep" in `proc_pid_stat(5)`,
both of which I read) does not die on `SIGKILL` until the call it is in returns,
and a wait that the kernel marks killable (the usual hard NFS wait) does.
`signal(7)` as installed here does not say either;
the claim is kernel knowledge,
not something this read checked.
So the unbounded `wait()` is certain from the code,
and whether a real stall reaches it depends on the stall.
The property the README states at `README.md:802` to `813` and the doc comment at `runner.rs:409` to `410` ("an unattended run cannot hang on the two read-only `rustup` questions") holds for a program that dies on `SIGKILL`.
The package's text never considers a program that does not (a search of `package/mpm-shadow` for "uninterruptible",
"killable" and "unkillable" finds nothing).
I kept this at medium because the bound is the feature's whole point;
if the stall is only the killable kind it drops to low.

Mend:
after `kill`,
poll `try_wait` for a short second bound,
then give up on reaping,
return the deadline failure with a clause saying the program could not be ended and is still running,
and leave the reader threads detached (they already are).
Ending the program this way costs a zombie or a stuck process that the failure sentence names,
which is better than a silent wait.

Read,
not run.

What the round of 2026-11-30 did with it,
in commit `c5628f5c87`.

Confirmed,
and mended.
What the reader could only recall is now established from the kernel's own documentation,
and the passages are in `doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`.
`signal(7)` (man-pages 6.20) says a pending signal is acted on at "a transition from kernel-mode to user-mode execution",
so a program inside an uninterrupted kernel call makes no such transition and its `SIGKILL` stays pending;
the same page says `SIGKILL` "cannot be caught,
blocked,
or ignored",
which is about being blockable and not about being acted on.
`Documentation/scheduler/completion.rst` states the difference the code depends on:
the plain wait "is to wait without a timeout and to mark the task as uninterruptible",
while the `_killable` variant "will return -ERESTARTSYS if it is interrupted";
and `proc_pid_stat(5)` names that state `D`,
"Waiting in uninterruptible disk sleep".

The code:
`end_the_program_at_its_deadline` no longer calls `child.wait()`.
It sends the stop and then asks the system whether the program has gone,
for at most `THE_BOUND_ON_ENDING_A_PROGRAM` (100 ms),
and answers one of two states it could not tell apart before:
the program was stopped within the bound,
or it was still there when the bound ran out.
The answer carries a state rather than an `Option`,
so "no deadline ended it,
but a stop it did not answer" cannot be built,
and a program that was never reported gone carries the death by `SIGKILL` as its status,
which is a failure in every caller.

The sentence a person reads in that second state says the program was still there
however many seconds after the command asked it to end,
that a program the kernel is holding inside a call acts on no signal until that call returns,
and that it may still be in the process table and ends when that call does.

The bound:
100 ms is 17 times the slowest of 1,200 stops measured on 2026-11-30
(medians 0.1830 ms and 0.1903 ms,
slowest samples 4.5965 ms and 5.8619 ms),
and it is below the question's own 0.5 s deadline,
so an ended question costs under 0.6 s and names what it is doing.

The controls:
`a_program_the_stop_ends_is_reported_stopped_within_the_bound`,
`a_program_the_stop_does_not_end_is_reported_after_the_bound_and_never_waited_for`,
`the_bound_on_ending_a_program_is_far_above_the_stops_measured`
and `the_deadline_sentence_says_whether_the_stop_was_answered`.
With the shipped `child.wait()` put back in place,
in a scratch copy of the crate,
the second one fails with `StoppedAtTheDeadline(199.99991ms)`,
which is the old wait returning a status for a program that was never reported gone.

What was not reproduced,
and why it is a property of this machine:
a program the kernel really holds.
This round may write only to ZFS,
which no block-layer throttle of a scope or container reaches;
the one block-device-backed filesystem is outside the folders a run may write to
and the raw device is not readable by this account;
and a FUSE request wait,
which is reachable,
is `wait_event_killable` in `fs/fuse/dev.c`,
so a `SIGKILL` would end that stand-in instead of leaving it held.
The record above states this rather than implying a run it did not make.

#### M-3: the README still says a shadow started by a shadow always stops, and `mpm`'s shim no longer does

Where:
`package/mpm-shadow/cli/src/shim.rs:485` stops only when `arrival_stop(&arrival, SHADOWED_NAME)` answers a reason (same tool name,
eight starts,
or a marker that names no tool).
`README.md:3555` to `3556` ("A shadow never starts a shadow of any version as its real tool"),
`3596` to `3599` ("was started by a shadow:
it does nothing,
prints one line and exits with status 2") and `3608` to `3610` ("a shadow that a shadow started stops at once") were not touched by the change;
none of the README's changed hunks reach those lines,
and a search of the README for `hop`,
`egrep` and `fgrep` finds nothing.

State:
a script of another shadow's tool that runs `mpm` (the marker then holds that tool's name and a count below eight) now runs the `mpm` shim,
where alpha.29 stopped with exit 2.
The change is deliberate and bounded (see "Sound" below),
so the code is not at fault;
the README states the old contract as current and points the reader to the other package's README for "the full description".

Mend:
change the three README passages to the new rule (stop on the same name,
on eight starts,
or on a marker that names no tool) and say what an installed older shadow does with the new marker (see "What alpha.30 does to someone on alpha.29").

Read,
not run.

What this round did about M-3,
by one Pi agent on DeepSeek (the same vendor as this file),
2026-11-30.
Unapproved and non-final:
the owner declares completion.
No code changed.

Confirmed in two of the three passages it names,
refuted in the third.
The two false passages are `README.md:3596` to `3599` and `README.md:3608` to `3610` as this read left them.
The sentence it cites at `README.md:3555` to `3556` holds and was left alone.

What decides each sentence:

- `src/shim.rs` `run_shim` asks `arrival_at_this_process()` and then `arrival_stop` before it looks `mpm` up,
  and returns `ARRIVAL_EXIT_CODE` (2) when that answers a reason.
- `src/shadow_identity/arrival_marker.rs` `arrival_stop` answers `NoToolName` when the marker carries no `tool` field,
  `SameTool` when that field is the name this shadow runs as,
  and `TooManyHops` when `arrival.hops.unwrap_or(0) >= MAX_ARRIVAL_HOPS`,
  which is 8;
  it answers nothing in every other state and the shim runs.
  `mark_start` writes `hop=<the count it inherited plus one>`
  and `tool=<the name that start looked up>` at the end of the marker.

The runs that decide the outcome (release build of this branch,
`mpm-shadow --version` answering `mpm-shadow 0.2.7-alpha.30`;
the installed shadow is `mpm-shadow 0.2.7-alpha.28`).
Every arm ran in a throwaway `HOME` with its own `XDG_*` roots and `CARGO_HOME`,
with a link named `mpm` to the shadow under test first on `PATH` and a stand-in real `mpm` after it
that prints its own words and the marker it was handed and exits 7.
Three rounds of every arm gave the same statuses.

- The marker the tool itself writes,
  captured from the program it starts:
  `spawn <pid> <birth> monochromatic-mpm-shadow 0.2.7-alpha.30 hop=1 tool=mpm`.
- A marker naming `mpm` at `hop=1`,
  `spawn`:
  stopped,
  exit status 2,
  "leads back to this shadow under the same name".
- A marker naming `egrep` at `hop=1`,
  `exec` (the mode GNU's `/usr/bin/egrep` leaves when its last line is `exec grep`):
  the shadow ran;
  the stand-in printed `stand-in real mpm ran with words: xyzzy --some-flag`,
  was handed `hop=2 tool=mpm`,
  and the status was 7,
  the stand-in's own.
  This is the arm the sentence at `3596` to `3599` forbids and the new text allows.
- The same marker at `hop=8` and at `hop=9`:
  stopped,
  exit status 2,
  "changed names as many times as one chain of starts may".
- The marker naming no tool,
  with no `hop` and no `tool` field:
  stopped,
  exit status 2,
  and the line names the starter as an older release whose marker does not say which name it looked up.
- An installed `0.2.7-alpha.28` shadow given the `exec` marker naming `egrep` at `hop=1`:
  stopped,
  exit status 2,
  and its one line names the starter `monochromatic-mpm-shadow 0.2.7-alpha.30 hop=1 tool=egrep (process <pid>)`.
  That is what this read's "What alpha.30 does to someone on alpha.29" said from `alpha.29`'s `parse_arrival`;
  here it is the installed binary's own line.
  The same shadow given the older shape stops too.

Why the third passage is refuted:
`README.md:3555` to `3556` says a shadow never starts a shadow of any version as its real tool.
That is the lookup's and the start's rule,
not the arrival rule's,
and this release did not change it:
`lookup_in_path` (`src/real_binary.rs`) passes over a candidate that carries the identity text
or a launcher record that leads to one,
and `vet` (`src/shadow_identity/vetted_program.rs`) refuses the chosen file when it carries that text.
The `egrep` arm above starts a script,
not a shadow:
the `mpm` shim looked its real `mpm` up and started a program without the identity text,
which then handed the name on.
So the sentence needed no change.

The control:
a script of this round's own asks every README and record sentence these two findings decide.
On the text as this read left it,
14 of its claims fail,
every one of them a sentence this round wrote;
on the text after this round every claim holds.
With one written sentence taken out of a copy of the README,
the one claim that sentence answers fails and no other,
so the control is not satisfied by prose that only looks right.

What changed in `README.md` (the numbers are the file's own after this round,
and this round's commit is the exact text):

- `README.md:3651` and the lines after it,
  the passage this read cites at `3596` to `3599`:
  it now says the shadow stops in three states,
  names which tool the marker holds and how many starts its chain has made,
  names the script that hands another name through and the real program that then runs,
  and says what an installed older release does with the new marker.
- `README.md:3684` and the lines after it,
  the passage this read cites at `3608` to `3610`:
  it now says the arrival rule stops the same name at once,
  and that the nesting count bounds what that rule lets through,
  which a chain that changes its name at every start reaches at the count's fourth level.
- `package/search-shadow/cli/README.md` needed no change:
  its "Never starts a shadow" section already states this rule,
  its `egrep` and `fgrep` subsection included,
  and this round read both against the source above.

#### M-4: the README calls the one state the lock rule cannot close "the state before anyone ran `--global`", and the record says the README names it

Where:
`README.md:2640` to `2641`:
"Anything else is the state before anyone ran `--global`.
That lock names nothing."
The record says the opposite of what the README holds.
`doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md:4842` to `4850` describes a state "this rule cannot close" (a mount point whose file system is away,
whose folder something wrote into while it was away,
on an account whose record has never named the lock,
so the folder holds entries and the table does not name it),
says "The README names that state and the answer that would close it",
and says that answer "is a register of mounts".
I read the README passages on the known locks (`README.md:2583` to `2745` and `2905` to `3040`) and searched it for "register",
"fstab",
"wrote into",
"never read the lock there" and every use of "mount":
the mount-point states it names are the empty folder (line 2637) and the worktree slots (lines 2934 to 2963),
and no passage names a non-empty,
unmounted,
unrecorded folder.

State:
that state reaches `the_word_for_a_machine_wide_lock_that_is_not_there` (`worktrees/the_machine_wide_lock_that_is_not_there.rs:262`) with a folder that exists,
is not in the table,
has no recorded lock below it and is not empty;
the function answers `None` (line 413),
`known_locks` adds nothing,
and `install`,
`prune --managers` and `prune --toolchain` remove what only the machine-wide lock named.
That is the same removal F1 reported,
now reachable only on an account that has not yet run a writing verb with the lock reachable,
or one whose record was deleted;
and the README tells the person it is the harmless state.
A person who reads the README to decide whether to trust this rule is told the open state does not exist.

Mend:
add the state and the record's own answer to the README next to line 2640,
and correct the sentence in the record.
The mend does not change code,
and the alternative the record rejects (a register of mounts) stays a choice for the owner.

Read,
not run.

What the round that answered this found and did
(2026-11-30T18:52:51-05:00,
the committer time of `59e3aced01`,
the commit that carries this paragraph;
unapproved and non-final):

**Held**,
both halves,
and the source is the two files this finding names:
the README at the commit this round's branch was made from holds exactly the two sentences quoted above,
and the F1 section of `doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md` says what this finding
quotes of it.
The line numbers this finding names have moved down since,
by this round's note,
which sits above them.
The control is one command per marker,
on that README and on this branch's,
run before the passage was written into the branch:

- `grep --count --fixed-strings 'register of mounts'`:
  0 on the commit this branch was made from,
  0 on `origin/main`,
  and 2 on this branch's.
- `grep --count --fixed-strings 'state this rule cannot close'`:
  0 on the commit this branch was made from,
  0 on `origin/main`,
  and 1 on this branch's.
- `grep --count --fixed-strings 'wrote into while it was away'`:
  0 on the commit this branch was made from,
  0 on `origin/main`,
  and 1 on this branch's.

A count of 0 is this finding red and a count above 0 is it green.
The log is `readme-open-state-control.log` in the folder this round kept,
which expires a day after its last change;
it names the two commits it read (`54e9af49f8` and `92a989421f`),
and their READMEs are the same file in that respect.

The mend is the README's known-locks bullet,
which now says,
after the sentence this finding quotes,
which state reads as that harmless one and is not,
which account meets it,
what a person in it loses,
in the README's own words,
"A checkout's `install` and its two `prune` verbs then remove the installs only that lock asks for,
with nothing in the output to tell the two states apart",
and that the answer which would close it is a register of mounts,
with the reason this tool keeps none:
what it keeps is the record of the locks it has read or written,
which names a lock only where a run recorded one.
It says the choice is the owner's and that no release keeps such a register,
so the register stays described and unbuilt here,
as the brief for this round asked.
No code changed for this finding.

The record's sentence is corrected in place at its own lines,
which now say that the section claimed the README named that state and that the README did not,
and name the round that mended it;
the record's own list of the states is left as the alpha.29 round wrote it,
and the sentence that describes the state this rule cannot close keeps its own words.

### Low

#### L-1: a tool whose id is rewritten into its folder name is never judged, and the "nothing to delete" line then says every version is named

Where:
`the_version_directories_under_the_toolchain_root.rs:257`:

```text
if copies.is_some_and(|found| return found.ids.iter().any(|id| return id != &name)) {
```

The comment (lines 247 to 250) and `README.md:2691` to `2693` say the guard is for a folder two different ids share.
The condition is true for one id as well whenever `install_dir_name` rewrites it (`:`,
`/`,
`@` become `-`),
because the id then differs from the folder name.
This repository's own lock has such a row on the `archive` route:
`conda:bubblewrap` (checked in `toolchain.lock.json` at the newer tag;
the `cargo:monochromatic-*` ids on the same route are this repository's own release archives and `published_here` skips them at line 231).
When its version moves,
the old version directory is never removed while any lock names the tool,
which defeats the aim of issue 6695 for it.
The only control of the guard (`a_directory_name_two_different_tool_ids_share_is_not_judged`,
test file line 539) uses two ids and does not pin the single-id case.
`the_prune_command.rs:119` then prints "nothing to delete under ...:
every cargo version and every tool version there is named by a known lock",
which is false for the kept old version.

This errs toward keeping,
so it loses nothing.
Mend:
test `found.ids.len() > 1`,
add a control for one rewritten id,
and make the empty-run line say that unjudged copies may remain.

Read,
not run.

What this round did (commits `95e9270c0b` and `705faba03b`):
confirmed.
The guard read `found.ids.iter().any(|id| return id != &name)`,
which is true for one id as well whenever `install_dir_name` rewrites it,
and this repository's own `toolchain.lock.json` has such a row on the `archive` route,
`conda:bubblewrap` at `0.13.1`,
whose directory is `conda-bubblewrap`.
The folder was therefore never judged,
so every version of it that no lock named stayed for ever.

The walk now skips a directory only when more than one id becomes its name,
which is the case the guard was written for,
and a directory whose one id is spelled differently is judged like any other.
`a_tool_directory_whose_one_id_is_spelled_differently_is_judged` is the control the read asked for:
a lock names `conda:bubblewrap` at `0.12.0` and a copy of `0.11.0` stands in `conda-bubblewrap`,
and the control asks that the `0.11.0` copy go.
With the old guard put back it fails,
and with the mend it passes.

The empty-run line no longer says that every version there is named by a known lock,
which was false for four states:
a copy whose install has not finished,
a directory whose name two tool ids share or that this build would spell differently,
a directory a row of a route this build does not know names,
and the newest finished version of a tool this repository publishes.
It now says that the run found no version it may delete,
and names the copies it keeps,
including a version an install finished after the listing.
`an_empty_prune_result_names_the_copies_it_may_not_judge` in `tests/toolchain.rs` runs the verb on a folder
that holds a copy no lock names and a directory this run does not judge,
and fails on the old sentence.

#### L-2: the "finished" shapes are looser than the README and the tests say

Where:
`the_version_directories_under_the_toolchain_root.rs:131` to `192`,
`the_copy_finished`.

- A copy with no completion marker is still judged by the Go shape (lines 179 to 190):
  a `bin` folder holding any executable counts as finished when no lock names the tool.
  An `archive` or `cargo-git` copy that an earlier release unpacked in place,
  or that a kill cut short after `tar` wrote an executable,
  usually has `bin/`;
  it is then removed,
  while `README.md:2686` to `2688` says a copy is judged only once its marker and program show,
  and the test comment at test line 504 to 506 says such a copy "stays".
  The control (`a_cut_short_archive`,
  test line 512) is a folder with only `lib/`,
  so it never meets this shape.
- An Android copy whose tool no lock names counts as finished once `cmdline-tools/<version>/bin` holds any executable (lines 159 to 162),
  which is true right after the unzip,
  before `android sdk install` has run its packages.
  The source comment at lines 151 to 153 says that moment is the one still running.
  With a lock naming the tool the declared programs are required (lines 164 to 168),
  so this is only the no-lock state.
  The test helper's own doc (test lines 119 to 127) says a finished copy "has to hold the programs the packages put there",
  and the code does not require it.

State that shows it:
only a version no known lock names,
so the removal is of a copy nothing asks for;
the harm is a copy an unknown install is still writing.
Mend:
require the marker for any copy that has a `bin` folder and a `cmdline-tools` folder only on the route shapes that write no marker,
or say in the README which shapes are judged without one.

Read,
not run.

What this round did (commits `95e9270c0b` and `705faba03b`):
confirmed in both halves,
and mended in the code,
with the README made to say what the code does.

First half.
`the_copy_finished` fell through from the marker branch to the Go shape for any copy holding a `bin` directory,
so a tree an earlier release unpacked in place,
which carries the archive's files and no completion marker,
was read as a finished Go install and removed.
The Go shape now asks `holds_only_the_go_bin` first:
the copy must hold nothing but the `bin` directory,
which is the whole of what that route leaves,
because the `archive` and `cargo-git` routes build under a hidden name and rename a marked copy into the
version's name.
`an_archive_copy_an_earlier_release_unpacked_in_place_is_not_judged` is the control:
a copy with `bin/uv` and a `lib` directory and no marker stays,
it was removed before the mend,
and it is removed again with `holds_only_the_go_bin` taken out of the walk.
The cost is the read's own point in the other direction:
a copy an earlier release unpacked in place,
whose row has left every known lock,
now stays until a person deletes it.
The README says so.

Second half.
An Android copy was judged finished by an executable in `cmdline-tools/<version>/bin`,
which is the state right after the unpacking and before `android sdk install` runs,
so the walk could remove a copy an install was still writing.
The first repair I wrote kept such a copy only when no lock declared a program for it,
and let a declared program stand for the end of the package step.
That is still not a proof,
for the reason this package's own README gives:
a package step that failed after `platform-tools` landed declares nothing that shows it,
so every declared program can be there while the step runs.
So no shape judges a copy of this route at all:
`the_copy_finished` answers "not finished" for any copy holding `cmdline-tools/<version>`,
and a person deletes such a version directory by hand once no install uses that tool.
`an_android_copy_with_every_declared_program_is_still_left_alone` is the control for the harder half,
and `an_android_copy_no_known_lock_names_is_left_alone` for the state with no row;
the copy was removed before the mend and is removed again with the Android guard taken out.
`tests/toolchain.rs` covers the boundary for the other two routes,
and asserts that a planted Android copy of the same state stands.

What this lets go is issue 6695's third route:
an Android copy whose row has left every lock is never removed by this verb,
where the first repair would have removed the ones with a declared program present.
That is a keep on a path that deletes,
and it is the whole of what the read's own evidence allows.

The way not taken:
the `android-sdk` route could write a completion marker after `android sdk install` exits 0,
as the `cargo-git` route does,
and the walk would then judge a copy by that marker,
which gives the cleanup back.
Two costs go with it,
and this round puts the choice to the owner:
it adds a file to what an install writes on a route no finding names,
and `observe_android_sdk` would have to read that same marker,
or `list` and `prune` would judge a copy differently,
which is the drift `cargo_git.rs` refuses for its own route.
That decision is the owner's,
and a later round records the answer where the reads' answers go,
`doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md`.

#### L-3: a failed listing of the toolchain root after earlier deletions names neither what was already removed nor the pass that failed

Where:
`the_version_directories_under_the_toolchain_root.rs:228` propagates `tool_directories(...)?` without `after_removing`,
and the error text built at `the_prune_itself.rs:120` to `123` says "cannot list <root> for the hidden installs it holds".
`prune_toolchain` has already removed cargo and archive versions by then (lines 332 to 363),
and `run_prune_command` prints an `Err` as `mpm-shadow: <message>` and nothing else (`the_prune_command.rs:131` to `134`),
so the removed paths reach a person only through `after_removing`.
The sibling pass at `the_hidden_installs_it_names.rs:257` wraps its other errors with `after_removing`;
this call,
and its own call at line 255,
do not.
A root that can be searched but not listed (the cargo walk needs only search permission on it) gives a failure that says nothing was said about the earlier removals and names "hidden installs" as the cause.
The failure messages that do go through `after_removing` end "nothing was deleted" or "already removed: <paths>",
so a person reading this one has no way to tell which of the two is true.
Mend:
wrap the call in `after_removing(error, removed)` and make the message name the folder and the pass.

Read,
not run.

What this round did (commit `95e9270c0b`):
confirmed.
The listing of the toolchain root built its failure in `tool_directories`,
whose words named "the hidden installs it holds" whichever pass had asked,
and the walk called it without `after_removing`,
so a person read neither which pass stopped nor whether anything had been deleted.

`tool_directories` now takes the words its failure ends with,
and each caller passes its own pass:
the walk passes "the version directories the other routes install into",
and the hidden-installs pass judges the listing the run took before the locks,
so it no longer lists the root itself and cannot fail there after a removal.
The listing the walk uses goes through `after_removing`,
which with the order M-1 gives it happens before any deletion and therefore says "nothing was deleted".

The control is `a_root_that_cannot_be_listed_says_nothing_was_deleted_and_which_pass_needed_it`:
a toolchain root with mode `0o300` can be searched but not listed,
the cargo scan reaches through it and the copy planted below is one only the archive rule of a named
release archive would judge,
so the listing is the first read that fails,
and the run must fail with a sentence that names the folder,
the pass,
and that nothing was deleted.
With the `after_removing` wrap taken out the control fails,
because the sentence ends at the errno.

#### L-4: a lock row whose route this build does not know is read as naming nothing, in a deletion command

Where:
`prune_cargo/what_the_known_locks_name.rs:258` to `267` (`Route::parse` fails,
then `continue`).
The comment says such a route "installs no version directory at this place",
which a build cannot know about a route a newer release added.
Mixed releases do meet in one toolchain root (the README has an older-lock warning for that reason).
If a later route uses the same `<root>/<id>/<version>` layout and writes a marker,
an alpha.30 prune in another worktree removes its versions.
Today there is no such route,
so this is a forward-compatibility gap.
Mend:
keep the folder an unknown-route row names (add its id with no versions and let the walk skip a folder that has a known-unjudgeable id),
or refuse as the cargo reader does for a row with no version.

Read,
not run.

What this round did (commit `95e9270c0b`):
confirmed as a gap this build cannot close by reading the row.
`named_copies` skipped a row whose `route` text this build cannot parse,
and a skip is the reading the walk deletes on.

The mend is the read's first suggestion.
`named_copies` returns the directory name of every row whose route is spelled and unknown,
one id to one directory name,
alongside the copies it names;
`NamedByTheLocks` carries that set as `unknown_route_directories`,
and the walk skips a directory it holds before it judges any version inside it.

The control is `a_row_of_a_route_this_build_does_not_know_keeps_its_directory`:
a lock names one tool on a route no build has,
and a finished Go-shaped copy of a version that row does not name stands under the directory it becomes.
The control asks for an empty plan and a copy that stands;
with the guard taken out the copy goes.

What it does not do:
it keeps the whole directory,
so a future route that installs somewhere else still costs that one directory a keep until a build that knows
the route judges it,
which errs toward keeping on a path that deletes.
It also leaves the row without any `route` text as it was,
because that is no route rather than a route this build does not know,
and such a row is not one this tool writes.

#### L-5: the deadline sentence says "a measurement on this machine" on every machine

Where:
`install_support.rs:218` to `224` (`the_deadline_failure`),
also the README block at `README.md:807`.
The measurement was taken on the writer's machine.
A person who sees "about 14 times the slowest of 1,200 ordinary answers these two questions gave in a measurement on this machine" reads it as a fact about their own machine,
which is the opposite of what the sentence needs to teach (their machine may be slower).
Mend:
say "in a measurement on the machine this tool was built on" or name the record.

Read,
not run.

What the round of 2026-11-30 did with it,
in commit `aef38a5fd8`.

Confirmed,
and mended.
The sentence now says the measurement was taken "for this release,
on one machine,
on 2026-11-30",
and adds that a machine whose ordinary answers are slower than that one's gets less room than the 14 times.
The reader's own alternative,
"the machine this tool was built on",
was not taken:
the release is built on a runner,
so that would have named a machine the measurement never ran on.
The control `the_readme_quotes_the_sentence_the_deadline_really_prints` reads `README.md`
and holds it to the sentence this code builds,
word for word,
and asserts the words "a measurement on this machine" are gone;
it was red before the words changed and green after.

#### L-6: a mount that the table names is checked before the record of locks read or written, so a mounted ancestor can hide a removed folder

Where:
`worktrees/the_machine_wide_lock_that_is_not_there.rs:324` to `329` returns "names nothing" when the deepest existing folder is a mount point,
before the record is consulted (lines 346 to 393).
The deepest existing folder is the first ancestor of the lock path that exists,
not the lock's own folder.
State:
`~/.config` is its own mount (a state the reader did not find on the machine it read from),
`~/.config/monochromatic-dev` is missing,
and the record names the lock below it.
The folder `~/.config` is in the mount table,
so the rule answers "a file system is mounted there now and holds no lock" and the machine-wide lock's installs are removed,
although the record knows a lock was read below that folder.
The README order (`README.md:2629` to `2640`) matches the code,
so this is a design edge,
not a divergence.
The control `a_folder_the_record_names_is_a_mount_point_whose_file_system_is_away` (`the_machine_wide_lock_that_is_not_there_tests.rs:194` to `230`) pins "the table names the folder,
so no keep" with the table naming the lock's own folder;
the case where the table names a folder above it is not covered by a control.
Mend:
consult the record first when the mounted folder is above the lock's own folder;
the cost is a keep that a person ends by deleting one record line,
which the line already tells them how to do.

Read,
not run.

What the round that answered this found and did
(2026-11-30T18:52:51-05:00,
the committer time of `59e3aced01`,
the commit that carries this paragraph;
unapproved and non-final):

**Held**,
and mended the way the mend above names.
The source:
in `worktrees/the_machine_wide_lock_that_is_not_there.rs` at the commit this round's branch was made from,
the mount table's answer is given before the record is read,
so a folder the table names ends the question,
and the lock is read as naming nothing.
The folder that answer is about is the deepest ancestor of the lock path that exists,
not the lock's own folder.
The control that pins the table's answer where it stands,
`a_folder_the_record_names_is_a_mount_point_whose_file_system_is_away`,
plants the table naming the lock's own folder only,
so no control covered a table that names a folder above it.

The control added for this finding is in the same test file
(`a_mount_point_above_the_locks_own_folder_does_not_hide_a_lock_the_record_names`),
and it plants this state:
the fixture writes the machine-wide lock,
records the read,
removes the tool's own config area,
and hands the rule a mount table that names `XDG_CONFIG_HOME`,
which is then the deepest folder above the lock that is there.
Red on this branch before the change:
the test ended at the keep it expects,
with the message
```text
a mount point above the lock's own folder does not hide a lock the record names
```
from the `.expect` that asks for it,
and `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1113 filtered out`.
Green after it:
`Summary [   0.063s] 13 tests run: 13 passed, 1220 skipped`.
The guard is shown failing with the guard taken out:
with the mount table's answer put back before the record,
and every other line of the change left in place,
the same test fails at the same `.expect`
(`the_machine_wide_lock_that_is_not_there_tests.rs:281`),
and the run is `Summary [   0.032s] 6/13 tests run: 5 passed, 1 failed, 1220 skipped`.
The three logs are in the folder this round kept,
named `red-l6-control-before-the-code-change.log`,
`green-l6-control-after-the-code-change.log` and `red-l6-guard-taken-out.log`.

The mend:
the rule asks the record of locks read or written before the mount table's answer for a folder above the lock's own
folder,
and keeps the table's answer standing for the lock's own folder,
which is what the alpha.29 control pins.
The line a person reads changes with the state:
a mount point above the lock's own folder is a file system that is there now,
so the keep line says so and names `mpm-shadow install --global`,
which writes the lock there again,
and the record's own line as the ways out,
instead of asking for a mount that is already made.
Two more states are pinned in the same test:
the same mount point over a record that names no lock below it still names nothing,
so an account whose config folder is a file system of its own does not keep every install,
and the same mount point over a record this run cannot read keeps,
because such a record says nothing about whether a lock was read below the folder.

The README states the order as the rule now asks it,
and the record of the alpha.29 round carries a note saying which round changed the order and how.

#### L-7: the busy-start budget is a sum of requested pauses, and the message reports that sum as the wait

Where:
`start_retry.rs:408` and `:415` (`self.tally.paused + self.next_pause > self.terms.budget`,
`self.tally.paused += taken`),
reported by `retry_line` (line 616) as "it started after N ms of waiting" and by `tried_again_note` as "over N ms of waiting".
`std::thread::sleep` only promises at least the requested time,
and each try also costs a fork and an exec,
so the real wait can be longer than the stated 20 ms on a loaded host.
The integration test asserts `waited <= BUSY_FILE_RETRY_BUDGET` on the figure the message itself states (`tests/launcher.rs`,
`a_launcher_tries_a_busy_start_again_until_its_budget_runs_out_and_says_what_it_tried`),
so it cannot see an overshoot,
and `elapsed >= waited` can only fail if the tool waited less than it asked.
The loop itself cannot spin:
at most five tries and four pauses (1,
2,
4 and 8 ms),
and the two causes keep separate tallies,
so alternating refusals cannot reset each other's budget.
Mend:
either measure elapsed time with `Instant` and report that,
or word the README and the message as "pauses of at most N ms in total".

Read,
not run.

What the round of 2026-11-30 did with it,
in commit `c5628f5c87`.

Confirmed,
and mended with both of the reader's suggestions at once.
The measured wait is now reported,
and the asked pauses are reported as their own figure.
`RetryTally` carries `paused`,
the sum the budget rules on,
and `waited`,
the time from that cause's first refusal to the answer,
read from `Instant`.
The line says "it started 23 ms after the first refusal,
of which 15 ms were the pauses it asked for",
and the two failure notes of the same cause say it the same way.
What made the difference visible:
each of the four pauses was measured taking longer than it asked for,
1.0558 ms for the 1 ms pause and 8.0585 ms for the 8 ms one at the medians of 200 rounds,
so the four medians add up to 15.2276 ms against the 15 ms asked
(`doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`).
The budget itself is unchanged:
it holds the pauses,
because that is what the stopping rule can spend without waiting.
The controls:
`the_line_states_the_wait_that_happened_and_not_the_pauses_it_asked_for`
makes one pause take four times what it asked for and holds the line to the measured figure,
and the integration tests that read the message now assert the asked pauses against the budget,
and that the wait is at least as long as the pauses inside it,
which is the state the old figure hid.

#### L-8: two bounds have no measurement or owner decision beside them

- `MAX_ARRIVAL_HOPS = 8` (`shadow_identity/arrival_marker.rs:49`).
  The comment gives the reason for a count,
  not for eight;
  the number matches the launcher's separate "at most eight hops" and no record of the shadow chain's longest honest length was found (searched `package/search-shadow`,
  `doc/` and this package).
- `THE_GRAIN_OF_A_PROGRAM_THAT_CLOSED_ITS_PIPES = 1 ms` (`runner.rs:675`).
  The comment says shorter buys nothing and longer delays only that state;
  it has no figure.
  With no deadline the loop at `runner.rs:635` to `643` polls `try_wait` every millisecond for as long as a program that closed both pipes keeps running,
  which the older blocking wait did not do.
The repository's rule for shipped limits is a measurement or an owner decision beside the value;
  both are cheap to add.

Read,
not run.

What the round of 2026-11-30 did with it,
in commit `c5628f5c87`.

Confirmed,
both bullets,
and mended.

`MAX_ARRIVAL_HOPS = 8` now cites a measurement of the honest chain this family really makes:
the installed `search-shadow` run as `egrep`,
with its own `grep` shadow on `PATH` and the system's
`/usr/bin/egrep` (a 102-byte script ending in `exec grep -E "$@"`) as the program it starts,
made two shadow starts and was stopped by the same-name rule,
not by the count.
Eight is four times those two,
which leaves room for two more hand-overs of that shape.
The comment also says what it is not:
a measurement of a longer chain nobody has written,
and the launcher's `MAX_LAUNCHER_HOPS` is the same figure written as a delegated pick.

`THE_GRAIN_OF_A_PROGRAM_THAT_CLOSED_ITS_PIPES = 1 ms` now carries its two sides.
One ask of `try_wait` was measured at 0.4045 microseconds over 2,000 asks against a program still running,
so a millisecond grain is a thousand asks a second and 0.405 ms of this process's own CPU per second of waiting,
four hundredths of one percent of a core,
and the whole 0.5 s a `rustup` question may spend in the loop is 458 asks and 0.203 ms.
What it gives up is stated against it:
a program that ends just after an ask is reported up to one millisecond later,
and the 10 ms arm measured in the same rounds would delay that ten times as far to save 0.365 ms of CPU per second.

The second half of the reader's bullet is answered in the code rather than in a figure:
a request with no deadline no longer reaches that loop at all.
`wait_with_both_readers` waits for the status with the system's blocking wait when the request has no deadline,
so the millisecond asking runs only inside a request that has one,
at most for its 0.5 s deadline,
which is the state the grain's cost is bounded by.
The control `a_request_with_no_deadline_is_waited_for_without_asking` runs a program that closes both pipes
and then keeps running for half a second,
and holds that no deadline ended it and no timer was needed;
`the_grain_spends_the_cpu_per_second_the_record_says` holds the derivation from the measured cost of one ask.

#### L-9: documentation that the change left behind

- `README.md:869` to `871`,
  the verb list,
  still says `prune --toolchain` "deletes the cargo tool versions no known lock names and the superseded versions of this repository's release archives".
  It now also deletes the version directories of the `archive`,
  `cargo-git`,
  `go-install` and `android-sdk` routes (`--help` says so,
  `cli.rs:94`;
  the "Cleanup" section says so at `README.md:2679`).
  The first place a person reads under-states the deletion.
- `README.md:309` to `313` says an ended parts question on a `rustup-toolchain` row makes the row drift with "its components and targets could not be read" (code:
  `status_cmd.rs:166` to `172`,
  the report is printed),
  while `README.md:811` says `list` "prints no report and exits 1" for the same two questions.
  Both are true,
  for different questions (the second question of a rust row,
  and the first question of any row),
  and the README joins them as one.
- The record `doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md` still says at line 4729 "First shipped:
  none yet" for the alpha.29 read,
  although this release ships those fixes.

Read,
not run.

What this round did about L-9,
by one Pi agent on DeepSeek (the same vendor as this file),
2026-11-30.
Unapproved and non-final:
the owner declares completion.
No code changed.
All three parts of it are confirmed,
and each is mended.

First part,
the verb list.
`mpm-shadow prune --toolchain --global --dry-run` ran on a throwaway `HOME`
whose machine-global plan and lock are this worktree's own copies (a pair the same build accepts,
with no digest refusal),
with three copies planted under that scope's toolchain root.
Each is a version no known lock names and each is finished in the shape its own route leaves:

- `<root>/go-honnef.co-go-tools-cmd-staticcheck/2026.1/bin/staticcheck`,
  the shape `go install` writes;
- `<root>/zig/0.16.0` with the completion marker `.mpm-shadow-installed` and its program,
  the shape an `archive` install writes;
- `<root>/android-sdk/22.0/cmdline-tools/22.0/bin/` holding every program that row declares,
  the shape an `android-sdk` install writes.

The run printed three lines and exited 0:
`would delete <root>/android-sdk/22.0`,
`would delete <root>/go-honnef.co-go-tools-cmd-staticcheck/2026.1`,
and `would delete <root>/zig/0.16.0`.
The bullet as this read left it,
`README.md:869` to `871`,
names only the cargo versions and this repository's release archives.
The `toolchain` argument's help in `src/cli.rs` says,
of `--toolchain`,
"delete the cargo tool versions no known lock names,
the version directories of the archive,
git-build,
go and Android routes no known lock names,
and the release-archive versions of this repository's tools that are older than the newest finished one",
and this round captured it by running `mpm-shadow prune --help` of the same build.
The bullet is now `README.md:881` and the lines after it,
and it names the four routes.
Second part,
the two questions.
Two runs of `mpm-shadow list --global` on a throwaway `HOME` with the same plan and lock,
and a stand-in `rustup` whose answers are this machine's own `rustup 1.29.3` captures
(`doc/the-answers-of-rustup-1-29-3-that-the-rustup-components-route-reads-2026-11-30.txt`),
sleeping past the shipped 0.5 s deadline on one of the two questions in each arm.

- `rustup which --toolchain nightly-2026-11-30 rustc` never answering:
  one sentence on standard error,
  no report at all on standard output,
  and exit status 1.
  The sentence,
  as the run printed it (a line it wraps in its own terminal):

  ```text
  mpm-shadow: `rustup which --toolchain nightly-2026-11-30 rustc` gave no answer within 0.5 s of this command starting it, so this command stopped waiting for it, ending it if it was still running, and the toolchain's parts could not be read. ...
  ```

- `rustup component list --installed --toolchain nightly-2026-11-30` never answering:
  the whole report,
  in which the row about that toolchain reads:

  ```text
  drift   rust  locked=nightly-2026-11-30  observed=nightly-2026-11-30  (its components and targets could not be read: `rustup component list --installed --toolchain nightly-2026-11-30` gave no answer within 0.5 s of this command starting it, ...)
  ```

  and exit status 1.
- Both answering:
  the same row reads:

  ```text
  drift   rust  locked=nightly-2026-11-30  observed=nightly-2026-11-30  (the toolchain lacks the declared component rust-src, the toolchain lacks the declared target aarch64-linux-android, the toolchain lacks the declared target x86_64-linux-android)
  ```

  which is drift for parts the listing names as missing,
  not for a listing that could not be read.

So both sentences are true of different questions,
as this read says.
`README.md:309` and the lines after it now say the drift is the listing's state,
and that an ended `rustup which` is a different state,
which prints no report.
`README.md:806`,
`README.md:809`,
`README.md:815` and `README.md:819` name,
each in its own passage,
which question's ending fails the command
and which one makes the row drift while the report is printed.

Third part,
the record.
The alpha.29 read's `First shipped:` line in
`doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md` read `none yet.`
`git merge-base --is-ancestor 793e622d55 44357ebd70` confirms that round's fix is an ancestor of the release commit
`44357ebd70`
(2026-11-30T23:03:24Z by `git log --format=%cI`),
so `doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md:4730` now names `0.2.7-alpha.30` and that commit,
and says the line read "none yet" until this round.
Left alone:
the alpha.28 read's own "First shipped:
none yet" at line 4208 of the same file,
which is another section's line and no part of this finding.

The control is the one under M-3:
the same script is red on the text as this read left it and green after this round,
and a copy with one written sentence taken out fails the one claim that sentence answers and no other.

## What the alpha.29 read found, and whether this release answers it

The record's own list is at `doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md`,
"The alpha.29 read".

- F1 (Medium,
  a lock behind a folder that cannot be reached):
  answered.
  The new rule (`worktrees/the_machine_wide_lock_that_is_not_there.rs`) and the record of locks read or written cover a
  dangling link,
  a folder that cannot be listed,
  a file where a folder belongs,
  a recorded lock,
  an unreadable record and an empty folder inside the tool's own config area.
  Every state I traced ends in "keep" except the mounted ancestor of L-6 and the residual state of M-4,
  which the record says the README names and the README does not.
  `known_locks` consults it only when `symlink_metadata` of the lock fails (`worktrees.rs:581`),
  and `prune --toolchain` refuses before any deletion (`the_prune_itself.rs:235` to `237`).
- F2 (Medium,
  the host tuple unreadable):
  answered.
  `plan_the_retirement` keeps every rustup entry before any manager is asked (`the_plan.rs`,
  `the_entry_no_comparison_can_decide`),
  and the one place that runs `rustup toolchain uninstall` (`the_removal.rs:138`) is reached only through that plan.
  The notice is printed before any removal line in `install`,
  `list` and `prune --managers`.
- F9 (Medium,
  a misleading record):
  answered in the record alone,
  as the record says;
  the corrected paragraph is at the record's lines 4914 to 4932.
- F3,
  F4,
  F5,
  F7:
  answered in code (`worktrees.rs`,
  `the_remedy_for_a_lock_that_cannot_be_read`,
  `the_missing_lock_refusal` at `the_prune_itself.rs:248`,
  `old_copy_places.rs`).
- F6 and F10:
  left open and named open in `README.md:3166` and `3184`;
  nothing in this release touches them.
- F8 (guards whose controls pass with the guard removed):
  not checkable by running,
  and only partly by reading.
  The unit controls of the machine-wide lock rule (`the_machine_wide_lock_that_is_not_there_tests.rs`) assert on the rule's answer,
  a refusal word or none,
  which is what that rule decides;
  none of them asserts that an install stands.
  The record says the removal-level assertions are in `manager_installs_tests.rs`,
  which I did not read.
  For the new prune walk I read the unit controls and the end-to-end test in `tests/toolchain.rs`:
  they assert that the directories stand or go,
  and the shared-name control fails if its guard is removed (the unnamed third version would be removed).

## What alpha.30 does to someone on alpha.29

- No file format changed that alpha.29 reads.
  The one new file,
  `<data home>/monochromatic-dev/mpm-shadow/read-locks`,
  is read only by alpha.30.
  The first alpha.30 run on a machine has no record,
  so the F1 rule's record-based states are open until a writing verb has read the machine-wide lock once.
  The README does not say so:
  it calls everything the four facts do not catch "the state before anyone ran `--global`" (M-4).
- Version directories written by alpha.29 on the four routes have their completion marker or `bin` folder,
  so alpha.30's `prune --toolchain` will judge them (see M-1,
  L-1,
  L-2).
  This is the largest change in what a command a person already runs will remove,
  and `prune --toolchain` is run by hand only (no caller outside this package was found:
  a search of the repository outside `package/mpm-shadow` and `doc/` finds none).
  The repository-scope root is shared by every checkout on the account,
  and the known locks are only this repository's worktrees and the machine-wide lock,
  so a second repository's tools are removed unless its lock is passed with `--lock`.
  The README says so for cargo versions (`README.md:2725`);
  the new bullet does not repeat it.
- The arrival marker now ends with two keyed fields (` hop=N tool=NAME`).
  An older shadow's `parse_arrival` takes everything after the birth as the starter's identity text,
  so it still parses and still stops when the marker is meant for it;
  the cost is a starter that reads "monochromatic-... 0.2.7-alpha.30 hop=1 tool=egrep" in its one-line message.
  I read alpha.29's `parse_arrival` at the older tag to confirm this.
  The other direction:
  a marker without the fields (an older starter) is read by alpha.30 as `NoToolName` and stops,
  as alpha.29 did.
  So a chain where an older shadow starts a newer one keeps stopping,
  and `egrep` through a shadow only passes when every shadow in the chain is alpha.30 or newer.
  Only `mpm-shadow`'s copy was read;
  the other three crates' copies are outside `package/mpm-shadow`.
- A `rustup-components` row was read from a directory no install makes in alpha.29,
  so `list` showed drift every time;
  alpha.30 reads rustup.
  No state moves.

## Which of the ten changes I judge sound

- `44357ebd70`,
  the release commit:
  sound,
  a version string in two files.
- `2222a88b53`,
  test-only names narrowed:
  sound.
  The diff is seven names and ten re-export lines,
  each `pub(crate)` to `pub(in crate::toolchain)`,
  and the compiler decides it.
  (The branch name says five;
  the merge message says seven names.
  Not worth a finding.)
- `70d52f333a`,
  plan insert modules moved:
  sound.
  The diff is the two module declarations,
  two `use` paths (`self::` and `super::super::`) and a file move;
  no behaviour line moved.
- `f9c9ad9609`,
  the copies check:
  sound.
  `files_under` walks the whole folder,
  compares the file sets both ways and compares bytes of every common file and of the three listed files,
  and every read failure panics instead of passing.
- `f8b344947e`,
  the busy-start retry:
  sound,
  apart from L-7 and L-8.
  The loop is bounded by tries and by its own budget per cause,
  the two causes keep separate tallies,
  `exec` in a launcher is retried only for the busy cause,
  and the launcher says nothing on success because it cannot.
- `0ca3635369`,
  `list` reads a rustup-components row:
  sound,
  apart from L-9.
  The row is read only through `RUSTUP_AUTO_INSTALL=0` questions,
  a failed listing with a failed or silent toolchain list becomes an error and not "absent",
  and `install` adds only a part the listing misses.
- `5939438fd6`,
  a lock behind an unreachable folder and an unreadable answer remove nothing:
  sound in code,
  apart from L-6;
  the README leaves out the open state (M-4).
  I traced each state to a keep or a refusal and traced the one removal of a rustup toolchain.
- `7bf0ed6b5b`,
  the deadline:
  sound for a program that dies on `SIGKILL`.
  I traced every caller of the two questions (`the_toolchains_bin_dir`,
  `find_bin_of`,
  `observe_*`,
  `the_parts_a_rust_toolchain_lacks`,
  `status_cmd`,
  the exposure pass,
  postinstall links and commands,
  managed losers,
  old copies):
  an ended question is a failure or a keep in each,
  never "absent",
  never "add",
  never "remove".
  Not sound as a bound until M-2 is mended.
- `7c85f16143`,
  `egrep` and `fgrep` and the marker:
  sound in code (tests cover the name,
  the count and the old marker);
  the mpm-shadow README is stale (M-3).
- `102558c2b3`,
  `prune --toolchain` on every route:
  the guards are right where I traced them and the change is not sound as released.
  Right:
  symlinked tool folders are skipped (`DirEntry::file_type` does not follow links),
  symlinked version folders are skipped,
  a folder with a `current` link is left to the archive rule,
  dot names and the five reserved names are skipped,
  a version any known lock names stays,
  a lock that cannot be read or is missing refuses before any deletion,
  and the removal uses `remove_dir_all` on a path built from a plain name.
  Not right:
  M-1 (listing order),
  and L-1 to L-3.

## Considered and left out

- The non-UTF-8 lock path is dropped from the record file without a line (`the_locks_this_tool_has_read.rs:305`).
  It needs a home folder with non-UTF-8 bytes;
  I would not fix it this round.
- `managed_losers.rs` `plan_root` asks the deadline question once per root even when a root has no copies,
  and `precondition_reason` asks it again,
  so a failure can print the same reason twice.
  Only a `rustup-toolchain` row can reach it and no such row has older copies here.
- `<root>/bin` is the `bin` manager's folder and also the `bin` CLI's own tool folder (its row is on the `archive` route in this repository's lock) and is not among the five reserved names.
  The walk treats it as the tool `bin`,
  so only its version folders are judged,
  and a version a lock names stays.
  I found no way for it to remove a program the `bin` CLI placed there,
  but the folder is doing two jobs.
- `rustup toolchain list` and `rustup show` carry no deadline.
  The owner's decision named two questions,
  and the README says so.
- `update/the_update_itself.rs:243` reads an ended question as "not installed" (`observe_tool(...).unwrap_or_default().is_none()`) to decide whether a failed lookup is retried after a sync.
  It is reachable only for `mpm-pnpm` and `mpm-uvx` rows,
  whose observation never asks `rustup`,
  and the sync it starts refuses with the question's own sentence,
  so I left it out.
- The measurement behind 0.5 s:
  I recomputed the ratios the README quotes (0.5 s over 34.559 ms is 14.5,
  2 s over it is 57.9,
  2 s over 21.081 ms is 94.9) and they agree;
  I did not re-measure.

## Not verified, and why

- No code was compiled and no test was run (instruction),
  so every claim that a control "fails with the guard removed" is the record's,
  not mine.
  Where I judged a control,
  I did it by reading what the assertion would see with the guard gone.
- No release binary of alpha.29 or alpha.30 was run,
  so no state was reproduced.
  Each finding names the input and the lines and was not run;
  M-2 depends on kernel behaviour for a process in uninterruptible sleep that I did not provoke.
- The other three shadow crates' copies of the arrival rule and the four-crate copies check were not read;
  only this package's copy and the test that compares them.
- `package/git-policy/cli/SPEC.md` (named by two comments) was not read.
- The record's measurements (the 1,200 answers,
  the 1 to 3 ms fork window,
  the 144-entry fixture account) were not re-taken.
- The doc files `the-deadline-of-the-two-read-only-rustup-questions-and-the-measurement-it-rests-on.md`,
  `the-reach-of-a-name-only-a-test-under-toolchain-reads.md` and the rustup answers text file were read only as far as the README and the code quote them.
- These test files were not read,
  or read by name only:
  `the_two_questions_end_at_their_deadline_tests.rs`,
  `a_rustup_components_row_is_read_from_the_toolchain_its_channel_names_tests.rs`,
  `start_retry_tests.rs`,
  `start_failure_tests.rs`,
  `observe_tests.rs`,
  `prune_cargo_tests.rs`,
  `manager_installs_tests.rs`,
  `worktrees/the_locks_this_tool_has_read_tests.rs`,
  `worktrees/the_mounts_this_process_sees_tests.rs`,
  `tests/a_start_that_fails_and_the_nesting_bound.rs` and `tests/the_retry_of_a_refused_start.rs` (test names and a few assertions only).
  So I did not check,
  control by control,
  that each assertion fails for the reason it claims,
  beyond the controls named in the findings.
- The README was read for the passages each change touches (the plan questions,
  the verb list,
  Cleanup,
  the known locks,
  the shadow rules,
  the busy-start passage),
  not end to end.

Finished at 2026-11-30T18:30:50-05:00 (`date --iso-8601=seconds`),
second pass of the older tag `9b72bcc12e67a23ae7042b6feba9fb68a61442f6` against the newer tag `44357ebd702adaf33083059d6b383c53297b3b63`.

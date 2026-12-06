# The second-pass read of the Git wrapper's `0.6.1-alpha.59`: commits, pushes, merges and the rest

Unapproved and non-final:
the owner declares completion.
This is the reader's own text,
committed on 2026-12-01 as the reader wrote it,
with its own line breaks;
what was done about each finding is recorded by the rounds that mend them.

Second pass (same vendor),
not an independent review

Review of `monochromatic-git-policy-cli` `0.6.1-alpha.59`,
read against `monochromatic-git-policy-cli-v0.6.1-alpha.58`.
Unapproved and non-final.
Only the owner declares work complete.
Read-only:
nothing was built,
run or posted.
Every line number is a line of the working file at the newer tag
(rechecked at the end:
`git diff --stat monochromatic-git-policy-cli-v0.6.1-alpha.59 -- package/git-policy/cli/src
package/git-policy/cli/README.md package/git-policy/cli/SPEC.md` is empty and `git status` of the package is empty).
Each finding says whether I read the deciding code or reasoned a step,
and how a round could show it red.

## What my part is, and how it was read

My part is every changed file under `package/git-policy/cli/src/native` outside the folders that begin `worktree_clone`
and outside `clone_holder_scan`,
with the README and SPEC passages about them.
Changed files by folder (from `git diff --stat`):
landing 58,
worktree_copying 44,
binary 35 (test support and controls),
worktree 33,
push 25,
merge 25,
service 23,
lock 15,
testing 11,
source_guard 10,
conflict 9,
repo_read 8,
health 7,
subvolume 6,
policy 4,
foundation 4,
and the small ones (repair,
checkout_boot_units,
account_companion,
commit,
config,
invocation,
process,
standards_review,
start_probe,
transaction,
lib.rs).

Read whole as a diff (source,
not tests):
landing,
lock,
push,
merge,
service,
worktree_copying,
foundation,
repo_read,
conflict (the deletions skimmed,
the kept files read),
policy,
health,
subvolume,
process,
invocation,
repair,
config,
transaction,
account_companion,
lib.rs and standards_review (doc lines only),
and the removal side of worktree.
Read whole at the tag:
`worktree/shell_quote.rs`,
`worktree_removal_the_folder_a_removal_left.rs`,
`worktree_copy_forward_the_name_a_removal_freed.rs`,
`worktree_copy_recovery.rs` `recover_transaction`,
`StageClaim::release` and `settle`,
`token_owner_is_dead`,
`worktree_remove_plan.rs`,
`a_printed_command_and_its_words.rs`,
the wait guard's scan,
the README and SPEC diff (the forced-removal hunks skimmed,
they are the other reader's).
Test files were read selectively (list at the end).

## Count

High: 0.
Medium: 3.
Low: 13.
"No High" comes from reading only:
no test,
build or program ran,
and the test files (about 42,000 diff lines in my part)
were sampled.
M1 names the one path I found that could become High.

## Medium

### M1. The look at a freed name deletes whatever stands there, silently, after every removal that ended well

Where:
`worktree/worktree_removal_the_folder_a_removal_left.rs:340` (`the_folder_a_look_finds`),
the deleting call at `:373`
(`remove_tree_beneath(native_parent_path, parent, name, None)`,
up to `LOOKS` = 3 times,
constant at `:122`).
Callers:
`worktree_copying/worktree_copy_forward.rs:243` (every removal Git performed through the wrapper that exits 0),
`worktree/worktree_remove_when_every_condition_holds.rs:567`,
`worktree/worktree_remove_around.rs:319`.
Read the deciding code;
the cases below are reasoned.

What the code does:
after a removal that reported success it opens the parent of the removed path by descriptor and,
while
anything stands at the name,
removes that tree with the trash walk (it refuses a mount it did not make and follows no link).
It checks nothing about who put the folder there:
the records of this wrapper are read only to word a refusal
(`the_copy`,
`the_package_state`),
never to decide;
it does not ask whether the folder is empty or registered.
When the walk
succeeds the look returns `None` and the command ends with the removal's own success and no line.
README says the removal
"takes what stands there with the same walk the trash uses" and gives as the reason a program of this wrapper writing into a
new worktree;
the code applies it to every folder.

Which folder is looked at:
`RemovePlan.target` (`worktree_command_facts.rs:148`,
built in `worktree_remove_plan.rs:101` and
`:108`) is the path Git picks by the last components of the registered paths (`path_git_picks_for_operand`,
byte for byte,
ambiguity declines),
else `canonicalize(start/operand)` if that is a directory.
So the common spellings (a unique suffix,
a path,
a link) name the worktree Git removed.
They diverge only where the wrapper declines and Git picks:
the code says a
name that differs from the registered path only by case under `core.ignorecase` "picks nothing here".
Then the plan falls
back to `start/operand`,
and if an unrelated folder of that name exists the look deletes it after Git removed another
worktree.
That path would be High.
It needs `core.ignorecase=true`,
which Git sets on a case-insensitive file system
and which is false on a case-sensitive one unless set by hand;
I did not show it.

What a person would see in the ordinary case:
nothing.
Another session or tool that creates the same path in the window
between Git's exit and the look (for example a second `git worktree add` of the same name) has its new folder removed
and its checkout then writes into a deleted tree under a registration that stays.
Content is lost only if something put it
there in that window,
so Medium.

Red:
after a Git-performed removal,
plant a regular file holding bytes no record names at the freed name before the look and
assert it is kept and the command says so;
and a control with `core.ignorecase=true`,
operand `Hotfix`,
registered `.../hotfix`,
and an unrelated `./Hotfix` directory.
The existing controls
(`worktree_removal_the_folder_a_removal_left_tests.rs:209`,
`:252`) assert the opposite for a writer's folder;
none plants a
person's file.

What was done about it,
recorded by the round that mended it on 2026-12-01:
the look takes a folder at a freed name only when every name standing in it is one a record of the wrapper says one of
its own writers writes at the top of that worktree,
and it keeps every other folder,
says in one line what stands there,
says that the folder was kept,
and ends in the status this package already gives a removal that left something.
The copy's journal names the ignored roots it copies and every path it created;
a filling's record names each build directory it fills,
and the queue answers that record (`landing/work_item_names_a_writer_writes.rs`),
because `worktree` may not use `repair`;
a relink's record names tools and no path,
so its leftovers stand and are reported.
The plan of a removal now names only a directory the repository registers (`worktree_remove_plan.rs`),
which closes the `core.ignorecase` case:
a folder of the operand's own spelling is Git's to leave alone,
and no look acts on it.
Both red controls are new:
the look's own control,
`a_file_no_record_of_this_program_names_is_kept_and_the_line_says_so`,
and the forwarded route's control,
`a_folder_git_did_not_remove_is_kept_and_the_run_reports_gits_own_success`.

### M2. A kill between the ceiling's record and the journal's removal leaves a record that says files are missing after the copy installed

Where:
`worktree_copying/worktree_copy_synchronize.rs:239` (the record,
named after the claim) then `:247`
(`remove_pending_journal`);
recovery `worktree_copy_recovery.rs:150` to `:290` (`recover_transaction`,
`Outcome::Installed`
at `:260`) and `worktree_copy_transaction.rs:362` (`forget_unfilled(state.pending.path)`,
the record named after the
journal).
Read:
`recover_transaction` whole,
`StageClaim::release` and `settle`
(`worktree_copy_stage_claim_held_by_a_command.rs:343`,
`:379`:
they remove the claim,
its marker and the `.add` record,
never
a `.unfilled` file),
`token_owner_is_dead` (a record with no owner counts as dead,
so it is always reported).
Reasoned:
that the next command's recovery is the one that finds the journal.

The order that mended the earlier read's first finding (record before the removal) is right.
But a kill after the record is
durable and before the journal's first unlink leaves the record (`ended=1`,
nothing tries again) and a whole journal with its
stage.
Recovery then sees phase `Staged`,
a registered destination and a stage,
installs it with a fresh ceiling
(the control switch is read only in `synchronize_created_worktree_noting`),
and forgets only the journal-named record.
The claim is already released,
so `claim_naming_stage` finds none and nothing settles the claim-named record
(`<identifier>.unfilled`,
a different file from the journal's `<uuid>...`,
`worktree_copy_journal.rs:193`).
Every later command in the repository then prints "holds less than <source> ignores ... ended before it finished" for a
worktree that holds the files,
with a line recommending hand copying and then `git worktree remove --force`.
No work is lost
by the program;
a person can be misled into a removal.

Why the round's control does not see it:
`binary/binary_fault_trace_owed_copy_tests.rs:173` returns Ok as soon as the worktree
holds its ignored entry,
and looks only at the first command after the kill.
Red:
after that recovery command,
run a second
command and require its standard error not to hold "holds less than" when the entry exists.

### M3. A printed `--force` removal command prints the typed operand bare, in one file the quoting round did not reach

Where:
`worktree/worktree_removal_goes_around_a_foreign_volume_reports.rs:205`,
`:213`,
`:225`,
`:232` (`git worktree remove --force {operand}`),
fed by `worktree/worktree_remove_around.rs:194`
(`request.plan.operand.to_string_lossy()`);
the file is unchanged by this release.
Read.

`operand` is the bytes the person's shell gave Git,
already unquoted.
Printed bare,
a path with a space pastes as two
operands (Git refuses;
nothing is removed),
and one with `;`,
`$(`,
a backtick or a leading `-` pastes as syntax or an
option.
The earlier read's F4 was closed by quoting sixty-six sites and listing thirty-four bare ones
(`release-pass-findings-2026-11-27.md:5862`);
this file is in neither group.
The other places my search of backticked commands
with placeholders turned up (`worktree_clone.rs:222`,
`worktree_copy_owed_copy_notices.rs:133`,
`package_repair_toolchain_copy_removal.rs:420`,
`cancel_command_checks.rs:77`,
`entry_zfs_slot_commands.rs:313`) are quoted or
are not pasted paths,
so this is the only unlisted bare site I found;
the search is not exhaustive.
Medium because these are
forced removals and the release says every such line is quoted.
Red:
the style of `a_printed_command_and_its_words.rs`
with `HOSTILE_VALUES` as the operand of each of the four reports.

## Low

L1.
`landing/push_record_waiting_for_its_programs.rs:171` calls `service_push_programs_held_in_memory::held`,
a static of the
calling process.
The service calls it in its own memory and is right.
`queued_push_notices`
(`service_handoff_push_notices.rs:423`) calls the same function in a command,
whose memory never holds a value,
so `waits`
there means only "the command lives":
the sentence "has not handed them over yet" can be false for the moments in which the
service already holds the programs,
and the command then skips both the line and the wake for that record.
While a command
lives (stopped,
hung) its push waits unbounded;
the service looks again every 5 s (`LOOK_AGAIN_AFTER_DEFERRING`) and writes
one journal line per look;
other records and commits are not blocked.
A killed command is handled (`proven_gone`:
boot,
pid and birth,
`held_push_holder_and_verdict.rs:293`).
Read for the code,
reasoned for the window.
Red:
a control that
puts a value in the service memory of a stand-in,
runs `queued_push_notices` in another process and expects no waiting line.

L2.
`push/push_address_that_cannot_be_a_remote.rs:134` (`shape_of`) calls every address with no colon before a slash,
no
leading `/` or `~` and no `..` "below the worktree".
A symbolic link or a mount point inside the worktree whose target is
absent gives Git's "does not appear to be a git repository" and ends the plan at the first refusal (the person is told
once;
the next commit tries again).
The doc's claim that no mount can put a repository there is false for such a name.
It
follows the owner's decision of 2026-11-13,
so it is a documentation point.
Read;
the case is reasoned.
Red:
a control with a
link below the worktree whose target is absent,
asserting the plan keeps its retry.

L3.
`service/service_provision_the_line_a_program_that_is_not_the_install_says.rs:210` pushes `char::from(byte)` for each byte
of the lossy text,
so a path with a non-ASCII character prints as Latin-1 mojibake in a line a person reads (not pasted).
Read.
Red:
a control with a path holding `é`.

L4.
`worktree/shell_quote.rs` (unchanged this release) spells a control character or a byte that is not UTF-8 as `$'...'`.
The login shell on this workstation is fish;
the fish language reference (master,
fetched with `gh` 2026-12-01,
2,179 lines)
names no `$'...'` form,
and says a variable name holds letters,
digits and underscores,
so such a printed command very
probably errors there (not run in fish,
so not verified).
The module doc names bash,
zsh and ksh,
so this is a limit.
No red needed beyond running a pasted `$'a\nb'` in fish.

L5.
Limits without a measurement or decision cited beside them (rule `LQM`):
`worktree_copying/worktree_copy_stage_left_out.rs:69`
`LEFT_OUT_RECORD_LIMIT` is 1 MiB ("far more paths than any checkout ignores") for a record whose write has no bound;
a read past it is a hard error that `worktree_copy_recovery.rs:238` returns with `?`,
ending that recovery.
`worktree/worktree_removal_the_folder_a_removal_left.rs:122` `LOOKS` = 3 is reasoned,
not measured.
`worktree/worktree_process_inside.rs:409` `THE_KERNEL_S_COMM_LIMIT` = 64 is named like the kernel's limit (16 including the
end) while its doc says it is the program's own read bound.
`CONTROL_PARK_CEILING` (60 s) is test-only.
The new
`SWEEP_CEILING` (1250 ms) cites a measurement and its share of `STOP_GRACE`,
which is the standard to meet.
Read.
Red:
a record of more than 1 MiB written by the stage and read by recovery.

L6.
The wait guard proves proximity,
not a bound.
`source_guard/every_test_wait_is_bounded_scan_tests.rs:286` (`bounded_near`)
accepts a wait when any of `Duration`,
`BOUND`,
`CEILING`,
`DEADLINE`,
`PATIENCE`,
`TIMEOUT` or a helper name
(`finished(`,
`passed(`) stands one line above to two below it,
and
`a_planted_wait_with_a_duration_the_scan_sees_is_not_reported` (`every_test_wait_is_bounded_tests.rs:633`) pins that.
The
ledger (780 lines,
the binary folder not moved) is counted per file,
so a new unbounded wait in a ledger file fails only if the
file's count rises.
It can fail (naked waits,
new files and stale lines have controls),
but the name
`every_test_wait_is_bounded` overstates it.
Read.
Red:
a bare `.wait()` with an unrelated `Duration` on the line below.

L7.
`worktree_copying/worktree_copy_unfilled_record_second_attempts.rs:122` takes `records.first()` in record-name order as
"the earliest" (the doc says:
the one the command that first saw the end wrote).
Names start with a random uuid,
so which
record's reason a line shows is arbitrary.
Read.
Red:
two records of one worktree with different reasons,
the later one with
the lower name.

L8.
`merge/merge_second_pass_worktree.rs:321` writes the pass's lines into `MERGE_MSG` when `a_merge_is_waiting`,
and that
function counts a stale `SQUASH_MSG` (`merge_second_pass_message.rs:62`).
A cherry-pick or revert with no finish plan while a
stale `SQUASH_MSG` stands gets the merge's lines in its own message;
README says a pick's message carries none.
A real squash
is fine:
Git reads `SQUASH_MSG` then `MERGE_MSG` (Git 2.50.1 `builtin/commit.c` lines 837 to 852,
fetched with `gh`).
Read;
the stale-file case is reasoned.
Red:
a cherry-pick with conflicts beside a stale `SQUASH_MSG`.

L9.
`merge/merge_second_pass_worktree_watch.rs:134` reads the whole `GIT_INDEX_FILE` (up to 1 GiB) after a failed command,
to decide whether to say the pass is off.
Read.
Red:
a measurement with a large index.

L10.
`service/systemd_dbus_session_address.rs:45` compares the socket to the one string `/run/dbus/system_bus_socket`;
the `/var/run` spelling or a link to it passes.
Close to the other reader's finding 15.
Read.
Red:
a control naming
`/var/run/dbus/system_bus_socket`.

L11.
`binary/binary_support_observation_tests.rs` `a_bound_counts_from_the_commands_own_start` has no clock but still sleeps 4.2 s
of a 5.8 s command:
a control thread delayed by more than 1.6 s sees the command end by itself and goes red on correct code.
The push control that now waits on a release (`service_work_items_side_by_side_tests.rs`) is sound:
if the push waits behind
slow work it lands after the claim lease with no slow item inside,
and the assertion fails.
Read;
the load case is reasoned.

L12.
README `README.md:8053`:
"and an entry of the checkout's own overlay that lies in a layer ... if that layer is a different
file system" is listed as left out,
two bullets after "an entry of the walk's own mount is copied".
The code (`worktree_copy_other_file_systems.rs`,
`decide`:
same mount id returns `Copy`),
SPEC and the control
`a_file_of_the_checkouts_own_overlay_is_copied_though_it_answers_a_layers_device` all copy it.
Also
`landing/service_index_prestage_making_control_window.rs` says the point is "compiled into the release executable":
the call
is,
the read is not (`test_only_switches::value` returns `None` without the feature).
Read.
Red:
a docs check,
or a control
that reads the README bullet against `decide`.

L13.
The sentence for `NoRoute::NoServiceAndNoManager` leads with a hypothesis the wrapper's own observation makes unlikely.
`landing/service_route.rs:323` builds it only when no session bus socket exists and nothing listens;
a program that a manager
starts and that cannot load needs a manager,
hence a bus,
and then the route is `Ok` and fails as `DidNotStart` or
`CouldNotStart`.
`landing/service_messages_of_no_service_and_no_manager.rs` says "run `<program> --version`,
and if it fails the
limit on open files is too low" before the `loginctl enable-linger` clause,
and the sentence does hedge ("nothing here says
which of the two it is").
The 2026-11-30 measurement in the commit (`fdecbd65e3`,
control
`a_service_program_that_cannot_load_is_named_with_the_program_and_the_limit`) is a fixture that starts the service itself
with no manager ("no manager answers a session that has none to ask"),
so the old platform sentence was true for the
measured state,
and the commit's claim that it sent a person with a manager after one is not shown by the control.
Read;
the reading of what states reach the branch is reasoned.
Red:
inputs of the branch (runtime directory,
no bus,
a program) asserting that the missing manager leads.

## The six questions

1. Lost work,
   from the source at the newer tag.
   Refused commit:
   `ClientFailure::Unavailable { built }` is answered only before the branch moves (after the move
   `finish_the_attempt` answers `Landed` whatever the head read gives),
   so "no branch names it,
   it is in this repository" is
   true of every path I traced;
   I did not trace every `FailureCode::Unavailable` site.
   Removal that reports success:
   M1.
   `.git` pointer file:
   `foundation/git_directory_of_a_pointer_file.rs` matches the quoted lines of Git's `read_gitfile_raw`
   (prefix `gitdir: `,
   strip trailing CR and LF only,
   empty refused,
   relative resolved against the worktree).
   Ten readers call
   it or `without_the_line_ends` (eight in my part).
   Five readers keep their own copy of the same rule (worktree_audit,
   worktree_add_binding_registration_path,
   worktree_registration_proof,
   worktree_copy_recovery_destinations,
   repo_read_layout_git_entry_and_head);
   all strip only CR and LF;
   the last declines a name holding a newline,
   which falls back
   to Git.
   Pathspec:
   only controls changed (`binary_commit_tests.rs`);
   I read their names and prose,
   not their bodies;
   no release code
   in my part changed for it.
   Lock a killed Git left:
   `lock/abandoned_lock_proving.rs` clears an equal-stamp PID file only with a record naming the number
   and `proved_gone` (process table plus every recorded identity gone),
   then the unchanged inode,
   change-time and byte
   re-checks run around the unlink.
   A live Git is kept by number,
   by record and by lease.
   The residual (an earlier holder's PID
   file within one birth tick of a later lock) is stated in SPEC and holds with the measured tick (no pair a millisecond apart
   shared a stamp in twenty).
   `conflict/`:
   the deleted `save_copies` and `conflict_side_source` had no production caller at alpha.58 (`git grep` of that tag
   finds `save_copies` only in tests),
   so the deletion loses no copy.
2. Sessions blocking each other.
   No new lock is held over an unbounded read.
   New waits:
   the stop's sweep (bounded,
   1250 ms),
   the
   push record waiting for a live command (L1),
   `until_next_wake` (never past the ceiling).
   One read of the records per pass
   (`RecordedHolders`) removes a cost that grew with the lock count.
   `lock/single_owner_claim.rs` `take_claim_over` uses a rename
   and a second listing,
   no lock;
   a lost race leaves a record naming a generation nothing reads as newest.
3. Kills between steps.
   Push record plus `programsFrom`:
   a killed command is proven gone and its push runs (control
   `a_record_whose_command_ended_is_claimed`).
   Claim take-over:
   a parent that hands over and dies leaves a claim naming a dead
   process.
   Sweep at the stop:
   markers left are the next acquisition's.
   Ceiling stop:
   M2.
   Left-out record:
   written atomically
   and unsynced after the stage,
   before the journal;
   a loss costs a notice only.
   `no_remote_at_the_address` record:
   unsynced rename,
   the plan's file goes after it;
   a power cut can lose the notice.
4. Words and printed commands:
   M3,
   L12,
   L13,
   L3,
   L7,
   and the README sentences of M1.
   The quoting function is whole and correct
   for a space,
   a quote and a newline (`$'a\nb'`);
   a leading `-` is printed bare (safe where the path is absolute or follows
   `--`;
   relative operands are not,
   see M3).
   The parser in `a_printed_command_and_its_words.rs` does not share the quoter's
   code or tables (its own bare set and `$'` reader),
   so its controls can fail on a quoter fault;
   its `-rf` value checks the
   word,
   not option injection.
   Sites left bare in my part,
   per the findings record:
   `health/doctor_zfs_route` (four) and
   `start_probe/probe_configuration_refusal.rs:157`,
   the layout rule's residue,
   unchanged.
5. Controls that cannot fail:
   none found that hold with the behaviour removed among those I read (push waiting record,
   refused commit,
   lock stamp,
   left-out record,
   the wait-on-event rewrites).
   Weak ones:
   L6,
   L11 and the M2 control.
6. Limits:
   L5.

## The earlier read's findings in my part (sections at lines 4713, 5612 and 6047 of the findings record, and the forced-act
## findings whose files are in my folders)

Mended means I checked the code,
not the record's words.

- F3,
  "another file system is a mount and a kind",
  `6af20af9e3`:
  mended (`worktree_copy_other_file_systems.rs` `decide`).
  The README clause in L12 contradicts it.
- F4,
  printed paths unquoted,
  `f8b4133855` and `0acec2725e`:
  mended at the sites I sampled (merge,
  push,
  landing,
  copy,
  subvolume,
  worktree,
  invocation);
  not closed:
  M3.
  F6,
  the plural verb and the README sentence on linked or bare sources:
  mended (`another_file_system_notice` inflects;
  README says what every source leaves out).
- F1,
  ceiling stop writes the record first,
  `8ec08ec81a`:
  mended in order;
  M2 is the gap beside it.
- F2,
  every staging failure was final:
  mended (`another_attempt_of(ceiling)` at `worktree_copy_synchronize.rs:177`,
  record answers `ended=0` or `ended=1`,
  notice names hand copying before any removal).
- F5,
  one worktree named twice:
  mended (`named` list in `report_unfilled_records`,
  `worktree_copy_unfilled_record.rs`).
- F7,
  a resumed copy installs without a word about what it left out:
  mended (`worktree_copy_stage_left_out.rs`,
  printed by `worktree_copy_recovery.rs`);
  L5 is its one limit.
- F9,
  a record with no `ended` line read as a kill-cut copy:
  mended (`Ended::AnEarlierReleaseWroteIt`).
- Forced-act findings 4 and 5,
  `0592e6e03b`,
  in `lock/single_owner_claim*.rs` and
  `foundation/the_holders_a_forced_removal_hands_over.rs`:
  I read the claim take-over (rename,
  second listing,
  `hand_over`) and the
  trace seam;
  the detached child itself is the other reader's.
- Finding 10,
  `7c58725b23`,
  `worktree_copying/worktree_removal_said_before_it_runs.rs`:
  I read the new opening-line sentence only.
- Finding 15,
  `service/systemd_dbus_session_address.rs` and `process/a_service_unit_stopped_through_the_accounts_manager.rs`:
  mended by an exact-string refusal (L10).

## What I did not verify, and what I did not reach

Not verified:
no test,
build or program ran (bounds of the brief),
so no finding was shown red.
Not run in fish (L4).
That every
`FailureCode::Unavailable` is answered before a branch moves (only the sites near the landing and the shutdown were traced).
The pathspec rounds were read by names and prose.
The measurements the release cites (ratios,
tick widths,
`SWEEP_CEILING`) were not repeated.

Not read whole:
the test files of landing,
service,
merge,
push,
lock,
worktree,
worktree_copying,
binary and testing (about
42,000 diff lines;
I read the controls named above and outlines of others);
the `binary/` support code (1,782 diff lines,
test infrastructure behind `cfg(test)`);
`testing/` except the words parser;
the 780-line ledger and the second half of
`every_test_wait_is_bounded_tests.rs`;
`health/` and `subvolume/` beyond their diffs;
`service/service_provision_which_program_the_install_is.rs` beyond its diff;
the SPEC and README hunks about forced removal;
the three sections of the findings record were read for their scope and finding lists,
not to the end.

Possible overlap with the other reader,
named and not read in depth:
`worktree/worktree_process_inside.rs`,
`worktree/worktree_process_mount_namespace.rs`,
`foundation/the_holders_a_forced_removal_hands_over.rs`,
`lock/single_owner_claim*.rs` (the forced act's child taking a claim over),
`process/a_service_unit_stopped_through_the_accounts_manager.rs`.

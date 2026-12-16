# Briefs for the Git wrapper's source files over the line limit, split in rounds that share no file

Status:
unapproved and non-final.
Written by a read-only survey round;
the owner declares completion.
`main` as this worktree holds it:
`04c18d982a`,
the branch merged `origin/main` twice,
at 2026-12-02T23:24:29-05:00
and at 2026-12-03T00:33:34-05:00.
The run was ended by a provider's server error at 21:17 and resumed;
nothing of the task changed.

What was done:
measured which files under `package/git-policy/cli/src` stand over the linter's `rust/max-lines` on `main`,
read each one,
wrote four briefs in `keep/briefs.json`,
and sized each piece by `AGENTS.md`'s `SZ1` to `SZ3`.
Nothing was built,
run as a test,
or changed in the repository
(no lint configuration,
allow list,
manifest or lock file was touched);
no issue was opened,
closed or commented on.

## The state, and the command that measures it

The rule is `rust/max-lines`,
300 code lines per `.rs` file as an error,
from `monochromatic-lint.config.jsonc`,
whose `rust` block sets `"max": 300` and whose `rust-exemptions` block turns the rule off for `**/tests/**/*.rs`,
`**/*_tests.rs`,
`**/build.rs`,
`**/fixture/**`,
`**/test-fixture/**`,
`**/invalid/**`,
`**/fuzz/**` and `doc/audit/**`.
`package/git-policy/cli/src/native/**` is not exempt from it (that block turns off `rust/require-rustdoc` only).

The command,
run from the worktree's root at 2026-12-02T23:32:40-05:00,
its whole output kept in `keep/lint-git-policy-cli-src-2026-12-02T23:32:40-05:00.jsonl`:

```sh
/home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint \
 --config monochromatic-lint.config.jsonc 'package/git-policy/cli/src/**/*.rs'
```

It reports 20 `rust/max-lines` findings,
and no file of the crate carries a `monochromatic-lint-disable` for the rule.
Its exit status is 2,
from those 20 errors and from 13 `rust/folder-uses-links`,
one `rust/file-order-in-folder` and one `core/processing-failure` finding (see "Seen on the way").

A second measurement,
`tokei --output json --files package/git-policy/cli/src` (`keep/tokei-git-policy-cli-src-2026-12-02T23:24:29-05:00.json`),
disagrees with the linter on this crate's doc-heavy files,
so the numbers below are the linter's:
tokei reads 554 code lines for `native/health/doctor_filesystem.rs` where the linter reads 337,
487 for `native/repo_read/repo_read_odb.rs` where the linter reports no finding at all,
and 317 for `native/invocation/alias_value.rs` where the linter reads 183.
On files whose doc comments are dense the two agree to a line or two (`native/invocation/entry.rs`:
tokei 643,
linter 644).
A brief or a round that counts with `tokei` alone would name four files the rule does not report:
`repo_read_odb.rs`,
`alias_value.rs`,
`binary_support_observation.rs` and `testing/test_support.rs`.

## The files over the limit on `main`, what each holds and where its seams are

Twenty files,
grouped by folder.
Counts are the linter's own.

### `src/native/invocation/` (a group folder, 10 files)

- `entry.rs` 644:
the program's entry decision.
`HowItRuns`,
`Ending`,
`Pending`,
`Answer`,
`Driving`,
then `plan_invocation` (61),
`plan_with_real_git` (72),
`run_the_action` (97),
`drive` (50),
`run_an_invocation`,
`become_git`,
`become_the_persons_command`,
`become_report`,
`ask`,
`status_of_forwarded`,
`run_process`,
`run_what_a_step_handed_up`.
Seam:
the planning half (`plan_invocation`,
`plan_with_real_git`,
`forwarded_to_self`) against the running half (`drive`,
`run_the_action`,
`ask`,
`become_*`).
Callers:
`plan_invocation` is named in 22 files,
among them `merge/word_merge_corpus`,
`push/` and `lfs/`.
- `management.rs` 514:
one plan per management subcommand.
`plan_management_with_section` (118),
`plan_doctor` (53),
`plan_convert` and `run_convert`,
`plan_migrate` and `run_migrate`,
`plan_service_with`,
`plan_settle`,
`the_route_of`,
and the section builders `host_filesystem_section`,
`host_section_with`,
`filesystem_section_with_link_line`.
Seam:
each subcommand's plan against the section builders and the dispatcher `plan_management`.
Callers:
`plan_management_with_section` in 5 files,
one of them `source_guard`.
- `wrapped_command_notices_snapshots_and_manual_push.rs` 463:
its own name lists three roles.
The notices (`show_push_failures` 116,
`push_notices_for`,
`record_escape_use`),
the held commits (`show_held_commits` 76,
`held_push_lines`,
`commit_name_of`,
`GitShortName`,
`CommitNamer`),
and the snapshot and manual push (`snapshot_before_worktree_removal` 47,
`prepare_manual_push` 49,
`sweep_shadow_pools_of_gone_worktrees`).
Seam:
those three.
- `wrapped_command.rs` 371:
`run_wrapped_command` (118),
`prepare_guarded_command` (52),
`run_commit_if_real` (35),
`recover_before_read_only`,
`stage_ending`,
`refused`,
`WrappedOutcome`.
Seam:
the guarded preparation against the run and its endings.
- `management_service_settle_earlier_batches.rs` 355:
`settle_earlier_batches_action` (80) and the sentences about earlier batches (`way_on` 42,
`unsure_way_on`,
`unsure_program_sentences`,
`unreadable_process_sentences`,
`held_back`,
`line_of`,
`earlier_batches_note`,
`plan_settle_earlier_batches`).
Seam:
the action against its sentences.
Callers of `way_on`:
6 files,
among them `worktree/` and `worktree_copying/`.
- `started_as_git.rs` 342:
whether this process is a real Git's child.
`started_as_git` (26),
`refusal_when_started_as_git` and `refusal_when_started_as_git_among` (25),
`refusal_text` (47),
the chain walk (`chain_ancestors`,
`record_continues`,
`first_marker_above`,
`ancestor_environments`,
`environment_of`,
`chain_marker_and_where`),
`ProcessFacts`.
Seam:
the chain walk against the refusal words.
Callers:
`started_as_git` in 17 files (`binary/`,
`push/`,
`repo_read/`,
`worktree_clone_forced_removal/`),
`refusal_text` in 12.
- `entry_forward_action_planning.rs` 327:
`forward_action` is one function of 217 code lines,
with four small planners beside it (`plan_worktree_add`,
`plan_copy_destination`,
`plan_worktree_remove`,
`plan_removal_target`).
Seam:
inside `forward_action` itself,
by the step it is at.
This file is also changed by the unmerged round on issue 6373.
- `real_git.rs` 311:
finding the real Git.
`candidate_sequence` (28),
`executable_names`,
`common_git_paths` (43),
`search_path_for_real_git` (26),
`process_resolution_inputs` (36),
`ResolutionInputs`,
`Platform`,
`SearchedCandidate`,
`RealGitNotFound`,
`verdict_words`.
Seam:
the candidate search against the verdict.
- `management_arguments.rs` 301:
`parse_management_arguments` (79),
`parse_direct` (61),
`parse_retired` (25),
`record_policy`,
`ManagementAction`,
`ManagementRefusal`,
`RetiredCommand`.
Seam:
the option grammar against each subcommand's parse.
- `global_arguments.rs` 305:
`scan_globals` (98),
`GlobalLayout` (65),
`directory_changes`,
`exec_path_option`,
`option_tokens`,
`without_directory_changes`,
`GlobalScan`,
`GlobalOutcome`.
Seam:
the layout of which global takes a value against the scan.
`GlobalLayout` is named in 18 files.

### `src/native/health/` (a group folder, 2 files)

- `doctor.rs` 347:
`doctor_action_with_section` (76),
`locate_hooks` (63),
`query` (27),
`directory_is_listed_with` (30),
`hook_directories_with` (18),
`path_answer_question`,
`HooksLocation`,
`CheckoutViewpoint`,
`ExplainedReport`.
Seam:
locating the hooks against writing the report.
Callers of `doctor_action`:
6 files,
among them `invocation/`.
- `doctor_filesystem.rs` 337:
`gather_facts` (36) and one builder per topic (`btrfs_lines` 38,
`kernel_argument_lines` 26,
`removal_option_lines` 25,
`zfs_lines`,
`overlay_lines`,
`parse_rootflags`,
`command_line_words`),
`FilesystemFacts`,
`MountSummary`,
`render_section`,
`checkout_section`.
Seam:
gathering the facts against rendering the section.

### `src/native/worktree/` (1 file)

- `mod.rs` 348:
212 `mod` lines,
136 `#[cfg(...)]` lines,
757 `//!` lines,
and no item at all (measured:
every non-comment line is one of those).
Its seams are not item seams:
the file is the folder's module tree and the folder's file list.
Seam:
the module tree itself,
which only a child folder per group of modules changes.

### `src/native/worktree_clone_forced_removal/` (4 files)

- `the_detached_child.rs` 452:
the child that takes the act out of the command's session.
Constants (`THE_RECORDS_ROOT`,
`THE_OUTSIDE_DIRECTORY`,
`THE_CLAIM_STEP`,
`THE_NOTHING_SAID_STEP`),
`TheDetachRefused`,
the three shapes handed to the child (`ThePlanToReread`,
`TheHandedRequest`,
`TheChildsRequest`),
`the_line_can_be_read_within` (36),
the holds and thread readings a control plants (443 to 733 and 913 to 963,
112 code lines),
`detach` (75),
`makes_its_own_session` (60),
`makes_the_act` (51),
`what_the_child_could_not_do` (26),
`the_session_the_line_names`.
Seams:
the control scaffolding,
and what the child does after it holds the request.
Callers:
`a_child_held` and `AChildHeld` in `worktree_clone_removal_proof_and_plan/removal_completion_forced_arm_tests.rs`,
`a_control_reads_the_threads_at_the_fork` and `the_threads_this_process_has` in the same file,
`the_hold_a_control_planted` in `the_progress_file_writes.rs`.
- `the_acts_shapes_and_endings.rs` 335:
the endings.
`end_here` (116),
`end_here_with_stops` (147 to 421,
the loop that makes the endings),
the ending's line (`the_line_of_one_ending`,
`the_signals_of`,
`THE_ASK_ALONE`,
`THE_ASK_AND_THE_KILL`,
`the_points`),
and the four refusal builders (543 to 705).
Seam:
the endings against the refusals.
Callers of the refusals:
`the_path_holders_the_command_ends.rs`,
`the_sentences_of_a_stop_before_the_plan.rs`,
`the_act_the_removal_asks_for_tests.rs`.
- `the_childs_act.rs` 328:
`detach_the_act` (85),
the two lines it prints (43),
the reasons (`TheReasonTheChildIsAsked`,
its impl,
`why_it_runs_in_group`,
`the_reasons_the_weighing_gave`,
73),
and the answer (`make_the_childs_answer`,
`the_guid`,
82).
Seam:
the reasons against the answer.
Callers:
`the_act_the_removal_asks_for.rs` names `the_reasons_the_weighing_gave`.
- `mod.rs` 304:
57 `mod` lines and 245 code lines of `pub use` flat re-exports in 31 blocks.
Seam:
none of its own;
the re-exports go with the crate split's step 6.

### `src/native/worktree_clone_removal_proof_and_plan/` (1 file)

- `removal_head_destroy.rs` 328:
the device trait (`DatasetDestroyDevice`,
`ZfsDevice` impl),
the absence proof (89 to 221:
`the_pinned_parent`,
`CloneAbsence`,
`the_clone_absence`,
`guid_of_reply`),
the re-ask (`TheDestroyAwaited`,
its impl,
`ask_the_destroy_again`,
`TheDestroyReAsk`,
`wait_out_the_pause`),
and the head destroy and its settlement (`HeadDestroyRequest`,
`HeadDestroyed`,
`destroy_the_head`,
`settle_the_head`,
`publish`).
Seams:
the absence proof,
and the re-ask.
Callers of `CloneAbsence` and `the_clone_absence`:
11 files,
among them `worktree_clone_removal_cancel/the_proof_reads.rs` and `worktree_clone_add_route/add_plan_clone_presence.rs`.

### `src/native/process/` (1 file)

- `a_service_unit_stopped_through_the_accounts_manager.rs` 308:
the stop's shapes (`TheUnitsStop`,
`StoppedUnit`,
`UnitNotStopped`,
`LeftBehind`),
the verdict and the two stops (`the_stops_verdict`,
`stop_the_unit`,
`stop_every_locked_unit`),
the vocabulary of a unit's state after the last signal (635 to 857),
and the read of the account's own session bus.
Seams:
the state vocabulary,
and the session bus.
Callers of the vocabulary:
`worktree_clone_forced_removal/the_seams_of_a_stop.rs`,
`the_units_tasks_ended_where_the_stop_did_not.rs` and both folders' tests.

### `src/native/clone_holder_scan/` (1 file)

- `holder_scan.rs` 302:
the request and the answer (`HolderScanRequest`,
`HolderScan`,
its impl),
the five limits,
the detail budget (`DetailBudget`,
its impl,
`bounded_reason`),
and the reading (`scan_holders`,
`scan_one_namespace`,
`causes_of`,
`cause_of`).
Seams:
the detail budget,
and the reading.
`bounded_reason` is read by `holder_scan_tests.rs` through the parent module.

## The briefs

Each is two lines:
its name,
then its one thing,
how it was sized,
and what it waits for.
Full bodies are in `keep/briefs.json`.

- `git-policy-cli-the-forced-removals-three-oversized-files-split-by-role-under-the-line-limit` Split `the_detached_child.rs` (452),
`the_acts_shapes_and_endings.rs` (335) and `the_childs_act.rs` (328) by role into siblings of the same folder,
one commit per file;
sized `fix with a control`,
because real runs met the state at `9e423e7a7c`,
`c369c39fd6`,
`f224770cea` and `c345754d4b` and left each file over the limit;
waits for `fix/git-policy-cli-a-removal-handed-to-its-child-after-the-plan-says-what-force-had-already-done-and-names-the-childs-two-files`,
which is running today and changes `the_childs_act.rs`'s sentences.
- `git-policy-cli-the-head-destroys-absence-proof-moves-to-a-sibling-file-under-the-line-limit` Move the absence proof out of `removal_head_destroy.rs` (328) into `the_clones_absence.rs`;
sized `fix with a control`,
because `6c993d7dfd` took the file from 280 to 328 and left it there;
waits for nothing.
- `git-policy-cli-the-holder-scans-detail-budget-moves-to-a-sibling-file-under-the-line-limit` Move `DetailBudget`,
its impl and `bounded_reason` out of `holder_scan.rs` (302) into `holder_scan_detail_budget.rs`;
sized `fix with a control`,
because `52a87b823a` took the file from 276 to 302 and left it there;
waits for nothing.
- `git-policy-cli-the-units-state-after-the-last-signal-moves-to-a-sibling-file-under-the-line-limit` Move the state vocabulary after the last signal (and `said_of`) out of `a_service_unit_stopped_through_the_accounts_manager.rs` (308) into `the_units_state_after_the_last_signal.rs`;
sized `fix with a control`,
because `c345754d4b` took the file from 299 to 308 and left it there;
waits for nothing.

## What got no brief, and why

### Twelve files of two group folders: a decision is owed

`invocation/entry.rs` (644),
`invocation/management.rs` (514),
`invocation/wrapped_command_notices_snapshots_and_manual_push.rs` (463),
`invocation/wrapped_command.rs` (371),
`invocation/management_service_settle_earlier_batches.rs` (355),
`invocation/started_as_git.rs` (342),
`invocation/entry_forward_action_planning.rs` (327),
`invocation/real_git.rs` (311),
`invocation/management_arguments.rs` (306),
`invocation/global_arguments.rs` (305),
`health/doctor.rs` (347),
`health/doctor_filesystem.rs` (337).

Both folders are group folders:
`layout-allow-list/folder-rule.txt` carries 60 `group-file` lines today,
50 of them for `src/native/invocation` and 10 for `src/native/health`,
and the linter's `shelf_findings` (`package/linter/monochromatic-lint/src/layout_group_folders.rs:111-131`) reports any other file in such a folder as "a group folder holds only its child folders and its `mod.rs`",
whose only remedy is a line on that allow list.
The allow list "may only shrink" (`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`,
"Decision",
line 20),
and the planning record says what that means for exactly these files:
"a split round for a group folder runs after round 7's move,
not before it,
or the owner grants an exception for the about 20 `group-file` lines a split of those eight files needs" (`doc/planning/cli-git-source-layout-target-tree.md`,
the note of 2026-11-26T20:03:52-05:00,
lines 8043 to 8066,
whose sentence at lines 8057 to 8062 reads exactly that).
A child folder per split file is blocked by the same record (it owes the group's summary links and cannot record a use that joins a tolerated loop).
So no brief:
the split cannot run under the records as they stand.

The question in one sentence:
does the owner grant the exception for the `group-file` lines a split of these files needs,
or do their splits wait for the crate split's move (`refactor/git-policy-cli-split-group-into-folders`)?

Two facts a decision-maker wants beside it:

- A real run has met this state and paid for it:
the alpha.50 round made one new file of `invocation/` to keep another file under the budget and took a `group-file` line for it,
and left `entry_forward_action_planning.rs` and `global_arguments.rs` over (planning record,
lines 8070 to 8078),
and the question whether that line stays is already open with the owner (`doc/handover/questions-for-the-owner.md`,
section "The wrapper:
one more line in the folder rule's allow list,
and two more files over the line budget",
line 5490 onward,
which ends "Nothing is built either way until the owner says").
- Round 4 of the crate split met the same wall and chose to grow `entry.rs` instead:
"The loop's home:
`entry.rs`,
at 634 code lines ...
Cost:
the one red file grows" (`doc/handover/questions-for-the-owner.md`,
line 11551 onward).
`entry.rs` is 644 now.

`invocation/entry_forward_action_planning.rs` has a second reason to wait:
the unmerged round on issue 6373 changes it (`fix/git-policy-cli-issue-6373-a-removal-never-destroys-git-work-as-the-project-decided-on-2026-11-12`,
35 commits not on `main`).

### `worktree/mod.rs` (348 code lines): no item to split

Measured:
212 `mod` lines,
136 `#[cfg(...)]` lines,
757 `//!` lines,
and no other code line at all.
A split "by role into sibling files" has nothing to move:
the lines are the folder's module tree,
and a module declared anywhere but this file would change its path from `crate::worktree::x` to `crate::worktree::<child>::x` for every caller.
The number falls when the folder holds fewer direct modules,
which is the crate split's move (`refactor/git-policy-cli-split-group-into-folders`,
"Next",
item 7),
or the owner's answer on the move's shape.
A brief written today would either perform that move early or rename the path of about thirty modules,
which is what 48 code lines of `mod` and `#[cfg]` lines are.
It also has today's work on it:
the live round `fix/git-policy-cli-issue-6428-a-removal-of-a-busy-worktree-its-log-nested-worktrees-and-a-subvolume-do-what-the-survey-found-main-does-not` changes it,
and the unmerged 6373 round changes it too.

### `worktree_clone_forced_removal/mod.rs` (304 code lines): round 6 deletes its bulk

Measured:
57 `mod` lines and 245 code lines of `pub use` blocks (31 of them).
The crate split's step 6 is "step 6,
which rewrites every `use crate::<file>` to name the folder and then deletes the 53 flat re-exports and the 512 named ones" (`doc/planning/cli-git-source-layout-target-tree.md`,
item 6 at lines 8245 to 8248,
`refactor/git-policy-cli-split-flat-re-exports`).
Splitting those 245 lines into a sibling file today would make a file that round deletes,
so no brief;
the file's own count falls with that round.
The first brief adds a few `mod` lines to it and is told to leave its `pub use` blocks alone.

### Nothing was met by `main` already

Every one of the 20 states stands on `main` at `04c18d982a`;
no piece of this work was dropped because `main` already met it.
No file was sized "one stated sentence":
each of the 20 is a linter error,
so each loses the crate's clean lint and each later change's room,
and `SZ1` gives such a state a fix.

## The recorded decisions quoted

- `doc/decision/rust-files-keep-the-300-line-budget-after-the-vertical-reformat.md`,
"The answer":
lines 34 and 35 read "Keep 300,"
and "split everything";
lines 37 and 38 read "and every file over 300 code lines is split by role into sibling files,".
"What follows",
lines 50 to 52,
makes the wrapper's splits round 2 of the crate split's order.
- `AGENTS.md`,
rule `MXL`,
lines 1210 to 1218.
- `AGENTS.md`,
rule `LN7`,
lines 1293 and 1294 ("Never loosen lint rules without prior approval."),
which is why no brief asks for a lint rule or an allow-list line.
- `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`:
"Write less code",
line 1087;
"A split keeps each item's reach and its platform gate",
lines 1106 to 1119;
"A published name takes a line in the list beside the surface control",
lines 1153 to 1176;
"Run the whole `source_guard` module before you report",
lines 1615 to 1624;
"The size budget,
and cutting as you go",
lines 2823 to 2865.
- `doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`,
"Decision",
line 20.
- `doc/planning/cli-git-source-layout-target-tree.md`,
"Next",
item 2,
lines 8005 to 8007 ("one branch per file,
/ before the loop breaks because a split changes a loop's members");
item 2's group-folder note,
lines 8063 to 8095;
item 6,
lines 8245 to 8248 (the flat re-exports);
item 7,
lines 8249 to 8253 (the move).
- `package/git-policy/cli/doc/debt-ledger-2026-11-25.md`,
item 15,
lines 1603 to 1662 (the rule,
the count of 24 files,
and "split each by role into sibling modules,
re-exporting,
never stripping docs (MXL);
one agent per file"),
the note of 2026-11-26T14:09-05:00,
line 1680 ("declared in that folder's `mod.rs` and re-exported,
so no caller changed") and line 1693 ("Each module's own controls pass with the same count before and after").
- `doc/handover/questions-for-the-owner.md`,
line 5490 onward (the open question on one more `group-file` line and two more files over the budget) and line 11551 onward (round 4's choice to let `entry.rs` grow).
- GitHub issue 6869 (closed 2026-12-02),
the precedent for a two-or-three-line overshoot:
its "Done means" paragraph asks for the two files to come under the limit "by splitting each along a role its parts already have (a sibling file per concern,
re-exported from the parent so no caller's path changes)",
and its body says "Both are three and two lines over,
not a design problem".

## Decisions older than the code they speak of

- The planning record's file list for the oversized-file round is the measurement of 2026-11-25 and 2026-11-26:
"the 24 files over 300 non-comment lines",
"of which the largest are `worktree/worktree_remove_hand_over.rs` (569),
`worktree_clone_mount_handler/record_checkout_mode.rs` (437) ..." (lines 8016 to 8040),
and "nine files of the folder are over it now" for `invocation/` (line 8078).
On `main` at `04c18d982a` the count is 20,
none of the named largest is over,
and `invocation/` holds ten files over the limit,
not nine.
The plan's list is history;
the measured list above is today's.
- The debt ledger's item 15 says "24 files over 300 and 30 more at 290 to 300" and names the same largest files (lines 1616 to 1633);
the counts moved with the reformat and with each round's splits,
so the numbers in it are the ledger's day,
not today's.
- The planning note of 2026-11-27 says "the two files of `src/native/worktree` still over `rust/max-lines` are `worktree_remove.rs` (468 code lines) and `mod.rs` (335),
neither of which this round may split or shorten" (lines 8198 to 8202).
`worktree_remove.rs` was split on 2026-11-27 by `4ffab3bd5c` and is 27 code lines now,
so only `mod.rs` stands,
at 348.
That sentence bound its own round,
not this one.

## What I could not judge by reading

- Whether the seams I name leave each part under 300 once the imports and the re-export lines are counted.
I counted the roles' code lines from the files themselves (for example `the_detached_child.rs`'s control scaffolding at 112 code lines,
its act at 137,
`the_childs_act.rs`'s reasons at 73),
and the briefs say a seam that does not fit is a finding;
but only the linter,
run after the move,
settles it.
What would settle it:
the round's own linter run.
- What the published-surface control does with a `pub use` path a split adds,
beyond what its own doc says.
I read `source_guard/nothing_becomes_nameable_from_outside_tests.rs`'s reading rules and the re-export precedent in `worktree_remove.rs`,
but I ran neither the control nor a compiler,
so I wrote the briefs to run the whole module and to move the listed lines rather than asserting an outcome.
What would settle it:
`native:rented:test` on a branch that has done one split.
- Whether a new sibling file in `clone_holder_scan` or `process` changes any `uses/` link or folder-rule finding.
Both folders already hold `uses/` links for the folders their files use,
so a move inside the folder should not,
but I did not run the linter on a tree with the new file.
What would settle it:
the linter on the round's branch.
- Whether the owner wants the group-folder exception at all.
That is a decision,
not a reading,
and it is the question in "What got no brief".
- The linter's `rust/avoidable-closure` rule could not run here (its `core/processing-failure` finding says "cargo dylint exited with 1"),
so my lint run covers every rule except that one;
and no clippy,
check or test was run,
by this round's own rules.
What would settle it:
a run of the crate's own check and clippy on a rented machine.

## Seen on the way

- `main` at `04c18d982a` carries 13 `rust/folder-uses-links` findings and one `rust/file-order-in-folder` finding in this crate,
among them the top doc of `src/native/subvolume/mod.rs`,
which lists `subvolume_what_a_deletion_keeps.rs` before `subvolume_tree_proof.rs`,
a file it uses.
- `tokei`'s `code` column and `rust/max-lines` disagree on this crate's doc-heavy files by up to 150 lines (`health/doctor_filesystem.rs` 554 against 337),
so a count taken with tokei names four files the rule does not.
- The resumed prompt called one rule new:
that no round changes a lint configuration.
No line of `package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md` on `main` at `04c18d982a` holds it.
A grep of that file for `lint` finds nothing.
The same requirement stands in `AGENTS.md` rule `LN7` at lines 1293 and 1294 and in
`doc/handover/cli-git-rust-implementation.md` at line 4320:
"the merge owner refuses any branch that changes lint configuration".
- `the_detached_child.rs` keeps 112 code lines of test-only scaffolding (the holds and thread readings a control plants) inside a release file.

## The state of the machine

No process,
unit,
container or guest of this round is left running:
the round started no `systemd-run` scope,
no container,
no guest and no long-running command;
every command it ran was a read (`git`,
`rg`,
`python3`,
`tokei`,
`monochromatic-lint`,
`pandoc`),
and each ended before the next began.
`packages/git-policy/cli`'s crate was compiled nowhere,
and no machine was rented.

## Files this round left in `keep/`

- `briefs.json`,
the four briefs.
- `report.md`,
this file.
- `lint-git-policy-cli-src-2026-12-02T23:32:40-05:00.jsonl`,
the linter's whole output.
- `tokei-git-policy-cli-src-2026-12-02T23:24:29-05:00.json`,
tokei's per-file counts.
- `inventory-over-limit-files-2026-12-02.json`,
the item list of each of the 20 files.
- `callers-of-the-group-folder-items-2026-12-02.txt`,
which files name each large item of the two group folders.
- `lint-git-policy-cli-src-2026-12-03T00:33:34-05:00.jsonl`,
the same linter run after the second merge of `origin/main`.
- one `lint-of-this-report-` file per proof-reading pass,
each named for the second it ran in.
Every one but the last holds the linter's findings on this report as it then read,
8 in the first,
then 3,
then 2,
then one or two as each edit narrowed them.
The last is empty:
the run that reports no finding on it.

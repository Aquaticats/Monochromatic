# Briefs for split round 2: none can start, and the one question that holds all fourteen

## What the coordinating session did with this report

Unapproved and non-final.
A read-only round wrote this report in the night of 2026-12-08;
the coordinating session copied it here at the clock reading 2026-12-08T03:35:31-05:00,
without its section on the state of the machine,
with home paths shortened.

- The session had started this round on its own belief that the fourteen files over the budget by more than
  path growth could be split while the tree-wide rewrites run,
  as the first one was.
  This report shows that belief was wrong,
  and the session takes it back:
  twelve of the fourteen stand in a folder that holds child folders,
  where every new sibling file costs a line of the folder rule's allow list,
  which the owner's rule of 2026-11-25 lets only shrink;
  the other two are index files with no item to move.
- So nothing is started from it.
  The fourteen wait for the move of every folder,
  as the session's recorded choice of 2026-12-07 has it,
  and the five that crossed on path growth wait for the closing brief after the last tree-wide rewrite.
- Its question,
  whether a split may add those lines,
  is one the owner's answer of 2026-11-26 already covers
  ("a file whose split would add an allow-list line waits"),
  and its neighbour stands with the owner in `doc/handover/questions-for-the-owner.md`;
  the session asks nothing new before the split's command reads finished.
- The measured seams of the twelve files
  (section "The seams,
  measured,
  for the round that gets the question answered") are what the briefs are written from when the move has merged.

Status:
unapproved and non-final.
Written by a read-only survey round on 2026-12-08;
the owner declares completion.

`main` as this worktree holds it:
`85dda6b7f4`,
whose `git log --format='%h %cI' -1` answers `85dda6b7f4 2026-12-08T03:01:10-05:00`,
and on which `git rev-parse HEAD origin/main` answers `85dda6b7f4` and `b6e06f935e`.
`origin/main` stands three commits further on
(`git log --oneline HEAD..origin/main`),
all of them outside the Git wrapper's crate:
a `cargo-shadow` release,
a documentation round on the split's command,
and the merge of both (`git diff --stat HEAD origin/main` lists `doc/planning/cli-git-source-layout-target-tree.md`,
`doc/handover/questions-for-the-owner.md`,
`package/cargo-shadow/cli/Cargo.toml`,
`package/cargo-shadow/cli/Cargo.lock`).
The three bring no Rust and change none of the nineteen files this report measures.

What this round did:
measured the linter's `rust/max-lines` findings over the crate's sources on `main`,
read each of the fourteen files and the records that bear on them
(the twelve by the items each holds,
the two `mod.rs` files by the kinds of line each holds),
took the five that crossed on path growth from the linter's own findings and the session's record of them,
measured what a new sibling file in each of the two group folders costs,
walked every unmerged branch that touches the fourteen,
read the prompts of the 26 rounds running today,
and wrote **no brief**,
because every one of the fourteen waits on a decision that is recorded
and still open,
and no split of any of them lands without breaking a rule the owner set.
`keep/briefs.json` is therefore the empty list,
so there is no brief to name in two lines:
this task's work is the question below and the measured seams that would fill twelve briefs.
No file of the repository was changed and nothing was committed or pushed,
so this round merged nothing into its branch:
its work is a reading,
and the three commits `origin/main` stands ahead by touch no file it measures.
No code was built,
no test or control was run,
and no machine was rented.

## The state on `main` today, and the command that measures it

The rule is `rust/max-lines`:
300 code lines per `.rs` file,
as an error
(`monochromatic-lint.config.jsonc`,
the `rust` block,
whose `files` list is `**/*.rs` and whose `rust-exemptions` block turns the rule off for `**/*_tests.rs`,
`**/tests/**/*.rs`,
`**/build.rs` and the fixture and fuzz folders).

The command I ran from the worktree's root at 2026-12-08T03:06:11-05:00,
its whole output kept in `keep/lint-git-policy-cli-src-2026-12-08T03:06:11-05:00.jsonl`,
and the 19 findings alone in `keep/rust-max-lines-findings-2026-12-08T03:06:11-05:00.txt`:

```sh
# run from the worktree's root
.cache/toolchain-bin/monochromatic-lint \
 --config monochromatic-lint.config.jsonc 'package/git-policy/cli/src/**/*.rs'
```

It reports 19 `rust/max-lines` errors,
each count the linter's own
("blank and comment lines excluded"),
so round 2 of the split's command reads 19 files over the budget,
as the merge message of `e6b413c44e` says it does
(`Round 2 of the split's command reads 19 files`).
The same run reports 47 `rust/folder-uses-links` errors,
one `rust/file-order-in-folder` error,
one `core/processing-failure` error for the closure rule's dylint driver,
and the Markdown rules' findings over the crate's Markdown;
none of those is this task's.

The fourteen that stand over by more than path growth,
with today's counts:

- `invocation/entry.rs`, 645.
- `invocation/management.rs`, 544.
- `invocation/wrapped_command_notices_snapshots_and_manual_push.rs`, 484.
- `health/doctor.rs`, 383.
- `invocation/wrapped_command.rs`, 366.
- `worktree/mod.rs`, 367.
- `invocation/entry_forward_action_planning.rs`, 358.
- `invocation/management_service_settle_earlier_batches.rs`, 355.
- `invocation/started_as_git.rs`, 340.
- `health/doctor_filesystem.rs`, 337.
- `worktree_clone_forced_removal/mod.rs`, 312.
- `invocation/management_arguments.rs`, 310.
- `invocation/real_git.rs`, 304.
- `invocation/global_arguments.rs`, 305.

The five that crossed the budget only because the removal of re-exports wrote longer paths,
which the session's decision of 2026-12-08T01:26 sends to round 2's closing brief:

- `health/doctor_zfs_route/route_checks.rs`, 310.
- `worktree_clone_unmount/staging_claim.rs`, 303.
- `health/doctor_zfs_route/mod.rs`, 301.
- `service/service_server_start_by_the_wrapper.rs`, 301.
- `worktree_clone_unmount/staging_calls.rs`, 301.

Every one of the nineteen stands as an error on `main` today,
and a real run has met every state:
a round merged each file over the budget and left it there,
and the merge message of `2d5560e5eb` names the five that crossed on paths alone.
So no piece of this work is met by `main`,
and no piece is sized "one stated sentence".

## What the task note says, and what `main` and the records answer

The task note (task 753,
an agent's own note and not the owner's words) says four things this round checked:

- "ROUND 2 READS 19 FILES ON MAIN AT `e6b413c44e`".
That holds:
  the linter reads 19 today,
  and the merge message says so.
- "THE NINETEEN THAT STAND" lists 19 files at the counts the note gives.
The list is the same 19 files;
  the counts moved with the merges since
(`entry.rs` 653 then and 645 now,
  `management.rs` 549 and 544,
`wrapped_command_notices_snapshots_and_manual_push.rs` 490 and 484,
`health/doctor.rs` 392 and 383,
  `wrapped_command.rs` 371 and 366,
`entry_forward_action_planning.rs` 365 and 358,
  `started_as_git.rs` 343 and 340,
`real_git.rs` 308 and 304,
  `management_arguments.rs` 305 and 310).
- "The `invocation` folder holds nine of them".
`main` holds ten of the fourteen in `invocation/`;
  the count of nine is a day older than the tree.
- "WHAT CAN RUN NOW ... the fourteen files that are over by more than path growth are split by briefs of their own,
  one file a brief,
  as the first was".
This is the claim the rest of this report answers,
  and `main` and the records do not bear it:
every one of the fourteen needs either an allow-list line the owner forbade or a child folder
the plan's own note blocks,
  and a recorded choice of 2026-12-07,
  veto open,
  says they wait.

The first split the note points at (`commit_index_named_worktree_entries.rs`,
merged as `e6b413c44e`) ran **without** either cost,
and its merge message says why:
"both are placed by the split rule under commit_index's row,
so no placement row is written and no layout allow list changed".
`src/native/commit/` holds no child folder
(`find package/git-policy/cli/src/native/commit -maxdepth 1 -type d` answers that folder alone),
so a new sibling there is no `group-file` finding.
That is the difference between the one file that could split and the fourteen that cannot.

## Why no brief can be written for the fourteen

### The twelve files in the crate's two group folders

`src/native/invocation/` holds 100 `.rs` files and one child folder
(`typed_network_command_relay/`);
`src/native/health/` holds 17 `.rs` files and three child folders
(`doctor_zfs_route/`,
`sanoid_coverage/`,
`uses/`).
Both are group folders in the linter's sense,
and every file directly in one of them is a `group-file` finding that only an allow-list line tolerates.

Measured,
not inferred:
the linter run with the two layout rules on and **no** allow list
(`keep/probe-layout-no-allow-list.jsonc`,
its whole output in `keep/probe-layout-no-allow-list-findings-2026-12-08T03:13:32-05:00.jsonl`) prints 62 findings of the shape "src/native/invocation holds the file entry.rs,
but a group folder holds only its child folders and its mod.rs",
52 for `invocation/` and 10 for `health/`.
`package/git-policy/cli/layout-allow-list/folder-rule.txt` holds exactly those 62 `group-file` lines,
and nothing else (`rg --count-matches '^group-file ' answers 62`).
So a second half placed beside its subject in either folder,
declared in the folder's index as a split must declare it,
is one more such finding,
and the finding's only remedy is one more line.
The rule reads the modules a `mod` line reaches and nothing else
(`package/linter/monochromatic-lint/src/layout_folder_index_files.rs`,
`files_by_folder`,
line 229 onward),
so a file nobody declares is not the finding;
a split's new file is.

The owner forbade growing that list
(`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`,
"Decision",
line 20:
"The loops and mutual uses that exist today go on an allow-list that may only shrink,
so new code cannot add one";
and "What the list holds",
line 111:
"each line is deleted when its finding goes").
A child folder per new sibling is blocked by the plan's own note of 2026-11-26T20:03:52-05:00
(`doc/planning/cli-git-source-layout-target-tree.md`,
lines 9215 to 9223):

> A new sibling file there is one more such finding,
> and its only remedy is a line,
> so a split of this folder cannot run while that list may only shrink;
> a child folder per split file is blocked too,
> because a use by that child which joins a loop the list tolerates
> cannot be recorded by any line,
> and the child owes the group's summary links,
> which the decision of 2026-11-25 defers until the loops break.
> So a split round for a group folder runs after round 7's move,
> not before it,
> or the owner grants an exception for the about 20 `group-file` lines
> a split of those eight files needs,
> which round 9 deletes once the files are child folders.

The first half of that "so" is a decision of the owner's
(`doc/decision/rust-files-keep-the-300-line-budget-after-the-vertical-reformat.md`,
"What follows",
line 53:
"a file whose split would add an allow-list line waits for the loop break that frees it"),
and the session applied it to exactly these files on 2026-12-07
(`doc/handover/questions-for-the-owner.md`,
line 4328 onward,
section "The wrapper's oversized files wait for the move of its folders into child folders
(taken 2026-12-07T17:14:34-05:00,
veto open)":

> Fourteen files under `package/git-policy/cli/src` stand over the 300-line budget,
> and a split of any of them inside a folder that holds child folders would add an allow-list line
> the owner's rule of 2026-11-25 forbids (the list only shrinks).
> ...
> the layout plan's item 7 moves each source folder into its child folders first
> ...
> which deletes about 62 allow-list lines,
> and the files then split with no new line.

That section also names,
as not taken,
"an exception of about 20 lines the move would delete later" and
"splitting a file into a child folder of its own group folder").
The newest word on when a file may split sooner is the session's of 2026-12-08T01:26:03-05:00,
which carves out only one case
(`doc/planning/cli-git-source-layout-target-tree.md`,
lines 7954 to 7957):

> Round 2's closing brief runs after the last such rewrite and takes every file then over.
> A file far over the budget,
> in a folder with no child folders,
> can be split sooner by a brief of its own.

Both group folders hold child folders,
so that case does not reach the twelve.

What the split would cost,
counted from each file's items
(`keep/code-lines-per-proposed-part-2026-12-08.txt`):
`entry.rs` 645 code lines divide by role into parts of 203,
109 and 214,
so two new files;
`management.rs` 544 into 189,
131 and 156,
two more;
`wrapped_command_notices_snapshots_and_manual_push.rs` 484 into 181,
119 and 120,
two more;
`wrapped_command.rs` 366 into 142 and 148,
one;
`health/doctor.rs` 383 into 185 and 164,
one;
`entry_forward_action_planning.rs` 358 into 259 and 50,
one;
`management_service_settle_earlier_batches.rs` 355 into 97 and 225,
`started_as_git.rs` 340 into 95,
140 and 82,
`health/doctor_filesystem.rs` 337 into 103,
154 and 61,
`management_arguments.rs` 310 into 99,
98 and 86,
`real_git.rs` 304 into 106,
119 and 18,
and `global_arguments.rs` 305 into 63,
122 and 117.
Nineteen new sibling files in all,
so nineteen `group-file` lines,
which is the "about 20" the plan's note priced and the session declined.

### `src/native/worktree/mod.rs`, 367 code lines

Measured by script (`keep/composition-of-the-two-index-files-2026-12-08.txt`):
230 `mod` lines,
137 `#[cfg(...)]` lines,
824 top doc lines,
and no other code line at all.
There is no item to move,
so "split by role into sibling files" has nothing to act on.
A child folder inside `worktree/` would make that folder a group folder,
and then each of its 344 `.rs` files directly in it becomes a `group-file` finding no line may record.
The number falls when the folder holds fewer direct modules,
which is the move's own work
(`doc/planning/cli-git-source-layout-target-tree.md`,
"Next",
item 7 at line 9417).
`worktree/` is the one folder of the fourteen with no child folder,
so the newer rule of 2026-12-08 would let a brief run here sooner;
what it cannot give is a seam,
because the file holds no items.

### `src/native/worktree_clone_forced_removal/mod.rs`, 312 code lines

Measured by the same script:
64 `mod` lines,
2 `#[cfg(...)]` lines,
one `#[path]` line,
25 `pub use` blocks holding 189 re-exported names,
6 single-line `pub use` statements,
and 366 top doc lines.
Every code line is a module declaration or a re-export of the folder's public surface;
no item of the folder is defined here.

Moving the re-export blocks into a sibling file leaves the parent reaching them only by a glob re-export,
which is a finding of the same folder rule that the list would have to grow for
(three `glob` lines stand on the list today),
and moving them into a child folder makes this folder a group folder and puts its 115 files on the list.
No record sends a `mod.rs`'s by-name re-exports away:
the plan's "Removal of the flat re-exports" sends the "126 non-index `pub use` lines" away,
and this file is an index.
The file already carries a comment saying so
(`src/native/worktree_clone_forced_removal/mod.rs`,
the comment over `pub use the_unmount_stage::take_the_copy_out;`):
under its `// What:` marker,
"the stop's fallback is named by its module path wherever a round reads it,
so this folder re-exports none of its names.",
and under `// Why:`,
"eight more re-export lines here would put this file past the linter's own code-line limit".
At 312 it is 12 lines over,
not "far over" the budget,
so the newer rule's "far over" does not reach it either.

The 2026-12-03 survey predicted the crate split's step 6 would delete this file's bulk.
That prediction is now false:
item 6 ran as the removal of re-exports outside index files,
merged as `2d5560e5eb`,
and it did not touch this file (`git show --stat 2d5560e5eb -- <the file>` is empty).
So this is the one of the fourteen whose old reason has expired,
and it still has no decided seam.

### The five that crossed on path growth

`health/doctor_zfs_route/mod.rs` (301),
`health/doctor_zfs_route/route_checks.rs` (310),
`service/service_server_start_by_the_wrapper.rs` (301),
`worktree_clone_unmount/staging_calls.rs` (301) and `worktree_clone_unmount/staging_claim.rs`
(303) are over only because the removal of re-exports wrote longer paths,
which the session decided on 2026-12-08T01:26 is not held for them
(`doc/planning/cli-git-source-layout-target-tree.md`,
line 7954 onward).
They are round 2's closing brief's,
which runs after the last tree-wide rewrite,
and this round is not that brief.

## What the fourteen wait on, and what runs today

The move that frees the twelve is plan item 7,
`refactor/git-policy-cli-split-group-into-folders`,
"one commit per source folder of the rescan's list,
bottom first,
which is the move the placement table describes" (`doc/planning/cli-git-source-layout-target-tree.md`,
line 9417).
No round is running it.
The 27 services `systemctl --user --no-ask-password list-units --type=service --state=running 'pi-*' --no-legend`
prints at 2026-12-08T03:20 are this round's own and 26 others,
which `keep/running-rounds-2026-12-08.txt` lists by name with the prompt each was started from:
10 rounds that break one loop between files or folders,
four rounds of the split's command (its own TypeScript),
the re-exports' second round,
the byte-test round,
the test-folders lift,
three rounds of a library's files,
three rounds of the wrapper's controls,
one kill-sweep round,
the folder-moving tool's round,
whose merge `9934f07a8d` is on `main`,
and two survey rounds of other tasks.

Three running rounds name files of the fourteen in their prompts,
so even with the exception each brief would have to wait by name:
`git-policy-cli-the-forty-seven-file-loop-between-the-earlier-names-and-the-earlier-service-journal-is-gone`
names `management_service_settle_earlier_batches`,
`git-policy-cli-the-four-file-loop-between-the-forwarded-index-write-and-the-pull-step-is-gone`
names `entry_forward_action_planning`,
and `git-policy-cli-the-two-file-loop-between-the-recorded-git-and-its-resolution-is-gone` names `real_git.rs`.
The re-exports' second round and the byte-test round name none of them.

Every unmerged branch together holds 158 commits that touch the fourteen
(one walk,
`git log --remotes --not origin/main --name-only -- <the fourteen paths>`,
kept as `keep/unmerged-walk-over-the-fourteen-2026-12-08.txt`):
21 commits for `worktree/mod.rs`,
10 each for `entry_forward_action_planning.rs` and `wrapped_command_notices_snapshots_and_manual_push.rs`,
9 for `entry.rs`,
3 each for `real_git.rs`,
`management.rs` and `wrapped_command.rs`,
2 each for `management_arguments.rs` and `management_service_settle_earlier_batches.rs`,
and 1 each for `health/doctor.rs`,
`health/doctor_filesystem.rs`,
`global_arguments.rs`,
`started_as_git.rs` and `worktree_clone_forced_removal/mod.rs`.
A brief written after the question is answered names them again.

## The seams, measured, for the round that gets the question answered

What each of the twelve files holds now,
and the seam a split would take,
read from `keep/outlines-of-the-twelve-files-2026-12-08.txt` and `keep/uses-between-the-proposed-parts-2026-12-08.txt`:

- `entry.rs` (645):
  the file's own doc reads "Decide what one `git` invocation of the native wrapper does,
  and perform it".
  The planning half (`forwarded_to_self`,
  `home_directory`,
  `plan_invocation`,
  `plan_with_real_git`,
  the `const`s,
  and the types `HowItRuns`,
  `Ending`,
  `Pending`,
  `Answer`,
  `Driving`,
  203 code lines) against the half that ends a run or a step (`ask`,
  `status_of_forwarded`,
  `overlay_with_the_marker`,
  `become_the_persons_command`,
  `become_git`,
  `become_report`, 109) against the run itself (`run_process`,
  `run_the_action`,
  `run_an_invocation`,
  `run_what_a_step_handed_up`,
  `drive`,
  214).
  The uses run one way:
  the planning half names no function of the other two,
  the ending half names the planning half's types,
  and the run names both.
- `management.rs` (544):
  one plan per management subcommand.
  The dispatcher and the two words (`plan_management`,
  `plan_management_with_section`,
  `plan_management_with_sections`,
  `retired_name`,
  `retired_explanation`,
  `scope_pathspecs`, 189) against `plan_doctor`,
  `the_route_of` and the section builders (131) against the subcommand plans (`plan_service`,
  `plan_service_with`,
  `plan_settle`,
  `plan_migrate`,
  `run_migrate`,
  `plan_convert`,
  `run_convert`,
  156).
  The section builders and the subcommand plans name each other today
  (`plan_service_with` calls `plan_service`;
  `plan_convert` calls `answer` and `optional_real_git`),
  so this seam needs `answer` and `optional_real_git` in the dispatcher's file to run one way.
- `wrapped_command_notices_snapshots_and_manual_push.rs` (484):
  its own name lists three roles.
  The notices (`record_escape_use`,
  `show_push_failures`,
  `push_notices_for`,
  181),
  the held commits (`show_held_commits`,
  `held_push_lines`,
  `commit_name_of`,
  `GitShortName`, 119) and the snapshot and manual push (`snapshot_before_worktree_removal`,
  `sweep_shadow_pools_of_gone_worktrees`,
  `manual_push_directory`,
  `prepare_manual_push`,
  120).
  The notices half calls `held_push_lines` and `GitShortName`,
  so it must come after the held commits in the folder's order.
- `wrapped_command.rs` (366):
  the wrapped command's own run (`run_wrapped_command`,
  `stage_ending`, 142) against the preparation (`WrappedOutcome`,
  `refused`,
  `prepare_guarded_command`,
  `run_commit_if_real`,
  `recover_before_read_only`,
  `push_is_dry_run`,
  `every_policy`,
  148).
  The run names `WrappedOutcome` and `refused` and every preparation function,
  and the preparation names `WrappedOutcome` and `refused`,
  so today the pair names each other and the seam needs the outcome type on one side only.
- `entry_forward_action_planning.rs` (358):
  `forward_action` alone is 254 code lines,
  and the four small planners beside it (`plan_worktree_add`,
  `plan_copy_destination`,
  `plan_worktree_remove`,
  `plan_removal_target`, 50) are a seam that costs nothing:
  `forward_action` names all four and none of them names it.
- `management_service_settle_earlier_batches.rs` (355):
  `settle_earlier_batches_action` (80) and
  `plan_settle_earlier_batches` (17) against the sentences about earlier batches
  (`way_on` 42,
  `unsure_way_on`,
  `program_sentences`,
  `unsure_program_sentences`,
  `unreadable_process_sentences`,
  `held_back`,
  `say_condition`,
  `is_still_open`,
  `git_context_of`,
  `line_of`,
  `unanswered_line`,
  `earlier_batches_note`).
- `started_as_git.rs` (340):
  whether this process is a real Git's child (`own_identity`,
  `mark_real_git_start`,
  the start counts,
  `record_marker`,
  `continues_this_start`,
  `chain_marker_among`,
  `chain_marker_and_where`,
  `ProcessFacts`,
  `started_as_git`, 95) against the chain walk (140) against the refusal words (`refusal_text`,
  `WAYS_OUT_TEXT`,
  `refusal_when_started_as_git`,
  `refusal_when_started_as_git_among`,
  82).
  The walk and the decision name each other today through `parent_pid` and `marker_of_pair`,
  so those two small items must go with the walk to make the seam run one way.
- `real_git.rs` (304):
  the search (`candidate_sequence`,
  `search_path_for_real_git`,
  `host_platform`,
  `process_resolution_inputs`, 106) against the candidates
  (`Platform`,
  `ResolutionInputs`,
  `SearchedCandidate`,
  `executable_names`,
  `common_git_paths`,
  `candidate_identity`,
  `lexically_tidied`, 119) against the verdict (`RealGitNotFound`,
  `verdict_words`,
  18).
  The uses run one way,
  the verdict last.
- `management_arguments.rs` (310):
  the option grammar (`parse_management_arguments`,
  `record_policy`,
  `is_option_token`, 99) against each subcommand's parse (`parse_direct`,
  `parse_retired`, 86) against the words it answers with (`MANAGEMENT_USAGE`,
  `MANAGEMENT_HELP`,
  `RetiredCommand`,
  `ManagementAction`,
  `ManagementRefusal`,
  98).
  `record_policy` and `is_option_token` are called only by the parses,
  so they belong there for the seam to run one way.
- `global_arguments.rs` (305):
  the six option tables and `takes_value` (63) against the scan
  (`GlobalScan`,
  `scan_globals`,
  `global_layout`,
  `GlobalOutcome`,
  `GlobalLayout`, 122) against the questions asked of the prefix (117).
  The uses run one way,
  the tables first.
- `health/doctor.rs` (383):
  locating the hooks (`HooksLocation`,
  `hook_directories`,
  `directory_is_listed_with`,
  `query`,
  `path_answer_question`,
  `locate_hooks`, 164) against writing the report (`doctor_action`,
  the section builders,
  `ExplainedReport`,
  185).
  Only the report half names the hook half.
- `health/doctor_filesystem.rs` (337):
  gathering the facts (`MountSummary`,
  `FilesystemFacts`,
  `command_line_words`,
  `parse_rootflags`,
  `gather_facts`, 103) against the lines it prints
  (154) against the checkout's section (`checkout_section`,
  its two readings,
  61).
  One way:
  the lines name the facts,
  the checkout names both.

Each of these is a reading of item bodies and of the names they hold,
not a proof;
the round that splits one confirms each call and each attribute before it moves anything.

## How the pieces were sized

By `AGENTS.md` rules `SZ1` to `SZ3`:
each of the fourteen is a state a real run has met (the linter's error on `main`,
carried there by merges),
and each loses the crate's clean lint and the room a later change asks for in these files,
so each would be a "fix with a control" in size.
None is "one stated sentence",
and none is a state that loses nothing.
The remedy itself is the question:
the cheapest change that makes the tree safe is already decided (wait for the move),
and it is the state `main` is in today.

## What got no brief, and why

- The twelve files of `invocation/` and `health/` listed above:
  a split of any of them needs nineteen `group-file` lines,
  which the owner's decision of 2026-11-25 forbids,
  and a child folder per sibling is blocked by the plan's note of 2026-11-26;
  the session's recorded choice of 2026-12-07 (veto open) waits for the move.
- `worktree/mod.rs` (367):
  no item to split,
  and a child folder would put 344 files on the list.
- `worktree_clone_forced_removal/mod.rs` (312):
  nothing but module lines and the folder's re-export surface,
  which no record sends away;
  a glob re-export or a child folder would each grow the list.
- The five that crossed on path growth:
  round 2's closing brief's,
  after the last tree-wide rewrite,
  by the session's decision of 2026-12-08T01:26.

No piece of this task is met by `main`,
so none is dropped for that reason.

## The question that is owed, with its options, how each works, and what each costs

One sentence:
may a round that splits a file inside a folder that holds child folders add the `group-file`
line each new sibling costs (nineteen lines for the twelve files,
62 today),
or do the twelve wait for the move of the folders into child folders that plan item 7 makes?

The two records it sets against each other are the owner's answer of 2026-11-26
("Keep 300,
split everything",
with "a file whose split would add an allow-list line waits for the
loop break that frees it") and the owner's rule of 2026-11-25 (the list "may only shrink").
They meet on exactly these files,
and the session's choice of 2026-12-07 took the second.

### A: wait for the move (the state today)

How it works:
plan item 7 moves each source folder into its child folders under the one level of groups the
owner chose on 2026-11-07;
each file that moves stops being a `group-file` finding,
its line is deleted as part of the move,
and the oversized files then sit in child folders and split with no new line.
The placement data gives each of the twelve its own target file name
(`doc/planning/cli-git-source-layout-groups.json`,
`after_the_reformat.placements`:
`entry` to `deciding_what_one_git_command_does` under `what_happens_when_you_type_a_command`,
`doctor` to `doctor` under `checking_that_your_setup_works`,
and so on).

- Pros:
  it is the route the plan orders and the session took;
  it deletes lines instead of adding them;
  every later split of every file in those folders is free of this question;
  the move is needed anyway,
  so the wait is not new work.
- Cons:
  it is the largest rewrite the layout plan holds,
  and every use in the crate names its folder again;
  the fourteen stay over the budget until the move runs,
  and the two `mod.rs` files past
  that.
- What must be true before it can run:
  the moving tool must place every file,
  and its last dry run reads 47 folders,
  refuses 10 of them
  for a crate the split has not lifted,
  and reports "2,679 files placed and 64 refused",
  writing nothing (`package/git-policy/cli/doc/the-mover-moves-every-folder-one-whole-move-at-a-time-2026-12-08.md`,
  lines 623 to 636).

### B: the owner grants the exception

How it works:
each split round adds one `group-file` line for each sibling it makes in `invocation/` or `health/`;
the plan's own note prices this at "about 20 `group-file` lines a split of those eight files needs,
which round 9 deletes once the files are child folders",
and a real run has done it once,
unratified (`entry_zfs_slot_commands_the_unread_place.rs`,
added by the alpha.50 round,
still on the list today,
and the question whether that line stays is still with the owner,
`doc/handover/questions-for-the-owner.md`,
section "The wrapper:
one more line in the folder rule's allow list,
and two more files over the line budget",
which ends,
at line 6258,
"Nothing is built either way until the owner says.").

- Pros:
  twelve budget errors clear,
  one round each,
  from the day the answer lands;
  the lines are named,
  dated,
  and deleted by the move that was always going to delete them;
  nothing else in the tree changes.
- Cons:
  the list grows by nineteen lines while the owner's rule says it only shrinks;
  each split writes a sibling into a group folder that the move undoes;
  the files the merge message of `2d5560e5eb` pushed over would then be the only "path growth" case left,
  and the rule that exempts them looks odd beside one exception made for the same reason.

### C: split into a sibling that already stands

How it works (a suggestion,
not a record of the project):
no file is added;
a role moves into an existing sibling of the same folder that has room,
such as `entry_forward_action_planning.rs`'s four planners into `entry_forward_action_planning.rs`'s
neighbour or `global_arguments.rs`'s prefix questions into `global_arguments_pathspec_modes.rs`.
No `group-file` line is added,
because the count of files does not change.

- Pros:
  it clears a budget error without growing the list and without a child folder.
- Cons,
  and what argues against it:
  every file of the crate is named for the one role it holds (`AGENTS.md` rules `MKY` and `VGW`),
  so a role moved into a neighbour makes that neighbour's name say something it does not hold,
  and its top doc would need rewriting to match;
  the split's own pattern,
  as the first one ran,
  is a new sibling whose items move unchanged
  (`e6b413c44e`:
  "13 of 13 blocks in exactly one new file with the same text");
  no record of the project names this shape,
  so it needs a decision before a brief can rest on it.

### D: split a file into a child folder of its own group folder

How it works:
the file's halves move into a child folder named for what one of them does,
the group's `mod.rs` declares that folder,
and the files that reach the halves name the child folder.
No new `group-file` line is added,
because the new files are not directly in the group folder.

- Pros:
  it clears a budget error without growing the list,
  and it is the shape the move gives every file anyway.
- Cons:
  the plan says "a child folder per split file is blocked too",
  because a use the new child makes which joins a tolerated loop cannot be recorded by any line and the child owes the group's summary links;
  a split of a `mod.rs` this way is what makes the folder a group folder.

Ranking:
B > A > C > D on the one thing the task wants,
which is the twelve files under the budget.

- B over A:
  B delivers twelve splits now and pays nineteen lines the move deletes;
  A delivers nothing until a rewrite the mover cannot yet run,
  and leaves `entry.rs` at 645 meanwhile.
- A over C:
  A is the plan's route and needs no new decision;
  C needs a decision and changes what every file of the folder is named for.
- C over D:
  C adds no folder and no summary link,
  where D adds both and joins the loops question.

If the answer is B,
the order is the one the first split ran,
and the twelve briefs can be written from this report:
one branch per file,
one commit per file,
the items moved unchanged,
`pub(crate)` where a sibling calls them,
no re-export outside an index file,
and the folder's file list in dependency order.
If the answer is A,
this task has no work until the move merges,
and its closing brief takes the five plus whatever the move pushes over.
If the answer is C or D,
one file on a branch decides it first.

## Every recorded decision this report quotes, with path and lines

- `doc/decision/rust-files-keep-the-300-line-budget-after-the-vertical-reformat.md`:
  "The answer",
  lines 34 and 35 ("Keep 300,"
  and "split everything"),
  line 38 ("and every file over 300 code lines is split by role into sibling files,"),
  and "What follows",
  lines 50 to 53 (the wrapper's splits are round 2 of the crate split's order,
  and "a file whose split would add an allow-list line waits for the loop break that frees it").
- `doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`:
  "Decision",
  line 20 (the allow list "may only shrink,
  so new code cannot add one");
  "What the list holds",
  line 111 ("each line is deleted when its finding goes");
  "Wiring uses merge with their findings unrecorded" (owner,
  by 2026-11-28T01:54:18-05:00),
  lines 115 to 118 (a use that joins a tolerated loop is "a finding with an empty key,
  so no line of the list can record it").
- `doc/handover/questions-for-the-owner.md`:
  line 4328 and onward,
  section "The wrapper's oversized files wait for the move of its folders
  into child folders (taken 2026-12-07T17:14:34-05:00,
  veto open)" with its four ways and the one taken.
- `doc/planning/cli-git-source-layout-target-tree.md`:
  the note of 2026-11-26T20:03:52-05:00 on `invocation/` as a group folder,
  lines 9211 to 9245;
  "The rule from here",
  lines 7947 to 7957 (the tree-wide rewrite is not held for a file whose paths grew,
  "Round 2's closing brief runs after the last such rewrite and takes every file then over",
  and a file far over in a folder with no child folders may split sooner);
  "Next",
  item 2 at line 9164 (the splits run "before the move because a split changes which files exist"),
  item 6 at line 9413 (the flat re-exports),
  item 7 at line 9417 (the move);
  "Removal of the flat re-exports" (only the "126 non-index `pub use` lines" go).
- `AGENTS.md`:
  rule `MXL` at line 1210 (split into sibling files,
  never strip docs),
  rule `LN7` at line 1293 (never loosen lint rules without prior approval),
  rules `SZ1` to `SZ3` at lines 308 to 320,
  and rule `MKY`,
  `VGW` for the file names.
- `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`:
  "Write less code" at line 1121,
  "A split keeps each item's reach and its platform gate" at line 1149,
  "A published name takes a line in the list beside the surface control" at line 1196,
  "The size budget,
  and cutting as you go" at line 2963,
  "One round's check,
  clippy and tests run on a rented machine" at line 1781.
- The linter's own rule text:
  `package/linter/monochromatic-lint/src/layout_group_folders.rs`,
  `shelf_findings` at line 85 onward,
  the finding "a group folder holds only its child folders and its mod.rs."
  at line 119,
  and the key `group-file` it is written with.
- `package/git-policy/cli/layout-allow-list/folder-rule.txt`,
  62 `group-file` lines,
  52 for `invocation` and 10 for `health`.

## Decisions and records older than the code they speak of

- The plan's note of 2026-11-26 says "a split of those eight files" and "about 20 `group-file` lines";
  `main` holds ten oversized files in `invocation/`,
  and the nineteen new siblings the twelve need is that count's own arithmetic,
  not eight.
- The plan's note says nothing of the two `mod.rs` files;
  the 2026-12-03 survey predicted item 6 would delete `worktree_clone_forced_removal/mod.rs`'s bulk,
  and item 6's own merge
  (`2d5560e5eb`) did not touch the file.
- `doc/handover/cli-git-rust-implementation.md`,
  "What the split rounds left",
  lines 6578 to 6592,
  lists 13 files over the budget including `foundation/lines_written_by_a_thread.rs`;
  `main` holds 19 and that file is not among them.
- The task note's counts (653 for `entry.rs`,
  549 for `management.rs`,
  490 for the notices file,
  392 for `doctor.rs`,
  371 for `wrapped_command.rs`,
  365 for `entry_forward_action_planning.rs`,
  343 for `started_as_git.rs`,
  308 for `real_git.rs`,
  305 for `management_arguments.rs`) and its "nine" files of `invocation/` are a day older than the tree,
  whose counts are the 14 above.
- The task note's "WHAT CAN RUN NOW" is newer than the session's own choice of 2026-12-07 and contradicts it,
  and no record amends that choice:
  the newest word on splitting sooner
  (2026-12-08T01:26) reaches only a folder with no child folders.

## What I could not judge by reading

- Whether a split of one of the twelve would leave every new file under 300 once the shared `use` block is divided.
  I counted each part's own code lines and the file's shared lines
  (`keep/code-lines-per-proposed-part-2026-12-08.txt`),
  and every part fits with room except
  `entry.rs`'s run half at 214 and `entry_forward_action_planning.rs`'s subject at 259;
  only the linter,
  run after the move,
  settles it.
- Whether the move's target folder for each of the twelve holds child folders,
  and so whether the split after the move is free of the group-folder rule.
  I read the placement rows and the shelves file and they disagree on some folder names (see "Seen on the way"),
  so I state only what the plan's note says:
  after the move the files are child folders and the lines are deleted.
- Whether `worktree_clone_forced_removal/mod.rs` can be brought under 300 by any change that loses nothing.
  Removing 12 of its 189 re-exported names means every caller names the module path instead,
  which is a tree-wide rewrite of paths,
  and I did not measure how many files that touches.
- Whether the owner wants the exception at all.
  That is a decision and not a reading,
  and it is the question above.
- The linter's `rust/avoidable-closure` rule did not run (`core/processing-failure`:
  its dylint driver did not compile),
  so my lint run covers every rule except that one;
  no check,
  clippy or test of the crate was run,
  by this round's own rules.

## Seen on the way

- The placement rows and the shelves file disagree on six target folders:
  `after_the_reformat.placements` holds 1,581 rows,
  and it places files into 123 different folders,
  of which `layout-placement/the-group-of-each-target-folder.json` names 117 and leaves out six,
  each of them a folder of a library's files:
  `planning_version_bumps_of_dependents`,
  `repairing_installed_packages`,
  `running_independent_jobs_side_by_side`,
  `starting_programs_catching_signals_and_keeping_their_output`,
  `watching_a_started_program_until_it_stops_making_progress`,
  and `which_programs_are_running_and_since_when`.
  The mover's rounds own that data,
  and this round changes none of it.
  That is why this report names each file's shelf and not the path the move will write.
- `monochromatic-lint` over the crate reports 47 `rust/folder-uses-links` and one
  `rust/file-order-in-folder` error beside the 19,
  all of them older than this task.
- The `group-file` lines grew from 60 to 62 since the 2026-12-03 survey measured them.

## Files this round keeps in `keep/`

- `briefs.json`,
  the empty list,
  and this `report.md`.
- `lint-git-policy-cli-src-2026-12-08T03:06:11-05:00.jsonl`,
  the linter's whole output over the crate's sources.
- `rust-max-lines-findings-2026-12-08T03:06:11-05:00.txt`,
  the 19 findings of that run alone.
- `probe-layout-no-allow-list.jsonc` and `probe-layout-no-allow-list-findings-2026-12-08T03:13:32-05:00.jsonl`,
  the probe configuration
  and the linter's answer with the rules on and no allow list:
  62 `group-file` findings.
- `outlines-of-the-twelve-files-2026-12-08.txt`,
  each of the twelve files' top-level items with the code lines each holds.
- `code-lines-per-proposed-part-2026-12-08.txt` and `uses-between-the-proposed-parts-2026-12-08.txt`,
  the code lines of each proposed part and which part names an item of another.
- `composition-of-the-two-index-files-2026-12-08.txt`,
  what the two `mod.rs` files hold by kind of line.
- `unmerged-walk-over-the-fourteen-2026-12-08.txt`,
  the one walk over every unmerged branch that touches the fourteen.
- `running-rounds-2026-12-08.txt`,
  the rounds running when this report was written,
  with the prompt file each was started from,
  and `running-round-prompts-2026-12-08.txt`,
  the plain list of those prompt files it was built from.
- `unmerged-source-walk-2026-12-08.txt` and `unmerged-commits-touching-the-fourteen-2026-12-08.txt`,
  two earlier cuttings of the same walk `unmerged-walk-over-the-fourteen-2026-12-08.txt` holds whole:
  the walk with each commit's source ref,
  and the walk without the files each commit touched.
- one `lint-of-this-report-pass-` file per pass the repository linter ran over this report,
  each named for its own start time and numbered in the order the passes ran.
  Pass 01 is the run that found no configuration for a file in this folder,
  pass 02 is the first pass over this text and reads 465 findings,
  passes 03 and 10 are the two `--fix` runs,
  and the highest-numbered pass is the one over this text as it stands.
  The passes that report nothing and the ones that report a finding are both kept,
  because a run's whole output is kept once and never written over.
- one `pandoc-render-` file per render of this report,
  each render's whole error stream,
  which holds the unit line and nothing else,
  the highest-numbered one made from this text.

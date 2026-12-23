# What the branches held for the ZFS switch still hold

Unapproved and non-final.
A Pi run on the project's writer wrote this page on 2026-12-17,
read the branch pages and the code at `0962cb221ba`,
and ran no program,
test,
build or container.
The owner declares completion;
this page cites no owner acceptance,
rejection or requested edits.

## What is missing and matters

- **Issue 6426,
  branch `d12acf3d2a`,
  commit `ce17e20c87` (F27).**
  A package repair's clone can delete another command's file that stands at the destination,
  a file the clone never made.
  Today `place` in
  `package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_tree_clone_placing.rs`
  removes `to` whenever the copy failed with `PermissionDenied` (line 104).
  The copy it is handed is `copy_file_exclusive_with` in
  `package/git-policy/cli/src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_stage_file_copying.rs:257`,
  which opens the source before it creates the destination,
  so an unreadable source fails with `PermissionDenied` before any partial file exists.
  The review's reproduction in `ce17e20c87` met it;
  no ordinary run in main's records is shown.
  Work can be lost.
  The fix is about 11 lines in the clone placing and 53 lines in the leaf copying,
  with its control;
  it is not on `main`.

- **Issue 6425,
  branch `c4f67da297`,
  state S3.**
  A review that states nothing,
  or names no built program it ran,
  is still accepted as a clean review,
  and the fix round it writes answers a review that proved nothing.
  `main` has no thinness reader and no restart:
  `start-reviews-of-finished-branches` refuses a branch already reviewed
  (`package/pi-shared/subagent-driver/README.md:4880`).
  The issue records that two of five finished reviews took the commit for the change,
  and no record shows a run of a thin review on `main`.
  Wrong result.
  The owner decided **"Restart once by itself ON A DIFFERENT MODEL"**,
  **"The other of the pair;
  Sonnet while Qwen is dry (Recommended)"**
  (`doc/decision/pi-subagent-driver-owner-answers-2026-11-15-to-2026-11-18.md`).
  The cheapest change is one thinness reader and one start of the second review
  on the other reviewer's provider and model,
  recorded once;
  it is not on `main`.

- **Issue 6383,
  branches `54733be64c` and `be13e799eb`.**
  Three states the guard chain adds are still missing on `main` and can lose work:
  - A written path outside the worktree,
    through a link,
    or under a `read-tree --prefix`.
    `word_below_the_top` in
    `package/git-policy/cli/src/understanding_the_git_command_you_typed/what_each_git_command_accepts/command_discard_written_paths_from_the_top.rs`
    stays lexical,
    and
    `package/git-policy/cli/src/understanding_the_git_command_you_typed/what_each_git_command_accepts/command_discard_written_paths.rs:174-201`
    glues the `--prefix` text to the name.
    The branch review ran `git checkout-index -f --prefix=../outside/ -a`:
    Git wrote over a person's file outside the worktree while the guard asked about a path inside it.
    Work can be lost.
  - An executable-bit change alone behind an `assume-unchanged` or `skip-worktree` mark.
    `entry_holds_a_different_object` in
    `package/git-policy/cli/src/running_every_check_in_order/the_repository_facts_the_transforms_and_the_events_of_a_check/repository_facts_the_marks_the_index_hides.rs:332`
    stores the index mode in `MarkedEntry` but compares only a link's target and a file's bytes.
    The branch review lost the bit in five `assume-unchanged` rows.
    The person's mode is lost.
  - A revision whose tree Git resolves differently from the guard's `git ls-tree` listing.
    `package/git-policy/cli/src/running_every_check_in_order/the_repository_facts_the_transforms_and_the_events_of_a_check/repository_facts_the_tree_a_form_writes.rs`
    lists the literal word and does not resolve a branch,
    tag,
    range or whole-tree form as the command does.
    The branch's edge script showed the mismatches;
    no run on `main` met a loss.
    Work can be lost.
  The page's fourth such state,
    `git rm -f --sparse` over a `skip-worktree` edit,
  is mended on `main` after the page:
  commit `f8df43bb719` (issue 6979) makes `Remove` ask both marks
  (`package/git-policy/cli/src/rules_about_what_a_command_may_do/rules_about_where_a_command_may_run/rule_worktree_the_marks_the_index_hides.rs:138-142`)
  and adds `a_sparse_removal_of_an_edit_behind_skip_worktree_is_refused`.
  The owner also chose **"Delete and log (Recommended)"** for a forced clean that would delete a nested repository,
  and `main` still saves the repository instead
  (`package/git-policy/cli/src/running_every_check_in_order/the_built_in_policies/policy_linked_worktree_nested_repositories.rs:222`);
  no file is lost there,
    and the owner's words stand.

- **Issue 6401,
  branches `1fc759ba80` and `11829f62e5`,
  held by the owner.**
  The design record (`doc/planning/cli-git-commits-never-fail.md`,
  2,711 lines),
  its two review-history files (2,108 and 703 lines),
  and the protocol models and commit components (76 and 38 files on the second branch) exist only on those branches.
  Nothing is broken on `main` today and no run met the old protocol;
  the risk is that deleting a branch takes the only copy.
  The owner paused the work with **"Resume after tokio's step (Recommended)"**
  (`doc/planning/what-is-left-to-build-of-the-commit-design-of-early-november.md`),
  and the tokio commit-path step has not landed there.
  The package README says the finished branches of 2026-11-04 to 2026-11-12
  are **"kept on origin as records of the work they did,
  and none of them is to be merged"**
  (`package/git-policy/cli/README.md:12132-12134`).

## Where each branch stands

The pages read on 2026-12-15 and 16 are the ground for every verdict they give;
the commits and places below are where today's tree confirms or corrects them.

### Issue 6435: the dated nightly Rust

Page:
[commit and push branches][commit-page],
piece 11.

- `fix/git-policy-cli-every-build-uses-the-dated-nightly-the-lock-names`
  (tip `0cc8c3ea99`):
  **on `main` in another form**,
  through the merge `70cfb45dd6` of the issue's round.
  The gate image installs pacman's `rustup` and the lock's toolchain
  (`package/git-policy/cli/native-test-base.Containerfile:60-76`,
  `bin/native-test-base.ts` passes `RUST_TOOLCHAIN`);
  every workflow that compiles Rust uses `.github/actions/rust-toolchain-setup/action.yml`,
  which reads `.tools.rust.version` through `package/monorepo-task/core-exec/src/rust-toolchain-setup.ts`;
  `doc/planning/rust-nightly-always-latest.md:116-124` records the correction,
  and `package/git-policy/cli/README.md:11230` cites the issue.
  The whole rented gates of 2026-12-10 and 11 pass (`f5340fb4e4`,
  `ced9ff389e`,
  `86b16aeb2d`).
  The owner chose **"Everything nightly.
  ... And the lock's nightly is always the latest nightly anyway."**
  (`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:143-145`)
  and on 2026-12-15 chose **"Keep open,
  name remainder (Recommended)"**
  for issue 6435 ([owner answers of 2026-12-15][dec15]).
  The remainder named by the audit is issue 1829's closure and owner sign-off;
  nothing of the branch is missing.

### Issue 6428: busy-worktree removal and renamed subvolumes

Page:
[removal branches][removal-page],
pieces 7 and 13 and 14.

- `fix/git-policy-cli-removal-refuses-a-worktree-a-process-works-in-and-logs-each-ignored-file-it-deletes`
  (tip `5db8e64c00`):
  **on `main` in another form**,
  through the issue's merged round `8b8089ca920`.
  The typed removal asks the process question (`1a9a6dcd8bf`),
  names each ignored entry before it goes (`97ac6ffb6e1`),
  keeps a detached nested worktree (`df39f784fbc`) and a worktree whose path holds non-text bytes (`ade4a96c8b4`).
- `integrate/git-policy-cli-pass-41-removal-refuses-a-worktree-a-process-works-in`
  (tip `c878269337`):
  its work is the same as `5db8e64c00` plus integration commits;
  not needed beyond it.
- `fix/git-policy-cli-renamed-subvolume-of-a-removal-handed-over-is-never-left-with-no-owner`
  (tip `6195681670`):
  superseded by `5d4e355e36`.
- `fix/git-policy-cli-renamed-subvolume-of-a-removal-says-true-words-about-its-attempts-and-its-scan-costs-nothing-per-entry`
  (tip `5d4e355e36`):
  **on `main` in another form**,
  through `8b8089ca920`.
  The walk checks the subvolume's own id against the sixteen digits of its name
  (`c2be2eb3787`,
  `package/git-policy/cli/src/extra_working_folders_for_one_project/removing_a_linked_worktree/worktree_removal_takes_its_pending_deletions.rs:141`);
  one command creates the queue record and counts the attempt (`226e0ee6ba5`,
  `package/git-policy/cli/src/extra_working_folders_for_one_project/removing_a_linked_worktree/worktree_removal_leaving_that_outlives_its_record.rs:415`),
  with `eight_commands_at_once_with_one_attempt_left_queue_the_delete_once`.
  The insertion of the control `de39a75c5a5` and the relative-journal repair `067034e7b59`
  close finding 18 and finding 19.
  This corrects the removal page,
  which says finding 10 and finding 15 are still on `main`;
  both are on `main` since 2026-12-02.
  What remains of `5db8e64c00` is the retry of a kept finished worktree (`5af676a901`),
  which loses space only and is open as issue 6387.
- `fix/git-policy-cli-settle-command-controls-pass-whatever-other-wrapper-programs-run-on-the-machine`
  (tip `b60102dea9`):
  **on `main` in another form**:
  `package/git-policy/cli/src/names_kept_from_the_earlier_release/telling_whether_an_earlier_commit_service_still_runs/earlier_service_unsure_program.rs:56`
  and
  `package/git-policy/cli/src/names_kept_from_the_earlier_release/reading_one_process_command_line_to_find_the_earlier_service/earlier_service_process_look.rs:274`
  read a relative journal word in its own working folder,
  with the control `07890596b76`.
  The owner's answer on entry 8 stands as **"Keep the code (Recommended)"**,
  with the specification rewritten at `SPEC.md:8400-8432`
  ([owner answers of 2026-11-29][dec29]).

### Issue 6426: the push, wake, landing, retiring service and stopped push

Page:
[commit and push branches][commit-page],
pieces 4,
12,
17,
20 to 24,
36 and 39,
with the survey report [of issue 6426][survey-6426].

- `fix/git-policy-cli-landing-never-waits-with-a-control-for-each-finding-a-green-guard-and-main-merged`
  (tip `d12acf3d2a`,
  including `de9bb8c909`):
  the landing waits,
  the pool and the slow lane are **on `main` in another form**;
  the exit bound is on `main` through `75d4537e99`;
  F29 is a stated sentence;
  **missing and matters:
  F27 above**,
  whose fix `ce17e20c87` is on the branch only.
- `fix/git-policy-cli-push-of-a-branch-that-is-not-checked-out-is-handled-as-that-branch`
  (tip `a38c6dbcc7`) and
  `fix/git-policy-cli-push-of-a-branch-that-is-not-checked-out-leaves-a-staged-removal-alone-and-stops-no-command`
  (tip `52701f4a5b`):
  **on `main` in another form** for the naming and the branch move.
  `package/git-policy/cli/src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/the_stacking_of_a_failed_push.rs:260`
  takes `branch_ref` from the pushed `remote_ref` (`3a12c27855`),
  and
  `package/git-policy/cli/src/pushing_after_a_commit_and_pushing_by_hand/pushing_what_the_commit_service_saved/auto_push_reconcile_branch_move.rs`
  moves the named branch.
  The issue's trial on 2026-12-15 with a non-fast-forward push found `main`,
  the local topic
  and the remote topic unchanged and no wrong merge;
  what stays open is that the wanted merge is not made and the person merges and pushes again,
  which loses nothing.
  The later commits of `52701f4a5b` that add a branch-move record are not on `main`;
  no loss is recorded for them today.
  This corrects piece 12 against piece 20 and the trial.
- `fix/git-policy-cli-wake-that-the-commit-service-took-no-byte-of-is-not-answered-as-delivered`
  (tip `a2f64e8f36`):
  **on `main` in another form**;
  the relink record stays queued until the add's run ends (`02b328d4d4`,
  `017696be5e`),
  and `service_client_wake.rs` waits for the take or the silence bound.
  The owner chose **"Relink in the add (Recommended)"**,
  **"as the wake branch builds it at `a2f64e8f36`"**
  (`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:21-25`).
- `commit-service-asked-to-retire-ends-within-a-bound-while-slow-work-holds-its-lane`
  (tip `bdcdbca2d6`) and its drain-ceiling sibling (tip `f350db8065`):
  **replaced** by `75d4537e99`:
  the service goes without waiting for the syncs of its answers;
  the branch's 5 s ceiling on `drain` was not taken.
- `push-stopped-at-its-window-ends-within-its-bound` (tip `44647d7aa6`):
  **replaced** by `main`'s bounded stop and stale-lock judgement
  (`package/git-policy/cli/src/running_the_real_git_program/running_a_push_and_stopping_it_when_it_stalls/stop_of_a_push_and_sweep_of_its_locks.rs`),
  with survey F37 KEPT and the remaining states stated sentences.
- Comment branches:
  `ad03d5c8cf` (push retry keeps plan when notice fails) is missing and loses no work,
  only the automatic retry;
  `b5353bf258` (gate reads within a ceiling) has its measured FIFO state mended by `073f595c80`,
  with the stopped-mount ceiling missing and no loss;
  `bba41f27d6` (repository-location read ceiling) is missing and no loss is recorded,
  a stopped mount only waits;
  `874425487f` (wrapper never waits on its stderr) is on `main` in another form;
  `2d3d754c7d` and `5ca7b7cc9c` are integration passes of work already landed or stated.
  The owner's words on the relink and the 2026-11-18 hold
  **"We shouldn't use worktrees heavily before we implement the zfs parts for the git wrapper"** stand,
  and the questions file keeps the stopped push's constants and the push branch's cost as questions for the owner
  (`doc/handover/questions-for-the-owner.md:3397-3422`).

### Issue 6425: the held driver branches and their main defects

The survey of 2026-12-02 [of issue 6425][survey-6425] is the ground;
the newer merged rounds are `14ae2f4a773` (four small states),
`7007dbd1836` (the 24-hour unclaimed worktree) and `fb10e5fa237` (the shorter limit for unreadable work).

- `c4f67da297` (review briefs demand what was read and run,
  and restart a thin review):
  the review-check states are not on `main` and are sentences in the survey;
  **S3 is missing and matters**,
  as above.
- `db8a6d84f9` (two starts of one run name):
  B1,
  B2 and S5 are **on `main`** through `14ae2f4a773`
  (`package/pi-shared/subagent-driver/src/start-pi-run-in-a-worktree.unit.test.ts:3188`);
  B3 and S6 are **on `main`** through `7007dbd1836`
  (`package/pi-shared/subagent-driver/src/a-worktree-no-run-folder-claims.ts`,
  `UNCLAIMED_WORKTREE_BOUND_MILLISECONDS` in `package/pi-shared/subagent-driver/src/driver-constants.ts`).
- `c1aa6b042d` (masking limits page and clock reading):
  **on `main` in another form**;
  `main`'s own masking page and clock reading serve the states,
  and the branch's page is not needed.
- `d525bcf531` (empty last answer,
  kept inbox messages):
  D2,
  D5,
  S8 and S9 are **on `main`** through `14ae2f4a773`:
  `empty-answer` in `watch-pi-run.ts` and `end-reasons.ts`,
  and the exclusive kept-name create in `an-inbox-message-pi-did-not-take.ts`.
- `58bfdf1ced` (scan for work a run left running):
  E1 and S10 are **on `main`** through `fb10e5fa237`:
  `UNREADABLE_WORK_MILLISECONDS = 30_000` in `kept-while-work-runs.ts`;
  E4 is met by counting only descendants of the run.
- `40c29379bf` (queue of runs as a folder):
  **on `main` in another form** through the rebuilt queue pass:
  `start-held-batches-at-the-writers-pace.ts` claims each held file before starting it
  and starts the entries behind a failing one;
  `a-pass-of-held-batches.ts` keeps the file and its failed-start count.
  The owner chose **"Folder,
  one file per entry (Recommended)"**.
- `7e530d5999` (a launcher outliving its run,
  an entry whose launcher fails):
  **on `main` in another form**;
  `--launcher-seconds` is 3,000,
  the launcher that bound ends is named in one line,
  the file stays where it is and no failed-start count is written beside it
  (`package/pi-shared/subagent-driver/README.md:3340-3392`).
- `a634fbf060` (first queue design):
  an ancestor of `40c29379bf`;
  **not needed** beyond the rebuilt queue.
- `e5598c41fe` (review brief says what the change is):
  **on `main` in another form**;
  `package/pi-shared/subagent-driver/src/writing-a-review-brief.ts` and
  `package/pi-shared/subagent-driver/src/material-of-a-review.ts` write the ranges,
  `change.diff` and `what-the-review-read.json`.
- `97a4137e0c` (review brief writer reads every kind of code file):
  **on `main` in another form**;
  `package/pi-shared/subagent-driver/src/material-of-a-review.ts` handles tests and build files
  and asks Git with `-z` (`material-of-a-review.ts:572-595`).
- `a75145b0b1` (start gate holds a machine-wide cap):
  **missing on `main`**;
  `doc/handover/agents-at-once-on-this-machine.md` records the branch as not in `main`,
  and no work is lost by it in any record.
- `32420328ac` (`merge-main-into-silence-branch`):
  a helper merge for issue 6384,
  not read further;
  **not needed** here.
- The owner's answers stand:
  **"Hold is over (Recommended)"** for issue 6425
  (`doc/decision/heavy-worktree-use-waits-for-the-zfs-route.md:232-239`),
  **"24 hours (Recommended)"** and **"Force,
  as built"** for the unclaimed worktree
  ([owner answers of 2026-11-29][dec29]),
  **"A shorter limit,
  then end as failed (Recommended)"** for unreadable work,
  and **"Restart once by itself ON A DIFFERENT MODEL"** for review restart.

### Issue 6401: the never-fail commit protocol

Page:
[commit and push branches][commit-page],
piece 10;
the reading page [of 2026-12-15][planning-6401] states what must reach `main`.

- `fix/git-policy-cli-commits-never-fail` (tip `1fc759ba80`):
  **kept as a record,
  not merged**.
  It holds the design record and its two review-history files,
  and six `SPEC.md` commits whose five owner answers are already on `main` in the two decision records.
  Its code commits do not need a port.
- `feat/git-policy-cli-commit-protocol-models` (tip `11829f62e5`):
  **kept as a record,
  not merged**.
  It holds the models,
  components and handover that `main` lacks
  and that must be ported by step to `main`'s folders when the work resumes.
- The owner pause **"Resume after tokio's step (Recommended)"** is quoted in the planning page,
  the waited-for tokio commit-path step has not landed,
  and `package/git-policy/cli/README.md:12132-12134` says none of the kept branches is to be merged.
  Nothing is broken on `main`;
  the branches must stay.

### Issue 6385: the test-only branches

Page:
the issue 6385 round's record [of the gate checkout and journal][issue-6385-page].

- `test/git-policy-cli-control-of-a-lock-held-commits-words-passes-whatever-the-fixture-path-is-named`
  (tip `98629b3061`):
  **on `main` in another form**.
  Its helper is
  `package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/text_without_the_paths_a_fixture_chose.rs`,
  used in
  `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_service_reference_lock_tests.rs:707`;
  the issue-6428 round's commit `de39a75c5a5` brought the same fix.
- `test/git-policy-cli-planted-controls-of-the-wrapper-name-current-sources-again`
  (tip `4fd4458c7b`):
  **not needed**.
  Its page `planted-controls-name-the-code-that-holds-their-guard.md` and README pointer
  are superseded by `main`'s newer page
  `package/git-policy/cli/doc/the-planted-controls-list-names-the-guard-that-stands-today-2026-12-05.md`,
  which names the guard that stands today.
- `test/git-policy-cli-tokio-mutants` (tip `85e6d2ab99`):
  **gone**;
  no such branch is on `origin` or locally,
  and mutation campaigns are paused.
- The three `fix/` branches the issue's second comment adds,
  `5bb4920aad` (a test service writes no line into the user journal),
  `a2ab26a324` (the gate fixture builds with the standing Git by path)
  and `7248162765` (package-repair controls wait for the work record):
  their substance is **on `main` in another form** through the merge `f9b2614c771`.
  The record page `issue-6385-the-gates-checkout-and-the-journal-a-controls-service-reached.md`
  names what was taken and what was left
  (the release-code rerouting,
  the second fixture module and the read-by-presence wait).
- `b60102dea9` belongs to issue 6428,
  not this issue.

### Issue 6383: the discarding guard

Page:
[discarding branches][discarding-page] and the states page [of issue 6383][states-6383-page].

- `fix/git-policy-cli-discarding-guard-reads-a-command-line-and-a-path-as-git-does`
  (tip `54733be64c`) and
  `fix/git-policy-cli-discarding-guard-refuses-nothing-git-runs-safely-and-a-failed-question-is-never-a-no`
  (tip `be13e799eb`):
  **on `main` in another form** for R1 to R7 and R12:
  `66d4fb87655` (R1,
  R3,
  R4),
  `874f4a832bd` (R5,
  R7),
  `04de0369a3` (R2,
  R6),
  `33cf2f34383` (R12).
  **Missing and matters**:
  the three states listed at the top
  (written path outside or through a link or prefix,
  executable bit alone behind a mark,
  revision spelling).
  The `rm -f --sparse` state the page lists is mended by `f8df43bb719` (issue 6979).
  R10,
  R11,
  R13,
  R14,
  R15 and R16 are stated sentences,
  safe-only refusals or ceilings,
  and lose nothing.
- The older branch `0b67e7ccae` named in the issue's comment:
  **not needed** beyond the two tips;
  its shell-alias direction is decided by **"Keep judging plain !git (Recommended)"**
  ([owner answers of 2026-11-29][dec29]),
  and its nested-repository clean direction by **"Delete and log (Recommended)"**
  (`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:479-482`),
  which `main` still does not do because it saves the repository instead.
  The owner's general rule stands:
  **"the exemption is from the linked-worktree rule only;
  a discarding command there is refused with an opt-out like anywhere else"**
  (`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md:274-278`).

### Issue 6376: the cargo-shadow lean deadline

Page:
[shadow tool branches][shadow-page],
piece 1;
the handover [cargo-shadow lean build folders][lean-handover].

- `fix/cargo-shadow-lean-deadline-ends-a-pass-and-a-pass-keeps-up` (tip `743059e153`):
  **on `main` in another form**,
  ported by `2940113226`,
  `5e7caf402b`,
  `7cb1adfcad` and `3bf23a2f44`,
  merged by `46f7bb661c` and `38f724c8ee`.
  The deadline reaches `package/cargo-shadow/cli/src/lean_build_trees/list_trees.rs:171`,
  `package/cargo-shadow/cli/src/lean_build_trees/profile_directories.rs:153,171,207`,
  `package/cargo-shadow/cli/src/lean_proc_scan.rs:469`
  and `package/cargo-shadow/cli/src/lean_policy.rs:193`;
  the age-first survey is `package/cargo-shadow/cli/src/lean_idle_trees/survey_and_order.rs:117,175`.
- The second branch `fix/cargo-shadow-lean-keeps-what-its-check-refused-and-never-waits-on-a-fifo`
  (tip `335462b6fd`):
  **on `main` in another form**,
  ported in `f78ff589ef`
  (FIFO refusal,
  trash claim naming,
  deadline in Podman cleanup,
  profile read and trash sweep).
- The owner chose **"Keep open,
  name remainder (Recommended)"** for issue 6376
  ([owner answers of 2026-12-15][dec15]);
  the remainder is a lean pass on the installed release with its measured bound,
  not branch code.

### Issue 6446: the build task leaves another checkout's program

Page:
[commit and push branches][commit-page],
piece 5.

- `fix/git-policy-cli-build-that-says-finished-leaves-the-binary-of-the-sources-in-front-of-it`
  (tip `4d20120f3a`):
  **on `main` in another form**,
  through the merge `fec9e4e9de`
  and its step `4d89d070d1`,
  with `918d8287fd` for the release and proof tasks.
  `package/git-policy/cli.container-tests/src/bin/build_fresh.rs`
  and its sibling steps in `package/git-policy/cli.container-tests/src/fresh_build_steps.rs`
  ask Cargo for its directories,
  refuse a foreign target directory,
  remove the program,
  clean this crate's units for the profile and build;
  `package/git-policy/cli/mise.toml:104-114` runs it;
  the diagnosis is `doc/troubleshooting/cargo-fresh-build-leaves-another-checkouts-program.md`.
  The old branch's flag words and stand-in Cargo were left;
  no caller used them.
  The issue comment records a cross-vendor review with zero defects
  and that the ZFS route still needs the step;
  what remains is a real `native:build` run against this crate and owner sign-off,
  not branch code.

## Where the pages and today's tree disagree

- The removal page says findings 10 and 15 of issue 6428 are still on `main`.
  Both are on `main` since 2026-12-02:
  `c2be2eb3787` compares the subvolume id with the name,
  and `226e0ee6ba5` makes one command own the attempt count.
- The commit and push page calls `52701f4a5b` missing for F4 while its own piece 20 says `3a12c27855` fixed F4.
  Today `the_stacking_of_a_failed_push.rs:260` uses the pushed `remote_ref`,
  and the issue's 2026-12-15 trial saw no wrong merge or moved branch.
- The discarding page says `git rm -f --sparse` still deletes a `skip-worktree` edit.
  Commit `f8df43bb719` (issue 6979),
  after the page was written,
  mends it on `main`.

## What was checked and what was not

- Read-only `git merge-base --is-ancestor`,
  `git log`,
  `git show`,
  `rg` and `gh issue view` for the commits,
  branches and issue text named here.
- No code was changed,
  no branch ported or deleted,
  no release or workflow dispatched,
  no GitHub write made,
  and no service manager or machine was started.
- No package was built and no test was run.
  Every claim about behaviour rests on the source lines,
  commit messages and review records named,
  not on a run by this run.
- The pages' own red controls and measurements are quoted as records of earlier rounds;
  the two corrections above come from reading the commits and the tree they name.
- No process,
  unit,
  container or guest of this run was left running.

[commit-page]: commit-and-push-branches-of-november-read-against-main-2026-12-15.md
[removal-page]: removal-branches-of-november-read-against-main-2026-12-15.md
[discarding-page]: discarding-branches-of-november-read-against-main-2026-12-15.md
[shadow-page]: shadow-tool-branches-of-november-read-against-main-2026-12-15.md
[issue-6385-page]: issue-6385-the-gates-checkout-and-the-journal-a-controls-service-reached.md
[states-6383-page]: the-states-issue-6383-leaves-free-2026-12-02.md
[lean-handover]: ../../../../doc/handover/cargo-shadow-lean-build-folders.md
[planning-6401]: ../../../../doc/planning/what-is-left-to-build-of-the-commit-design-of-early-november.md
[survey-6425]: ../../../../doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done-evidence/survey-of-issue-6425-report.md
[survey-6426]: ../../../../doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done-evidence/survey-of-issue-6426-report.md
[dec15]: ../../../../doc/decision/owner-answers-of-2026-12-15-the-backup-client-dead-issues-the-documentation-pass-the-watcher-fix-and-a-cpu-sign.md
[dec29]: ../../../../doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md

## One line for each issue

```text
6435 | mended | met by a run | a wrong result | The gate image and release workflows built with whatever nightly, or pacman's stable Rust, and now install the lock's dated nightly through 70cfb45dd6; the owner chose "Everything nightly" and "Keep open, name remainder (Recommended)".
6428 | mended | met by a run | work | A removal could delete work a process held, delete a nested worktree's only edit, destroy a person's subvolume named after its id, or spend one attempt twice; main now refuses busy worktrees, logs each ignored entry, keeps detached and non-text nested worktrees, checks the subvolume id, and queues once, and the owner chose "Keep the code (Recommended)"; only retrying a kept finished worktree for space is missing (6387).
6426 | left | met by a run | work | A package repair's clone can still delete another command's file at its destination because the fix ce17e20c87 is left on d12acf3d2a; the other held branches are on main another way or replaced, while the issue's 2026-11-18 hold "We shouldn't use worktrees heavily before we implement the zfs parts for the git wrapper" and the owner's "Relink in the add (Recommended)... as the wake branch builds it at a2f64e8f36" stand.
6425 | left | met by a run | a wrong result | Main still accepts a thin or empty review and writes a fix from it, the S3 state of c4f67da297, while the owner chose "Restart once by itself ON A DIFFERENT MODEL" and "Hold is over (Recommended)", with "24 hours (Recommended)" and "Force, as built" for the unclaimed-worktree removal; other states are mended or not needed.
6401 | left | a reader's observation | nothing a user meets | Nothing is broken today, but the 2,711-line design record and protocol models exist only on the two kept branches; the owner paused the work as "Resume after tokio's step (Recommended)" and the README says those branches are "kept on origin as records of the work they did, and none of them is to be merged".
6385 | gone | a reader's observation | nothing a user meets | The test-only branches no longer hold anything needed: the fixture-path helper is on main in package/disposable-test-folders, the planted-controls page is superseded by the 2026-12-05 page, the tokio-mutants branch is gone, and the three fix branches' substance was taken in another form by f9b2614c771.
6383 | left | met by a run | work | A forced checkout or reset can still write outside the worktree through a link or prefix, lose an executable-bit change behind an index mark, or read a different tree than the revision Git resolves, because those three states of be13e799eb are missing; rm -f --sparse is mended by f8df43bb719, and the owner's "Delete and log (Recommended)" for a nested repository and "Keep judging plain !git (Recommended)" stand.
6376 | mended | a reader's observation | time | The lean pass now stops its base listing, profile walk and process scan at the deadline and judges oldest idle trees first through 2940113226, 5e7caf402b, 7cb1adfcad and 3bf23a2f44, with the FIFO and trash safety in f78ff589ef; the owner kept it open with "Keep open, name remainder (Recommended)" for a measured installed-release pass.
6446 | mended | a reader's observation | a wrong result | The build tasks now run bin/native-build-fresh.ts, which refuses a foreign target directory, cleans this crate's units and builds the sources in front of it, through fec9e4e9de and 4d89d070d1; the old branch's extra flags and stand-in were left, and issue 6446 waits only for a real native:build run and sign-off.
```

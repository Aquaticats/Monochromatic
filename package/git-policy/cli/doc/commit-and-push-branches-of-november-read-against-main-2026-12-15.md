Written by a Pi run that read and built nothing;
nobody has checked it.
Unapproved and non-final.
Owner acceptance:
this report cites none.

# Commit and push branches of November read against main, 2026-12-15

Tried since with the installed 0.6.1-alpha.107,
on 2026-12-15:

- Two merges at once can leave an index that deletes the files one of them brought:
  four of ten rounds (issue 6983,
  being mended).
- A fast-forward writes over an ignored file of the same name and keeps no copy,
  as Git does by itself.
- The other pieces were not tried:
  they are rare or lose nothing,
  and wait until somebody meets them.

## What this page read and how it judged

It judges 53 unmerged branches of `package/git-policy/cli` named for commit,
push,
landing,
merge and their controls,
grouped into 42 pieces by the ancestor chains among their tips.
Every branch tip is absent from `origin/main` (`git merge-base --is-ancestor <tip> origin/main` exits 1 for all 53).
The reading is against `origin/main` at `d9ec1189a0` (2026-12-15T20:39:12-05:00).
Source files cited were read at `368f225b48` and are unchanged between that commit and `d9ec1189a0`;
`package/git-policy/cli/README.md`,
`SPEC.md` and `mise.toml` moved,
and their line numbers here are from `d9ec1189a0`.
Searches by behaviour used `rg` over `package/git-policy/cli/src`,
`package/fix-packages-after-copying-a-folder`,
`package/starting-and-watching-programs`,
`.github/actions` and the package docs,
`git log -S` and `git log --grep`,
dry-merge independent checks by file names,
and the records already on main:
`doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done-evidence/`
(the routing tables and the survey of issue 6426),
`doc/audit/eight-issues-that-wait-for-the-owners-sign-off-checked-against-main-2026-12-15.md`,
`doc/planning/what-is-left-to-build-of-the-commit-design-of-early-november.md` and
`package/git-policy/cli/README.md:11767-11776`.
Open issues were searched with `gh issue list --repo Aquaticats/Monochromatic --state open --search`
and `gh issue view <n>`;
where nothing is named the words searched are stated.
No build,
test,
container or code change was made by this run;
only this page.

The project's global disposition of the finished branches of 2026-11-04 to 2026-11-12 is in
`package/git-policy/cli/README.md:11767-11776` (commit `d04f0cdd96`,
2026-12-02,
answering issue 6429):
those 21 branches "are kept on `origin` as records of the work they did,
and none of them is to be merged".
That disposition leaves the question of what main still lacks to each piece below,
and several of those pieces were answered on main later by another change.

Kinds used:
(a) on main today in this or another form;
(b) decided against or overtaken by a later design;
(c) missing and a real run met the state or work can be lost;
(d) missing and neither a real run met the state nor work can be lost.

## Each piece, its kind and its evidence

### 1. Commit arguments and commit bytes chain (last round `commit-records-the-bytes-git-records-and-refuses-what-git-refuses`, tip `ff479bf11a`; includes `commit-options-end-of-options-and-abbreviated-only` (tip `e68caf343b`) and `kimi-findings-commit-message-options-round-210-findings` (tip `949f007f47`))

Kind (c).
Main has parts another way:
`commit_args.rs` reads long options as Git does
(`service_commit_args_fixed_message.rs:57-128`),
and `commit_args_token_bytes.rs:7-43` keeps tokens as bytes,
but `commit_args.rs:137-153` still ends options only at `--`,
and `service_amend_replayed_the_commit_made_again.rs:323-331` still reads only `-S...` short spelling.
Missing:
`commit_args_reading.rs` (option boundary at `--end-of-options`,
value positions,
abbreviated selection controls),
`service_amend_replayed_signing.rs` (key for signed amend),
and `service_commit_utf8_as_git_writes_it.rs` (identity and message bytes as Git writes them).
Branch commits `22858a07a8`,
`7ad76a2dd2`,
`6c2ee317e6`,
`59135aef36`,
`fe0f75ffa8`,
`ecfb311cf3`,
`da2dc0766b`,
`fe00787224` record reproduced divergences from real Git through the built wrapper.
Decided:
issue 6429 (`README.md:11767-11776`) kept these tips as records,
none to be merged.
Open issue:
searched `commit arguments end of options`,
`signed amend key`,
`UTF-8 commit identity`;
found only unrelated 6435 and 660,
and none.
Smallest part making the state safe:
read the commit region's end at both `--` and `--end-of-options`
and read selection and signing spellings through Git's own option resolution,
with the UTF-8 byte reading of `ecfb311cf3` and `da2dc0766b`.

### 2. Automatic push of a branch never pushed (`fix/git-policy-cli-automatic-push-of-a-branch-never-pushed-sets-its-upstream`, tip `c11272e4b6`)

Kind (a).
The behaviour is on main and stated:
`SPEC.md:16054` says "A branch with no upstream in a repository
that names no remote is skipped silently".
The branch is test-only (`binary_push_a_branch_never_pushed_tests.rs` absent).
No open issue searched (`automatic push branch never pushed upstream`);
none found.

### 3. Binary controls remove the runtime folders they make (`fix/git-policy-cli-binary-controls-remove-the-runtime-folders-they-make-in-the-scratch-root`, tip `68dd421444`)

Kind (d).
Test-only support (`fixture_teardown.rs`,
`folder_identity.rs`,
`paths_a_test_thread_made.rs`,
`binary_support_runtime_folders.rs`);
searched those names and `test_support` on main,
none.
No production path;
no recorded run met a lost file.
No open issue searched (`runtime folders scratch root test teardown`);
none.

### 4. Retiring service ends within a bound (`commit-service-asked-to-retire-ends-within-a-bound-while-slow-work-holds-its-lane`, tip `bdcdbca2d6`, and `binary-test-of-the-second-commit-finding-its-marker-passes-in-its-suite-as-it-does-alone`, tip `f350db8065`, whose one commit is the drain ceiling)

Kind (b).
Main chose the other answer:
commit `75d4537e99` (2026-12-02,
in main) makes the service go without waiting
for the syncs of its answers,
and the branch's 5 s ceiling on `drain` was not taken.
Survey of issue 6426 records F25 and F32 as one state and the later commit mends it another way.

### 5. Build that says Finished leaves the sources' binary (`build-that-says-finished-leaves-the-binary-of-the-sources-in-front-of-it`, tip `4d20120f3a`)

Kind (a).
Main runs `node bin/native-build-fresh.ts` for `native:build` and `native:build:release`
(`mise.toml:104-114`) after commits `4d89d070d1` and `918d8287fd` (2026-12-02),
with the troubleshooting page
`doc/troubleshooting/cargo-fresh-build-leaves-another-checkouts-program.md` and the unit test on main.
Issue 6446 is OPEN.

### 6. Checkout migration (`checkout-migration-does-not-refuse-its-own-repository-for-a-record-a-wrapper-wrote-during-the-copy`, tip `b785062e78`)

Kind (a),
with the held branch's remaining rollback findings left unmerged by decision.
Main's integration commit `191242ba0e` (2026-12-02) names this branch:
"The held branch b785062e78 was read,
its proof shape and kept-folder idea taken,
its record,
rework,
flag and nine rollback findings left,
and it was neither merged nor deleted."
The four data losses are on main:
byte proof and kept folder
(`subvolume_tree_proof.rs`,
`subvolume_preflight_paths.rs:81,119-124`,
`README.md:4461-4463,4499-4508`),
non-blocking source open (`subvolume_sync_copy_one_entry.rs:203-210` comment),
index lock return,
rollback report,
and the backup sentence (`README.md:4521`).
Issue 6420 is open for owner sign-off and names the two remaining write windows and the nine unmerged
rollback findings (`doc/audit/eight-issues-that-wait-for-the-owners-sign-off-checked-against-main-2026-12-15.md:214-265`).

### 7. Drawn shadow chain (last round `commit-built-from-a-drawn-shadow-tree-holds-what-real-git-would-commit-during-a-stopped-revert`, tip `3822c44c2f`; includes `drawn-shadow-tree-handed-to-a-commit-is-never-removed-by-the-sweep-for-its-age`)

Kind (d) for what remains;
the rest is (a).
On main today:
`shadow_drawn.rs:226-272` renews a member before the rename and marks a held tree after it
(commit `c2aee5e647`,
2026-12-12,
"protect a drawn shadow through the handoff to a commit"),
so branch 14's renewal is on main another way;
the presence check of issue 6380 is on main (`commit_index_listings.rs:86,121`,
called `service_native.rs:277`,
`service_prepare.rs:189,327`;
commits `3cabad8867`,
`e5e64f755c`,
`0f4f38f38d`).
Missing:
holding a commit of named paths against the tree those paths make (`the_tree_the_named_paths_take`,
`NAMED_PATHS_INDEX` absent from main;
branch commit `dd18474bf3`).
The state:
a `git commit -- <path>` during a stopped revert is refused with "tree nobody asked for"
where real Git makes the commit (`dd18474bf3` message;
audit 6380 names "the second named-path commit during a stopped revert" outside it).
The commit is refused,
the worktree and index keep the person's bytes.
No recorded run in main met it;
only the branch's binary controls.
No open issue names it;
searched `stopped revert named paths` and `6380` (6380 open for owner sign-off).

### 8. Commit waits behind the service's record write on another drive (`commit-does-not-wait-behind-the-services-writes-to-another-drive`, tip `85e5e20476`)

Kind (c).
See full section 1 below.

### 9. Commit is made when the service stops reading or answering (`commit-is-made-when-the-service-stops-reading-or-answering`, tip `3b33af6478`)

Kind (b).
Issue 6429 routing:
"superseded as a whole by the owner's 'Fail with a clear message' of 2026-11-12",
and main holds the words for a service that stopped reading or answering in
`service_messages_of_a_service_that_stopped.rs` (file present on main).

### 10. Commit design of early November (`feat/git-policy-cli-commit-protocol-models`, tip `11829f62e5`, and `fix/git-policy-cli-commits-never-fail`, tip `1fc759ba80`)

Kind (d).
`doc/planning/what-is-left-to-build-of-the-commit-design-of-early-november.md` (merged in `40ac1a059c`,
2026-12-15) says the five owner decisions are on main in two decision records,
main has its own journal,
held-commit,
kept-reference,
owed-index and service-start without a manager,
and the design record files and model/component files "must be ported by step to the folders main uses".
Its merge message says "Nothing is to be resumed from it before issue 6364";
issue 6364 closed 2026-12-03T00:14:52Z,
and no later record orders a resume.
No run met the old protocol;
no person's bytes are lost (the design work is preserved on origin).
Open issue:
searched `commit protocol models`,
none.

### 11. Every build uses the dated nightly the lock names (`every-build-uses-the-dated-nightly-the-lock-names`, tip `0cc8c3ea99`)

Kind (a).
Landed through `70cfb45dd6` (2026-12-02,
in main;
merge of the issue 6435 round).
`.github/actions/rust-toolchain-setup/action.yml` runs `rust-toolchain-setup.ts`,
which reads `.tools.rust.version` from `chromapm.lock.json`;
`cargo-publish.yml`,
`crate-release.yml` and `npm-release.yml` use it;
`native-test-base.Containerfile:60-76` installs the lock's toolchain from `RUST_TOOLCHAIN`,
which `bin/native-test-base.ts` reads;
`doc/planning/rust-nightly-always-latest.md:116-124` records the correction;
owner answer `doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:143-147`.
Issue 6435 is open only for owner sign-off (audit page section Issue 6435).

### 12. Fast-forward merge and pull carry what a diverged merge carries (`fast-forward-merge-and-pull-carry-what-a-diverged-merge-carries`, tip `6e1f7ba095`)

Kind (c).
See full section 2 below.

### 13. Gate script unit test builds its checkout without the installed wrapper (`gate-script-unit-test-builds-its-throwaway-checkout-without-the-installed-wrapper`, tip `a2ab26a324`)

Kind (a).
Main's fixture Git is the standing Git by its own path (`0ad3a57c70`,
2026-11-27,
`fixture-git-environment-for-tests.ts`;
`native-gate-main-tip.unit.test.ts:151-213` uses `gitProgram = standingGitProgram`),
and the journal guard landed in `9ab1d02597` (Dec 2).
Issue 6385 stays OPEN after its 2026-12-02 routing verdict ROUND;
main now has the fixture Git and journal guard,
so the states named there are on main another way.

### 14. Held-push holder spelled another way (`held-push-holder-spelled-another-way-is-never-taken-for-gone`, tip `930d3c6c62`)

Kind (d).
Main's cli layer still compares boot parts naively:
`owner_record_of_a_folder.rs:504-526` `proven_gone` returns `true` for any `boot != current_boot_id()`,
and `held_push_holder_and_verdict_tests.rs` asserts `proven_gone("an-earlier-boot/...")` true,
while `package/starting-and-watching-programs/core-rust/.../
what_a_reader_makes_of_a_holders_identity.rs` answers `HolderState::Unknown(WhyUnknown::BootShape)` for a
boot text not in the kernel's shape.
Branch commits `6c79cacdf2`,
`76afd44a0f`,
`184d86ec9a` add `is_boot_id`/`is_birth_identity` checks.
Owner answer of 2026-11-16 ("A:
stays,
command says how",
`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:235,307`) says a record shown
neither alive nor gone stays.
No run met a live holder spelled another way (branch citation is a review);
nothing is lost today.
No open issue;
searched `held push holder boot birth spelling`;
none.

### 15. Issue 6293, private runtime directory and push to no remote (`issue-6293-private-runtime-directory-is-the-boundary-and-a-push-to-no-remote-ends-at-once`, tip `52cb9ea514`)

Kind (a).
Main self-starts the service with no service manager:
commit `08381c6f6f` ("provisioning deleted,
so no release file writes a unit or starts a manager for the commit service"),
decision `doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md` ("Remove systemd
as a hard dependency"),
`SPEC.md:15852` ("the commit starts the service itself and needs no manager"),
and `SPEC.md:16054` (a branch with no upstream in a repository naming no remote is skipped silently).
Issue 6293 closed 2026-12-15T20:40:42Z.

### 16. Journal line of a commit carries any path and no temporary file outlives a kill (`journal-line-of-a-commit-carries-any-path-safely-and-no-temporary-file-outlives-a-kill`, tip `99beeadef8`)

Kind (c).
See full section 3 below.

### 17. Landing never waits chain (last round `landing-never-waits-with-a-control-for-each-finding-a-green-guard-and-main-merged`, tip `d12acf3d2a`; includes `landing-of-a-commit-never-waits-behind-housekeeping-a-push-or-a-package-repair-in-its-service`, tip `de9bb8c909`)

Kind (c) for the clone's partial file;
the rest is (a)/(b)/(d).
Main covers the three waits by its own design:
slow lane `service_work_slow_lane.rs:51,134`,
the push round `service_round.rs:268`,
and the reserved place;
the exit bound was answered by `75d4537e99`;
F29 (a dropped background sync) remains a stated sentence.
Missing F27:
main's `package_repair_tree_clone_placing.rs:103` removes the destination on a copy error,
while `worktree_copy_stage_file_copying.rs:252-290` opens the source first and returns `PermissionDenied`
before creating the destination,
so `to` can be another command's file.
Branch `ce17e20c87` fixes it.
See full section 4 below.

### 18. LFS URL shows only a recognised secret masked (last round `lfs-url-is-shown-and-only-a-recognised-secret-in-it-is-masked`, tip `28f7377091`; includes `review-findings-lfs-output-masks-every-secret`, tip `cda54f2d9e`)

Kind (a).
Main masks recognised secrets:
`hiding_passwords_in_urls.rs`,
`lfs_output_mask_url_parts.rs`,
`SPEC.md:19058` area,
`doc/troubleshooting/lfs-credential-in-url.md`,
commits `f1f08fbb35`,
`c3ffafa18b`,
`d790bd16b8`,
`4ff9135986`,
`28dc8f6521`.
The owner overturned the branch's mask-everything choice on
2026-11-12 (`doc/decision/cli-git-never-discarding-a-persons-data-means-refusing-with-an-opt-out-owner-answers-2026-11-12.md:147,157`),
and `doc/decision/memory-settings-persist-and-lfs-url-mask-shows-short-segments.md` (2026-11-24) records
the later mask;
the branches stay as records (issue 6429).

### 19. Owed-push control removes its fixture after its service's writers end (`owed-push-control-removes-its-fixture-while-nothing-of-its-service-still-writes-there`, tip `de8c4f2c3c`)

Kind (d).
Test-only:
modifies `scoped_start.rs` and adds `scoped_start_started_threads_test_support.rs` and
`writers_into_a_repository_tests.rs`;
main has no `scoped_start.rs` (searched `rg --files` and `git log -S scoped_start`),
so the file the fix changes is gone;
no production path and no recorded run.

### 20. Push of a branch not checked out is handled as that branch (`push-of-a-branch-that-is-not-checked-out-is-handled-as-that-branch`, tip `a38c6dbcc7`)

Kind (a).
Main fixed F4 in `3a12c27855` (2026-12-02,
"a push of a branch that is not checked out is named after that branch"):
`the_stacking_of_a_failed_push.rs:254-260` takes `branch_ref = Some(update.remote_ref.clone())`
instead of the worktree's `HEAD`,
and the wording is fixed.
Issues 6426 (open umbrella) and 6429 (closed) name the old tip;
the state on main is fixed.

### 21. Push reads its gate records within a ceiling (`push-reads-its-gate-records-off-the-runtime-worker-and-within-a-ceiling`, tip `b5353bf258`)

Kind (a) for the measured state;
(d) for a stopped mount.
Main's plain-file reader opens with `O_NONBLOCK` and refuses a pipe (`plain_file.rs:96,108,315`;
`work_item_holding.rs:145` "a pipe there answers at once instead of waiting for a writer"),
commit `073f595c80` (2026-12-12).
The branch's measured FIFO state is answered without a wait;
a record on a stopped mount still has no ceiling in `work_item_holding.rs`,
no run met it,
nothing is lost,
a round hangs.

### 22. Push retry keeps its plan when its notice could not be written (`push-retry-keeps-its-plan-when-the-notice-of-a-final-failure-could-not-be-written`, tip `ad03d5c8cf`)

Kind (d).
Main lacks `push_retry_owed_record.rs`,
`service_work_replanning_keeps_the_record_it_owes.rs` and
`service_push_retry_owed_record_tests.rs` (searched `owed` in `push_retry*.rs`;
none).
Survey 6426 F18 was not reached;
branch commit `5e66a72648` says a plan whose record the storage refused keeps its words.
No open issue names it (searched `push retry notice plan`;
only 6426,
whose five sections do not include it).
The commit stays local;
the automatic retry is forgotten,
not the work.

### 23. Push stopped at its window ends within its bound (`push-stopped-at-its-window-ends-within-its-bound`, tip `44647d7aa6`)

Kind (b).
Main has the bounded stop and the stale-lock judgement instead of the branch's owed-sweep record:
survey 6426 F37 (table lines 994-1020,
`survey-of-issue-6426-table.md`) records main's
`stop_of_a_push_and_sweep_of_its_locks.rs:199` and `stopped_git_locks.rs` (`1e8f358711`,
2026-11-08) and its control,
KEPT;
F38,
F39,
F42,
F43 and F46 were sized SENTENCE by that survey,
and the routing table gave issue 6426 GONE (issue still OPEN).

### 24. Read of a repository's location within a ceiling (`read-of-a-repositorys-location-that-every-guarded-command-asks-ends-within-a-ceiling`, tip `bba41f27d6`)

Kind (d).
Main still calls `std::fs::canonicalize` on the caller's thread in `repository_location_without_git.rs:154,
166,296,361,386` and has no `repo_read_layout_within.rs` or `LOCATION_READ_CEILING` (searched those names
and `canonicalize`).
Survey 6426 "Seen on the way" says this read has no ceiling on main;
no run met a stopped mount;
nothing is lost,
a command waits.
No open issue;
searched `repository location ceiling canonicalize`;
only the umbrella 6426 came back,
whose text does not name it.

### 25. A delivered matching push is not called failed (`review-findings-a-delivered-matching-push-is-not-called-failed`, tip `657b7ae45b`)

Kind (c).
See full section 5 below.

### 26. Gate and install scripts round-210 findings (`review-findings-gate-and-install-scripts-round-210-findings`, tip `210efeaba2`)

Kind (d) for the remaining install-commit outcome;
part is (a).
On main:
deadline option refusals (`native-gate-arguments.ts:407-423`,
commit `1a97cd7292`),
run identity (`native-capped-scope-command.ts:191,203`,
commit `c3124cca80`),
standing Git for fixtures (`0ad3a57c70`).
Missing:
`native-install-checkout.ts` and `commitLock`/`lastCommitHoldsFile` in `native-install.ts`
(`210efeaba2`,
`1d9fe866ef`,
`c11943833c`,
`7486ee063d`):
main's `native-install.ts:147` still prints the step's failure;
no check of HEAD holding the lockfile after a failed commit (`lastCommitHoldsFile`,
`commitLock`) was found in it.
No recorded run met the install failure;
no work is lost;
no open issue (searched `gate install scripts deadline commit recorded`;
none).

### 27. Review findings tokio next step round 231 (`review-findings-tokio-next-step-round-231`, tip `dd78289ee1`)

Kind (b).
Issue 6364 closed 2026-12-03 (`SENTENCE`:
"the landing is awaited on main;
no run met a blocking one,
and nothing was lost",
four branches left as they stand).
Main has its own awaited landing files
(`service_work_drains_awaiting.rs`,
`service_work_common_directory.rs`,
`transaction_git_awaiting.rs`,
`service_work_storage_awaited.rs`) and the blocking-code guards;
the branch's fixes to a tree main replaced are not needed.

### 28. Tracking repair chain (last round `tracking-repair-second-pass-shown-through-the-wrapper-and-the-held-record-gaps`, tip `4639274af2`; includes `review-findings-tracking-repair-moves-only-tracking-references`)

Kind (c).
See full section 6 below.

### 29. Second merge while one is part-way (`second-merge-while-one-is-part-way-and-a-merge-step-that-never-ends`, tip `5c579487c5`)

Kind (c).
See full section 7 below.

### 30. A test's service writes no line into the user journal (`service-a-test-starts-writes-no-line-into-the-user-journal-of-the-machine`, tip `5bb4920aad`)

Kind (a).
Main has the guard and the fixture start that closes both roads:
`no_test_service_is_handed_the_runs_streams_tests.rs` (added `9ab1d02597`,
2026-12-02) and `binary_support_fixture_service_start.rs:4-49,90-95`,
with `doc/troubleshooting/git-policy-cli-test-services-write-into-the-user-journal.md`
in main's docs (the branch's page name matches).
Issue 6385 stays OPEN after its 2026-12-02 routing verdict ROUND;
the guard state it named is on main another way.

### 31. Service logs of a control under a limit are read after their copier ended (`service-logs-of-a-control-under-a-limit-are-read-after-their-copier-ended`, tip `27b1108a94`)

Kind (a).
Main's `binary_support_fixture_service_log.rs:5-23,43-51,95-102` has the copy-ended event and reads only
after it (rewritten on main by `96c930201f`,
2026-11-27,
and later);
branch's files are test-only and the behaviour exists on main another form.

### 32. Service stopped during a hung branch write ends by its shutdown (`service-stopped-during-a-hung-branch-write-ends-by-its-own-shutdown-in-the-gate-container`, tip `e353f89140`)

Kind (a).
Main has the same behaviour in its own files:
`service_server_shutdown_after_a_stop.rs:6-23,122-147`
starts the sweep at the stop and asks within `SWEEP_CEILING` (`longest_waits.rs:1260`),
leaving it behind past the bound and naming what it left (`39a6e6711e`,
`0b91d87055` on main,
2026-11-30),
with `service_sweep_of_the_markers_at_the_stop.rs`.

### 33. Settle command controls pass whatever other wrapper programs run (`settle-command-controls-pass-whatever-other-wrapper-programs-run-on-the-machine`, tip `b60102dea9`)

Kind (a).
Issue 6428's routing verdict is GONE ("main refuses and records all four states another way";
the issue is still OPEN),
and main now has `journal_word_is_relative` (`earlier_service_unsure_program.rs:56`,
`earlier_service_process_look.rs:274`)
and the control `the_settle_command_is_not_held_by_a_program_whose_relative_journal_folder_is_gone`
(`binary_service_tests.rs:1285`).

### 34. Settle-wait of binary controls is one function (`settle-wait-of-the-binary-controls-is-one-function-from-the-two-branches-that-each-repaired-it`, tip `250174bccf`; includes `two-binary-controls-that-fail-inside-their-suite-and-pass-alone`, tip `bf47616d2a`)

Kind (a).
Main's wait lives in `binary_support_observation_waiting_for_the_after_commit_work.rs` (moved by `a53c4b0199`,
2026-11-26):
`A_RECORD_IN_FLIGHT_FOLDERS` at lines 55-62,
the `run_before_each_folder_read` hook at lines 77-95 for the control between reads,
and the two-sample wait;
its controls are in `binary_support_observation_tests.rs`.

### 35. Three gate controls that failed on a held-down machine (`three-gate-controls-that-failed-for-the-first-time-on-a-held-down-machine`, tip `542fbe1165`)

Kind (a).
Main's `binary_support_process_cpu_counters.rs:3-6,123,143,194` reads the whole process's ticks as the
kernel counts them,
keeps `thread_ticks`/`ticks_of_threads` for what only they say,
and has later controls
(`the_process_wide_number_counts_the_ending_threads_time`,
`a_thread_that_ended_between_two_readings_leaves_the_second_reading_no_smaller`)
in `binary_support_process_cpu_counters_tests.rs`;
the branch's test file names are not on main but the state is mended by main's later rewrite.

### 36. Wake that took no byte is not answered as delivered (`wake-that-the-commit-service-took-no-byte-of-is-not-answered-as-delivered`, tip `a2f64e8f36`)

Kind (a).
Survey 6426 F20 (table lines 678-701,
`survey-of-issue-6426-table.md`) KEPT:
main keeps the relink record queued until the add's own run ends (`02b328d4d4`,
`017696be5e`),
and `service_client_wake.rs` waits
for the take or the silence bound.
F21 KEPT by `service_messages_of_a_work_that_was_not_handed_over.rs`.
The branch's claim (`package_repair_relink_claim.rs`) and tighter wake answer are not needed for that behaviour.

### 37. Work record the service settles is moved by one owner (`work-record-the-service-settles-is-moved-by-one-owner`, tip `1d5ad2597d`)

Kind (c).
See full section 8 below.

### 38. Worktree made from a shell whose home is a link can load its linked packages (`worktree-made-from-a-shell-whose-home-is-a-link-can-load-its-linked-packages`, tip `b9d6c08283`)

Kind (c).
See full section 9 below.

### 39. Wrapper never waits on its own standard error when its timing lines cannot be queued (`wrapper-never-waits-on-its-own-standard-error-when-its-timing-lines-cannot-be-queued`, tip `874425487f`)

Kind (a).
Survey 6426 report "Seen on the way" (`survey-of-issue-6426-report.md`):
"holds nothing main lacks;
main's log queue drops and counts a line that finds no room (`a_stream_nobody_drains_holds_no_caller`)".
The branch changed `journald_native.rs` only to the same end.

### 40. Commit of many changed files within five seconds of real Git (`perf/commit-of-many-changed-files-is-made-within-five-seconds-of-real-git`, tip `a13faa0d55`)

Kind (a).
Main has both halves:
`private_index_stage.rs:101` "Write every correction of one pass into the private
index in two Git starts" and `index_reset_tree.rs:50` "the walk reads each tree once" (commit `d226fd9250`,
2026-12-01,
and the budget control asserts at most two Git starts),
with `binary_large_commit_tests.rs` superseded by main's controls.

### 41. Performance judge measures the changed commit rule (`perf/performance-judge-measures-the-changed-commit-rule`, tip `0efb4bcb4d`)

Kind (a).
Main's `native-perf-judge.ts:7,92-93` judges each commit round against max(5 s,
2 x that round's real Git time),
with `commitDeltaBound` tests in `native-perf-judge.unit.test.ts:288`,
merged by `e77e760584`
(2026-12-02,
"the perf judge reads each commit round against its own native time");
the owner's rule is quoted in `doc/decision/`.

### 42. Tokio landing chain (last round `refactor/git-policy-cli-tokio-landing-two-slices-brought-onto-main-and-the-batch-body-converted`, tip `3a1de3fd9e`; includes `owed-index-and-replay-awaited` and `batch-body-storage-steps-awaited`)

Kind (b).
Issue 6364 closed 2026-12-03 with verdict SENTENCE:
main's `serve_in_a_landing` and commit path are awaited
on the runtime through its own files (`service_server_work_loop_awaiting.rs`,
`service_land_git_steps_awaiting_tests.rs`,
`blocking_code_off_the_runtime*` guards),
no run met a blocking landing,
and the four branch tips are left
as they stand.
Overtaken by main's own integration,
not merged.

## Kind (c) pieces in full

### (c) 1. Commit waits behind the service's record write on another drive

Branch:
`fix/git-policy-cli-commit-does-not-wait-behind-the-services-writes-to-another-drive`,
tip `85e5e20476`.

Does main do this today?
No direct form.
`plan/push` aside,
the landing board still writes a decision file per request on the journal's drive:
`the_background_commit_helper/landing_commits/service_busy.rs:29-30`
("publishing the file `<id>.decision` without replacing"),
`:64` ("The record is a file of the journal
(`busy/<id>.decision`)"),
`:97` (`write_private_file_unsynced`),
`:332-360` (`publish`).
Search for `service_decision_record_hold_control_window` or `service_file_work_off_the_workers` finds none on main.

What happens to a person without it,
and can work be lost?
A commit's landing waits behind a synced write to the journal drive.
Nothing of the person's bytes is lost;
the wait is time.
The branch's page
`doc/troubleshooting/git-policy-cli-commit-waits-for-the-services-record-write.md` records two commits of
2026-11-15 that waited 120,560 ms and 78,864 ms while that drive took 109,241 ms for a 4 KiB write and sync
and the repository's drive answered in 10 ms;
a control holding that write measured a commit at 6141 ms
against a 5000 ms bound with `queued_ms=5975` (commit `5378fc9517`).

Did a real run meet it?
Yes,
those two commits of 2026-11-15 are the real run (branch commit `5378fc9517`
and its troubleshooting page;
main line as stated above).

Decided?
No record in `doc/decision` names the drive or the decision-file write;
issue 6426's five sections do not include it.
Searched `doc/decision` and `doc/planning` for the page name and `decision record`:
only the branch's own page on origin.
Open issue?
`gh issue list --state open --search 'another drive decision record'` returned 6425,
6440,
6358,
6432 and a closed 6690;
none names this state.
6358 (open) is the broader commit-in-five-seconds issue.

Smallest part of the branch making it safe:
do the landing board's decision without the synced file write on the journal drive,
as branch commits `8882b0a741` and `5378fc9517` do in `service_busy.rs` (in-memory board,
`service_file_work_off_the_workers.rs`,
`service_decision_record_hold_control_window.rs` control).

### (c) 2. Fast-forward merge and pull carry what a diverged merge carries

Branch:
`fix/git-policy-cli-fast-forward-merge-and-pull-carry-what-a-diverged-merge-carries`,
7 commits `bcf6850cc0` to `6e1f7ba095`.

Does main do this today?
No. `index_writer_forward.rs:216` says "A merge that cannot create a commit (a fast-forward,
or nothing to merge) is native Git's without the isolated attempt",
and `:258` says native Git never waits for the index lock;
`merge_isolation_git_reads.rs:136-137` and `merge_options.rs` treat a fast-forward as native Git's;
`SPEC.md:12178` says "a merge saves its result on a side ref" while
`index_writer_forward.rs` hands a fast-forward to native Git.
`rg 'side ref|refs/cli-git'` over merge,
conflict,
repair and lock finds only word-merge corpus fixtures.
The branch adds `merge_isolation_a_fast_forward_that_would_take_an_entry.rs` and
`doc/troubleshooting/cli-git-merge-fast-forward-carries.md` (on the branch at `6e1f7ba095`).

What happens to a person without it,
and can work be lost?
Yes,
work can be lost.
The branch's troubleshooting page (commit `6e1f7ba095` and its ancestors) records:
a fast-forward merge overwrote an ignored untracked file with no copy;
refused an unsaved edit with `error: Your local changes ... would be overwritten by merge`;
removed a file at the ancestor of an added path;
removed a named pipe at a written path.
`SPEC.md:12178` and the branch's page also record the held `index.lock` case:
native Git exits 1 in 4 ms while the wrapper exits
1 after 60 s (`doc/planning/cli-git-merge-and-repair-route-findings-on-main.md:371,745-750`,
item R4).

Did a real run meet it?
Yes,
the troubleshooting page's four reproductions are dated runs on main before the branch (2026-11-12 branch;
page records the real Git error text and the 4 ms against 60 s measurement).

Decided?
The plan `doc/planning/cli-git-merge-and-repair-route-findings-on-main.md:59,99,371-388` states the
owner's decision that a merge saves its result on a side ref and that a held index lock must not turn a
4 ms refusal into a 60 s one (item R4);
the same doc notes `SPEC.md:12178` already promises the side ref.
Issue 6429 lists this branch among the kept records (none to be merged),
not a decision against the behaviour.

Open issue?
`gh issue all --search 'fast-forward merge index lock overwrite'` returned only closed 6429;
no open issue names this state.

Smallest part of the branch making it safe:
route a fast-forward (and pull's fast-forward) through the same isolation and carry the diverged merge uses,
adding the branch's `merge_isolation_a_fast_forward_that_would_take_an_entry.rs` and the `merge_options.rs`,
`index_writer_forward.rs`,
`merge_isolation.rs` and `pull_isolation.rs` changes of `bcf6850cc0` to `6e1f7ba095`
(7 commits,
10 files,
about 900 lines).

### (c) 3. Journal line of a commit carries any path and no temporary file outlives a kill

Branch:
`fix/git-policy-cli-journal-line-of-a-commit-carries-any-path-safely-and-no-temporary-file-outlives-a-kill`,
commits `306d7350f5`,
`79ca1dfde4`,
`5406c2c119`,
`b3514d5934`,
`99beeadef8`.

Does main do this today?
No. Main's journal records use hexadecimal fields (`path_bytes_in_records.rs`,
`path_of_the_two_fields`,
`path_of_hex`) but the plain `paths=` line is still written as lossy text and read
field by field (`service_journal_intent_text_and_parse.rs` uses the hex fields;
search `encode_field`,
`decode_field`,
`format=2`,
`sweep_temporaries`,
`temporary_file_of_a_writer` finds none on main),
and `private_storage.rs` and `saving_private_files.rs` still name staging files `.<record>.<random>.partial`
(`STAGING_SUFFIX: .partial` at `saving_private_files.rs:176,190-223`) with no writer name or sweep by process identity;
the journal read sweeps temporaries by age only (`TEMPORARY_GRACE` at
`service_journal_records_read_from_the_journal.rs:61`,
`:179-189`).

What happens to a person without it,
and can work be lost?
A path holding a tab or line break can end a `paths=` line or add an item;
the fields written after it (`derived`,
`cleanup`,
`cleanupHex`,
`index`,
`gitdir`,
`stamp`) are read from the first line that names them,
so a record can name a conclusion state,
an index or a Git directory the commit never wrote (branch commit `306d7350f5`).
Work can be lost or acted on wrongly because the commit's own recovery record and target Git directory can be misread;
a kill between a write and its rename also leaves a staging file that no writer-owned sweep removes (`79ca1dfde4`).

Did a real run meet it?
A built-wrapper run with hostile names and a kill between write and rename is the branch's control (`5406c2c119`);
no ordinary run in main's records is shown,
and the commit message says "a record the service can be made to read through any writer of the journal directory".
The state's mechanism is in main's code at the lines above.

Decided?
No decision record names it.
Searched `doc/decision`,
`doc/planning`,
`package/git-policy/cli/doc` for `journal`,
`temporary`,
`escape`;
no record.
Open issue?
Searched `journal path escaped temporary file`,
`journal line path escape`,
`temporary file outlives`:
none.

Smallest part making it safe:
escape every field value with a reversible encoding and name the format on the first line,
refusing a record whose plain and bytes fields disagree (`306d7350f5`,
`encode_field`/ `decode_field` in `path_bytes_in_records.rs`,
`format=2`),
plus temporary names carrying the writer's process and birth identity and a sweep at the next write (`79ca1dfde4`,
`99beeadef8`,
`temporary_file_of_a_writer.rs`).
The control is `binary_journal_paths_and_temporary_files_tests.rs`.

### (c) 4. Landing chain: the clone removes a partial file only when the copy made it (issue 6426 F27)

Branch:
`fix/git-policy-cli-landing-never-waits-with-a-control-for-each-finding-a-green-guard-and-main-merged`,
tip `d12acf3d2a` (includes `de9bb8c909`);
the part is commit `ce17e20c87`.

Does main do this today?
No,
this one finding is missing.
Main's `package_repair_tree_clone_placing.rs:83-110`
calls `copy(&from, &to)` (type `CopyFileExclusively = fn(&Path, &Path) -> std::io::Result<()>`,
lines 66-68);
main's `worktree_copy_stage_file_copying.rs:252-290` `copy_file_exclusive_with` opens the source first with
`open_plain_file`,
so an unreadable source returns `PermissionDenied` before the destination is created.
`package_repair_tree_clone_placing.rs:100-106` then treats any `PermissionDenied` as its own partial file and
runs `std::fs::remove_file(&to)`,
which can delete another command's file.
Branch `ce17e20c87` makes the copy report whether it made the destination and `place` remove only a file of its own.

What happens to a person without it,
and can work be lost?
Another command's file at the destination is deleted by the package repair's clone,
losing work that command made.
Branch commit `ce17e20c87` says the
seventh review of `e1a615aab0` (F1) reproduced another command losing a file the clone never made:
cleanup read the error kind,
and `copy_file_exclusive_with` opens the source before creating the destination,
so an unreadable source failed `PermissionDenied` and the guard let removal run.

Did a real run meet it?
The review's reproduction in `ce17e20c87`'s message met it;
no ordinary run in main's records is shown.
Survey 6426 F27 was not reached by reading and named this exact question for settlement.

Decided?
No decision record names it;
issue 6426 routed GONE for main's reimplementation but F27 was left "not
reached" (`survey-of-issue-6426-table.md:851-859`).
Open issue search `clone removes file never made` returned only 6446,
6378 and 427,
none about this.

Smallest part making it safe:
have the copy return whether it created the destination and have `place` remove only when it did (branch `ce17e20c87`,
11 lines in `package_repair_tree_clone.rs` and 53 in `worktree_copy_stage_leaf_copying.rs` plus tests).
This is 11 and 53 lines against main's split file names,
not the branch's 77 commits.

### (c) 5. Delivered matching push proves delivery by containment

Branch:
`fix/git-policy-cli-review-findings-a-delivered-matching-push-is-not-called-failed`,
tip `657b7ae45b` (5 commits beyond main's earlier integration:
`9da6f5b21f`,
`1f8edec3cb`,
`5f64d2eed3`,
`d1f68ed3b7`,
`657b7ae45b`).

Does main do this today?
Only in part.
Main has `matching_push_delivered_the_recorded_branch.rs` (merge `acdef3ebd6`,
issue 6736 closed 2026-12-10) with `delivered_although_git_failed` (lines 323-415) and `every_url_named_it` (line 196),
which compares `ls-remote` answers for equality with `landed_oid`.
It lacks the branch's containment proof `every_url_proved_it` (not on main;
searched that name and `holds_the_commit`),
its fetch into the private ref (`fetch_remote_tip_awaiting` without `--no-write-fetch-head` on main;
branch commit `5f64d2eed3` adds it),
and the journal wording fix:
`service_work_pushes.rs:137` still says "a branch of this push was refused and was not published:
{line}" where branch commit `5f64d2eed3` changes it to "the remote refused a ref of this push:
{line}".

What happens to a person without it,
and can work be lost?
Equality reads a branch another client moved past the pushed commit as "not delivered":
the push is reported failed,
the person gets a record saying the remote might not have the commit,
and the service plans retries with growing pauses that a branch behind its own remote can never satisfy;
the journal also claims a refused ref "was not published" when the commit is
already contained in what the remote holds.
No commit bytes are lost (the commit is on the remote),
but the publication record is false and retries run without end (branch `9da6f5b21f` message).

Did a real run meet it?
Branch `9da6f5b21f`'s message states the observed journal `outcome=retrying`,
`next_try 2, 3, 4` with growing pauses and no count;
that is the recorded run meeting it.
The parenthetical is in the commit message on origin.

Decided?
Issue 6736 closed as a docs change (`523b77bb9f`,
`acdef3ebd6`) for the refusal wording;
no decision against containment.
Issue 6429 kept these tips as records.
Open issue?
Searched `matching push` (open):
no issue;
6736 closed.

Smallest part making it safe:
the containment and fetch changes of `9da6f5b21f` (`every_url_proved_it`,
`holds_the_commit`,
private-ref fetch) plus the `--no-write-fetch-head` and wording of `5f64d2eed3`;
these are 5 commits,
about 520 lines.

### (c) 6. Tracking repair writes only the remote-tracking reference and creates an absent one

Branch chain:
`fix/git-policy-cli-tracking-repair-second-pass-shown-through-the-wrapper-and-the-held-record-gaps`,
tip `4639274af2`,
9 commits (`3dc472c0cb`,
`f3c1bafefe`,
`c18ab0e6e6`,
`6944a6aa3c`,
`76e289fecd`,
`c1f188652a`,
`f64dae6286`,
`4639274af2`),
including `review-findings-tracking-repair-moves-only-tracking-references` (tip `6944a6aa3c`).

Does main do this today?
In part.
Main's `push_tracking_ref_repair.rs` has expected-value compare-and-swap
(`already_there:279`,
`write_the_reference:300`,
`bring_up_to_date:351`,
`bring_up_to_date_awaiting:390`,
`UPDATE_BY_PUSH:56`) but `full_ref_from:177-190` still accepts any name answering `refs/...` (first `name`,
then `refs/remotes/<name>`),
so a local branch called `origin/main` is moved;
`value_of:234` returns `None` when the reference is absent,
so `bring_up_to_date:366-369` refuses and never creates the absent remote-tracking reference;
the awaited face lacks the `already_there` guard (`:390-410`),
and every refusal is still said as "another Git holds its lock" (`still_behind:425-440`).
The branch's `push_tracking_ref_repair`
changes (450 lines) and `auto_push.rs`/`auto_push_awaiting.rs` ask the upstream by config and create an
absent ref with the empty expected old value.

What happens to a person without it,
and can work be lost?
Yes.
A repository that holds a local branch named
like the upstream has that branch moved to the delivered commit by the repair while the remote-tracking
reference stays behind (`3dc472c0cb` message):
the local branch's previous tip is left only in its reflog
(work loss risk).
An absent tracking reference leaves every later question answering nothing,
and a refusal from another cause is misreported as a lock.
Also `f3c1bafefe` shows a hold written over a push the queue already approved or settled,
and `c1f188652a` a promotion replacing a record the queue holds,
which can run a push twice or hold a later push.

Did a real run meet it?
The branch's commits call it "Cross-vendor review of 2026-11-11,
round 231,
findings 1 to 3" (review by reading);
the branch's controls name a local branch of the upstream's name and an absent tracking reference,
and the wrapper run is in `push_tracking_ref_repair_tests.rs`.
No ordinary run in main's records is named;
work can be lost,
so it is kind (c) on that arm.

Decided?
No decision record;
issue 6429 kept these tips as records.
Open issue?
Searched `tracking reference repair`,
`tracking reference repair absent lock`:
only 6429 (closed) and 455;
none open.

Smallest part making it safe:
derive the full name only as `refs/remotes/<upstream>` accepted only when Git answers exactly that,
use the expected old value on both faces,
create an absent reference with an empty expected old value,
and name the cause in the refusal (`3dc472c0cb` and `76e289fecd`;
`f3c1bafefe` and `c1f188652a` for the hold record).
Main already has the compare-and-swap write.

### (c) 7. One merge installs in a worktree at a time, and a merge step has a bound

Branch:
`fix/git-policy-cli-second-merge-while-one-is-part-way-and-a-merge-step-that-never-ends`,
tip `5c579487c5`,
10 commits (change `3ae05055e6`,
checkout bound `059e38c399`).

Does main do this today?
No. Main has `merge_isolation_round.rs` and a saved-merge recovery
(`finishing_or_saving_a_merge_another_command_left/merge_isolation_recovery_*`,
`MERGE_LOCK_CEILING`) but no install mark or guard:
search `merge_install_guard`,
`MERGE_LOCK_CEILING` usage in the install path,
`.installing`,
and `one merge installs` finds no install guard on main
(`merge_install_guard.rs` absent);
the branch adds `<git-dir>/...-merges/.installing` taken with `O_EXCL` under the same owner record as a merge intent,
waits bounded at `MERGE_LOCK_CEILING` and saves itself on a side ref when still met,
and ends the checkout step at the bound of a bulk step.

What happens to a person without it,
and can work be lost?
Yes.
Branch commit `3ae05055e6` records F12 of the alpha.12 audit:
a second merge that arrived while the first was part-way installed beside it,
held at `merge-cleared`,
both exited 0 and the index lacked two files the merge commit holds;
held at `merge-clear-file`,
the first exited 2,
its record was kept,
and every later command in that worktree,
`git status` included,
exited 2.
A merge's checkout step was measured at 642 s with `git` and `git-lfs` still running and `index.lock` held,
while real `git-lfs` 3.8.1 bounds each attempt at 30 s with 8 retries
(about ten minutes in all).
Two merges interleaving in one index can lose entries;
a held `index.lock` blocks every command.

Did a real run meet it?
Yes,
the alpha.12 audit's held reproductions and the 642 s measurement quoted in `3ae05055e6`;
both are recorded in the branch's commit message on origin.

Decided?
No decision record;
issue 6429 kept this tip as a record.
Open issue?
Searched `merge installs much worktree second merge`,
`merge installs second merge`:
open 6339 (pnpm install after worktree add),
6398 (daily update),
6566 closed;
none names this.

Smallest part making it safe:
the install guard of `3ae05055e6` (`.installing` O_EXCL mark,
bounded wait at `MERGE_LOCK_CEILING`,
side-ref save,
recovery clear by owner liveness) and the checkout step's bound of `059e38c399`;
about 800 lines including tests.

### (c) 8. The service names the fact arranged instead of guessing its cause

Branch:
`fix/git-policy-cli-work-record-the-service-settles-is-moved-by-one-owner`,
tip `1d5ad2597d`.

Does main do this today?
Partly.
Main has the plain-file claim open the branch also adds (`open_plain_file` at `work_item_claim_taking.rs:57,66`,
commit `5e76e7d7a9` region) and `claim_time.rs:123` references the shared holder reader.
It lacks `work_record_where_it_went.rs` (383 lines;
searched that name,
absent) and still guesses in `service_claim_renewal.rs:513`:
`"{reason}; its lease probably ran out and another instance took the work over"`.
The branch changes the sentence to name the fact arranged,
reports the walk's three endings
(place absent,
something else at its name,
unreadable),
names all three endings of a move between steps
(recovering to claimed,
pending,
failed),
and keeps names a part-way walk reached (`adce54b9b2`,
`5a616e1171`,
`1d5ad2597d`).

What happens to a person without it,
and can work be lost?
Nothing is lost;
the record misleads:
a claim kept
because a look failed is said to have lost a lease to another instance,
and a move in flight is told as a removal nobody made or a permission problem.
The person cannot tell what happened or that the work is kept
until its lease runs out.
Branch commit `adce54b9b2` cites the 2026-11-14 gate writing that guess 106 times,
100 by a service less than or equal to its claim lease (64 ms to 38 s uptime,
median 192 ms).

Did a real run meet it?
Yes,
the 2026-11-14 gate's lines;
`doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md:3414`
on main holds one such line verbatim ("its lease probably ran out and another instance took the work over").

Decided?
No decision record;
issue 6426 routed GONE for its five sections,
which do not include this wording.
Open issue?
Searched `work record lease ran out`,
`work record where it went`:
open 6345 (a gate control),
6426 (umbrella);
neither names this wording.

Smallest part making it safe:
replace the guessed sentence with the cause the look read and add the
three-ending report of a move and the walk's reach (`work_record_where_it_went.rs`,
`work_item_state_directories_and_claim_names.rs` and `service_claim_renewal.rs` lines of `adce54b9b2`);
no safety-critical product change is needed.

### (c) 9. Worktree from a shell whose home is a link can load its linked packages

Branch:
`fix/git-policy-cli-worktree-made-from-a-shell-whose-home-is-a-link-can-load-its-linked-packages`,
tip `b9d6c08283`,
6 commits (`16f9bc0d8f`,
`14cca09ef4`,
`f8a639863d`,
`3f1d62270d`,
`e0ecf8750f`,
`b9d6c08283`).

Does main do this today?
No. Main's pnpm repair moved to
`package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_pnpm.rs`
(extracted by `a8440e85b7`,
2026-12-09) and still runs pnpm with the environment as it stands:
search `HOME`,
`canonical`,
`physical` in that file finds only the program resolution lines 43 and 91;
there is no `physical_home_for_pnpm` and no child-only `HOME` override.
The branch's 60 lines in `package_repair_pnpm.rs`
(and test `binary_package_repair_pnpm_linked_store_tests.rs`) are absent.

What happens to a person without it,
and can work be lost?
A new worktree made from a shell whose `HOME` is
a symbolic link can have pnpm write a dangling workspace-override symlink in the global virtual store,
then Node fails to import the package (`Error [ERR_MODULE_NOT_FOUND]: Cannot find package 'proper-lockfile'`)
even though the wrapper reports its package state repaired.
No bytes are lost;
the worktree's tooling does not load until fixed by hand.
The branch's doc `doc/troubleshooting/dependencies.md` records the mechanism in
pnpm 12.21.0 (`create_symlink_layout.rs:49-67`,
`symlink_dir.rs:30-34,118-121`) and that it is pnpm's link writer,
not the wrapper or shim.

Did a real run meet it?
Yes.
The branch's troubleshooting entry is dated 2026-11-18T22:04:28-05:00 and gives the reproduction at pnpm 12.21.0:
a worktree add reported its state repaired,
then Node failed with that error;
its minimal offline reproduction produces a dangling override link and confirms that the physical
home spelling resolves it.
Main's `doc/troubleshooting/pnpm-symlinked-store-path.md` is the public symptom record (logged on main 2026-12-06).

Decided?
No decision against;
no issue open names the wrapper relink fix.
Searched `pnpm worktree home link`,
`pnpm override dangling home`,
`pnpm home link worktree`:
open 6681 (offline pnpm install in a ZFS clone,
hard links),
397;
no issue names this wrapper change.

Smallest part making it safe:
give only the pnpm child the physical spelling of `HOME` when the wrapper can
resolve it inside `REPAIR_TOOL_START_CEILING`,
as branch `14cca09ef4` and `e0ecf8750f` do
(`physical_home_for_pnpm`,
60 lines),
ported into main's `package_repair_pnpm.rs` under `package/fix-packages-after-copying-a-folder/core-rust`,
with the linked-store test.

### (c) 10. Commit arguments and commit bytes as Git reads them

Branch chain:
`fix/git-policy-cli-commit-records-the-bytes-git-records-and-refuses-what-git-refuses`,
tip `ff479bf11a`;
includes `commit-options-end-of-options-and-abbreviated-only` (tip `e68caf343b`) and
`kimi-findings-commit-message-options-round-210-findings` (tip `949f007f47`).

Does main do this today?
In part.
Main has Git's long-option table and abbreviation rule for value-taking
options (`service_commit_args_fixed_message.rs:57-128`) and keeps every token as bytes
(`commit_args_token_bytes.rs:7-43,177`),
but `separator_index` in `commit_args.rs:137-153` ends a commit region only at `--` and not at `--end-of-options`;
`service_commit_args_fixed_message.rs:87-128` still treats
an abbreviated option that may be one of the dropped ones by exact spelling;
`signing_option` in `service_amend_replayed_the_commit_made_again.rs:323-331` reads only `-S...` short tokens;
and search for `service_commit_utf8_as_git_writes_it.rs`,
`commit_args_reading.rs`,
`service_amend_replayed_signing.rs`,
`boundary_index` and `short_letter_takes_a_value` finds none on main.
The branch's `service_commit_args_message.rs` main lines 20-39 still describe only trailing-whitespace trimming,
not the branch's full byte reading.

What happens to a person without it,
and can work be lost?
A commit spelled `git commit -m msg --end-of-options
-m x` reached real Git as `-m msg --end-of-options x` and landed `x` alone,
exit 0,
while the intended edit stayed uncommitted (branch `22858a07a8`);
`--on a.txt -m msg` failed exit 128 with "No paths with --include/--only does not make sense";
`--include --pathspec-fr list.txt --message=x` landed only `a.txt`
while staged `b.txt` stayed staged;
`-mip` could be rewritten to `-m` and lose the message (`59135aef36`);
a signed amend whose key was `--gpg-sign=KEY` or `--gpg-s=KEY` landed signed with the default key
(`7ad76a2dd2`);
an identity that is not UTF-8 was recorded differently from Git (`ecfb311cf3`) and a commit
message lost whitespace Git removes (`da2dc0766b`).
Work is not erased but a commit can carry the wrong paths,
the wrong message or the wrong signing key while exiting 0.

Did a real run meet it?
The branch's commit messages record these as reproduced against real Git through
the built wrapper (binary controls `binary_commit_bytes_match_direct_git_tests.rs`,
`commit_args_tests.rs`,
`service_commit_utf8_as_git_writes_it_tests.rs`,
and the table of shapes in `8017a46928`,
`9c374bb232`);
no ordinary run in main's records is named.

Decided?
Issue 6429 (`README.md:11767-11776`) kept these tips as records,
none to be merged;
the routing table of issue 6429 notes main has parts of `commit-records` another way.
No decision against the fixes.
Open issue?
Searched `commit arguments end of options`,
`signed amend key`,
`UTF-8 commit identity`:
only unrelated 6435 and 660,
and none.

Smallest part making the state safe:
read the commit region's boundary at both `--` and `--end-of-options`
and route value positions,
selection controls and signing keys through one byte-level reading as Git resolves them (`commit_args_reading.rs`,
`service_amend_replayed_signing.rs`,
`boundary_index`,
`value_positions`,
`short_letter_takes_a_value` from `22858a07a8`,
`7ad76a2dd2`,
`6c2ee317e6`,
`59135aef36`),
plus the UTF-8 identity and message reading of `ecfb311cf3` and `da2dc0766b`.

## What could not be settled

- Issue 6420's owner sign-off:
  main has fixed the four data losses and three further defects in another form
  (commit `191242ba0e`,
  audit page section Issue 6420),
  yet the issue stays open because nine rollback findings
  of the held branch were read and left unmerged and two write windows remain open.
  Whether the owner wants those nine findings built is not recorded;
  this report does not classify them as a separate missing state.
- Issue 6380's owner sign-off and the second named-path commit during a stopped revert:
  the audit says the issue stands on the owner signing off the 288-cell matrix (main has that fix),
  and names the named-path stopped-revert state as outside it;
  no open issue tracks that state separately,
  and no run on main met it.
- The held-push holder rule (`owner_record_of_a_folder.rs:504-526`) disagrees with the shared reader's
  `HolderState::Unknown` and with the owner's 2026-11-16 answer for a record shown neither alive nor gone;
  no run was recorded meeting a live holder spelled another way,
  so it is classified (d),
  not (c).
- Gate-record reads on a stopped mount (not a FIFO) still have no ceiling on main
  (`work_item_holding.rs` reads with `plain_file::read_plain_text` on the caller's thread);
  the measured FIFO state is mended,
  and no run met a stopped mount.
- Dropped background syncs (survey 6426 F29) have no retry on main and were sized SENTENCE there;
  no run met a loss,
  so this branch's retry was not counted as a missing state.
- The two older design branches (commit-protocol-models and commits-never-fail) are preserved on origin and
  described in `doc/planning/what-is-left-to-build-of-the-commit-design-of-early-november.md`;
  whether to port
  their design records and model files now that issue 6364 is closed is an owner question the page leaves open,
  and nothing in the tree says to resume.
- For `issue-6293-...` the tip hash was not re-read in this pass;
  the branch's work is on main through the service self-start rebuild (`08381c6f6f`,
  `SPEC.md:15852,16054`) and issue 6293 is closed,
  so the kind does not turn on the hash.

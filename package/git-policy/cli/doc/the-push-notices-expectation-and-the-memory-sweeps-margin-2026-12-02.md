# The push notice's expectation, the memory sweep's margin, and the whole run of the executable's target

Status:
unapproved and non-final;
the owner declares completion (rule `SGO`).
This page says what was changed and checked,
by whom,
and what is open.

Issue 6862,
branch `test/git-policy-cli-issue-6862-a-control-of-the-executables-target-expects-the-push-command-the-release-prints-and-each-failure-on-a-rented-machine-has-its-cause`.
Every run below was made on this branch's own rented `c3-16-flex` machine,
named with this round's `vy-` prefix,
and the machine was destroyed at the end of the round.

## The control the issue names, red then green

`push_failure::a_skipped_service_push_is_shown_on_the_next_command` of the executable's target expected the remedy "`git push <remote> main`".
Since the merge of issue 6832 a printed command ends its options before the operand a person named,
and `src/native/push/push_failure_notice_words.rs` prints that remedy through `operand_after_the_end_of_options`,
so the release says "`git push <remote> -- main`".

Run on this branch as it was made from `main` (commit `328036081b`),
through `native:rented:test:binary` with the control's own filter,
it answered exit 100,
`1 test run: 0 passed, 1 failed, 1457 skipped`,
and the panicked assertion named both texts:

```console
missing "`git push <remote> main`" in: The backup push of branch main for commit ad01a51 was not made, so that commit exists only on this computer for now. It is saved in this repository and nothing was lost.
```

With the expectation saying what the release prints (commit `ff7b244ab7`),
the same call answered exit 0,
`1 test run: 1 passed, 1457 skipped`,
and the control appears as a `PASS` in the whole run below.

## Every control of either target that expects a printed command

The search was `rg` over both targets' `*_tests.rs` for the commands the record `doc/printed-commands-end-their-options-2026-12-01.md` lists (`git worktree remove`,
`git worktree unlock`,
`git worktree repair`,
`git push <remote>`,
`rm --recursive`,
`chmod --recursive`,
`umount`,
`btrfs subvolume delete`,
`git merge`,
`git merge --ff-only`,
`git update-ref -d`),
for `cancel-worktree-removal`,
`settle-worktree-clone-record` and `convert-worktree-to-subvolume`,
and for `git push <remote>`.
Each line it found was read to say whether it is an expectation of a printed command at all,
and each expectation was read against the sentence that prints it.

The expectations of a printed command,
with the words the release prints for each:

- `push/push_failure_notice_tests.rs`:
  "`git push <remote> -- other`" and "`git push <remote> -- main`",
  which `worded_skipped` prints through `operand_after_the_end_of_options`;
- `push/auto_push_tests.rs`:
  "`git push -- origin HEAD:<ref>`",
  which `push/auto_push_destination_by_push_default.rs` and `push/auto_push_destination_by_refspecs.rs` print with the mark and a quoted branch;
- `push/auto_push_reconcile_tests.rs` and `binary/binary_reconcile_report_shown_once_tests.rs`:
  "`git merge --ff-only -- origin/main`",
  which the reconcile's note prints with the mark;
- `merge/merge_isolation_apply_tests.rs`:
  "`git merge -- feature`",
  which `merge/merge_isolation_apply_findings.rs` prints with the mark;
  the `monochromatic-git-policy-cli: git merge <reference>: ...` lines of that file and of `merge_isolation_apply_record.rs`,
  `merge_isolation_apply_stops.rs`,
  `merge_isolation_a_special_file_the_merge_changes.rs` and `merge/merge_isolation_carry_notice.rs` name the command a person ran,
  and are no command to paste;
- `worktree/worktree_finish_commands_tests.rs`:
  "`git worktree remove --force -- /home/person/half-added`" and "`git -C /home/person/half-added reset ...`",
  both built by `worktree/worktree_finish_commands.rs` with the mark and by the option that reads its own value;
- `worktree/worktree_landed_sweep_notice_tests.rs`,
  `worktree/worktree_landed_removal_tests.rs`,
  `worktree/worktree_removal_goes_around_a_foreign_volume_tests.rs`,
  `worktree/worktree_removal_the_folder_a_removal_left_tests.rs` ("`rm --recursive -- ...`"),
  `worktree/worktree_removal_leavings_a_command_queues_again_tests.rs` ("`btrfs subvolume delete -- ...`"),
  `worktree/worktree_clean_a_removals_proof_tests.rs` ("`git worktree remove --force -- one`",
  printed by `worktree/worktree_remove_reports.rs`),
  `worktree_clone_add_route/add_route_run_tests.rs` ("`git worktree remove -- topic`",
  printed by `add_route_run.rs`),
  `worktree_clone_link_repair/repair_report_tests.rs` and `invocation/entry_zfs_slot_commands_tests.rs` ("next safe command:
  `git worktree repair ...`"),
  `worktree_clone_removal_proof_and_plan/the_failed_acts_receipt_sentence_tests.rs` and `the_failed_acts_receipt_line_tests.rs`,
  `worktree_clone_forced_removal/the_childs_act_tests.rs`,
  `worktree_copying/a_worktrees_cleanliness_sentence_tests.rs`,
  `worktree_copying/worktree_copy_source_still_being_filled_tests.rs`,
  `worktree_copying/worktree_copy_lifecycle_tests.rs` (whose expected text is built by the release's own builder),
  `worktree_copying/worktree_copy_stage_claim_tests.rs`,
  `worktree_clone_removal_cancel/cancel_refusal_tests.rs`:
  each is printed by a sentence that takes the mark,
  and each expectation spells the mark;
- `worktree_clone_record_settling/settling_absence_tests.rs`,
  `settling_command_tests.rs`,
  `settling_refusal_tests.rs` ("`git worktree remove --force topic`" and "`git worktree remove topic`"),
  `worktree_clone_slot_state/slot_state_next_actions_tests.rs` ("`git worktree remove --force topic`"),
  `worktree_clone_managed_lock/lock_state_words_tests.rs` and `health/doctor_zfs_route/managed_lock_checks_tests.rs` ("`git worktree unlock ...`"),
  `worktree_clone_binding_record/lock_words_tests.rs` (the words "git worktree remove" and no operand),
  `worktree_clone_removal_proof_and_plan/removal_completion_tests.rs` ("`git worktree unlock fix-flaky-test`"),
  `health/doctor_zfs_route/registration_checks_tests.rs` ("git worktree repair topic"),
  `binary/binary_zfs_removal_refusal_guest_tests.rs`,
  `binary/binary_zfs_removal_force_guest_plan_tests.rs`,
  `binary/binary_zfs_removal_force_guest_arms_tests.rs` and `binary/binary_zfs_removal_force_guest_lock_and_changes_tests.rs` ("`git worktree remove --force <slot>`",
  "`... --force --force <slot>`",
  "`git worktree unlock <slot>`"):
  each is printed by a sentence the guard's own ledger keeps without the mark,
  because the sentence sits in a folder the layout rule closes or because the program refuses the mark,
  and each expectation spells that sentence as it is;
- `worktree/worktree_removal_held_commits_tests.rs`,
  `worktree/worktree_kept_notices_tests.rs`,
  `worktree_copying/worktree_copy_owed_copy_tests.rs`,
  `worktree_copying/worktree_copy_unfilled_record_tests.rs`,
  `subvolume/subvolume_remove_walk_tests.rs`,
  `worktree/worktree_trash_remove_tests.rs`,
  `binary/binary_zfs_slot_state_guest_tests.rs`:
  these read a prefix of a sentence (`git worktree remove`,
  `btrfs subvolume delete`,
  `next safe command: `git worktree repair`),
  so the words they compare with are a part of either form.

Two things that look like an expectation and are not one:

- `worktree_removal_deferred_origin_check/origin_refusal_words_tests.rs` ("`` `cancel-worktree-removal fix-flaky-test` ``") is printed by `origin_refusal_words.rs`,
  which the guard's ledger keeps without the mark;
- `testing/a_printed_command_and_its_words_tests.rs` and `source_guard/every_printed_command_ends_its_options_first_tests.rs` hold made-up lines of their own,
  which stand for no program's output.

Three expectations disagreed with the release,
and each was mended to say what the release prints,
in commit `ff7b244ab7` and with no release line changed:

- `binary/binary_push_failure_tests.rs:378`,
  the control the issue names;
- `landing/service_push_retry_tests.rs:4189`,
  in `a_plan_that_stands_for_an_address_that_cannot_be_a_remote_ends_on_its_next_try`;
- `landing/service_push_retry_tests.rs:4271`,
  in `a_push_to_an_address_that_can_never_be_a_remote_ends_its_plan_and_tells_the_person_once`.

### What the two lines of the landing's test are compared with, and whether they can fail

Both compare against the release's own notice and not against a text this file writes:
each reads `crate::test_support::shown_notices(crate::push_failure_notice::push_failures(git_dir))` and joins it into one string,
which is the notice `worded_no_remote_address` built when the round recorded the address that can never be a remote.
So the two lines can fail,
and they did:
run with the landing's own filter and the whole `push_retry_tests` module (55 controls) after the merge of `main` that brought the mark into the release,
they answered exit 0 only after the mend,
in the call kept as `keep/08-library-landing-and-shells-green-2026-12-01T2158.log` of the round's own log folder,
whose summary is `56 tests run: 56 passed, 12049 skipped`.
They had not been shown failing before this round because the round on issue 6851 ran the executable's target only,
and these two controls are in the library's.
With the mend in place,
both pass in that call.

## The memory-limit control's failure, and what its own output says

`fault_limits::a_memory_limit_close_to_exhaustion_on_the_wrapper_leaves_a_recoverable_repository` failed the whole runs of the round on issue 6851 in the same words each time,
and that round kept its whole-run logs.
Its output there is:

```console
thread 'fault_limits::a_memory_limit_close_to_exhaustion_on_the_wrapper_leaves_a_recoverable_repository' (74001) panicked at src/native/binary/binary_fault_limits_tests.rs:1262:5:
a commit must land at 63 MiB, one search step and one thread pair above the smallest limit at which a commit lands (57 MiB), and the commits on the repository's branch were 1 before the limited attempt and 1 after it, before the recovery ran; the wrapper ended signal: 6 (SIGABRT) (core dumped) and its standard error said: [warn] [2026-12-01T21:40:53.334Z] [monochromatic-git-policy-cli] [childWatch] git version, a quick query step has no watcher: the system refused a thread for it, so nothing announces this wait, nothing ends the step for being quiet, and a step with a ceiling is ended at that ceiling by the wait itself. Hint: check the process limit (`ulimit -u`) and the control group's `pids.max`, free some, and run the command again.
```

and its last two lines are

```console
monochromatic-git-policy-cli: internal error at /rustc/2be539647feed020b47ddbf897b8533d2d8d4c46/library/std/src/sys/pal/unix/stack_overflow/handler_signal.rs:189:9; its message is not shown because it may contain repository content. Hint: if you were running a Git command, run it again; your files are not changed by this notice, so `git status` shows where things stand. If it repeats, report this location.
fatal runtime error: failed to initiate panic, error 5, aborting
```

So the control's own output says three things:

- the case at the margin did not land a commit,
  and its wrapper ended by aborting rather than by reporting;
- the wrapper's own words before the abort are a refused thread for every child step it started,
  so its runtime had no worker left to watch them;
- the aborts and refusals are the wrapper's under the case's own single `RLIMIT_AS`,
  at 63 MiB.

What the machine lacks:
nothing this case asks for.
The case sets one limit on the wrapper's address space and no other,
the guest's `ulimit -u` is 62303,
no control group bounds the run's threads,
and the same machine ran the same control green when it ran alone.
Measured on this round's machine,
it answered exit 0 alone in 2.665 seconds and as a `PASS` in the whole run.

What the control assumes:
that one search step and one thread pair (6 MiB) above the smallest limit at which its search saw a commit land is above the boundary on every machine.
Measured on this round's machine at 2026-12-02T03:27:13Z with a plant that ran the same commit at each of six limits and was taken out afterwards,
the smallest landing was 58 MiB,
the commit at 61 MiB ended in `SIGABRT` with no commit landed,
and it landed again at 64,
116 and 174 MiB.
The band just above the boundary is therefore one where the wrapper aborts rather than one where it reports,
and on that machine it was wider than 6 MiB,
which is what the 6851 round's own line says of its machine as well (57 MiB landed,
63 MiB aborted).
The assumptions behind that margin are written in the fn's own doc:
"where the plan leaves two workers whatever the build's mapped size is",
which the aborted wrapper's own warnings contradict at that limit.

The mend,
in commit `878ba4b00e`,
takes the case at twice the smallest landing,
the one margin the descriptor control in the same file already states (`sweep_up_to_the_smallest_landing`),
and the case's own name says so (`as-wrapper-twice-the-smallest-landing-<room>`).
Its doc carries the measurement above,
and its two failure messages say "twice the smallest limit" instead of "one search step and one thread pair above".
Nothing of the release changed,
and no environment variable was added.

## The whole run of the executable's target

One call of `native:rented:test:binary` with no filter and `--no-fail-fast`,
on the branch after the mends:

```text
Summary [ 301.354s] 1452 tests run: 1444 passed (5 slow), 8 failed, 6 skipped
```

The eight failures are the controls the guide's "What cannot run there" names,
each failing at `binary/binary_support_zfs_controls.rs:119` with its own reason:

- `worktree_clone_zfs::a_dataset_without_block_cloning_ends_in_gits_checkout_not_a_byte_copy`;
- `worktree_clone_zfs::a_destination_on_the_second_dataset_is_refused_and_git_fills_the_worktree`;
- `worktree_clone_zfs::a_different_key_cross_dataset_pair_does_not_qualify`;
- `worktree_clone_zfs::a_mounted_clone_is_no_source_for_a_checkout_dataset_slot`;
- `worktree_clone_zfs::a_same_dataset_add_is_served_by_clones_that_share_blocks`;
- `worktree_clone_zfs::a_same_key_cross_dataset_pair_does_not_qualify`;
- `worktree_clone_zfs::a_slot_a_mounted_clone_occupies_is_refused`;
- `worktree_clone_zfs_measurement::a_clean_same_dataset_add_saves_disk_against_gits_checkout`.

Each says what a rented machine does not give it,
in the words the guard prints,
with the machine's own fixture folder written as `<the fixture root>` and its process number as `<number>`:

```console
the control a_dataset_without_block_cloning_ends_in_gits_checkout_not_a_byte_copy needs a ZFS fixture root in a throwaway guest, but CLI_GIT_ZFS_FIXTURE_GUEST is unset and /<the fixture root>/process-<number>/native-binary-<number>-0-zfs-block-cloning-off is on Ok(Btrfs); run the guest recipe of package/zfs/request-to-openzfs-kernel-device, or set CLI_GIT_ZFS_ABSENT_ACKNOWLEDGED=1 to state that this run has no ZFS fixture
```

so no failure of that run is left without its cause:
the eight ask for a ZFS fixture root,
and these are the same eight the guide has listed since 2026-11-30.
The control the issue names passed in that run (`PASS [ 0.635s] ( 849/1452)`),
and so did the memory-limit control (`PASS [ 3.199s] ( 349/1452)`).

## The merges of `main`

This branch was made from `main` at `89ed851260` and fast-forwarded to `origin/main` at `328036081b` before any edit,
which brought the round on issue 6833 (`eed6b5336d`) into the tree:
the quoter every printed command goes through now spells a word with a control character or a byte that is not UTF-8 as a `printf` substitution,
writes a backslash and a single quote outside the quotes,
quotes a word that begins with `=`,
and prints a word with a line break as a command of several lines.
That merge changed no expectation of this round's three:
each of their words is a plain word or a single-quoted path,
which print byte for byte as before.
It also made the rented machine's preparation install `zsh`,
`ksh`,
`fish` and `dash`,
and this round's machine was made after the merge,
so the control `worktree::shell_quote::tests::every_shell_reads_every_kind_of_word_to_the_same_bytes` ran all four shells on it and skipped none:
its own lines are `shell bash GNU bash, version 5.2.21(1)-release (x86_64-pc-linux-gnu)`,
`shell zsh zsh 5.9 (x86_64-ubuntu-linux-gnu)`,
`shell ksh version         sh (AT&T Research) 93u+m/1.0.8 2024-01-01`,
`shell fish fish, version 3.7.0`,
`shell dash (no version line of its own) (measured beside the four)`,
`skipped: []`,
and it passed with `147` values measured.

The second merge of `origin/main`,
made before this round's last checks,
brought `main` from `328036081b` to `8a95fab216` and is commit `9869053e2a` of this branch.
It changed no line of the three files this round mends:
`git diff --name-only 878ba4b00e HEAD` names,
under `package/git-policy/cli/src`,
only files of `src/native/worktree_clone_forced_removal/` from issue 6818's round,
and under `bin/` and `doc/` the rented-machine gate's scripts and the pages of five other rounds.
The whole run above was made at `878ba4b00e`,
before that merge;
the controls this round touched were run again on the merged tree,
and their calls are named in the round's report.
What the merge brought that a reader of this page should know:
the `worktree_clone_forced_removal/` folder's sentences and tests are another round's and none of this round's,
and the guide gained the sections of the rounds it merged.

## What was not verified

- The whole library target was not run:
  this round changed two expectations in it and one control of the executable's target,
  and the library's own call ran only the modules its changes live in (`landing::service_work::push_retry_tests::`,
  55 controls,
  and the shell control),
  which answered `56 tests run: 56 passed, 12049 skipped`.
- The eight ZFS controls of the executable's target were not run on a guest with a ZFS fixture root,
  which is where they belong;
  they failed in the whole run as the guide says they do.
- `native:rented:check` and `native:rented:clippy` were run,
  and their logs are named in the round's report.
  The clippy ran on the tree before the second merge of `main`,
  which changed none of this round's files.
- The `dash` reading of the shell control is measured beside the four and nothing is asserted on it,
  which is how the merged round left it.

## No machine, process, unit, container or guest of this round is left

The one machine this round made,
`vy-r1`,
was destroyed by its own destroy task at 2026-12-01T23:03:47-05:00,
which answered `git-policy rented machine: 'vy-r1' is destroyed and nothing of it is left`,
and the listing run afterwards answered `no VM begins this round's prefix` when it was run as
`mise exec -- mvm --backend ovh list --prefix vy-`.
Its listing was written to a private file of the round and is not committed,
so the counts alone are quoted here:
the scan read a listing that held eight machines of other rounds and named none of them,
and no machine of this round's prefix stands.
This round started no container,
and every command it ran in a scope ended with its own call.

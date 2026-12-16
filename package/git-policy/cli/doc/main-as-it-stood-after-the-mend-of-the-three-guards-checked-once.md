# `main` as it stood after the mend of the three guards, checked once on a rented machine

Unapproved and non-final:
one Pi run made this measurement,
and the owner declares completion.
No source file of the crate changed here,
so every count this page gives is what one run of each command gave on the commit it names.

The first measurement of this kind,
`main-as-it-stood-after-the-merges-of-2026-12-02-checked-once.md`,
measured `1677a20e47`,
which is older than about half of the merges of that night.
After it,
three tests of the `source_guard` module were red on `main`,
and `d8c827d231` mended them.
So this page records what `main` itself does when it is compiled,
linted and tested once,
with that mend in it.

## The commit measured

The commit is `cc26e2f1d998b67f90af9fe888755bccb08ab7cb`,
whose commit time is `2026-12-03T02:26:14-05:00`.
The branch fetched `main` before the first check,
and merged it with plain `git merge origin/main`,
which fast-forwarded it to that commit.
`git rev-parse origin/main` then answered the same commit,
so the tree measured is `main`'s own.
`git merge-base --is-ancestor d8c827d231` that commit ended 0,
so the mend is in the tree measured.

That merge brought 70 of `main`'s files into the branch,
nine of them under `package/git-policy`.
None of the nine is under `package/git-policy/cli/src`:
`git diff --name-only d8c827d231 cc26e2f1d9 -- package/git-policy/cli/src` printed nothing,
so the crate's Rust sources measured here are the bytes `d8c827d231` holds.
The nine are `README.md`,
`mise.toml`,
where only the description of `test:service-manager` moved,
and seven files of the package's `bin/` folder.

The measurement ran from `2026-12-03T02:38:07-05:00` to `2026-12-03T03:49:28-05:00`.

## What ran, and each command's exit status

Two variables named the backend and the size for every call:
`MVM_BACKEND=ovh` and `MVM_OVH_FLAVOR=c3-16-flex`.
One machine of the round's prefix `ak-` was made,
used and destroyed,
and no file here names it.
Every call ran in a `systemd-run --user --scope --slice=agent-work.slice` of its own,
with a memory cap,
a CPU quota,
a task cap,
an I/O weight and a runtime bound.

- `mise run //package/git-policy/cli:native:rented:check -- <the round's machine>`,
  from `2026-12-03T02:38:07-05:00` to `2026-12-03T02:43:31-05:00`,
  exit 0.
  This is the call that made and prepared the machine.
  Its cargo line ended with `Finished`,
  and the words after it were `dev profile [unoptimized + partial debuginfo] target(s) in 1m 51s`.
  The machine read its own highest memory in use as 5,859 MiB.
- `mise run //package/git-policy/cli:native:rented:clippy -- <the round's machine>`,
  from `2026-12-03T02:44:33-05:00` to `2026-12-03T02:47:14-05:00`,
  exit 0,
  with no clippy warning line of any kind,
  its own `Finished` line reading `in 1m 31s`,
  and 6,173 MiB at its highest.
- `mise run //package/git-policy/cli:native:rented:destroy -- <the round's machine>`,
  from `2026-12-03T03:44:19-05:00` to `2026-12-03T03:44:42-05:00`,
  exit 0,
  and its last line said the machine "is destroyed and nothing of it is left".
- `mise exec -- mvm --backend ovh list --prefix ak-` then answered one line,
  `no VM begins this round's prefix`,
  so no machine of this round stands.

## The crate's check and its clippy

Both ended 0 on the commit named,
and both compiled every target of the crate:
the check's cargo line is `cargo check --locked --offline --all-targets`,
and the clippy's is the same line under `cargo clippy` and the crate's `-D warnings`.
So no target either reads has a warning,
and the two calls are the words the package's own `mise.toml` gives those tasks.

## The library target, part by part

The library target holds 12,289 tests:
the `source_guard` call's summary line counts 271 run and 12,018 skipped,
and the two add to that number.

A nextest filter matches a test's name as a substring,
so a part whose words are short reaches tests of other modules too,
and the parts' counts add up to more than the target's 12,289.
Every top-level module of the crate is still reached by some part:
`src/native/lib.rs` declares 66 `pub mod` lines,
and a script compared each module's name with the filter words of these parts,
printing no module left over.

- `source_guard`,
  from `2026-12-03T02:47:57-05:00` to `2026-12-03T02:51:34-05:00`,
  exit 0:
  271 run,
  271 passed,
  0 failed,
  12,018 skipped,
  and one test its log names is `source_guard::no_control_writes_a_fixture_git_in_the_run_tests::the_scan_finds_a_control_that_writes_the_fixture_without_a_child_of_its_own`.
- `invocation`,
  from `2026-12-03T02:52:06-05:00` to `2026-12-03T02:53:14-05:00`,
  exit 100:
  97 of 522 run,
  96 passed,
  1 failed,
  11,767 skipped.
  This call took no `--no-fail-fast`,
  so nextest stopped it at the first failure and 425 of its tests never ran;
  the second call of this part reached them.
- `command`,
  from `2026-12-03T02:53:14-05:00` to `2026-12-03T02:54:49-05:00`,
  exit 0:
  1,063 run,
  1,063 passed,
  0 failed,
  11,226 skipped,
  and one test its log names is `worktree_clone_removal_cancel::the_cancel_command::tests::a_binding_rewritten_under_the_claim_refuses_with_the_two_guids`.
- `invocation` again,
  with `--no-fail-fast`,
  from `2026-12-03T02:56:35-05:00` to `2026-12-03T02:58:02-05:00`,
  exit 100:
  522 run,
  521 passed,
  1 failed,
  11,767 skipped.
- the failing test alone,
  `a_checkout_naming_its_own_work_tree_is_the_state_the_shell_has`,
  from `2026-12-03T02:58:02-05:00` to `2026-12-03T02:59:14-05:00`,
  exit 100:
  1 run,
  0 passed,
  1 failed,
  12,288 skipped.
- `policy candidate markdown dependent_version standards_review config`,
  from `2026-12-03T02:59:25-05:00` to `2026-12-03T03:00:56-05:00`,
  exit 0:
  1,045 run,
  1,045 passed,
  0 failed,
  11,244 skipped,
  and one test its log names is `worktree_clone_mount_handler::handler_install_paths::tests::the_configuration_path_is_the_designed_one`.
- `commit shadow transaction landing`,
  from `2026-12-03T03:00:56-05:00` to `2026-12-03T03:03:02-05:00`,
  exit 0:
  2,234 run,
  2,234 passed,
  0 failed,
  10,055 skipped,
  and one test its log names is `landing::service_land::adoption_tests::an_open_batch_is_left_alone_while_a_service_of_the_worktree_may_run`.
- `service kept_references`,
  from `2026-12-03T03:03:02-05:00` to `2026-12-03T03:05:14-05:00`,
  exit 0:
  1,711 run,
  1,711 passed,
  0 failed,
  10,578 skipped,
  and one test its log names is `landing::service_work::tests::the_awaited_drain_runs_every_kind_of_item`.
- `push lfs merge conflict`,
  from `2026-12-03T03:05:23-05:00` to `2026-12-03T03:09:50-05:00`,
  exit 100:
  1,534 run,
  1,533 passed,
  1 failed,
  10,755 skipped,
  one of the passing ones marked slow,
  and one test its log names is `push::auto_push_reconcile::tests::a_status_differs_only_when_its_bytes_do`.
- `worktree`,
  from `2026-12-03T03:09:50-05:00` to `2026-12-03T03:11:53-05:00`,
  exit 0:
  4,145 run,
  4,145 passed,
  0 failed,
  8,144 skipped,
  and one test its log names is `worktree::worktree_process_inside::tests::a_process_that_ended_while_it_was_read_does_not_count`.
  That one word reaches `worktree_copying`,
  the `worktree_clone_*` modules and `worktree_removal_deferred_origin_check` beside `worktree` itself.
- `checkout account_companion group_drop_report`,
  from `2026-12-03T03:11:53-05:00` to `2026-12-03T03:13:02-05:00`,
  exit 100:
  397 run,
  396 passed,
  1 failed,
  11,892 skipped,
  and one test its log names is `checkout_propagation::mount_descriptor_read::tests::an_answer_for_another_mount_is_no_answer`.
  The word `checkout` also matches the name of `a_checkout_naming_its_own_work_tree_is_the_state_the_shell_has`,
  and that test is the failure this part met.
- `zfs subvolume clone_holder_scan mount_namespace_scan start_probe`,
  from `2026-12-03T03:14:24-05:00` to `2026-12-03T03:15:44-05:00`,
  exit 100:
  1,011 run,
  1,010 passed,
  1 failed,
  11,278 skipped,
  and one test its log names is `zfs_mounted_dataset::the_designs_datasets_in_the_mount_table::tests::one_dataset_mounted_at_two_paths_is_several`.
- `repair health machine_route_facts repo_read repository_link_check`,
  from `2026-12-03T03:15:44-05:00` to `2026-12-03T03:17:07-05:00`,
  exit 0:
  1,051 run,
  1,051 passed,
  0 failed,
  11,238 skipped,
  and one test its log names is `repository_link_check::repository_link_doctor_line::tests::an_unreadable_identity_file_is_said`.
- `index lock`,
  from `2026-12-03T03:17:07-05:00` to `2026-12-03T03:18:44-05:00`,
  exit 0:
  1,462 run,
  1,462 passed,
  0 failed,
  10,827 skipped,
  and one test its log names is `policy::policy_pass::tests::keep_going_collects_every_stage_and_still_blocks`.
  The word `lock` also stands inside words such as `blocking` and `clock`,
  so this part is broader than the `lock` module.
- `process foundation room_for_blocking_jobs_in_a_control testing`,
  from `2026-12-03T03:18:44-05:00` to `2026-12-03T03:20:14-05:00`,
  exit 0:
  1,018 run,
  1,018 passed,
  0 failed,
  11,271 skipped,
  and one test its log names is `worktree_copying::worktree_copy_compare::tests::the_source_walk_takes_a_place_of_the_processs_bound`.

## The executable target

The `native_binary` target holds 1,482 tests.
The tests this page's task asks for are the ones that need no guest,
and the ones that need a guest are the eight controls that ask a ZFS fixture root:
`worktree_clone_zfs` holds seven of them and `worktree_clone_zfs_measurement` one,
and each of the eight stops at `on_zfs_or_acknowledged` on a machine with no pool.
A nextest filterset that names the two modules with `not` is how the eight are kept out.

Two calls of the same task before that one named the exclusion as a bare filter word,
and both selected nothing.
The first gave `not (test(worktree_clone_zfs::) or test(worktree_clone_zfs_measurement::))`,
from `2026-12-03T03:20:36-05:00` to `2026-12-03T03:22:53-05:00`,
and the second gave `not test(worktree_clone_zfs)`,
from `2026-12-03T03:25:57-05:00` to `2026-12-03T03:27:38-05:00`.
Each started 0 tests of 1,482 and ended with status 4.
A bare word after the machine's name is a substring filter in this task,
as the package's own guest scripts show by writing their expressions as `--filterset`,
so an expression needs that option in front of it.

- `mise run //package/git-policy/cli:native:rented:test:binary -- <the round's machine> --filterset 'not test(worktree_clone_zfs)' --no-fail-fast`,
  from `2026-12-03T03:30:37-05:00` to `2026-12-03T03:37:20-05:00`,
  exit 100:
  1,468 run,
  1,467 passed,
  1 failed,
  14 skipped,
  five of the passing ones marked slow,
  and one test its log names is `service_heartbeat::a_commit_the_service_named_no_place_for_is_told_the_service_has_not_said_where_it_stands`.
  The 14 skipped are the eight the filterset excluded and six the target marks `#[ignore]` itself,
  each of which says in its own attribute that it is a measurement or needs a program of an older release.

## The four tests this page follows

All four are on `main` at the commit measured,
and three of them ended green:

- `source_guard::every_printed_command_ends_its_options_first_tests::every_printed_command_ends_its_options_before_the_operand_a_person_named`
  passed in 1.381 s inside the `source_guard` part.
- `source_guard::blocking_code_off_the_runtime_tests::the_release_code_keeps_blocking_work_off_the_runtime`
  passed in 5.355 s in the same part.
- `source_guard::every_test_wait_is_bounded_tests::every_test_wait_is_bounded` passed in 4.657 s in the same part.
- `invocation::entry::shell_alias_judged_where_its_words_point::a_checkout_naming_its_own_work_tree_is_the_state_the_shell_has`
  failed,
  in the `invocation` part and again alone,
  and the section "The failures" gives it.

## The failures

Four tests are not green on this tree.
Three are failures of the run,
and the fourth is a control the package's guide says a rented machine cannot run,
which fails rather than skipping.

### `invocation::entry::shell_alias_judged_where_its_words_point::a_checkout_naming_its_own_work_tree_is_the_state_the_shell_has`

It failed in the `invocation` part after 0.282 s,
and it failed again when it was the only test that call ran,
after 0.181 s,
so its answer does not turn on the suite around it.
Its assertion is at `src/native/invocation/entry_shell_alias_judged_where_its_words_point_tests.rs:938:9`,
and its own words are:

```text
assertion `left == right` failed: the alias spelling of ["checkout", "--", "tracked.txt"] in a checkout that names its own work tree is judged as that state
```

Its two sides begin `left: Refused` and `right: Ran`:
the alias spelling of the command is refused under the policy `linked-worktree-only/linked-worktree-required`,
while the direct spelling of the same state runs.
The brief of this round says another round looks into this test's cause,
so nothing here mends it.

The file the assertion lives in is no product of a merge of the day.
`git log --merges --since=2026-12-02T00:00 --format='%h %cI %s' origin/main` on that file printed nothing,
and its last three commits are `ef2206f5eb` (`2026-11-28T03:39:16-05:00`),
which named the test,
`c87f309101` and `e56b4636df`.
What the assertion measures was changed on 2026-12-02 by a merge:
`a11a98677c` (`2026-12-02T22:22:55-05:00`),
the round on issue 6790,
changed `src/native/policy/policy_linked_worktree.rs` and `src/native/command/rule_worktree_dirty.rs`,
which decide the refusal each side of the comparison reads.

### `landing::service_work::push_retry_tests::a_note_that_could_not_be_written_is_written_after_the_fault_is_mended`

It failed in the `push lfs merge conflict` part,
as the last of that part's 1,534 tests,
after 199.539 s.
It passed when it was the only test that call ran,
after 1.905 s.
Its assertion is at `src/native/landing/service_push_retry_tests.rs:2885:9`,
and its own words are `the note was written by the retry`.
The line the same test's standard error holds before the panic names the bound that ended the wait:

```text
a control's wait gave up after 79.4 s because the run showed no sign of work for 60.0 s
```

So in that part the retry never wrote the note inside the control's own bound,
and alone it did.
This page records the two answers and no cause.

The brief's own command answers nothing for its file,
and one word changes that.
With `--full-history`,
which stops Git from simplifying a merge out of a file's history,
`git log --merges --since=2026-12-02T00:00 --format='%h %cI %s' origin/main` on
`src/native/landing/service_push_retry_tests.rs` names `fabc2ff89e` (`2026-12-02T00:07:58-05:00`),
the round on issue 6862,
as the merge that changed that file that day.

### `worktree_checkout_workers::an_unset_checkout_workers_gets_parallel_checkout_before_the_subcommand`

It failed in the executable target's part after 0.624 s,
and it failed again when it was the only test that call ran,
after 0.530 s.
Its assertion is at `src/native/binary/binary_worktree_checkout_workers_tests.rs:265:5`,
and its own words are:

```text
assertion `left == right` failed: one reset --hard reached Git under the wrapper's --no-checkout add
```

Its two sides are `left: 0` and `right: 1`:
the wrapper's own `worktree add --no-checkout` reached Git,
and the `reset --hard` the control expects Git's checkout to run there did not.
The brief's own command answers nothing for its file,
and its last three commits are `8b53b85eda` (`2026-12-01T07:48:14-05:00`),
the round that mended this control,
`add2081e76` and `57bf0918fc`,
so no merge of 2026-12-02 or 2026-12-03 changed the file the assertion lives in.

### `subvolume::fs_kind::tests::zfs_a_real_mount_answers_with_its_kind`

It failed in the `zfs subvolume clone_holder_scan mount_namespace_scan start_probe` part after 0.013 s,
and it failed again when it was the only test that call ran,
after 0.024 s.
Its assertion is the control's own refusal at `src/native/subvolume/fs_kind_tests.rs:174:9`,
with the folder it was given elided at `…`:

```text
the control zfs_a_real_mount_answers_with_its_kind needs a ZFS fixture root, but … is on Btrfs; set CLI_GIT_TEST_ROOT to a directory on ZFS, or set CLI_GIT_ZFS_ABSENT_ACKNOWLEDGED=1 to state that this run has none
```

A machine rented for these actions has no ZFS pool,
and the package's guide says in so many words that this control cannot do its work there and does not skip.
The brief's own command answers nothing for its file,
and its last commits are `57bf0918fc` (`2026-11-26T01:03:47-05:00`) and `be5161b84c` (`2026-11-19T22:23:01-05:00`),
the round that made the control state its own absence.

## The format check

`mise run //package/git-policy/cli:format:rust -- --check` ran on this workstation twice.
The first call ran from `2026-12-03T03:49:20-05:00` to `2026-12-03T03:49:28-05:00`,
and the second after the later merge of `main`,
from `2026-12-03T04:08:21-05:00` to `2026-12-03T04:08:28-05:00`.
Both ended 0,
and both printed their own task line and `cargo fmt --check` and nothing else,
so no file of the crate's Rust sources is laid out otherwise than the root `rustfmt.toml` asks,
on the tree measured and on the tree the later merge left.
Those calls compile nothing of the crate.

## What later merges of `main` brought

The commit measured is `cc26e2f1d9`,
and `main` had already moved while the measurement ran.
So the branch merged `origin/main` once more before its last checks.
That merge is `e38dc0f228`,
whose second parent is `b0029f17ef` (`2026-12-03T03:26:51-05:00`),
and it brought 20 files,
seven of them under `package/git-policy`.
Three of the seven are under `src/native/account_companion`:
`companion_deadline.rs`,
`companion_parent.rs`,
and the new `companion_guest_cost_measurement_tests.rs`,
which declares three `#[test]` functions.
So the crate's Rust sources on this branch are no longer the bytes measured,
and the library target here holds three tests more than the 12,289 the measurement counts,
worked out from that file's own `#[test]` lines.
Two more of the seven are TypeScript unit tests of the package's `bin/` folder,
and the seventh is `mise.toml`,
where the task that changed is `native:test:archive`;
the eighth file of the package in that merge is `btrfs-controls-in-a-guest-2026-11-30.md`.
The merge before the run ended found `main` at that same commit and brought nothing.
Nothing was re-run for either merge:
this page is one run of each command on `cc26e2f1d9`.

## What was not run

- Any guest:
  none was made,
  so no arm that needs a file-backed pool ran,
  and the executable target's eight ZFS controls were excluded by the filterset this page names rather than met.
- The six `#[ignore]`d tests of the executable target,
  each of which says in its own attribute why it does not run on its own.
- The crate's third test target,
  `native_candidates`,
  which the package's `mise.toml` declares beside the two this page counts and which the brief does not name.
- The ZFS control and the walk's two controls that the package's guide runs on this workstation:
  this crate compiles nothing here,
  so no test target of it ran on this machine.
- The linter over the crate:
  the repository's linter ran on this page alone.
- The three tests the later merge of `main` added under `src/native/account_companion`,
  which no run here reached,
  because the measurement is of `cc26e2f1d9` and no command was repeated for a later tree.
- Anything twice:
  each command here ran once,
  apart from the parts whose own first call a failure or a wrong filter word cut short,
  which this page names beside the call that reached their remaining tests.
  No stress tool and no mutation campaign ran.

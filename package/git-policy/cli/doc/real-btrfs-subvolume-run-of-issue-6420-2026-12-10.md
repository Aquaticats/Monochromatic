# A real btrfs subvolume run of the issue 6420 controls

What this is:
the measured run issue 6420 waited for,
of the checkout migration's data-loss controls against a real btrfs subvolume,
on the rented machine `bt-btrfs-1` on 2026-12-10,
after a real-Btrfs test arm was added and a defect that arm found was fixed.

Why it was needed:
the controls in `src/converting_the_main_checkout/subvolume_no_data_is_lost_tests.rs`
ran only on the stand-in platform (`PlainPlatform`),
which copies a plain directory and exchanges two names with the kernel's rename,
so no control had ever made a real subvolume,
swapped one with `renameat2(RENAME_EXCHANGE)`,
or deleted one with the kernel's subvolume destroy
(the merge `191242ba0e` says so in its own record,
and the issue's last comment names the same gap).

Unapproved and non-final:
the owner declares completion.

## What the round added

- A real-Btrfs arm beside every scenario.
  Each scenario's body is one function,
  and two controls call it:
  the existing one on `PlainPlatform`,
  and a `btrfs_` control on `LinuxPlatform`,
  inside a fixture folder on the mounted btrfs test root named by `CLI_GIT_REAL_BTRFS_ROOT`.
  The module holds ten scenarios:
  the nine the issue names,
  and `a_file_of_the_checkout_the_original_tree_holds_with_other_bytes_is_not_lost_by_the_rollback`,
  which the same file already held.
  So the module has twenty scenario controls and one positive control,
  and `nextest` reports twenty-one tests.
- The variable is the arm's own and not `CLI_GIT_TEST_ROOT`,
  because that root is set on every run including the container gate's tmpfs,
  so only a second variable can say "this run has a real subvolume".
  Unset,
  each real control prints one `REAL BTRFS CONTROL NOT RUN` line naming itself and passes.
  Set to a directory that is not on btrfs,
  each fails with the filesystem it found.
- The positive control `btrfs_the_real_root_is_btrfs_and_exchanges_real_subvolumes`
  asks the kernel for the filesystem's `f_type` and requires `BTRFS_SUPER_MAGIC` (`0x9123683e`),
  asks `Platform::is_subvolume_root` and the subvolume root inode (`256`) before and after the exchange,
  creates a real subvolume beside a plain directory,
  exchanges them with the real `renameat2`,
  destroys the subvolume with the real ioctl,
  and asks `btrfs subvolume show` to name the subvolume at both names.
- A paragraph in "What a rented machine is prepared with",
  in `doc/how-to-write-this-packages-code-and-tests.md`,
  naming the variable and how to run the arm by hand.

## The machine and its btrfs filesystem

Measured on the machine at 2026-12-10T19:21:19-05:00:

- machine `bt-btrfs-1`,
  4 vCPUs and 8 GiB of RAM,
  in the OVH backend;
- kernel `6.8.0-136-generic`,
  Ubuntu 24.04,
  `#136-Ubuntu SMP PREEMPT_DYNAMIC Wed Jul 1 21:53:05 UTC 2026`;
- `btrfs-progs v6.6.3` (`mkfs.btrfs, part of btrfs-progs v6.6.3`);
- `cargo 1.102.0-nightly (17f7fa48a 2026-12-05)` and `cargo-nextest 0.9.152 (26ebeda79 2026-11-13)`;
- the filesystem:
  a sparse file `/home/ubuntu/bt-btrfs-loop/bt-btrfs.img`,
  `truncate`d to 8 GiB,
  formatted once with `mkfs.btrfs --label bt-btrfs-6420`,
  and mounted with `mount --options=loop,user_subvol_rm_allowed` at `/home/ubuntu/bt-btrfs-loop/mount`;
- `findmnt` answered
  `/dev/loop1 btrfs rw,relatime,discard=async,space_cache=v2,user_subvol_rm_allowed,subvolid=5,subvol=/`;
- `stat --file-system --format=%T` answered `btrfs`,
  and the positive control's own `statfs` read the magic `0x9123683e`;
- the mount was unmounted and the image deleted at the end of the run,
  and `mountpoint` then answered that the folder is not a mountpoint.

The mount point and the image are the run's own throwaway:
the preparation's btrfs root was left alone,
(`/home/ubuntu/git-policy-cli-rented/btrfs-fixture`),
and this round's arm names the throwaway one through `CLI_GIT_REAL_BTRFS_ROOT`.

## The red run, and the defect it found

First real-Btrfs run at 2026-12-10T19:21:19-05:00:
`21 tests run: 19 passed, 2 failed`.
The kept log is `guest-real-btrfs-run-2026-12-10T19-21-19-05-00.log`.

### A real defect: a keep out of a subvolume failed with `EXDEV`

`btrfs_a_file_of_the_checkout_the_original_tree_holds_with_other_bytes_is_not_lost_by_the_rollback`
failed in 0.506 s with exit status 1 and this refusal:

```text
git monochromatic-git-policy-cli migrate-to-subvolume: refused: .../repo holds 1 entr(ies) that the tree this keeps does not, and they could not be moved to .../repo.kept-from-the-deletion: README.md. Nothing was deleted.
  What to do: Copy what you want out of .../repo yourself, or move the names that stand in the way out of .../repo.kept-from-the-deletion, then run the command again. Both trees are exactly as they were.
Nothing was changed.
```

What happened:
a rollback proves the checkout's bytes against the original tree,
and moves each file it cannot place into `<root>.kept-from-the-deletion` beside the checkout.
The checkout is a btrfs subvolume after the migration,
the kept folder is a plain directory in the parent subvolume,
and the kernel refuses a rename between two subvolumes with `EXDEV`.
The stand-in platform never shows this,
because its "subvolume" is a plain directory on one filesystem.
So on a real subvolume the rollback refused and deleted nothing for every file the rollback had to keep.

The fix,
in `src/converting_the_main_checkout/subvolume_what_a_deletion_keeps.rs`:

- `move_into_the_folder` now hands its rename to `move_into_the_folder_with`,
  which takes the rename as a value so a control can state the kernel's `EXDEV` answer;
- when the rename fails with `EXDEV`,
  `copy_the_entry_into` copies the file's bytes,
  or creates the symbolic link the source held,
  into the kept folder,
  and then takes the source away.
  A source that could not be taken away is no loss:
  its bytes already stand in the folder,
  and the deletion that follows removes it.
  A directory or a named pipe is still named as an entry that could not be kept,
  and the deletion still refuses rather than deleting it;
- `rename_one_entry` is the kernel rename written as the one signature the walk takes,
  because `std::fs::rename` is generic over its two path types.

The fix has three controls of its own,
in `src/converting_the_main_checkout/subvolume_what_a_deletion_keeps_tests.rs`,
each handing in a rename that answers `EXDEV`:

- `a_file_a_rename_cannot_carry_across_subvolumes_is_copied_into_the_folder`,
  which asserts the bytes in the folder,
  the source gone,
  and the entry recorded as kept;
- `a_symbolic_link_a_rename_cannot_carry_is_copied_as_a_link`,
  which asserts the link is copied as a link pointing where it pointed;
- `a_directory_a_rename_cannot_carry_across_subvolumes_is_left_where_it_stands`,
  which asserts the entry is named as one that could not be kept.

Red first,
as a guard test must be:
on the machine's own pushed tree,
the `EXDEV` branch's copy call was replaced with `false`,
and the file control failed in 0.020 s:
`assertion left == right failed, left: [], right: ["README.md"]`.
The log is `guest-plant-exdev-fallback-2026-12-10T19-45-00-05-00.log`.
The original file was restored byte for byte (`cmp` exit 0),
and the module's eight controls then ran green at 2026-12-10T19:52:00-05:00:
`8 tests run: 8 passed`,
log `guest-restored-keep-controls-2026-12-10T19-52-00-05-00.log`.

### A control defect: `btrfs subvolume show` needs root

The positive control failed on its first `btrfs subvolume show`:
`btrfs_the_real_root_is_btrfs_and_exchanges_real_subvolumes`.

```text
btrfs subvolume show names .../positive-control/left: ERROR: Could not search B-tree: Operation not permitted
```

Measured on the machine:
`btrfs subvolume create` works as the account (`ubuntu`),
the subvolume root is inode `256`,
`btrfs subvolume show` and `btrfs subvolume list` answer `Operation not permitted` to that account,
and `btrfs subvolume show` as root names the subvolume and its `Subvolume ID`.
The tool searches the filesystem's B-tree and needs root,
so the control was wrong to require it of an ordinary account run.

The control now asks the kernel for the two answers that cannot be a plain directory
(the `statfs` magic and the subvolume root inode),
and asks the tool through `btrfs_subvolume_show_says_subvolume`:

- a successful tool answer must name a `Subvolume ID`,
  and any other tool refusal fails the control;
- a refusal for want of the account's privilege prints one
  `BTRFS TOOL NOT RUN: btrfs subvolume show needs root on this kernel ...` line,
  and the kernel's answers stand.

The tool's own confirmation was then taken by running the same control,
as root through the compiled test binary,
where both `btrfs subvolume show` calls answered,
before and after the exchange:

```text
test converting_the_main_checkout::subvolume_no_data_is_lost_tests::btrfs_the_real_root_is_btrfs_and_exchanges_real_subvolumes ... ok
test result: ok. 1 passed; 0 failed; ... finished in 0.01s
```

## The green run

At 2026-12-10T19:40:07-05:00,
with `CLI_GIT_REAL_BTRFS_ROOT=/home/ubuntu/bt-btrfs-loop/mount`,
`cargo nextest run --locked --offline --lib --features test-only-switches --no-fail-fast subvolume_no_data_is_lost`
printed an empty failure list:

```text
Starting 21 tests across 1 binary (12147 tests skipped)
Summary [ 1.449s] 21 tests run: 21 passed, 12147 skipped
```

Every test and its status:

- PASS 0.121 s `a_failure_while_the_migration_holds_the_index_lock_gives_the_lock_back`
- PASS 0.132 s `a_file_turned_into_a_named_pipe_after_the_listing_is_not_waited_for`
- PASS 0.155 s `a_file_of_the_checkout_the_original_tree_holds_with_other_bytes_is_not_lost_by_the_rollback`
- PASS 0.165 s `a_file_of_the_old_tree_with_an_older_time_and_newer_bytes_is_not_lost`
- PASS 0.118 s `a_quiet_tree_is_deleted_with_nothing_kept`
- PASS 0.170 s `a_file_written_into_the_old_tree_while_the_carry_runs_is_not_lost`
- PASS 0.160 s `a_write_that_keeps_the_size_and_the_time_of_its_copy_is_not_lost`
- PASS 0.200 s `a_rollback_reads_the_ref_the_checkout_packed`
- PASS 0.246 s `btrfs_a_failure_while_the_migration_holds_the_index_lock_gives_the_lock_back`
- PASS 0.442 s `btrfs_a_file_of_the_checkout_the_original_tree_holds_with_other_bytes_is_not_lost_by_the_rollback`
- PASS 0.387 s `btrfs_a_file_turned_into_a_named_pipe_after_the_listing_is_not_waited_for`
- PASS 0.417 s `btrfs_a_file_of_the_old_tree_with_an_older_time_and_newer_bytes_is_not_lost`
- PASS 0.395 s `btrfs_a_file_written_into_the_old_tree_while_the_carry_runs_is_not_lost`
- PASS 0.394 s `btrfs_a_write_that_keeps_the_size_and_the_time_of_its_copy_is_not_lost`
- PASS 0.448 s `btrfs_a_quiet_tree_is_deleted_with_nothing_kept`
- PASS 0.057 s `btrfs_the_real_root_is_btrfs_and_exchanges_real_subvolumes`
- PASS 0.536 s `btrfs_a_rollback_reads_the_ref_the_checkout_packed`
- PASS 0.403 s `btrfs_the_bytes_of_a_hard_link_written_while_the_carry_runs_are_not_lost`
- PASS 0.125 s `the_bytes_of_a_hard_link_written_while_the_carry_runs_are_not_lost`
- PASS 0.124 s `the_rollback_says_which_entries_it_puts_back_that_the_checkout_deleted`
- PASS 0.255 s `btrfs_the_rollback_says_which_entries_it_puts_back_that_the_checkout_deleted`

So every one of the issue's nine controls ran on a real subvolume,
and so did the rollback carry the same file already held and the positive control.
The log is `guest-real-btrfs-run-2026-12-10T19-40-07-05-00.log`.

The same command with `CLI_GIT_REAL_BTRFS_ROOT` unset,
in the same call,
printed `21 tests run: 21 passed`,
and exactly eleven `REAL BTRFS CONTROL NOT RUN` lines,
one for each real control:
the ten `btrfs_` scenarios and the positive control.
That is the ordinary non-btrfs run:
green,
with every real arm named as not run.

## The checks on `bt-btrfs-1`

Every one ran against the tree the worktree pushed:

- `native:rented:check`,
  exit 0 at 2026-12-10T19:35:16-05:00 (134 s of call),
  log `native-rented-check-2026-12-10T19-35-16-05-00.log`;
- `native:rented:clippy`,
  exit 0 at 2026-12-10T19:37:38-05:00 (139 s),
  log `native-rented-clippy-2026-12-10T19-37-38-05-00.log`;
- `cargo fmt --check`,
  exit 0 at 2026-12-10T19:43:00-05:00,
  log `guest-format-check-2026-12-10T19-43-00-05-00.log`.

The clippy run needed the machine's pinned toolchain to carry `rustfmt`
(`rustup component add rustfmt` answered 0,
`rustfmt 1.12.0-nightly (4d56d8a174 2026-12-09)`),
where the first `cargo fmt --check` answered
`'cargo-fmt' is not installed for the toolchain 'nightly-2026-12-10-x86_64-unknown-linux-gnu'`.

Two earlier calls on the same machine failed on the new code and were fixed before the green ones,
and their logs are kept:

- `native:rented:clippy` at 2026-12-10T19:09:49-05:00,
  exit 101:
  `clippy::shadow_reuse` on `let Some(named) = named`
  and `clippy::question_mark` on a `let ... else` that returns `None`,
  both in `subvolume_no_data_is_lost_tests.rs`.
  A second clippy call at 19:15:50 was green (320 s),
  log `native-rented-clippy-2026-12-10T19-15-50-05-00.log`.
- `native:rented:check` at 2026-12-10T19:32:31-05:00,
  exit 101:
  `E0277` because `std::fs::rename` is generic and cannot be handed in as a `Fn` value,
  which `rename_one_entry` now answers.

The repository linter
(`/home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint --max-warnings 0`)
reports no finding on the three Rust files this round touched,
and none on this report.
The guide `doc/how-to-write-this-packages-code-and-tests.md` still carries the findings it had before the round
(51 `markdown/semantic-line-breaks-at-no-boundary` warnings at 2026-12-10T19:55:00-05:00),
and none of the lines the round added is one of them.
It still reports one finding outside the round's files,
`src/lib.rs is the index of its folder ... but it holds an extern crate line`,
which is on the tree before the round.

## What this does not settle

- A copy has one window a rename does not:
  a writer that keeps writing to the kept file during the copy lands neither in the folder nor in the tree.
  The README's own list of write windows,
  which names the write after the proof and the write between the rollback's proof and the exchange,
  is where this one belongs,
  and the round did not amend that list.
- A directory a rename cannot carry across subvolumes is still refused,
  not copied:
  the deletion names it and deletes nothing.
  No scenario met that state,
  because a directory is walked by its children,
  and the refusal is safe,
  but it remains a place where a real btrfs rollback stops rather than finishing.
- Only this one module ran.
  The whole suite,
  the executable's own target and a whole-library run were not run this round.
- The stand-in arm still runs beside every real arm,
  and the container gate still runs only the stand-in arm and the named-not-run lines.
  No release gate requires these real controls yet;
  nothing wires `CLI_GIT_REAL_BTRFS_ROOT` into a task.

`bt-btrfs-1` was destroyed at 2026-12-10T19:51:28-05:00 with
`mise run //package/git-policy/cli:native:rented:destroy -- --backend ovh bt-btrfs-1`.
Its last line was:

```text
git-policy rented machine: nothing of the prefix 'bt-' is left standing: 1 ended, and the listing read again named none
```

Then `mise exec -- mvm list --backend ovh` answered `no VMs found`.
The logs are `native-rented-destroy-2026-12-10T19-51-28-05-00.log`
and `mvm-list-after-teardown-2026-12-10T19-52-00-05-00.log`.

Two commits after the measured run changed this record and the guide's example only,
and no Rust line.
So the machine's checks and the green run above stand for the branch's final tree,
and the linter on this machine checked the later Markdown.

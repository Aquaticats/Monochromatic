# The round that answers issue 6903: the size-cap mount control makes its mount-point folders before it measures

Status:
**unapproved and non-final**.
Written by the round that answers issue 6903 on 2026-12-02.
Only the owner declares completion.

Every claim in this page about what the code does is a line of this branch,
named by file and line number,
or a command of this round and what it answered.

## What was wrong, confirmed line by line

The control is `package/cargo-shadow/cli/src/lean_size_caps_tests.rs`,
`a_mount_below_a_unit_is_counted_neither_by_the_size_cap_nor_by_its_figure`,
which the round on issue 6895 merged as `d03b034dee`.
On `main` at `f567db1f02`,
the commit this branch rests on,
its statements stood in this order.

- `:231` and `:233`:
  `let mut own_bytes: u64 = 0;`
  and the loop that adds `tree_bytes(path, &deadline, length_bytes).bytes` of every path of both units.
  This is the figure the cap rests on,
  and it is taken while neither mount-point folder exists.
- `:252`:
  `fs::create_dir_all(&mount_point).expect("the folder the bind mount goes on");`,
  the first folder made below the newer unit,
  after that figure.
- `:256`:
  `fs::create_dir_all(&tmpfs_folder).expect("the folder the tmpfs goes on");`,
  the second,
  after it too.
- `:296`:
  `let outcome: ProfileOutcome = cap(&profile, own_bytes + 1);`,
  the cap,
  one byte over the figure taken before either folder existed.

So the figure was taken on a shape the pass never sees:
a unit with no mount-point folders in it.
Where a directory's size follows its entries,
making those folders grows the unit,
and the pass then measures the grown unit and finds it over the cap.
What the pass measured in the red btrfs arm says exactly that:
the fixture's figure was 8,432 bytes and its cap 8,433,
and the pass measured 8,516 bytes there and removed the older unit.
8,516 is 8,432 plus 84,
and 84 bytes is what a directory of that file system reads once it holds those two folders,
which the same log's positive control measured on an otherwise empty directory.
The mend of issue 6895 itself holds:
what the two mounts show is counted by neither the figure nor the cap,
which is why the drift is those 84 bytes and not the two megabytes the mounts hold.

## The change, in test code only

`package/cargo-shadow/cli/src/lean_size_caps_tests.rs` is the only file that changes.

- `:236` and `:238`:
  both mount-point folders are made before either unit is measured,
  where they stood after it.
- `:250` to `:252`:
  the figure is taken after them,
  so `own_bytes` is the bytes of the tree the pass then measures.
- `:268` and `:270`:
  the two mounts are made where they were made before,
  on folders that now already exist.
- `:309`:
  the cap and every assertion are unchanged.

The test's own documentation states the order and why it is the order.

Nothing else changes:
no source of the tool,
no README,
no release file.

## The second mount control the round on issue 6895 left out

The round on issue 6895 left two controls out of its workstation run,
by name,
and the second one is
`lean_removal::lean_removal_tests::a_folder_bound_below_a_claimed_tree_is_left_and_every_file_of_it_stays`
(`package/cargo-shadow/cli/src/lean_removal_tests.rs:455`),
the control of issue 6891.

It has no such order and needs no change.
It measures no bytes and sets no cap:
it writes a folder of the same file system,
binds that folder below a claimed tree at `<tree>/mounted`,
claims the tree into a trash folder,
removes it,
and requires the bound folder's two files to still be there and the tree's own file to be gone.
Nothing in it rests on a figure taken before a mount-point folder exists,
so the crate holds no second fixture of this shape.

## Where the workstation run's exclusion is written, and why

It is written in one place,
and that place is a record of what one run did,
not a control any command reads:
`package/cargo-shadow/cli/doc/the-round-that-answers-issue-6895-the-size-walk-enters-nothing-the-deleting-walk-leaves-2026-12-02.md`,
`:917` and `:918`,
"the whole suite with the two controls whose state is a mount left out by name
(`cargo nextest run --release --no-fail-fast -E 'not (...) '`)",
beside the totals it answered,
again at `:872`,
and with the kept log's name at `:921`.
The two names themselves are not written there:
the filter is elided as `(...)`.
The crate's `test` task in `package/cargo-shadow/cli/mise.toml` carries no such exclusion,
and no workflow runs this crate's suite:
`rg -l cargo-shadow .github/workflows/` answers three files,
and the one that runs `cargo nextest` there,
`advisory-core.yml`,
runs it for the repository's other crates.
So a whole-suite run on a host that may not mount writes that filter by hand.

Why:
that round's brief forbade mounting on this workstation,
and its own page says so at `:458`,
"The first run of it in this round was made on this workstation before the brief's rule against mounting here was
heeded".
This round's brief forbids it too.

Something still needs the exclusion,
and nothing needs it in CI:
a whole-suite run on this workstation leaves both controls out,
because both mount,
and this round's own workstation run did the same,
with the filter quoted in the section "The checks".

No record of the project asks for that sentence of the 6895 page to be changed,
so it stands as written,
and this page is where a reader finds the two names its elision leaves out.

## The red and the green, on btrfs and on ext4

The machine was one OVHcloud `b3-8-flex` of 2 vCPUs and 8000 MiB on Ubuntu 26.04,
made by `mvm create` through the `ovh` backend and destroyed with `mvm destroy` before this page was committed.
It answered:

- `rustc 1.102.0-nightly (2be539647 2026-11-29)`;
- `cargo 1.102.0-nightly (39eba940b 2026-11-27)`;
- `cargo-nextest 0.9.152 (26ebeda79 2026-11-13)`;

which are the versions `toolchain.lock.json` names.

The crate was not cloned there.
Each state of it was sent as `git archive`,
of that commit's own `package/cargo-shadow`,
`package/dependency-catalog`
and the one file a test includes from another package,
`package/mpm-shadow/cli/doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`
(`include_str!` at `src/shadow_identity_tests.rs:1464`).
So an arm compiles the committed bytes of its commit and nothing else.
The two states are `f567db1f02` before the change and `e893a9392d` with it,
and `diff --brief` over the two trees' `src/lean_size_caps_tests.rs` answers that they differ.

The file system whose directory size follows its entries was made there as the brief asks:
a 4 GiB sparse file,
`mkfs.btrfs` on it,
mounted from `/dev/loop0` at `/mnt/za-6903-btrfs`.
The crate's fixture root is `current_exe().ancestors().nth(3)` joined with `test-scratch`
(`src/test_scratch.rs`),
so it is the `CARGO_TARGET_DIR` the arm built in:
on that mount for the two btrfs arms,
and in the account's own home on `/dev/sda1`,
which `findmnt` calls `ext4`,
for the two ext4 arms.

Each arm runs the one control,
and before it a positive control that the file system under the fixture root can show the property at all:
a directory with no entries,
and a directory of the same file system holding the control's two folders.

### btrfs: red before the change

`red-on-btrfs.log`.
The positive control read 0 bytes for an empty directory and 84 bytes for one holding the two folders,
so the file system shows the property the control is about.
The control failed:

```text
    assertion `left == right` failed: the units' own 8432 bytes are under a cap of 8433 bytes, and the pass removed 1 unit(s): ProfileOutcome { ... units: 1, ... }
```

and the pass's own line says what it measured:

```text
    cargo-shadow lean: removed unit a-00000000000000a1 (3 paths, compiler 7, last invoked 1797408000): the profile directory held 8516 bytes, over its cap of 8433 bytes; oldest first until under it; ...
```

That is the finding:
8,432 bytes of the units' own files,
84 bytes of growth from the two folders,
and the older unit gone on that 84 bytes alone.

### btrfs: green after the change

`green-on-btrfs.log`.
The same positive control on the same file system,
and the control passed:

```text
        PASS [   0.077s] (1/1) monochromatic-cargo-shadow lean_size_caps::lean_size_caps_tests::a_mount_below_a_unit_is_counted_neither_by_the_size_cap_nor_by_its_figure
     Summary [   0.079s] 1 test run: 1 passed, 1485 skipped
```

### ext4: green before the change

`red-on-ext4.log`.
The positive control read 4096 bytes for an empty directory and 4096 bytes for one holding the two folders,
so this file system gives a directory one size whatever it holds,
and the old fixture cannot fail on it,
which is why this arm was green before the change.
The control passed:

```text
        PASS [   0.077s] (1/1) monochromatic-cargo-shadow lean_size_caps::lean_size_caps_tests::a_mount_below_a_unit_is_counted_neither_by_the_size_cap_nor_by_its_figure
     Summary [   0.079s] 1 test run: 1 passed, 1485 skipped
```

### ext4: green after the change

`green-on-ext4.log`.
The same positive control,
and the control passed:

```text
        PASS [   0.075s] (1/1) monochromatic-cargo-shadow lean_size_caps::lean_size_caps_tests::a_mount_below_a_unit_is_counted_neither_by_the_size_cap_nor_by_its_figure
     Summary [   0.077s] 1 test run: 1 passed, 1485 skipped
```

### The machine and the sparse file after the round

The sparse file is unmounted and gone:
`umount /mnt/za-6903-btrfs` answered `unmounted`,
`rm --force /home/ubuntu/btrfs-on-a-sparse-file.img` left `ls` answering that no `.img` file is there,
and `losetup --list` held no attached loop device afterwards.
`mvm destroy za-6903-r1` answered this line,
which names the machine and says nothing of it stands:

```text
VM za-6903-r1 destroyed: the project's listing has let it go and its own record answers no machine
```

and `mvm list --prefix za-` was read afterwards and answered "no VM begins this round's prefix"
(`the-listing-after-the-destroy.log`).
This page names the label only after that read.

## The checks

Each on this workstation,
in its own `systemd-run --user --scope --slice=agent-work.slice`,
and run after each merge of `origin/main` this round made,
except the one the run was ended at (`e6e0bfbbb5`),
which was followed by no check
because the run was ended there and resumed.
The crate's sources are the same at every one of those trees,
which `git diff --stat e893a9392d..HEAD -- package/cargo-shadow/cli/src package/dependency-catalog`
answers with nothing:

- `mise run //package/cargo-shadow/cli:lint` (`cargo check`):
  exit 0,
  kept as `workstation-the-check-of-the-crate.log`;
- `mise run //package/cargo-shadow/cli:lint:clippy`
  (`cargo clippy --release --all-targets -- --deny warnings`):
  exit 0,
  kept as `workstation-the-clippy-of-the-crate.log`;
- `mise run //package/cargo-shadow/cli:format:rust -- --check`:
  exit 0,
  kept as `workstation-the-format-check-of-the-crate.log`;
- `/home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint package/cargo-shadow/cli/src/lean_size_caps_tests.rs`:
  exit 0 and no finding,
  kept as `workstation-the-linter-on-the-changed-file.log`;
- the whole suite with the two controls whose state is a mount left out by name,
  because this workstation may not mount:

  ```sh
  cargo nextest run --release --no-fail-fast -E 'not (test(=lean_size_caps::lean_size_caps_tests::a_mount_below_a_unit_is_counted_neither_by_the_size_cap_nor_by_its_figure) | test(=lean_removal::lean_removal_tests::a_folder_bound_below_a_claimed_tree_is_left_and_every_file_of_it_stays))'
  ```

  `1455 tests run: 1455 passed, 31 skipped`,
  exit 0,
  kept whole as `workstation-the-suite-without-the-two-mount-controls.log`,
  and for each merge after it under its own name:

  - `workstation-the-suite-without-the-two-mount-controls-after-the-last-merge.log`;
  - `workstation-the-suite-without-the-two-mount-controls-after-the-third-merge.log`;
  - `workstation-the-suite-without-the-two-mount-controls-after-the-fourth-merge.log`;
  - `workstation-the-suite-without-the-two-mount-controls-after-the-fifth-merge.log`.

The checks of the later merges are kept under names of their own:

- `workstation-the-check-of-the-crate-after-the-third-merge.log`;
- `workstation-the-checks-after-the-fourth-merge.log`,
  and `workstation-the-checks-after-the-fifth-merge.log`,
  each holding that merge's check and its clippy;
- `workstation-the-clippy-of-the-crate-after-the-third-merge.log`;
- `workstation-the-format-check-of-the-crate-after-the-third-merge.log`,
  and `workstation-the-format-check-after-the-fifth-merge.log`;
- `workstation-the-linter-on-the-page.log`,
  `workstation-the-linter-on-the-page-after-the-third-merge.log`,
  and `workstation-the-linter-on-the-page-after-the-fourth-merge.log`,
  all empty because the linter found nothing there.

The same suite was run before the first of those merges,
on the tree this branch held then,
and answered the same:
`1455 tests run: 1455 passed, 31 skipped`,
exit 0.
Only its tail of 40 lines was kept,
as `workstation-the-suite-without-the-two-mount-controls-before-the-first-merge-of-main-tail-of-40-lines.log`.

The crate's own `test` task was not run as a task:
on this workstation its program would run both mount controls here,
and its program needs `node` and `mise`,
which the preparation did not install on the machine.
The command the task wraps is the `cargo nextest run --release` line of "The checks",
and the arms on the machine ran that same command with a filter naming the one test.

Two runs of an arm ended on something other than the control,
and each is kept under a name of its own:

- `the-arm-run-that-found-no-cargo-on-the-path.log`:
  the arm ran `cargo` and the guest answered `cargo: command not found`,
  because `ssh` runs one command and reads no login file,
  so the script now puts `$HOME/.cargo/bin` on its own path;
- `the-arm-run-that-found-a-test-including-another-packages-doc.log`:
  the archive lacked the one document another package's test includes,
  so the crate did not compile there,
  and the archive now carries that file.

Neither of those two runs is counted as an arm.

## The branch

The work rests on commit `f567db1f02` of `main`,
which this branch merged before its change,
and the branch merged `origin/main` again for each move of it while the round ran,
the last of those merges being the one this page is committed after.
The crate's own sources are the same at the change's commit and at this page's tree,
and this command answers with nothing:

```sh
git diff --stat e893a9392d..HEAD -- package/cargo-shadow/cli/src package/dependency-catalog
```
The commits of this round,
each pushed as it was made:

- `e893a9392d` the fixture,
  in `package/cargo-shadow/cli/src/lean_size_caps_tests.rs` alone;
- this page,
  which carries the closing line for issue 6903,
  because the btrfs red and the btrfs green are both recorded here,
  in the section on btrfs and ext4.

## What is not verified, and why

- **The control on this workstation's own ZFS.**
  Not run here:
  this workstation may not mount,
  and its pool is not this round's to change
  (`doc/decision/cli-git-zfs-start-probe.md`).
  The btrfs arm stands in for it because both file systems make a directory's size follow its entries,
  which the positive control in each btrfs log measured.
  The round that merges this branch runs the whole suite on the ZFS host,
  and that run is where this control's green on ZFS is seen.
- **Any file system other than btrfs and ext4.**
  Two were measured.
  XFS has a directory size that does not follow its entries either,
  and it was not run.
- **The suite as a whole on the machine.**
  Only the one control was run there:
  four arms of one run each,
  because a whole suite there would have needed the `node` and `mise`
  that the preparation did not install,
  and because nothing else of the crate changed.

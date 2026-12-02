# The round that answers issue 6891: a mount below a claimed tree is left

Status:
**unapproved and non-final**.
Written by the round that answers issue 6891,
the Medium and the three Lows of the second-pass read of `0.1.5-alpha.32`.
Only the owner declares completion.

Every claim below about what the code does is a line of this branch,
named by file and by symbol or line number,
or a command of this round and what it answered.
Where a claim rests on a stand-in rather than on a run,
it says so.

## Step 1: the read kept in the repository

`doc/second-pass-read-of-0.1.5-alpha.32-of-2026-12-02.md` holds the read,
beside the four earlier reads,
and `doc/second-pass-read-of-0.1.5-alpha.31-of-2026-12-01.md` is the shape it copies:
the reader's own text,
with the few opening lines that say whose text it is.

Its words are unchanged.
The read and this file's reader text are the same string with every run of whitespace read as one space,
which is what a script compared before the commit:

```text
the read is 37645 bytes and 347 lines
the kept file is 38500 bytes and 823 lines
whitespace-normalized, the read and the kept reader's text are the same
```

The line breaks moved where `markdown/semantic-line-breaks` asks them to and nowhere else,
which is the same licence the earlier kept reads took,
and `monochromatic-lint` finds nothing in the file.

## Step 2: the trace of M-1, confirmed

The read's trace holds on `main`.
Every line number below is a line of `package/cargo-shadow/cli` at commit `e3cc568fee`
unless it says it is the read's,
and each is named by the symbol the test or the call stands in,
so a later reformat moves the number and not the sentence.

- The walk tests one thing about each entry,
  and it is the device number:
  `src/lean_removal/deletion_walk.rs`,
  `delete_entry`,
  the test `if metadata.dev() != walk.device {` at line 187.
  Its own doc,
  on the `Walk` struct's `device` field,
  says what that test means:
  "An entry on another device is a mount inside the claimed tree,
  and the walk leaves it and everything under it."
- A mount of the same file system below the tree passes that test,
  and the walk goes on to `if metadata.is_dir() {` at line 196,
  `fs::read_dir(path)` at line 230 and `delete_entry(&entry.path(), walk)` for each child.
  So the walk enters it.
- The claim does not stop it:
  `src/lean_removal/claim_into_trash.rs`,
  `claim_into_trash_unless_a_file_system_left`,
  renames the tree with `renameat_with(CWD, &item.path, CWD, &target, RenameFlags::NOREPLACE)`,
  at line 173.
  The kernel refuses that rename only when the renamed entry itself is a mount point.
  This round measured the other half on its rented machine,
  inside the control's private namespace:
  the rename of a directory holding a bind mount succeeded,
  because the control's own fixture went on from there,
  and the only thing that did not go was the mount point itself,
  which the kernel answered with `Device or resource busy`.
- No other guard on the removal's path reads the mounts below a tree.
  `rg` over `src` finds mount readings in three places,
  and none of them is about what lies below the entry being removed:
  `src/lean_mounts.rs` and `src/lean_mounts/` (the reading a pass takes,
  the kernel's question about one folder,
  and where a bind mount leads),
  `src/lean_age_record.rs` (the mount options of the build folder itself,
  for the age rule),
  and `src/control_group*.rs` (the procfs and cgroup file systems).
  The removal's own mount work is `hold_the_mounts_at` and `the_mount_point_whose_file_system_left`,
  and both are given the folders at or above the workspace,
  never the tree's contents.
  `src/lean_proc_scan.rs` and `src/lean_lock_probe.rs` name a mount in a comment only,
  and a bind mount needs no process to hold it.
- The README said the opposite of the state,
  in the bullet that ended "so nothing outside the claimed entry is touched.",
  at line 3919 of the merged README.

One sentence of the read is corrected by this round's own measurement rather than by the source.
The read's weakest link was that a directory holding a mount point can be renamed,
and it wrote that a rename of the mount point itself is refused as busy.
Both hold:
the claim's rename goes through,
and the mount point stays.

## Step 3: the control, red and then green

The control is `src/lean_removal_tests.rs`,
`a_folder_bound_below_a_claimed_tree_is_left_and_every_file_of_it_stays`.
It builds a folder of two files and a claimed tree,
binds the folder below the tree at `tree/mounted`,
requires that the mount point and the tree report one device number and that the mount point
shows the bound folder's file,
claims the tree with `claim_into_trash`,
removes it through `delete_claimed`,
and then requires that every file of the bound folder is still there,
that what the tree held outside the mount is gone,
and that the removal's line names the mount point.

It made a mount,
so it runs where a mount may be made and nowhere else:
the outer half of the test starts the same test binary again for exactly that test,
inside `unshare --user --map-root-user --mount --propagation private`,
and the inner half makes the bind mount there.
That re-execution was written for the fixture root that must take a name which is not UTF-8;
it now stands in `src/test_scratch/in_a_private_mount_namespace.rs`,
and both controls use it,
so each differs only in what it mounts and why.
No mount is made in the namespace this workstation's other work sees.

The two runs below are kept whole in the round's own log folder,
as `rented-machine-the-control-red-at-d1e89d13ed.log` and as `rented-machine-the-control-green-at-486a48a840.log`,
and the workstation's two are kept as `cargo-shadow-tests-red-the-mount-control-on-the-workstation-2026-12-02T05-13-47-0500.log`
and as `cargo-shadow-tests-green-the-mount-control-on-the-workstation-2026-12-02T05-14-01-0500.log`.

Red,
at the commit that adds the control and nothing else
(`d1e89d13ed`,
`test(cargo-shadow-cli): a control of a folder of the claimed tree's own file system bound below it`),
on the rented machine:

```text
the file of the bound folder is still there: Deleted { bytes: 4154, modes_added: [], remaining: ["/home/ubuntu/shadow-6891/package/cargo-shadow/cli/target/debug/build/monochromatic-cargo-shadow/test-scratch/.tmpjnX7Jf/trash/9496-1796207247978818137-1-tree/mounted could not be removed: Device or resource busy (os error 16)"] }
```

which is the finding:
both files of the bound folder were deleted,
and what stayed is the mount point's own directory.
The same arm on this workstation is red with the same assertion and the same words,
and its mount was made inside the private namespace of the test's own child.

Green,
at the mend (`486a48a840`),
on the same machine:

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1398 filtered out; finished in 0.07s
the control lean_removal::lean_removal_tests::a_folder_bound_below_a_claimed_tree_is_left_and_every_file_of_it_stays ran inside a user and mount namespace of its own, mounting a bind mount of a folder of the same file system below a claimed tree, which no other namespace sees
```

### Where the control runs, and where it does not

On this workstation the control runs:
this account may make an unprivileged user namespace,
so the outer half re-executes the test and the inner half mounts inside its own namespace,
and the mount is seen by no other namespace.
It is neither skipped here nor marked with `#[ignore]` as a test that needs a machine.
The brief expected one of those two,
and the round took the third way the crate already had:
the control of the fixture root that must take a name which is not UTF-8 mounts a tmpfs the same way,
and a control that quietly skipped on every machine would pass a run in which it never ran.
What that costs:
this suite now makes one mount inside a namespace of its own on any machine that allows one,
including this workstation,
which changes nothing outside that namespace and nothing that outlives the test.
Where a host allows no unprivileged user namespace at all,
the control ends with this package's line for a test that did not run,
which is the line a degraded run leaves such a test out by and a run with a delegated scope reads as a failure.
The round ran this control here twice,
once against the walk as `main` had it and once against the mend,
before it read that the brief expected a skip;
both logs are kept and both mounts lived only inside the child's own namespace.

On the rented machine the account was `ubuntu`,
unprivileged,
and Ubuntu 26.04 refuses an unprivileged user namespace through AppArmor until
`kernel.apparmor_restrict_unprivileged_userns` is `0`;
the round set that on its own machine before the arms ran,
and the setting is in the script that prepared it.

A run of this suite as a root account does not work,
and this round did not meet it before it ran one:
`this_process_is_the_inner_half` proves a process is inside a user namespace of its own
by requiring `/proc/self/uid_map` to put id 0 somewhere other than 0,
which is what `unshare --map-root-user` writes for an unprivileged caller
and is `0 0 1` for root.
So on root the guard refuses with "the variable ... is set in a process whose id 0 is this machine's own id 0".
The state loses nothing but that run,
no workflow in this repository runs this crate's suite,
and the shape the crate's own controls assume is the unprivileged account;
it is written down here rather than mended under the size this issue is given.

## Step 4: the mend

The property:
nothing reached through a mount below a claimed tree is removed,
whatever device the mount is on,
and the line the removal prints names what stayed.

Two shapes meet it,
and the one taken leaves less code outside test files:

- **the walk leaves a directory that is the root of a mount,
  and everything under it**,
  the way it already leaves an entry on another device.
  One question per directory the walk enters,
  and what stays is one directory and its contents,
  named;
- **the removal keeps the whole tree when a directory the walk would enter is the root of a mount.**
  That removes less still,
  but it needs a walk of the whole tree before the claim to find such a directory,
  it gives up a removal that was right for every other directory in the tree,
  and it changes the protocol in `src/lean_idle_trees/qualified_tree_removal.rs`
  rather than the walk in `src/lean_removal/deletion_walk.rs`.

The first shape is this round's.
It leans on what was already there:
`src/lean_mounts/is_a_file_system_mounted_there_now.rs` asks the kernel the one question
(`statx` with `AT_NO_AUTOMOUNT` and the attribute `STATX_ATTR_MOUNT_ROOT`),
and the walk asks it through `a_mount_begins_at` in the same file
(line 205 of `src/lean_mounts/is_a_file_system_mounted_there_now.rs`),
re-exported from `src/lean_mounts.rs` at line 162,
and asked by the walk at line 208 of `src/lean_removal/deletion_walk.rs`.

What changed,
outside test files:

- `src/lean_removal/deletion_walk.rs`:
  inside `if metadata.is_dir() {`,
  before the mode of the directory is widened,
  the walk leaves a directory `a_mount_begins_at` answers for,
  and pushes a reason naming it.
  18 lines added,
  11 of them comment and 7 code,
  and nothing removed.
- `src/lean_mounts/is_a_file_system_mounted_there_now.rs`:
  `a_mount_begins_at`,
  one function that answers the walk's question from the same kernel call.
  52 lines added,
  37 of them comment and 15 code,
  and nothing removed.
- `src/lean_mounts.rs`:
  the re-export of that function,
  15 lines,
  14 of them comment and 1 code,
  and nothing removed.
- nothing else:
  no other line of the removal path changed,
  and the four callers of `delete_claimed` (`src/lean_removal/trash_sweep.rs`,
  `src/lean_idle_trees/qualified_tree_removal.rs`,
  `src/lean_unit_removal.rs` and `src/lean_run_records.rs`) needed nothing.

Counted by `git diff d1e89d13ed 486a48a840 --numstat`,
and the comment lines by asking that diff for the lines whose first characters are `//`.

What it costs:
one `statx` of each directory the walk enters,
which is the same call the rule already makes of one folder per removal.

Where the kernel cannot answer for a directory,
the walk takes the side that removes less:
a kernel whose mask does not report the mount-root attribute (Linux before 5.8),
a refusal such as `EACCES`,
and a kernel that answers something else all leave the directory and everything under it where it is,
and the line names it.
That side is also the tests' side:
a build of the tests answers from the answer its own control installed,
and a control that installed none means the state every control of this crate builds,
which is a tree with no mount anywhere below it.

## Step 5: the README sentence that was false

The sentence "so nothing outside the claimed entry is touched" is true of the code now,
and it was false before,
because the walk entered a bind mount and deleted the files of the folder it shows.
The sentence itself needed no change;
the bullet it ends gained the paragraph that says why it is true:
a directory a file system is mounted at is not entered,
whatever device the mount is on,
the line names it,
one `statx` of each directory is what that costs,
and where the kernel cannot say whether a directory is the root of a mount the walk leaves it too,
because leaving a directory removes less than entering one.

## Step 6: three passages of words

### The automount point

The README listed an automount point among the arms where the question about a mount "cannot be asked at all".
It is no such arm:
the trigger is itself a mount,
so the kernel answers that a file system is mounted at the point,
which is the answer `AT_NO_AUTOMOUNT` keeps
(`src/lean_mounts/is_a_file_system_mounted_there_now.rs`,
`the_flags_the_lookup_is_made_with`).
The README said none of that when this branch began.

The state that removes was another one,
and this branch stated it while the round on issue 6892 mended it:
the kernel makes the mount catatonic when the daemon's pipe goes,
every lookup below the point then answers that the path is not there
(`fs/autofs/waitq.c` of the Linux kernel,
`autofs_catatonic_mode_locked` and `autofs_wait`,
fetched from `master` on 2026-12-02:
"In catatonic mode,
we don't wait for nobody" and `return -ENOENT;`),
and the arm answered `Gone`.

After issue 6892's merge the same state is kept:
the mount table's line of a trigger is `autofs` and nothing is mounted over its point,
so the absence below it is `MaybeNotMounted`
(`src/lean_mounts/an_automount_point_nothing_is_mounted_over.rs`,
and `absence_of_the_path` in `src/lean_mounts/absence.rs`),
and the line says that an automount whose daemon is gone answers as an absent folder does.
The merged README holds this branch's correction of the count and of the arm
beside 6892's own sentences about the trigger and about the absence it now keeps.
This branch changed no code for that arm,
and 6892's merge changed none of the code this branch changed.

What this rests on:
the kernel source fetched as above,
the crate's own lines named above,
6892's merge,
and the read's finding.
This round did not start an autofs daemon and did not kill one,
so neither state was built by this round.
6892 built its own state with two controls,
and the crate's suite runs them.

### Podman

Two things were missing and are now said:

- a removed volume takes its contents with it and nothing makes those again,
  which is the one loss of the two that a rebuild does not undo,
  because an image is a build or a pull that a command makes again;
  `podman volume rm` is given no `--force`,
  so only a volume no container mounts goes
  (`src/lean_podman_real.rs`,
  `remove_volume`);
- an image's age is its own creation time,
  which `podman images --format json` reports in its `Created` field
  (`src/lean_podman_real.rs`,
  `parse_images`),
  and for a pulled image that is when it was built upstream and not when it arrived here,
  which `src/lean_podman_cleanup/judgement.rs` (`judge_images`) compares with the grace period.

That `podman images` reports a build time and never a pull time is from Podman's own interface;
this round ran no `podman`.

### The window of issue 6856

The page `doc/the-file-system-that-leaves-between-the-last-look-and-the-rename-2026-12-01.md`
said a tree was removed although its workspace only went away with its file system.
The state it measured has a ledger naming `<world>/data/ws`,
a workspace that was never inside the file system mounted at `<world>/data`,
so the tree that went was one the removal was right to remove,
and the page now says so.

The same page gave the hold as "the microseconds of one removal".
The hold runs from `hold_the_mounts_at` to `drop(held_mounts)` in `src/lean_idle_trees/qualified_tree_removal.rs`,
so it spans the profile directories' locks,
the tree's activity read again,
the scan of every process,
the tree's identity read and the rename,
and the page now says that,
with no figure of its own.

## The three passages, as they now read

Each quote below is copied from its file,
and a script compared each with the file again with every run of whitespace read as one space.

The arms the question about a mount cannot be asked on,
and the automount point that is not one of them,
in the README's bullet on the walk over the folders above a path,
after issue 6892's merge:

> Two arms of that question cannot be asked at all,
> and each of them answers that a file system is mounted there,
> so the reading of the table stands on that arm:
> a refusal other than `ENOENT`,
> which is a kernel before `statx` (`ENOSYS`) or a folder this account may not search (`EACCES`);
> a kernel or a file system whose mask does not report the mount-root attribute.
> On such a host the mend of issue 6842 does not reach:
> a file system that left during a pass is not seen to have left.
> An automount point is no arm of that kind:
> the kernel does answer about it,
> and the answer is that a file system is mounted there,
> which `AT_NO_AUTOMOUNT` leaves as the mount that is there rather than following it to what a trigger would mount,
> and which is the root of a mount whether or not anything is mounted over it,
> because the trigger is a mount of its own.
> The folders below such a point are the daemon's and not a mounted file system's,
> so an absence below a point the table names once,
> whose own line is an `autofs` mount,
> is kept,
> and its line says that an automount whose daemon is gone answers as an absent folder does
> (`src/lean_mounts/an_automount_point_nothing_is_mounted_over.rs`;
> L-1 of the second-pass read of `0.1.5-alpha.32`,
> issue 6892);
> a file system the trigger mounted over its own point names that point a second time,
> and an absence below a mount point of any other kind is the deletion the arm answers `Gone` for.

An image's age,
in the README's Podman section:

> An image's age is its own creation time,
> and `podman images --format json` reports that time in an image's `Created` field
> (`src/lean_podman_real.rs`).
> For an image built here that is when it was built,
> and for an image pulled from a registry it is when that image was built upstream,
> not when it arrived here:
> an image pulled today that was built a month ago is past the grace period the moment it is pulled,
> and is removed if no container holds it,
> no current source names a tag of it,
> and a newer image of its repository exists.

A volume's contents,
in the same section:

> A removed volume takes its contents with it,
> and nothing makes those again:
> a volume is Podman's own record of a folder that holds whatever a container wrote into it,
> so what it holds is the one thing of this pair whose loss a rebuild does not undo,
> where an image is a build or a pull that a command makes again.
> `podman volume rm` is given no `--force` (`src/lean_podman_real.rs`),
> so only a volume no container mounts goes,
> and what it goes for is its creation time and nothing else
> (Low 2 of the second-pass read of `0.1.5-alpha.32`,
> issue 6891).

The state the page on the window of issue 6856 measured
(`doc/the-file-system-that-leaves-between-the-last-look-and-the-rename-2026-12-01.md`):

> A file system unmounted inside that protocol was still read as mounted.
> The state this page measured has a tree whose ledger names `<world>/data/ws`,
> a workspace that was never inside the file system mounted at `<world>/data`,
> so the pass read that workspace as gone before the unmount and after it,
> and the tree that went was one this removal was right to remove.
> What the page measured is that a file system can leave inside the protocol and the arm goes on answering `Gone`.
> The wrong removal this page is about needs the workspace to be on that file system,
> which no state here built.

How long the hold lasts,
in the same page's cost of the hold:

> **Cost.**
> One `open` and one `close` per mount point per removal,
> and a file system held busy for as long as one removal's protocol runs,
> which is from the hold to the claim's rename
> (`src/lean_idle_trees/qualified_tree_removal.rs`,
> `hold_the_mounts_at` to `drop(held_mounts)`):
> the profile directories' locks,
> the tree's activity read again,
> the scan of every process,
> the tree's identity read,
> and the rename.
> Its length is the length of those steps and no figure of its own,
> and a person's own unmount in that span is refused for as long as it lasts
> (measured:
> on the mend the script's ordinary unmount answered 32,
> `umount: <world>/data: target is busy`).

## The rented machine

The machine was `mvm-ur-6891-r1`,
an OVHcloud `b3-8-flex` made by `mvm create` through the `ovh` backend,
destroyed by this round with `mvm destroy ur-6891-r1`,
which answered done only after the project's listing had let it go.
The listing was then read again with `mvm list --prefix ur-`,
which answered "no VM begins this round's prefix".
This page names the machine only after that,
because a commit is pushed the moment it is made,
and a label pushed while its machine stands is a fault.

The provider's listing answered `500 Internal server error` to every read the first five destroy commands made,
fifteen reads from 10:44:13 to 10:53:50,
so no destroy could be made for eleven minutes and the machine billed on;
the sixth command found the listing and the machine went.
Each destroy command's attempts and its answer are in the round's own log of them,
and three separate `mvm list` commands answered the same 500 in that time.

## What this round did not decide

Nothing of the automount state was decided here:
the round on issue 6892 decided it and mended it,
and this branch changes no code for that arm.
What this branch says about it is the README's correction of the two arms,
the absence below such a point being kept,
and this page.

## Step 7: the merge of `main` that brings the crate's layout

The round on issue 6877 merged the pinned formatter's output for every Rust file of this crate into `main`
(`21d0e26038`,
whose cargo-shadow commit is `7a3f027ca7`),
and this branch merged `origin/main` with plain `git merge origin/main`.
That is the one commit `main` had made to `src/lean_mounts.rs` since this branch's base,
so the conflict there was the layout alone and this round's side of the file was kept.
`git diff origin/main` for each of the seven files this round changed shows this round's change and nothing else:

```text
  18  0  src/lean_removal/deletion_walk.rs
  15  0  src/lean_mounts.rs
  52  0  src/lean_mounts/is_a_file_system_mounted_there_now.rs
 193  0  src/lean_removal_tests.rs
  18  0  src/test_scratch.rs
 320  0  src/test_scratch/in_a_private_mount_namespace.rs
  20 297  src/test_scratch/fixture_root_taking_any_name.rs
```

`mise run //package/cargo-shadow/cli:format:rust` then wrote three of this round's test-support files into that layout
(`af1b61ed52`).

Two further plain merges of `origin/main` brought `2154ea7809` and then `1fa27a3f5b`,
neither of which touches a file of this crate,
so nothing of this round changed for them.
On the tree of the last of them `mise run //package/cargo-shadow/cli:format:rust -- --check` exits 0,
so the crate is laid out as the root `rustfmt.toml` asks,
and the crate's check,
clippy and test tasks answer 0 on that tree.

## The branch

The work rests on commit `30f73c2802` of `main`,
which was `main`'s tip when this branch began,
and it merged `main` five times by plain `git merge origin/main`:
`30f73c2802` into `e50955a339`,
then `2154ea7809` and `1fa27a3f5b` into the two merges after it,
and then `62fe449fb1` into the merge that met issue 6892,
and `84ef9ad717` into the one after it,
which touches no file of this crate.
The commits of this round,
each pushed as it was made:

- `1717c72b46` the read kept in the repository;
- `d1e89d13ed` the control,
  which is red;
- `486a48a840` the mend,
  which turns it green;
- `12d5d6d40d` the README,
  the two pages and this page;
- `e50955a339` the first merge of `main`;
- `af1b61ed52` the formatter's layout for this round's test-support files;
- `e3cc568fee` the one line clippy refused;
- the last three merges of `main`,
  and this page's own last commits.

## What was run

On the rented machine,
every command through `mise exec -- mvm`:

- the script that prepared it:
  the packages this image's repository holds,
  the toolchain `toolchain.lock.json` names (`rustc 1.102.0-nightly (2be539647 2026-11-29)`),
  and the one setting its own kernel needs for an unprivileged user namespace;
- `run-the-mount-control.sh d1e89d13ed red-before-the-mend`:
  `test result: FAILED. 0 passed; 1 failed`,
  and the assertion that failed is the bound folder's file;
- `run-the-mount-control.sh 486a48a840 green-after-the-mend`:
  `test result: ok. 1 passed; 0 failed`.

On this workstation,
each in its own `systemd-run --user --scope --slice=agent-work.slice`:

- the same control with the walk as `main` has it:
  0 passed,
  1 failed,
  with the same assertion;
- the same control with the mend:
  1 passed,
  0 failed;
- `mise run //package/cargo-shadow/cli:lint` (`cargo check`):
  status 0;
- `mise run //package/cargo-shadow/cli:lint:clippy`
  (`cargo clippy --release --all-targets -- --deny warnings`):
  status 101 on the merged tree,
  for one finding this round's control had written,
  `needless_borrows_for_generic_args` at the `unmount` of the control's bind mount;
  status 0 after that one `&` was dropped (`e3cc568fee`),
  and 0 is what this branch's last commit answers;
- `mise run //package/cargo-shadow/cli:test`,
  on the tree of the last merge:
  `Starting 1451 tests across 6 binaries (29 tests skipped)` and
  `Summary [  34.503s] 1451 tests run: 1451 passed, 29 skipped`,
  exit 0,
  the six binaries being the crate's own unit tests and the files under `tests/`
  (`lean.rs`,
  `shim.rs`,
  `never_start_another_shadow.rs`,
  `shadow_identity_copies.rs` and the children that file starts),
  the same suite having run `1451 tests run: 1451 passed, 29 skipped` in 35.105 s on the tree of the first merge
  and in 34.343 s on the tree of the second,
  and `1453 tests run: 1453 passed, 29 skipped` in 34.444 s on the tree of the 6892 merge,
  which holds issue 6892's two controls beside this round's one,
  with this round's control among the passed lines,
  `lean_removal::lean_removal_tests::a_folder_bound_below_a_claimed_tree_is_left_and_every_file_of_it_stays`;
- `monochromatic-lint` over the four Markdown files this round changed:
  no finding in the kept read,
  the round's page or the page on the window of issue 6856,
  and in the README the findings it already had and none on a line this round wrote;
- each of those four files rendered once with `pandoc --from=gfm --to=html5`.

## Step 8: the merge of issue 6892, which changed the same two places

The round on issue 6892 merged into `main` as `62fe449fb1` while this branch was in flight.
It changed `src/lean_mounts.rs`,
four files under `src/lean_mounts/`,
and the same README paragraph this round had changed,
so this branch was the second of the two to merge,
and this was the merge that met it.

`src/lean_mounts.rs` merged itself:
this round's re-export of `a_mount_begins_at` at line 174
and 6892's `mod an_automount_point_nothing_is_mounted_over;` at line 119 stand in one file,
and `git diff origin/main` for it shows this round's fifteen added lines and nothing else.

The README paragraph was resolved by hand,
and both changes stand:

- this round's words:
  the arms where the question about a mount cannot be asked are two,
  the refusal and the mask,
  and an automount point is no third arm of that kind,
  because the kernel does answer about it;
- 6892's words:
  what `AT_NO_AUTOMOUNT` leaves the trigger as,
  that the point is the root of a mount whether or not anything is mounted over it,
  that the folders below it are the daemon's,
  that an absence below a point the table names once whose own line is an `autofs` mount is now kept,
  what its line says,
  and that a file system the trigger mounted over its own point names that point a second time.
  Its own citation of `src/lean_mounts/an_automount_point_nothing_is_mounted_over.rs` and of issue 6892 stands.

What the merged passage now says the code does is what the code does:
`absence_of_the_path` answers `MaybeNotMounted` with `AnAutomountPointNothingIsMountedOver`
for a point whose own line is `autofs` and which no second line names,
so the tree is kept,
and the line says that an automount whose daemon is gone answers as an absent folder does.

On that merged tree:

- `mise run //package/cargo-shadow/cli:format:rust -- --check`:
  exit 0;
- `mise run //package/cargo-shadow/cli:lint:clippy`
  (`cargo clippy --release --all-targets -- --deny warnings`):
  exit 0;
- `mise run //package/cargo-shadow/cli:test`:
  `Starting 1453 tests across 6 binaries (29 tests skipped)` and
  `Summary [  34.444s] 1453 tests run: 1453 passed, 29 skipped`,
  exit 0.
  `main` after 6892 reads 1452 passed and 29 skipped,
  and this branch adds its own one control to that.

The merge commit `567a7507f5` carries a body this round wrote wrong:
the message was written through a shell which read its backticks as commands,
so two code spans went out of it and two of its sentences came out ungrammatical.
That commit is pushed and is not amended.
This paragraph is the correction of it,
and the words it should have held are these:
the round changed the same README paragraph and `src/lean_mounts.rs`,
and an absence below a point whose own line is an `autofs` mount is now kept.

## The branch scan

Every commit of this round was pushed by the Git wrapper's own push after it was made,
and the repository's scan of the branch was run by hand alongside:

- `mise exec -- node package/mvm/cli/src/scan-a-branch.ts --base origin/main --backend ovh`
  answered 0 before the first three commits,
  with "nothing of a refusing class";
- the next four attempts answered 2,
  which its own words call not scanned rather than clean,
  because every read of the provider's project listing answered `500 Internal server error`;
- the eleventh attempt of a bounded retry answered 0,
  reading 2192 added lines of `origin/main...HEAD` and finding nothing of a refusing class;
- every attempt after it answered 0 as well,
  each on a page whose own sentences had changed in the commit before it,
  and the last of them found nothing of a refusing class.
  The count of added lines moves with every sentence this page gains,
  so it is not a figure this page fixes.

Nothing of this branch holds a machine's label but the one section above,
and that machine was gone before the sentence naming it was written.

## What was not verified, and why

- The automount state of step 6 was not built:
  this round started no autofs daemon and killed none.
  What the README says about it rests on the kernel's `fs/autofs/waitq.c` (fetched from `master`,
  not the version on any machine here),
  on the crate's own lines named in that step,
  and on the read's finding.
- Podman's own report of an image's `Created` field was not run:
  this round ran no `podman`,
  and what the README says rests on `src/lean_podman_real.rs`,
  `parse_images`.
- The hold's length was not measured:
  the page on the window of issue 6856 now says what the hold spans and gives no figure,
  because this round measured none.
- The state M-1 loses was not measured beyond the control:
  the control shows the two files of a bound folder deleted and then kept,
  and no measurement was made of a real build tree with a mount inside it.
- The `TaskMax`,
  `MemoryMax` and `CPUQuota` of each scope were sized by the rules of this machine,
  not by a measurement of this crate's suite,
  which needs no more than the suite's own concurrency.

## What this round chose that its brief did not decide

- **The shape of the mend.**
  The section on step 4 names the other one and what it would cost:
  a walk of the whole tree before the claim,
  a keep of every other directory in the tree,
  and a change to the protocol in `src/lean_idle_trees/qualified_tree_removal.rs` instead of the walk.
- **Where the shared re-execution lives.**
  `src/test_scratch/in_a_private_mount_namespace.rs` now owns it and the control of the fixture root that must take a
  name which is not UTF-8 calls it,
  so that control's file lost its copy.
  The way not taken is a second copy in the new control's own file,
  which is about two hundred lines of the same code again.
- **What a build of the tests answers when a control installed nothing.**
  The walk's question answers "no mount here" then,
  which keeps every older control of this crate independent of this machine's mounts and of whether a user namespace is
  allowed.
  The way not taken is the answer `is_a_file_system_mounted_there_now` gives a test build with nothing installed,
  which is "mounted",
  and that would have made every control of the removal keep every directory.
- **How the control behaves where no mount may be made.**
  It mounts inside a user and mount namespace of its own,
  which the crate already did for the fixture root that must take a name which is not UTF-8,
  and it is neither skipped nor marked with `#[ignore]`.
  The ways not taken are the two the brief named:
  a skip line,
  which would pass a run in which the control never ran,
  and an `#[ignore]`d test,
  which no `mise` task of this crate runs unless a person asks for it by name,
  so the state the issue is about would have no control that a suite runs at all.
- **What the README says of the arms.**
  The list is two arms now and the automount point stands in a paragraph of its own.
  The way not taken is leaving the sentence that counted three arms and adding the automount paragraph after it,
  which would have said "three" beside a paragraph saying the third is not one,
  and the round on issue 6892 rewrites that paragraph anyway.

## What was not run, and why

- `cargo-shadow lean run` in any form,
  against this account's own build folders or any other.
- `mise run toolchain:install` and `pnpm install`,
  in this worktree or anywhere.
- No mount and no unmount on this workstation outside the private mount namespace a control makes for itself,
  and none outside that namespace anywhere.
- No `podman`,
  no release and no workflow.
- No command of this round changed anything on this workstation:
  no package was installed,
  no unit was started,
  stopped or enabled,
  no `systemctl` verb named anything but `--user`,
  and no `sudo` was called here.
  `sudo` ran on the rented machine,
  which is the machine's own throwaway setting for the preparation and the one `sysctl`.

## What is left running

Nothing.
Every process,
scope and machine this round started has ended:

- the rented machine is destroyed,
  and the provider's listing was read until no machine of this round's prefix stood in it,
  whatever the destroy itself answered;
- no `systemd-run` scope of this round stands,
  and no process whose working folder is this worktree runs;
- no container and no guest of this round is left.

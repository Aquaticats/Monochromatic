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
Every line number below is a line of `package/cargo-shadow/cli` of this branch
unless it says it is the read's.

- The walk tests one thing about each entry,
  and it is the device number:
  `src/lean_removal/deletion_walk.rs`,
  `delete_entry`,
  the test `if metadata.dev() != walk.device {`.
  Its own doc,
  on the `Walk` struct's `device` field,
  says what that test means:
  "An entry on another device is a mount inside the claimed tree,
  and the walk leaves it and everything under it."
- A mount of the same file system below the tree passes that test,
  and the walk goes on to `if metadata.is_dir() {`,
  `fs::read_dir(path)` and `delete_entry(&entry.path(), walk)` for each child.
  So the walk enters it.
- The claim does not stop it:
  `src/lean_removal/claim_into_trash.rs`,
  `claim_into_trash_unless_a_file_system_left`,
  renames the tree with `renameat_with(CWD, &item.path, CWD, &target, RenameFlags::NOREPLACE)`.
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
  in the bullet that ends "so nothing outside the claimed entry is touched."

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
and there the run needed no root and mounted nothing on the host.

Green,
at the mend (`486a48a840`),
is the section below.

### Where the control runs, and where it does not

On this workstation the control runs:
this account may make an unprivileged user namespace,
so the outer half re-executes the test and the inner half mounts inside its own namespace.
Nothing on this workstation is mounted.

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
and the walk asks it through `a_mount_begins_at` in the same file,
re-exported from `src/lean_mounts.rs`.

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

Counted by `git diff d1e89d13ed 486a48a840 --numstat`,
and the comment lines by asking that diff for the lines
whose first characters are `//`.
- nothing else.
  No other line of the removal path changed,
  and the four callers of `delete_claimed` (`src/lean_removal/trash_sweep.rs`,
  `src/lean_idle_trees/qualified_tree_removal.rs`,
  `src/lean_unit_removal.rs` and `src/lean_run_records.rs`) needed nothing.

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

The state that removes is another one,
and the README now says what a pass reads at it and what it then does:
the kernel makes the mount catatonic when the daemon's pipe goes,
and every lookup below the point then answers that the path is not there
(`fs/autofs/waitq.c` of the Linux kernel,
`autofs_catatonic_mode_locked` and `autofs_wait`,
fetched from `master` on 2026-12-02:
"In catatonic mode,
we don't wait for nobody" and `return -ENOENT;`).
The pass then reads the workspace as absent
(`missing` is `NotFound` only,
`src/lean_identity.rs`),
the mount table still names the point
(the table's reader filters no file system type,
`src/lean_mounts/declared_and_mounted.rs`,
`mounted_mount_points`),
the kernel still answers that a file system is mounted there,
and nothing keeps the absence open,
so `absence_of_the_path` answers `Gone` and a tree under the point that is idle past the seven-day bar is removed.
What that loses is a rebuild.

The list of arms is now two arms,
and the automount point stands in a paragraph of its own,
with one sentence naming issue 6892 as the round that holds the mend of that state.
The code of that arm is unchanged here.

What this rests on:
the kernel source fetched as above,
the crate's own lines named above,
and the read's finding.
This round did not start an autofs daemon and did not kill one,
so the state itself was not built.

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

## What this round did not decide

Nothing of the automount state was decided here:
the round on issue 6892 holds its mend,
and this branch changes no code for that arm.
What this branch says about it is the README's paragraph and this page.

## What was run

On the rented machine (every command through `mise exec -- mvm`):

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
- `mise run //package/cargo-shadow/cli:lint:clippy`:
  status 0;
- `mise run //package/cargo-shadow/cli:test`:
  the suite's own totals,
  read below.

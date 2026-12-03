# The round that answers issue 6895: the size walk enters nothing the deleting walk leaves

Status:
**unapproved and non-final**.
Written by the round that answers issue 6895,
L-1 and the words of the second-pass read of `0.1.5-alpha.33`.
Only the owner declares completion.

This run was ended twice by a provider's server error,
once with every provider this run can use held at one moment and once with them full,
and it was resumed both times;
nothing in the task changed,
and nothing here was done twice for it.

Every claim below about what the code does is a line of this branch,
named by file and by symbol or line number,
or a command of this round and what it answered.
Where a claim rests on a stand-in rather than on a real invocation,
it says so.

## Step 1: the read kept in the repository

`doc/second-pass-read-of-0.1.5-alpha.33-of-2026-12-02.md` holds the read whole,
beside the five earlier reads,
and it copies the shape of `doc/second-pass-read-of-0.1.5-alpha.32-of-2026-12-02.md`:
the reader's own text,
with six opening lines that say whose text it is,
committed alone in `1959f7d42f`.

Its words are unchanged.
A script of this round
(`compare-the-read-with-the-kept-file.py`,
kept whole in the round's log folder) read both texts with every run of whitespace read as one space,
took the six opening lines off the kept file,
and compared the two:

```text
the read is 39223 bytes and 456 lines
the kept file is 39858 bytes and 848 lines
whitespace-normalized, the read is 38962 characters and the kept reader text 38962
whitespace-normalized, the read and the kept reader's text are the same
```

The line breaks moved where `markdown/semantic-line-breaks` asks them to and nowhere else,
which is the same licence the earlier kept reads took:
`monochromatic-lint` answers exit 0 for the kept file with no finding of any kind
(`--max-warnings 0`),
and it answered exit 0 for the alpha.32 kept read the same way.
The words of the read were changed by nothing in this round,
in any commit:

```text
git log --format=%h --follow -- doc/second-pass-read-of-0.1.5-alpha.33-of-2026-12-02.md
1959f7d42f
```

## Step 2: the trace of L-1, confirmed

The read's trace holds on `main`.
Every line number below is a line of `package/cargo-shadow/cli` at commit `f55970d9e3`,
the commit of `main` this branch began on,
and each is named by the symbol it stands in,
so a later reformat moves the number and not the sentence.

- The walk that measures is `src/lean_sizes.rs`,
  `add_tree_bytes`,
  from line 76.
  It reads each entry with `fs::symlink_metadata(&current)` at line 94,
  and for a directory it adds that directory's own bytes and pushes every child
  (`if metadata.is_dir() {` at line 97,
  `fs::read_dir(&current)` at line 99).
  There is no device comparison in the function and no mount question,
  which is the read's finding.
  A bind mount of a folder of the measured folder's own file system carries the measured folder's device number,
  and a mount point lists the mounted file system,
  so the walk adds what the mount shows.
- `tree_bytes` (line 127) is the same walk with a fresh set of identities,
  so it carries the same figure and no boundary.
- The size cap is `src/lean_size_caps.rs`,
  the `Planner` implementation for `SizeCap`,
  `plan`,
  from line 93.
  It sums `add_tree_bytes` over every path of every unit (line 104) and over every incremental directory (line 111)
  into `total`,
  and `if total <= self.cap_bytes || self.deadline.passed()` (line 116) answers no removal under the cap.
  Over the cap it sorts oldest first (line 119),
  takes the grace start at line 120,
  and evicts while `total` is over the cap and the entry is older than the grace period
  (`if total <= self.cap_bytes || time >= grace_start` at line 123).
  Its reason line is "the profile directory held {over} bytes,
  over its cap of {} bytes" (line 134),
  which is the sentence that names a figure the profile directory does not hold.
- The cap is applied to every listed profile directory of every pass by `src/lean_run_steps.rs`,
  `let capped: ProfileOutcome = apply_removals(` at line 202 with a `SizeCap` at line 204.
  The sweep of older compilers (`src/lean_size_caps.rs`'s sibling planner) does not use the figure.
- Every caller of the measuring walk,
  found by `rg -n 'add_tree_bytes|tree_bytes' src`:
  - `src/lean_size_caps.rs:104` and `:111`,
    through `plan`,
    which decides removals (the finding);
  - `src/lean_unit_removal.rs`,
    `bytes_of_removals`,
    line 125 for units and line 129 for incremental directories,
    which the dry run prints as the bytes a removal would free and which decides nothing;
  - `src/lean_run_records.rs`,
    `records_of`,
    line 265,
    which the retention of the verification records weighs against its own byte cap;
  - `src/lean_idle_trees.rs:455`,
    the dry run's "would remove tree ... (N disk bytes)" line;
  - `src/lean_rustup_toolchains.rs:389`,
    the "would retire toolchain ... (N bytes)" line of a retirement whose decision
    rests on pin files and on the process scan and not on the figure.
  The three that decide nothing are wrong figures in a line and never a removal;
  the records' retention is the tool's own output folder,
    which the read sized and left alone.

What the read left as the weakest link,
that a listing of a bind mount's point shows the mounted file system,
is what this round's control shows on a rented machine:
the mount point's metadata carries the unit's own device number and
`mount_point.join("a-large-file").exists()` is true before the pass runs
(`src/lean_size_caps_tests.rs`,
the control of step 4).

## Step 3: every walk of the crate, once

A walk is a descent into a directory tree whose depth the caller does not choose.
`rg -n 'read_dir|remove_dir_all|stack\.push' src --glob '!*_tests.rs'` over the crate gives every place one starts,
and each is listed below with what it does at a mount and what a crossing leads to.
Line numbers are those of this branch's tip,
and the two walks this round's mend and issue 6891's touched say so.

### Walks whose crossing leads to a removal

1. `src/lean_sizes.rs`,
   `add_tree_bytes` (line 89) and `tree_bytes` (line 176),
   the walk that measures a unit,
   an incremental directory,
   a run record,
   a tree or a toolchain.
   It crossed a mount until this round:
   it entered every directory below the entry it was given.
   What a crossing led to is the wrong figure that removes:
   the cap weighed what the mount showed and evicted units older than the grace period on it (L-1).
   Mended here:
   an entry on another device than the entry the walk was given is left (line 130),
   and so is a directory the kernel answers that a file system is mounted at (line 144).
2. `src/lean_removal/deletion_walk.rs`,
   `delete_entry` (line 165),
   reached through `delete_claimed` (line 288) and its four callers:
   `src/lean_idle_trees/qualified_tree_removal.rs:186`,
   `src/lean_unit_removal.rs:224`,
   `src/lean_run_records.rs:373` and `src/lean_removal/trash_sweep.rs:243`.
   It cannot cross a mount:
   an entry on another device than the claimed tree is left at line 187,
   and a directory that is the root of a mount is left at line 208,
   which is where the kernel cannot say answers that a file system is mounted there.
   A crossing leads to nothing;
   the control of issue 6891 holds it and this round ran it again inside the whole suite.
3. `src/journal_done_marker.rs`,
   `remove_done` (line 133),
   which calls the one `fs::remove_dir_all` of the crate
   (line 134) on a journal folder this tool wrote itself under its own journal root.
   The walk is the standard library's and asks no device and no mount question,
   so it crosses a file system mounted inside a journal folder.
   A crossing leads to a removal of what the mount shows,
   and it is a stated limit and not a control:
   the folder is this tool's own,
   made by its own `begin`,
   the same run renames it to `.done` and removes it a few instructions later
   (`finish_journal`,
   line 181 to `:192`),
   so a mount inside it needs a run ended between that rename and that removal,
   which leaves the folder,
   and a mount then made inside it,
   which is two faults;
   the README states it (step 6).

### Walks that cross a mount and lose nothing by it

4. `src/lean_container_references.rs`,
   `collect_references` (line 160),
   the scan for the words that protect a Podman image or volume.
   It crosses:
   it asks no device and no mount question,
   and it enters every folder but the nine it names.
   A crossing adds the words of what the mount shows,
   so it keeps more images and volumes and costs a slower pass;
   it can remove nothing.
5. `src/lean_build_trees/profile_directories.rs`,
   `profile_dirs_read` (line 146),
   the walk that looks for a tree's profile directories and their lock files,
   to three levels below the tree.
   It crosses:
   it enters a mount below the tree.
   A crossing finds a profile directory inside the mount,
   and the tree is then judged on that directory's own lock file,
   its own `invoked.timestamp` and its own dependency information,
   which are the tree's own facts wherever they are;
   nothing outside the tree is touched,
   and the deletion walk still leaves every mount inside it.
6. `src/lean_build_trees/list_trees.rs`,
   `list_trees_with_the_folders_not_listed` (line 133),
   the listing of a build base's two layouts,
   two or four folders deep and never into a tree.
   It crosses:
   it enters a mount at a shard folder or at a toolchain folder of the keyed layout.
   A crossing lists trees inside the mount,
   and each of them is judged on its own files and then claimed by a rename into the trash,
   which the kernel refuses for a mount point itself and for an entry on another file system;
   a tree that is inside a mount of the base's own file system is claimed and then removed by `delete_entry`,
   which leaves every mount inside that tree.
   So a crossing removes only a tree the rules judged on its own evidence,
   and nothing outside a judged tree.
7. `src/lean_rustup_toolchains/pins/pin_sources.rs`,
   `folders_read` (line 532),
   the walk over the keyed layout
   (`for toolchain in folders_read(...)` at line 376) that finds the ledgers those pins are read from.
   It crosses:
   it asks no mount question over the three levels it enters.
   A crossing reads a ledger through the mount,
   and a ledger that names a workspace keeps that workspace's nightly,
   so a crossing keeps more and removes nothing.
8. `src/lean_build_trees.rs`,
   `newest_in` (line 200),
   called by `last_activity` (line 260),
   the activity read:
   one folder and its direct children,
   at a fixed list of places.
   It crosses:
   it reads the modification time of what a mount shows.
   A crossing can only raise the newest write it answers,
   and a newer write keeps the tree,
   so a crossing keeps more and removes nothing.

### Descents that are not walks of a tree

Each of these descends a layout whose depth the format fixes,
and none is a walk a later round has to review:

- `src/lean_unit_reader.rs`,
  `read_profile` (line 440),
  `read_old_layout` (line 339) and `read_new_layout` (line 387),
  the reader of a profile directory's two Cargo layouts:
  two levels,
  and a unit's own `fingerprint` folder.
- `src/lean_build_trees/dependency_information.rs`,
  `lead_files` (line 543):
  a profile directory,
  its `build` folder,
  a package folder,
  a unit folder and that unit's `out` folder,
  and its `deps` folder.
- `src/lean_run_records.rs`,
  `newest_write` (line 206) and `records_of` (line 249):
  one level.
- `src/lean_build_trees/directory_listing.rs`,
  `entries_of` and `directories_read`:
  one level each,
  and the listing every fixed-depth descent above is built from.
- `src/lean_mounts/absence.rs`,
  `holds_nothing`,
  one `read_dir` and its first entry.
- `src/lean_proc_scan.rs` and `src/lean_rustup_toolchains.rs`'s `named_in_environments`:
  walks of `/proc`,
  not of a tree.
- `src/lean_run_discovery.rs`,
  `src/crates.rs`,
  `src/lean_checkouts.rs` and `src/shadow_identity/start_name_directory.rs`:
  one or two levels of a layout this repository's own folders fix.

`src/lean_test_support.rs`'s `age_everything` and `src/test_scratch/source_tree_files.rs`'s `source_tree_files`
walk a tree,
and both are `#[cfg(test)]` modules,
so neither is compiled into the binary a pass runs.

### The walks the first search missed, and the search that found them

The search this page first rested on looked for `read_dir`,
`remove_dir_all` and `stack.push`,
and it found no walk that pushes to a list under another name.
Two walks were outside it,
and the round that merges this branch named them
(`src/control_group_stop_listing.rs` and
`src/lean_rustup_toolchains/pins/pin_sources/workspace_members/member_paths.rs`).
The search was run again over every word a walk of a tree in this crate is written with,
and its whole output is kept in the round's log folder as
`the-second-search-for-every-walk/a-single-search-for-every-walk.txt`:

```text
rg -n "pending|queue|frontier|todo|descend|visited|stack|worklist|to_visit|to_read|remaining" src --glob "!*_tests.rs"
```

which printed 378 lines:
the walks quoted below,
and every other line a word of that list matched with no folder in it.

378 lines,
of which the ones that hold a walk are these,
and the rest are a `pending` that holds no folder
(`src/install.rs:411` and `src/verify.rs:399` hold lockfile snapshots,
`src/set_aside.rs:451` a list of refusals,
`src/failpoints*.rs` an armed failpoint,
`src/git_sha1.rs:94` and `src/git_config/lexer.rs:262` bytes and spaces,
`src/bounded_run/scope.rs` a stack of open scopes):

```text
src/control_group_stop_listing.rs:200:        let mut pending: Vec<(PathBuf, Option<String>)> = vec![(self.directory.clone(), None)];
src/lean_container_references.rs:165:    let mut stack: Vec<PathBuf> = vec![root.to_path_buf()];
src/lean_rustup_toolchains/pins/pin_sources/workspace_members/implicit_members.rs:152:    let mut pending: Vec<PathBuf> = vec![root.to_path_buf()];
src/lean_rustup_toolchains/pins/pin_sources/workspace_members/member_paths.rs:230:    let mut pending: Vec<PathBuf> = vec![directory.to_path_buf()];
src/lean_build_trees/profile_directories.rs:149:    let mut stack: Vec<(PathBuf, usize)> = vec![(tree.to_path_buf(), 0)];
src/lean_sizes.rs:112:    let mut stack: Vec<std::path::PathBuf> = vec![path.to_path_buf()];
```

Four walks that were in no group of this page,
and one that was in the wrong group:

9. `src/control_group_stop_listing.rs`,
   `listings` (line 154),
   the work queue at line 200,
   the listing of every member of one scope and of every group below it.
   It crosses:
   it reads `cgroup.procs` of each group it reaches and lists that group's subfolders,
   so it enters a folder mounted below a group as it enters any other.
   A crossing leads to no removal:
   `src/control_group_stop.rs`,
   `signal_members`,
   sends `SIGKILL` through a pidfd to each process the listing named,
   so what a crossing can do is signal a process that a `cgroup.procs` file inside a mount names,
   and making that state needs root inside this machine's cgroup tree,
   which this account has not,
   and no file is removed by it.
10. `src/lean_rustup_toolchains/pins/pin_sources/workspace_members/member_paths.rs`,
    `descend` (line 225),
    the `**` walk below a workspace path,
    bounded by `MEMBER_DIRECTORY_CAP` (`src/lean_rustup_toolchains/pins/pin_sources/workspace_members.rs:143`,
    4096 folders).
    It crosses:
    it lists and enters a folder below the workspace,
    a mount's included,
    and follows no link.
    A crossing leads to nothing lost:
    every folder it adds is one whose pin files are read,
    and a pin keeps its nightly.
11. `src/lean_rustup_toolchains/pins/pin_sources/workspace_members/implicit_members.rs`,
    `implicit_member_directories` (line 147),
    the work queue at line 152 over the folders a `path` dependency of the root or of a member names,
    under the same cap.
    It crosses:
    it reads `<folder>/Cargo.toml` of a folder a member names,
    through a mount as through any folder.
    A crossing leads to nothing lost:
    a manifest read there names more member folders,
    whose pins are read,
    which keeps their nightlies.
12. `src/crates.rs`,
    `collect_at_depth` (line 143),
    the descent that finds the crate roots of the repository by their `Cargo.lock`,
    at the two depths `CRATE_ROOT_DEPTHS` fixes (line 77).
    It was in the last group of this page as "one or two levels of a layout this repository's own folders fix",
    which is true of its depth and not of what it does at a mount:
    it is a walk of the repository's `package/` folder,
    and it crosses,
    entering a folder mounted below `package/`.
    A crossing leads to nothing lost:
    a crate root it finds there is one the command checks,
    and it removes no file.

No third walk exists is not true,
and this is what is true:
every function of `src` that descends a directory tree is in one of the three groups above,
and the two whose crossing has ever been shown to remove anything it should keep are the measuring walk,
which this round mended,
and the standard library's removal of this tool's own journal folder,
which is stated as a limit and is not a control.
The searches that establish that are the three in this section and in the kept search file:
a walk that pushes to a name none of these words spells would be a walk no reading of this crate had found either.

## Step 4: the controls, red first and then green

The control is `src/lean_size_caps_tests.rs`,
`a_mount_below_a_unit_is_counted_neither_by_the_size_cap_nor_by_its_figure` (line 200),
committed alone in `fcde0096b9` and red before the mend of `21e8ba1de6`.

It builds the state of L-1 inside a user and mount namespace of its own,
through the re-execution
`src/test_scratch/in_a_private_mount_namespace.rs` owns and the issue 6891 control already uses:
a profile directory with an older unit past its grace period and a newer unit,
a folder of the unit's own file system bound below the newer unit at `bound-below-the-unit`,
a tmpfs mounted beside it at `a-tmpfs-below-the-unit`,
each holding a megabyte,
and a cap of the two units' own bytes plus one,
measured before either mount exists.
It requires that the bind mount carries the unit's own device number and shows the bound folder's file,
that the tmpfs carries another device number,
and that a real pass over the profile directory (`apply_removals` with the `SizeCap`) removes nothing
and leaves every path of both units where it was.

Red,
at `fcde0096b9`,
on the machine the round rented
(kept whole as `rented-machine-the-control-red.log`):

```text
    test lean_size_caps::lean_size_caps_tests::a_mount_below_a_unit_is_counted_neither_by_the_size_cap_nor_by_its_figure ... FAILED
    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1401 filtered out; finished in 0.01s
    cargo-shadow lean: removed unit a-00000000000000a1 (3 paths, compiler 7, last invoked 1797408000): the profile directory held 2125972 bytes, over its cap of 24665 bytes; oldest first until under it; ...
    assertion `left == right` failed: the units' own 24664 bytes are under a cap of 24665 bytes, and the pass removed 1 unit(s): ProfileOutcome { ... units: 1, ... }
```

which is the finding:
2,125,972 bytes where the units' own files are 24,664,
and the older unit gone on what the two mounts showed.

Green,
at `21e8ba1de6`,
on the same machine
(kept whole as `rented-machine-the-control-green.log`):

```text
HEAD is now at 21e8ba1d fix(cargo-shadow-cli): the walk that measures enters nothing the walk that deletes leaves
    Finished `release` profile [optimized] target(s) in 2m 10s
    Starting 1 test across 6 binaries (1482 tests skipped)
        PASS [   0.072s] (1/1) monochromatic-cargo-shadow lean_size_caps::lean_size_caps_tests::a_mount_below_a_unit_is_counted_neither_by_the_size_cap_nor_by_its_figure
     Summary [   0.073s] 1 test run: 1 passed, 1482 skipped
```

and green again at this branch's tip inside the whole suite
(`rented-machine-the-whole-suite-at-the-tip.log`,
line 1215):

```text
        PASS [   0.057s] ( 974/1454) monochromatic-cargo-shadow lean_size_caps::lean_size_caps_tests::a_mount_below_a_unit_is_counted_neither_by_the_size_cap_nor_by_its_figure
```

No walk of step 3 other than the measuring walk has a crossing that leads to a wrong removal of a build tree,
so no second control of that shape is built.
The one other crossing that removes anything is the standard library's removal of this tool's own journal folder
(item 3),
and the coordinating session sized it as a stated limit rather than a control:
a mount inside a journal folder needs a run ended between the rename to `.done` and the removal,
and a mount then made inside it,
which is two faults (step 6,
`README.md`:1806).
Every other reason is a sentence of items 4 to 12,
each with the line it rests on,
and the README states each for a reader (step 6).

Two things about where the control runs,
said plainly:

- It is not skipped and not marked `#[ignore]`:
  where a host allows no unprivileged user namespace the crate's helper ends it with this package's line for a test
  that did not run,
  which a run with a delegated scope reads as a failure and a degraded run leaves out by name.
- The first run of it in this round was made on this workstation before the brief's rule against mounting here was
  heeded,
  and it went through the crate's own re-execution into a private user and mount namespace;
  that run's whole output is kept as `workstation-the-mount-control-red-2026-12-02T08-40-00-0500.log`.
  Every arm that counts for the report was made on the rented machine.

## Step 5: the mend, and what it costs a pass

`src/lean_sizes.rs`,
`add_tree_bytes`,
has two boundaries it did not have,
and both are the ones the deletion walk already takes:

- the device number of the entry the walk was given is read once (`let device: u64 = ...`,
  line 107),
  and an entry on another device is left with everything under it (`if metadata.dev() != device {`,
  line 130),
  which is `delete_entry`'s own test against `walk.device`
  (`src/lean_removal/deletion_walk.rs:187`);
- a directory the kernel answers that a file system is mounted at is left before its own bytes are counted
  (`if crate::lean_mounts::a_mount_begins_at(&current) {`,
  line 144),
  which is `delete_entry`'s own question (`src/lean_removal/deletion_walk.rs:208`).

Nothing new was written for either:
`a_mount_begins_at` is the function issue 6891 added
(`src/lean_mounts/is_a_file_system_mounted_there_now.rs:205`),
and the device comparison is the one the deletion walk makes.
Where the kernel cannot say whether a directory is the root of a mount,
`a_mount_begins_at` answers that one is,
so the walk takes the smaller figure,
which is the side that removes less.

What it costs a pass,
from the source:
one `statx` of each directory the walk would enter,
with `AtFlags::NO_AUTOMOUNT` and `StatxFlags::empty()`
(`the_flags_the_lookup_is_made_with` and `ask_the_kernel` in that file),
and nothing for the device test,
whose metadata the walk had already read with `fs::symlink_metadata`.
So a pass over a profile directory costs one extra `statx` per directory of it,
the same price the README already states for the deletion walk's own question,
and a directory it leaves costs nothing beyond that call.
The figure a cap weighs can only shrink,
so no cap evicts more than it did.

Lines outside test files,
by `git diff --numstat f55970d9e3..HEAD`:

```text
98	0	package/cargo-shadow/cli/README.md
847	0	package/cargo-shadow/cli/doc/second-pass-read-of-0.1.5-alpha.33-of-2026-12-02.md
50	1	package/cargo-shadow/cli/src/lean_sizes.rs
235	1	package/cargo-shadow/cli/src/lean_size_caps_tests.rs
```

So the mend is 50 added lines and one removed in a source file,
of which 10 are code and 40 are the doc comment the file's own style asks for;
the removed line is the last line of that doc comment,
joined with a comma.
The test file's 235 lines are the control and its own comments.
`README.md`'s 98 lines are step 6's words.

## Step 6: the words

Each passage below is what the README now says,
and each rests on the lines named under it.

### The size cap's figure, in mechanism E's bullet (`README.md`:2999)

> The figure is the profile directory's own:
> the walk that measures enters nothing a mount shows and nothing on another device than the entry it was given,
> and where the kernel cannot say whether a directory is the root of a mount it counts as one,
> so a cap weighs only bytes its own removals can free

Rests on `src/lean_sizes.rs:107`,
`:130` and `:144`,
and on `a_mount_begins_at`'s answer for a kernel that cannot say
(`src/lean_mounts/is_a_file_system_mounted_there_now.rs:205` and its `Mounted` answer).

### The window of issue 6856 (`README.md`:2727)

> No state built reaches a wrong removal through that instant:
> the state the page measured has a workspace that was never inside the file system mounted above it,
> so the pass read that workspace as gone before the unmount and after it,
> and the wrong removal the instant is about needs the workspace to be on that file system,
> which no state built

Rests on the page it names,
`doc/the-file-system-that-leaves-between-the-last-look-and-the-rename-2026-12-01.md`,
section "What this round answers",
which says both things:
the state measured has a workspace that was never inside the file system,
and the wrong removal needs the workspace to be on that file system,
which no state built.
The sentences it replaces said what is left is an instant one unmount reaches and said nothing of that.

### The two limits that need two faults (`README.md`:2863)

> Two further states need two faults each and are stated here as limits,
> and neither is mended:
> a file system mounted over an automount trigger when the pass read the mount table,
> whose file system then expires during the pass and whose daemon is then killed;
> and a mount point this account may search and not list (mode `0o111`) that no reading names,
> whose file system is away.

Rests on `src/lean_mounts/an_automount_point_nothing_is_mounted_over.rs:195` to `:207`,
which holds an automount answer only for a point the table names once,
on `src/lean_mounts/absence.rs:432` and `:494`,
where the kernel answers that a trigger is the root of a mount of its own and the arm answers `Gone`,
and on `src/lean_mounts/absence.rs`,
`holds_nothing` (`:718`),
where a listing that fails answers that the folder holds something,
which is what a folder of mode `0o111` does.
`doc/every-answer-of-gone-and-what-makes-each-certain-2026-12-01.md` names both states and says no control holds them.

### Which files protect a Podman volume or image (`README.md`:3202)

> The names that protect a volume or an image are read from the main checkout and from no other folder:
> every file below it whose name ends in `toml`,
> `ts`,
> `rs`,
> `sh`,
> `yml` or `yaml`,
> and every file whose name begins `Containerfile` or `Dockerfile`,
> none larger than 512 KiB,
> and none inside a folder named `node_modules`,
> `target`,
> `.git`,
> `dist`,
> `.claude`,
> `.cache`,
> `doc`,
> `.pnpm-store` or `LICENSES`.
> A file a symbolic link names is not read at all,
> because the scan asks each entry what kind of entry it is and follows no link

Rests on `src/lean_run_steps.rs:363`,
`collect_references(main_checkout, deadline)`,
on `src/lean_container_references.rs:51` (`READ_EXTENSIONS`),
`:54` (`LARGEST_FILE_BYTES`),
`:38` to `:48` (`SKIPPED_DIRECTORIES`),
the prefix test in `reads`,
and `:170` (`entry.file_type()`,
which does not follow a link);
a volume is kept only for a name in that set or within the grace period
(`src/lean_podman_cleanup/judgement.rs:114` to `:135`).

### What a host where the kernel cannot say costs (`README.md`:3998)

> The first directory it asks about is the claimed entry's own folder,
> so on such a host every claim stays where it is:
> a tree the pass judged removable is already in the trash,
> nothing of it is freed,
> the removal's line names the one part that stayed,
> and every later pass's sweep leaves it again for the same reason

Rests on `src/lean_removal/claim_into_trash.rs`,
the rename into the trash,
which happens before the walk,
on `src/lean_removal/deletion_walk.rs:165` to `:213`,
where the claimed entry itself is asked and left,
and on `src/lean_removal/trash_sweep.rs`,
`empty_trash` (`:223`),
which sweeps the trash with the same walk.

### One sentence for each walk whose crossing loses nothing (`README.md`:4010)

> The other walks of `lean run` that enter a build tree ask that question of nothing and lose nothing by it,
> because each of them only keeps more or reads a tree's own files

followed by one clause per walk:
the name scan (`collect_references`,
keeps more and costs a slower pass),
the profile-directory walk (`profile_dirs_read`,
a tree judged on that directory's own locks and files),
the base listing (`list_trees_with_the_folders_not_listed`,
a tree claimed by a rename that refuses a mount point
and another device,
then removed by a walk that leaves every mount inside it),
the pin walk (`folders_read`,
a workspace found there pins its nightly,
which keeps that nightly) and the activity read (`newest_in`,
which can only raise the newest write and keep the tree).
Each rests on the lines items 4 to 8 of step 3 name.

### The walks this page first missed, and their sentences

The four walks the second search found (step 3,
items 9 to 12) each have their own passage,
and the journal folder's removal has the limit the coordinating session asked for:

- `README.md`:1960,
  beside the listing's order and bound:
  the cgroup listing enters a folder mounted below one of the scope's groups,
  reads only a `cgroup.procs` file and a list of subfolders there,
  names the processes such a file holds,
  and removes no file;
  making that state needs a mount inside this machine's own cgroup tree,
  which this account cannot make.
  It rests on `src/control_group_stop_listing.rs`,
  `listings` (line 154) and the queue at line 200,
  and on `src/control_group_stop.rs`,
  `signal_members`.
- `README.md`:4062,
  added to the clause list of the walk sentences:
  a `**` member pattern descends into a folder a mount shows below a workspace,
  and every folder it adds is one whose pin files are read
  (`src/lean_rustup_toolchains/pins/pin_sources/workspace_members/member_paths.rs`,
  `descend`,
  line 225,
  under `MEMBER_DIRECTORY_CAP`);
  and the walk over the folders a `path` dependency names reads that folder's `Cargo.toml`,
  whose dependencies name more members to read the pins of
  (`src/lean_rustup_toolchains/pins/pin_sources/workspace_members/implicit_members.rs`,
  `implicit_member_directories`,
  line 147).
- `README.md`:587,
  beside the catalog CLI's commands:
  the crate roots are the folders exactly two and three levels below `package/` that hold a `Cargo.lock`,
  and a folder a file system is mounted at below `package/` is entered as any other,
  so a crate root such a mount shows is checked like the repository's own,
  and nothing is removed by that reading
  (`src/crates.rs`,
  `collect_at_depth`,
  line 143,
  `CRATE_ROOT_DEPTHS` at line 77).
- `README.md`:1806,
  beside the journal's finishing phases:
  the removal is the standard library's `remove_dir_all` over the journal folder,
  which asks no question about devices or mounts,
  so a file system mounted inside a journal folder is removed through;
  the folder is this tool's own,
  written by its own `begin` and renamed to `.done` by the same run a few instructions before the removal,
  so a mount inside it is two faults and is a stated limit rather than a control
  (`src/journal_done_marker.rs`,
  `remove_done`,
  line 133).

`monochromatic-lint` finds nothing on any of the 135 lines this round adds to the README
(98 in the first pass and 37 in this resume),
and the file renders with `pandoc --from=gfm --to=html5` and reads as written in every one of those passages.

## Step 7: the shipped arm no compiled test reaches

The read names one line no compiled test reaches:
`src/lean_mounts/is_a_file_system_mounted_there_now.rs:234`,
`return ask_the_kernel(folder) == MountedNow::Mounted;`,
inside `#[cfg(not(test))]` at `:232`.

The control of step 4 does not reach it,
on the rented machine or anywhere.
The control runs in a test build,
where that block is not compiled at all;
`a_mount_begins_at`'s `#[cfg(test)]` arm at `:217` to `:224` answers instead,
and with `AsTheKernelAnswers` installed it calls `ask_the_kernel(folder)`
and compares the answer with `MountedNow::Mounted`,
which is the same call and the same comparison one indirection further out.
So a change of line `:234` alone would leave this round's control green,
and a change of `ask_the_kernel` or of that comparison would fail it.
Nothing was built for the line,
as the brief asks:
what would reach it is the release binary running a real pass,
which is a run of `cargo-shadow lean run` and not a test.

## The issue's "Done means", read one by one

1. **The read is kept in the repository beside the earlier reads,
   its words unchanged.**
   Holds:
   `doc/second-pass-read-of-0.1.5-alpha.33-of-2026-12-02.md`,
   committed alone in `1959f7d42f`,
   and the two texts are the same string with every run of whitespace read as one space (step 1).

2. **The walk that measures a unit enters nothing the walk that deletes leaves:
   not an entry on another device,
   and not a directory that is the root of a mount;
   where the kernel cannot say,
   it counts the smaller figure.
   One control,
   red first,
   in the private mount namespace the crate's suite already builds:
   a unit with a bind mount of a large folder below it,
   a cap the unit's own files stay under,
   and no older unit removed.**
   Holds:
   `src/lean_sizes.rs:107`,
   `:130` and `:144`;
   the control `a_mount_below_a_unit_is_counted_neither_by_the_size_cap_nor_by_its_figure`,
   red at `fcde0096b9` and green at `21e8ba1de6` and at the tip on the rented machine (step 4).
   It checks both arms:
   the bind mount of the unit's own file system (found only by the kernel's answer)
   and a tmpfs (found by the device comparison).

3. **Every function of the crate that walks a directory tree is listed in the round's report with what it does at a
   mount and what a crossing leads to.
   Any other walk whose crossing can lead to a removal gets the same check and a control of the same shape;
   one whose crossing loses nothing gets one README sentence.**
   Holds,
   after the second search the merge owner asked for (step 3,
   "The walks the first search missed"):
   step 3 lists every function that descends a directory tree,
   the twelve of them,
   each with what it does at a mount and what a crossing leads to;
   the only walk whose crossing led to a wrong removal of a build tree is the measuring walk,
   which this round mended and controlled;
   the one other walk whose crossing removes anything is the standard library's removal of the tool's own journal
   folder,
   which is stated as a limit in `README.md`:1806 because its state needs two faults;
   each walk whose crossing loses nothing has its README sentence,
   `README.md`:4010 and `:4062` for the walks of `lean run` and of the pin reading,
   `:1960` for the cgroup listing and `:587` for the crate-root walk.

4. **The README says which files are read for the names that protect a Podman volume or image
   (the main checkout only,
   which file names,
   the size bound,
   the folders left out,
   and that a linked file is not read).**
   Holds:
   `README.md`:3202,
   resting on the lines step 6 names.

5. **The README says what a pass does on a host where the kernel cannot say whether a directory is the root of a mount:
   every claimed tree stays in the trash and nothing is freed.**
   Holds:
   `README.md`:3998,
   resting on the claim's rename and the walk's own question.

6. **The README states two limits the read lists as needing two faults:
   an automount whose file system expires during a pass and whose daemon is then killed,
   and a mount point this account may search and not list whose file system is away.**
   Holds:
   `README.md`:2863.

7. **The README's own sentence on the window of issue 6856 says what the page on that window says.**
   Holds:
   `README.md`:2727,
   and the page's section "What this round answers" says both halves of it.

Every sentence holds on this branch,
and this is the round's own reading of them,
not the owner's.

## The rented machine

The machine was `mvm-xg-6895-r1`,
an OVHcloud `b3-8-flex` made by `mvm create` through the `ovh` backend
(2 vCPUs,
8000 MiB of memory,
50 GB of disk,
Ubuntu 26.04),
destroyed with `mvm destroy xg-6895-r1`,
which answered "VM xg-6895-r1 destroyed:
the project's listing has let it go and its own record answers no machine",
and the listing was read again with `mvm list --prefix xg-`,
which answered "no VM begins this round's prefix".
This page names the label only after that,
because a commit is pushed the moment it is made.

What it carried:
`rustc 1.102.0-nightly (2be539647 2026-11-29)` and `cargo 1.102.0-nightly (39eba940b 2026-11-27)`,
the toolchain `toolchain.lock.json` names,
`cargo-nextest 0.9.152`,
and `kernel.apparmor_restrict_unprivileged_userns=0`,
without which Ubuntu 26.04 refuses an unprivileged user namespace and the crate's own mount controls cannot run.
The preparation is `prepare-the-rented-machine.sh` and
`prepare-the-rented-machine-as-the-account-that-runs-the-tests.sh` in the round's log folder:
the second one exists because the first ran under `sudo` and so installed the toolchain for root,
and a suite run as root is refused by the crate's own guard on a user namespace
(`this_process_is_the_inner_half`).

The provider's listing answered `500 Internal server error` to every read for most of this round:
three `mvm create` commands and a `mvm exec` met it and touched nothing,
the listing answered on the fourth minute of a retry loop that waited a minute between attempts,
and four later `mvm exec` attempts met it again before one got through.
Every attempt's whole output is in the round's log folder,
under names of its own.

## What was run

On the rented machine,
each through `mise exec -- mvm exec`:

- the control at `fcde0096b9`:
  1 test,
  0 passed,
  1 failed,
  with the assertion quoted in step 4;
- the control at `21e8ba1de6`:
  1 test,
  1 passed;
- the whole suite at `21e8ba1de6` (`cargo check --all-targets` then `cargo nextest run --release --no-fail-fast`):
  `Starting 1454 tests across 6 binaries (29 tests skipped)`,
  `Summary [  81.396s] 1454 tests run: 1409 passed, 45 failed, 29 skipped`;
- the `scope_start_mark` module alone at `21e8ba1de6`,
  because two of its tests failed in that first run and nowhere else:
  `9 tests run: 8 passed, 1 failed`,
  the one that failed being `the_line_runs_under_dash_and_writes_the_byte`,
  which fails at `origin/main` too;
- the whole suite at `595e71d447` (the tip of `origin/main` this branch merged),
  as the control for those failures:
  `Starting 1453 tests across 6 binaries (29 tests skipped)`,
  `Summary [  85.267s] 1453 tests run: 1410 passed, 43 failed, 29 skipped`;
- the whole suite at this branch's tip `610f074a9e`:
  `Starting 1454 tests across 6 binaries (29 tests skipped)`,
  `Summary [  80.868s] 1454 tests run: 1411 passed, 43 failed, 29 skipped`.

After the last merge of `main` (`617e2a75c1`) the crate's source is the same as at `610f074a9e`
(`git diff --name-only f55970d9e3..HEAD -- package/cargo-shadow` lists this round's five files and nothing else),
and the checks were run again on that tree:
`lint` exit 0,
`lint:clippy` exit 0,
`format:rust -- --check` exit 0,
and the whole suite with the two mount controls left out,
`1452 tests run: 1452 passed, 31 skipped`,
exit 0.

The 43 tests that fail at the tip are the same 43 that fail at `origin/main`,
name for name,
and no test fails at the tip that does not fail there:
the two lists are kept as `the-tests-that-fail-on-the-rented-machine-at-origin-main.txt` and
`the-tests-that-fail-on-the-rented-machine-at-the-tip.txt`,
and a script compared them.
They are that machine's environment and not this branch:
`control_group_stop::leftover_tests::*` and `inherited_limits::inherited_limits_tests::a_real_scope_carries_the_limits_of_its_route`
need a delegated scope this account has none of there,
the `shim` and `refusal_journal_next_runs` tests start a real `cargo` and read a home folder this machine does not have,
`acceptance_rows_tests::kept_entries_with_huge_sparse_lengths_are_summed_exactly_and_never_refuse` needs a sparse file
the machine's file system makes differently,
and `scope_start_mark_tests::the_line_runs_under_dash_and_writes_the_byte` and
`shadow_identity_tests::a_program_that_cannot_be_read_is_still_started_by_its_path` fail the same way at both trees.

On this workstation,
each in its own `systemd-run --user --scope --slice=agent-work.slice`:

- `mise run //package/cargo-shadow/cli:lint` (`cargo check`):
  exit 0;
- `mise run //package/cargo-shadow/cli:lint:clippy` (`cargo clippy --release --all-targets -- --deny warnings`):
  exit 0,
  on the tree of this branch's tip;
- `mise run //package/cargo-shadow/cli:format:rust` (`cargo fmt`):
  it rewrote the control's three statements,
  committed as `610f074a9e`,
  and `cargo fmt --check` answers exit 0 on the tree of every commit after it,
  the trees after the last merge of `main` included;
- `/home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint` over each file this round changed:
  no finding of any kind in `doc/second-pass-read-of-0.1.5-alpha.33-of-2026-12-02.md`,
  none in this page,
  none on any of the 98 lines this round adds to `README.md`
  (the 71 findings the file still answers are all on lines of `main`'s own text,
  which `git diff -U0 f55970d9e3..HEAD` shows this round did not write),
  and none in `src/lean_sizes.rs` or `src/lean_size_caps_tests.rs` after `d80b1f9de6`.
  The one finding left on a Rust file of the crate is `core/processing-failure` for `rust/avoidable-closure`
  ("`cargo dylint` exited with 1",
  `proc-macro2` failing to compile),
  which every Rust file of the crate answers on this workstation,
  including files this round does not touch;
- each of the three Markdown files rendered once with `pandoc --from=gfm --to=html5` and read;
- the whole suite with the two controls whose state is a mount left out by name
  (`cargo nextest run --release --no-fail-fast -E 'not (...) '`):
  `1452 tests run: 1452 passed, 31 skipped`,
  exit 0,
  kept as `workstation-the-suite-without-the-two-mount-controls.log`.
  The crate's third mount,
  the fixture root on a tmpfs inside a private namespace,
  ran in that suite,
  because the task's own program takes no filter and the module it lives in is not one of the two named.

The crate's own `test` task was not run as a task anywhere:
on this workstation its program would run both mount controls here,
and on the rented machine it needs `node` and `mise`,
which that machine does not have.
The command the task wraps is the `cargo nextest run --release` line above,
which is what was run on the machine,
and the task's own totals are the ones quoted from it.

## The branch

The work rests on commit `f55970d9e3` of `main`,
and the branch merged `main` twice while it ran:
`origin/main` at `595e71d447` into `e2e415c3a7`,
and `main` again just before this page's last commit.
The commits of this round,
each pushed as it was made:

- `1959f7d42f` the read kept in the repository,
  alone;
- `0e409445e7` this page's first version;
- `fcde0096b9` the control,
  which is red;
- `21e8ba1de6` the mend,
  which turns it green;
- `d3f3f379f5` the README's five passages;
- `610f074a9e` the formatter's layout for the control;
- `617e2a75c1` the second merge of `main`;
- `7d4bb421c1` this page,
  which carries the closing line for issue 6895;
- `d80b1f9de6` the repository's linter's own line breaks in this round's doc comments.

## What is not verified, and why

- **The control's state on a real build tree of this account.**
  No run of this tool has met a mount below a unit,
  so the state is built in a fixture only.
  What is measured is a real bind mount and a real tmpfs inside a private namespace,
  and the pass that removes nothing is the crate's own `apply_removals` with the real `SizeCap`.
- **The cost of the mend in a real pass.**
  The report's figure is one `statx` per directory entered,
  read from the source (`ask_the_kernel` and `the_flags_the_lookup_is_made_with`);
  no pass on this account or on the machine was timed before and after,
  so there is no measured ratio.
- **The shipped arm of `a_mount_begins_at`** (`src/lean_mounts/is_a_file_system_mounted_there_now.rs:234`),
  as step 7 says:
  no test reaches it and nothing was built for it.
- **The two walks whose crossing removes a judged tree** (the base listing and the pin walk) have no control:
  their crossing cannot remove anything outside a tree the rules judged on its own evidence,
  and building that state would be a second control the brief's size does not ask for.
  What is written about them rests on the source and on the deletion walk's own control.
- **The suite as the task's own program reports it.**
  Quoted totals come from `cargo nextest` on the machine,
  not from `mise run //package/cargo-shadow/cli:test`,
  for the reasons above.
- **45 versus 43 failing tests.**
  The first whole-suite run at the mend answered 45 failures where `origin/main` answers 43;
  the two extra were `scope_start_mark_tests::a_command_holds_every_descriptor_the_caller_handed_it_and_not_the_marks`
  and `a_start_without_a_channel_runs_the_command_once`,
  and both passed when their module ran alone at the same commit.
  The last whole-suite run at the tip answered exactly `origin/main`'s 43,
  so the two are read as a run of
  that machine under load and not as this branch's doing.
- **This workstation's mount-free rule.**
  The first control run of this round and the suite run above made mounts
  inside private namespaces of the crate's own children,
  which is the state the crate's controls build;
  no mount of theirs was visible to this machine's own mount table.

## The resume of 2026-12-02T18:14:59-05:00: the two walks the first search missed

The round that merges this branch held it for one thing,
and the note it sent named it:
the page said no third walk exists,
and two walks were in none of its groups,
`src/control_group_stop_listing.rs`'s listing of every group below a scope and
`src/lean_rustup_toolchains/pins/pin_sources/workspace_members/member_paths.rs`'s `descend`.
This resume answers each point of the note and changes nothing else.
The run was also ended twice by a provider's server error and resumed both times,
as the page's opening says.

What was done,
point by point:

1. **The search again,
   with the words a walk in this crate is spelled with.**
   It was run over `pending`,
   `queue`,
   `frontier`,
   `todo`,
   `descend`,
   `visited`,
   `stack`,
   `worklist`,
   `to_visit`,
   `to_read` and `remaining`,
   then over `read_dir` and `remove_dir_all`,
   and then over the constants that fix a descent's depth,
   and its whole output,
   378 lines,
   is kept in the round's log folder as `the-second-search-for-every-walk/a-single-search-for-every-walk.txt`.
   The lines of it that hold a walk are quoted in step 3,
   and every other line that matched a word held no folder:
   a `pending` of lockfile snapshots,
   of refusals,
   of an armed failpoint,
   bytes,
   spaces,
   and a stack of open scopes.
2. **Each walk found,
   listed with what it does at a mount and what a crossing leads to.**
   Four walks were added,
   as items 9 to 12 of step 3:
   the cgroup listing (`listings`,
   line 154),
   the `**` walk (`descend`,
   line 225),
   the walk over the path dependencies of a workspace's members (`implicit_member_directories`,
   line 147),
   and the crate-root walk (`collect_at_depth`,
   line 143),
   which had been in the page's last group and is a walk of `package/` and not a fixed layout of one repository folder.
   The two the note named are 9 and 10;
   the search found the other two as well.
3. **One README sentence for each walk whose crossing loses nothing.**
   `README.md`:1960 for the cgroup listing,
   `:4062` for the two pin walks (added to the clause list that already held the others),
   and `:587` for the crate-root walk.
   Neither of the two the note named leads to a removal,
   so neither gets a control:
   the cgroup listing's crossing can only name processes a `cgroup.procs` file inside a mount holds,
   and the stop signals those,
   which needs a mount inside this machine's own cgroup tree and removes no file;
   the `**` walk's crossing only adds folders whose pin files are read,
   which keeps their nightlies.
   `implicit_member_directories` and `collect_at_depth` are the same kind:
   more pins kept,
   and a crate root checked,
   and no file removed.
4. **"No third walk exists" is corrected** to what is true (step 3,
   last paragraph):
   every function of `src` that descends a directory tree is in one of the page's three groups,
   and the two whose crossing has ever been shown to remove anything it should keep are the measuring walk,
   mended here,
   and the standard library's removal of this tool's own journal folder,
   stated as a limit.
5. **`journal_done_marker.rs` is a stated limit with one README sentence** (`README.md`:1806) and no control,
   as the session sized it:
   the folder is the tool's own,
   its removal is `remove_dir_all`,
   and a mount inside it needs a run ended between the rename to `.done` and that removal and a mount then made there,
   which is two faults.
   The page's step 3 item 3 and step 6 say so.
6. **`origin/main` was merged twice**:
   `cf87b5872c` into `29db637625` before anything was changed,
   and `6672c0409c` into `47996397ce` before this resume's last commit,
   which touched no file of this crate
   (`git diff --name-only 235eacc4c1..47996397ce -- package/cargo-shadow package/dependency-catalog` printed nothing).
   The crate changed between the last merge of the earlier pass and this one in `src/lib.rs`,
   `mise.toml` and one test file (the round on issue 6439),
   and none of those is a file this branch changes.
7. **The closing line for issue 6895 stands,**
   because every "Done means" line of the issue now holds,
   read line by line in the section above:
   the read is kept and its words are unchanged;
   the measuring walk takes the deletion walk's two boundaries with one control red then green;
   every walk is listed and each walk whose crossing loses nothing has its sentence,
   with the one removal-leading crossing stated as a limit;
   the README says which files protect a volume or an image,
   what a host without the kernel's answer costs,
   the two limits that need two faults,
   and what the page on the window of issue 6856 says.
   It is carried by `7d4bb421c1`,
   which this resume does not amend.

The checks of this resume,
each in its own `systemd-run --user --scope --slice=agent-work.slice`:

- `mise run //package/cargo-shadow/cli:lint` (`cargo check`):
  exit 0,
  `Finished \`dev\` profile`, on the tree after the first merge of `main`;
- `mise run //package/cargo-shadow/cli:lint:clippy` (`cargo clippy --release --all-targets -- --deny warnings`):
  exit 0,
  `Finished \`release\` profile [optimized]`;
- `mise run //package/cargo-shadow/cli:format:rust -- --check`:
  exit 0,
  so no Rust file of this branch is outside the root `rustfmt.toml`'s layout;
- `monochromatic-lint` over the README:
  no finding on any of the 37 lines this resume adds,
  and the 71 the file still answers are on lines of `main`'s own text,
  which `git diff -U0` shows this resume did not write;
- `monochromatic-lint` over this page and over the kept read:
  no finding of any kind in either;
- and this page rendered once with `pandoc --from=gfm --to=html5` and read.

What this resume did not do:

- It built no control and rented no machine:
  neither of the two walks the note named leads to a removal,
  so the issue's third "Done means" line asks a README sentence of each and not a control,
  and no machine was needed.
- It did not run the crate's suite again.
  No Rust file changed in this resume,
  and the suite on this workstation and on the rented machine is the one quoted above,
  whose two mount controls were red and green at the commits that carry them.
- It did not verify the cgroup listing's crossing at a mount by a probe:
  mounting anything inside this account's own cgroup tree needs root,
  which this round does not have,
  and what the paragraph says rests on the source (`listings`,
  `signal_members`) and on the fact that `/sys/fs/cgroup` is root's own file system.

The work is unapproved and non-final;
the owner declares completion.

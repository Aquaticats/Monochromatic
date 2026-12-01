# The workspace reached through a bind mount

Status:
**unapproved and non-final**.
Written by the round that answers issue 6843,
finding H-2 of the second-pass read of `0.1.5-alpha.30`;
the owner declares completion.
This page is the round's report,
one section per step of the brief.

The base this round works on is commit `37170653dd` of `main`,
which is the merge of the round that answered issue 6842.
The round's own commit that answered the finding is `db292457d0`,
and the commit that made the state expressible in the crate's suite is `e666c47824`.

## Step 1: what the mount table's reader keeps of a line, and what it drops

A line of `/proc/self/mountinfo` is
`<id> <parent> <major>:<minor> <root> <mount point> <options> [optional fields] - <file system> <source> <super options>`
(`proc_pid_mountinfo(5)`).
The reader in `src/lean_mounts/declared_and_mounted.rs`,
`mounted_mount_points`,
keeps the fifth field,
the mount point,
with the kernel's octal escapes undone,
and drops every other field:
the line's identifier and its parent's,
the two device numbers,
**the fourth field**,
the mount options,
the optional fields,
the `-` separator,
the file system's name,
its source and its super options.

The fourth field is the folder *inside the file system* that the mount shows.
It is `/` for a mount of a whole file system,
and the folder the bind's source stands at for a mount of a subtree,
which a bind mount makes.
So a bind mount's line,
 read as the fifth field alone,
says exactly one thing:
a file system is mounted at that mount point now.
That is true,
and the kernel says the same,
which is why neither the table's reader nor `statx` could tell issue 6843's state from a live file system,
and why the record of mount points was never asked (H-2 of the second-pass read of `0.1.5-alpha.30`).

The register's reader,
`declared_mounts`,
keeps the second field of each row,
the mount point,
and drops the source,
the type and the options.
The record's reader,
`mount_points_named`,
keeps the path after `mount ` and drops nothing else.

The reading this round adds,
`src/lean_mounts/where_a_bind_mount_leads.rs`,
keeps the third,
fourth and fifth fields,
because a folder inside a file system can be placed in this process's namespace only by another mount of the same
file system:
the mount point of that mount plus the rest of the fourth field is the folder the bind's source stands at,
and that is the folder the record and the register have to be asked about.

## Step 2: the reader's construction, whether it is reachable, and the state built

### The machine

`vl-6843-r1`,
an OVHcloud `b3-8-flex` (2 vCPUs,
8 GB,
50 GB of disk),
image Ubuntu 26.04,
kernel `7.0.0-28-generic`,
rented by this round and destroyed by it.
The provider's listing answered that no machine begins this round's prefix after the destroy,
and again before this page's last sentence was written.
One account that may mount through `sudo`,
as a workstation of this repository may not.

### The reader's construction, built as the issue writes it

`keep/probe-whether-a-bind-shows-while-its-source-is-away.sh`,
whose whole output is `keep/probe-whether-a-bind-shows-while-its-source-is-away.log`:

- a 128 MiB file formatted as ext4 and mounted at `/data`,
  with the folder `/data/x/y/ws` inside it;
- `mount --bind /data/x/y /mnt/b`,
  so `/mnt/b` shows the dataset's folder and `/mnt/b/ws` answers;
  the bind's line reads `285 46 7:0 /x/y /mnt/b rw,relatime shared:288 - ext4 /dev/loop0 rw`;
- `sudo umount /data` answered status 0,
  so the dataset's own mount went away while the bind stood;
- `/data` answered `is not a mountpoint` (status 32),
  the mount table held no line whose mount point is `/data` (the count was 0),
  and the bare mount point held nothing;
- and `/mnt/b/ws` **still answered** (status 0),
  through the bind.

So the reader's construction is **not reachable**:
a bind mount is a clone of a mount,
and the clone holds the file system alive.
Taking the file system's own mount point away detaches that mount and leaves the file system mounted through the bind,
so what the bind shows when its source's file system is "away" is that file system's folders,
and the workspace the construction needs missing is there.
The bind's line is not stale either:
it names device `7:0` and root `/x/y`,
which no mount places in the namespace once `/data` is unmounted,
so the mend answers nothing about it (a control holds that shape,
`a_bind_mount_whose_file_system_has_no_mount_left_in_the_table_leads_nowhere`).

### The nearest reachable state, and the state built

The state the machine can reach is the same bind made while the file system is away:
`keep/the-state-of-a-workspace-below-a-bind-mount.sh`.

- no file system is mounted at `/data`;
- the folder `/data/x/y` on the **root** file system is bound onto `/mnt/b`,
  so the bind's line reads
  `106 46 8:1 /data/x/y /mnt/b rw,relatime shared:1 - ext4 /dev/sda1 rw,discard,errors=remount-ro,commit=30`:
  the fourth field is the folder's whole path on the mounted root file system,
  and the device is the root file system's;
- `/mnt/b` is a mount point,
  the kernel says a file system is mounted there,
  and every path below it is missing,
  because the bind shows the empty folder on the root file system rather than the dataset;
- the record of mount points names `/data`,
  which is not a mount point now;
- a build base of 200 trees,
  each with a `debug` profile,
   the build lock,
  a unit and times ten days old,
  and 199 of their ledgers name workspaces that exist;
  the two-hundredth names `/mnt/b/ws`.

### The pass on `main`

The binary is `0.1.5-alpha.30` built from `37170653dd` on the workstation,
run on the rented machine as `lean run --only trees --why-tree <that tree>`.
Whole output:
`keep/step-2-the-state-on-main-37170653dd.log`.

```text
cargo-shadow lean:
```
 removed tree /home/ubuntu/world-2/base/0d/000000000199 (device 2049 inode 256143):
 its workspace /mnt/b/ws is gone;
 idle for 864000 s,
 longer than 604800 s;
...

```text
idle trees:
```
 200 of 200 trees judged;
 removed 1 (0.00 GiB by disk blocks);
 partly removed 0 (0.00 GiB by disk blocks freed,
 what stayed is named);
 kept 199;
skipped 0

```text
why /home/ubuntu/world-2/base/0d/000000000199:
```
 removed:
 its workspace /mnt/b/ws is gone;
 idle for 864000 s,
longer than 604800 s

The tree was removed.
Two earlier attempts of the state are kept as their own logs,
`keep/step-2-the-state-on-main-37170653dd-the-first-attempt-the-world-under-a-root-owned-folder-failed.log`
and
`keep/step-2-the-state-on-main-37170653dd-the-second-attempt-wrote-the-ledger-to-a-tree-name-that-does-not-exist.log`,
because each failed and a failed run keeps its whole output:
the first could not make its world under `/`,
and the second wrote the ledger into a tree whose key had the wrong number of digits.

### What this makes of the question issue 6842 added

`is_a_file_system_mounted_there_now` asks the kernel with `statx` and `STATX_ATTR_MOUNT_ROOT` whether a folder is the
root of a mount now.
The bind mount point answers **yes**,
and it answers yes correctly:
a mount begins there.
So that question cannot tell a bind mount from a live file system of its own,
and it is not a stale reading to be corrected:
the table's line for the bind is true.
What it leaves out is the fourth field of the same line,
which is where the bind leads,
and that is what this round answers.
The round of issue 6842 measured the same thing and said so:
its probe of a real bind mount found the folder's own answer `MOUNT_ROOT=no` and the bind mount point's answer `yes`
(`doc/the-file-system-that-left-during-a-pass-2026-12-01.md`,
"What was run").

## Step 3: the control in the crate's own suite, red first

The mount table's text **can** express a bind,
so the README's sentence that no fixture can build that state without mounting anything was wrong:
the fourth field of the line is the folder inside the file system,
and a second line of the same device names where that file system is mounted.

`MountTable::from_the_text_of_the_mount_table(text, declared, remembered)` is the constructor a control builds the state
with,
so the reading of the table's own fields is exercised by the same text a pass reads,
and a control mounts nothing.

The three controls,
red at `e666c47824` and green at `db292457d0`:

- `lean_mounts::lean_mounts_tests::a_workspace_reached_through_a_bind_mount_of_a_folder_a_pass_saw_mounted_is_kept`
  (`left: Gone`,
  `right: MaybeNotMounted { folder: "/data", why: APassSawItMounted }`);
- `lean_mounts::lean_mounts_tests::the_base_a_pass_reaches_through_a_bind_mount_of_a_folder_a_pass_saw_mounted_is_kept`
  (`left: None`,
  `right: Some(MaybeNotMounted { folder: "/data", why: APassSawItMounted })`);
- `lean_idle_trees::lean_idle_trees_tests::a_tree_whose_workspace_is_reached_through_a_bind_mount_of_an_away_dataset_is_kept`
  (`got Removed { reason: "its workspace .../a-bind-mount/ws is gone; ..." }`).

The two guards,
green before the mend and after it:

- `lean_mounts::lean_mounts_tests::a_workspace_reached_through_a_bind_mount_of_a_folder_mounted_now_is_still_gone`;
- `lean_idle_trees::lean_idle_trees_tests::a_tree_whose_workspace_is_reached_through_a_bind_mount_of_a_mounted_dataset_is_still_removed`.

The reading's own eight controls are in `where_a_bind_mount_leads_tests`,
and they are green in both runs,
because the reading is not the mend.

The red run of all thirteen,
whole:
`keep/the-red-run-of-all-thirteen-bind-controls-before-the-mend-no-fail-fast.log`
(`13 tests run: 10 passed, 3 failed`),
and the first red run that nextest stopped at the first failure:
`keep/the-red-run-of-the-bind-controls-before-the-mend.log`.
The green run:
`keep/the-green-run-of-the-thirteen-bind-controls-after-the-mend.log`
(`13 tests run: 13 passed`),
and the two modules the controls live in after the mend:
`keep/the-two-modules-after-the-mend.log`
(`115 tests run: 115 passed`).

## Step 4: the mend, what it gives up, and what it costs for one path

### What it does

- `src/lean_mounts/where_a_bind_mount_leads.rs` reads a line's device,
  root and mount point,
  and answers,
   for each mount point whose root is not `/`,
  every folder of this namespace its source stands at:
  for each mount of the same device whose root is a proper prefix of the line's root,
  that mount's point joined with the rest of the root.
  A line whose file system no other line mounts leads nowhere.
- `src/lean_mounts/a_reading_prepared_for_the_match.rs` keeps that answer in the reading of the mount table,
  and every other reading answers that none of its mount points is a bind.
- `src/lean_mounts/the_walk_over_the_folders_above_a_path.rs` asks it in the one place the walk passes a folder over as
  mounted:
  the folders at or above where the bind leads are asked the same three questions,
  and the first one that answers leaves the absence open.
  One bind is followed,
  and the walk over where it leads follows no second one.
- `src/lean_mounts/absence.rs` asks the same question in the one place it answers `Gone` for a mounted folder,
  because the folder that held a missing path is not one the walk above asks about.

The answer is one of the facts the rule already has,
so it carries no new sentence and no new remedy:
the line names the folder the record's line or the register's row spells,
and a person mounts it and runs again.
The folder named is the dataset's mount point,
not the bind's,
which is the folder a person has to mount.

### What it gives up, and the way not taken

- **A bind whose file system has no mount left in the table leads nowhere.**
  The bind holds that file system alive and shows its folders,
  so what is missing below it is missing;
  the machine's experiment above is that state,
  and a control holds the reading's answer for it.
- **One bind deep.**
  A bind mount that stands among the folders above where another bind leads is passed over as mounted,
  because the walk over where a bind leads asks about a second one only as a mount of a live file system.
  I can construct no state in that shape that carries a wrong removal,
  because such a bind holds its own file system alive.
- **It keeps more than it removes in one state.**
  A workspace deleted from a folder that stands below a dataset's bare mount point,
  and shown through a bind to that folder,
  is kept while the record's line for the dataset is there:
  the record says a file system is mounted there and is not,
  and the pass cannot tell that from the workspace being away.
  That is the direction the rule has chosen everywhere else,
  and a person removes the line when nothing will be mounted there again.
- The way not taken for the fact:
  a new `WhyNotConfirmed` variant naming the bind mount point and the folder it leads into,
  at the cost of a new sentence,
  a new remedy and a new line in the README and the page.
  The existing fact says the same thing about the folder a person has to mount,
  and the round changed nothing else of the absence rule.
- The way not taken for the reader:
  choosing only the innermost mount of the file system that places a root,
  which loses the folder when a file system is mounted at two folders.
  Every placing mount is answered,
  and a control holds that
  (`a_bind_mount_whose_file_system_stands_at_two_folders_leads_into_both`).

### What it costs for one path

Measured on the rented machine,
as the round that answered the link's cost measured its own:
`strace --count` over a pass of each arm,
and the calls named one by one.

- A dry pass over **4,001 trees whose workspaces are not under a bind mount**
  made the same file system calls with both arms:
  112,195 `statx` calls each,
  of which 4,047 answered an error.
  So no path a bind mount does not stand above pays a call
  (`keep/the-cost-of-the-mend-measured.log`).
- Five rounds,
   the two arms alternating inside each round,
  over that same world,
  each pass timed (`keep/the-cost-of-the-mend-measured.log`):

  - round 1:
     593 ms on main,
     589 ms with the mend,
    a ratio of 0.9933;
  - round 2:
     645 ms and 597 ms,
    0.9256;
  - round 3:
     594 ms and 617 ms,
    1.0387;
  - round 4:
     599 ms and 599 ms,
    1.0000;
  - round 5:
     610 ms and 603 ms,
    0.9885.

  The mend's pass was **0.9256 to 1.0387 times** the pass on main,
  median 0.9933,
  and the arm on main's own spread against itself was 593 to 645 ms,
  which is 1.0877.
  So the cost is inside the machine's own round-to-round spread.
- **One path a bind mount stands above** costs 5 `statx` calls in a whole pass:
  216 against 211 over a base of one tree,
  with both arms answering the same about that tree so that they do the same
  work (`keep/the-cost-for-one-path-both-arms-answering-the-same.log`).
  The calls are named in `keep/the-calls-one-path-makes.log`:
  one resolution of the folder where the bind leads,
   which is three calls along `/data`,
  `/data/x` and `/data/x/y`
  and is kept for the rest of the process,
  and two `statx` calls with `STATX_ATTR_MOUNT_ROOT` for the folders above it.
- A pass over 4,001 trees where one tree's ledger names a workspace below the bind mount made 112,201 calls with the
  mend against 112,195 with main (`keep/the-final-machine-runs.log`),
  so the five calls are the whole of it and the 4,000 other trees pay none.

Not measured:
the mend's cost where a machine's table holds hundreds of bind mounts.
Every mount point that a walk passes over as mounted costs one lookup of its bytes in the map this round builds,
which is the same shape as the lookups the table's reading already answers,
and I measured no such machine.

## Step 5: the words

- `README.md`,
  the mount rule's passage:
  the bind mount has left "What it does not close",
  where the sentence said no fixture could build it and no line of the record matched it;
  "What an earlier pass left open is answered" now says what is closed
  (a path reached under another spelling through a bind mount is matched with the record by where the bind leads,
  and a bind of a folder the record names keeps the trees below it while that file system is away),
  what still answers as it did
  (a bind of a folder of a mounted file system,
  and a bind whose line no other mount of its file system places),
  and what the match costs.
- `doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md`:
  the third step of "What the pass does" carries the bind's fact and its file,
  the paragraph after the list says why the kernel's answer about a bind mount point is not enough and what the match
  costs,
  and the bullet of "What this does not cover" that said no fixture could build the state is now the two limits that
  remain.
- `src/lean_mounts.rs`,
  `src/lean_mounts/absence.rs` and `src/lean_mounts/where_a_bind_mount_leads.rs`:
  the module docs say what the fourth field is,
  why a bind mount's answer is not the kernel's answer,
  and that where a line's file system stands is what matches it.

## Step 6: the rented run after the mend

The same script as step 2,
with the binary of this branch at `db292457d0`:
`keep/the-final-machine-runs.log`,
first section,
and the state's world before the change's simplification:
`keep/step-6-the-state-with-the-mend-db292457d0.log`.

```text
idle trees:
```
 200 of 200 trees judged;
 removed 0 (0.00 GiB by disk blocks);
 partly removed 0 (0.00 GiB by disk blocks freed,
 what stayed is named);
 kept 200;
skipped 0

```text
why /home/ubuntu/world-4/base/0d/000000000199:
```
 kept,
 because its workspace /mnt/b/ws exists or cannot be shown to be gone:
 no entry answers at it,
 and a pass of this tool saw a file system mounted at /data and none is mounted there now,
 so a file system that is not mounted there answers as this does:
 mount it and run again,
or delete its line in the state file lean-mount-points if nothing will be mounted there again

```text
the tree whose ledger names the workspace below the bind:
```
still there

### The second control, on the machine

`keep/the-second-control-a-workspace-truly-gone-below-a-bind-mount.sh`:
the dataset **is** mounted at `/data`,
a folder of it is bound onto `/mnt/b`,
the workspace `/mnt/b/ws` was never made there,
and the record names `/data`.
The same 200-tree base,
with the two-hundredth tree's ledger naming `/mnt/b/ws`:

- with the binary of this branch:
  > cargo-shadow lean:
   removed tree /home/ubuntu/world-control-final/base/0d/000000000199 ...:
   its workspace /mnt/b/ws is gone;
   idle for 864000 s,
   longer than 604800 s;
  ...

  and `removed 1 ...; kept 199`
  (`keep/the-final-machine-runs.log`,
  second section);
- with the binary of `main`:
  the same removal and the same counts
  (`keep/the-final-machine-runs.log`,
  `keep/step-4-the-second-control-on-main-37170653dd.log`).

## What was run

On the workstation,
each in its own `systemd-run --user --scope --slice=agent-work.slice` with `CPUQuota`,
 `MemoryMax`,
`TasksMax` and `IOWeight`:

- `mise run //package/cargo-shadow/cli:build` (release,
  twice),
- `mise run //package/cargo-shadow/cli:lint` (`cargo check`),
- `mise run //package/cargo-shadow/cli:test` (`cargo nextest run --release`),
- `mise run //package/cargo-shadow/cli:lint:clippy`,
- the filtered `cargo nextest run` runs whose tests are named in step 3,
- `mise exec -- monochromatic-lint` on every Markdown file this round touched,
- `pandoc --from=gfm --to=html5` on the same files,
  read once.

The suite's totals and the names of its tests are in "The checks" below.

On the rented machine:
`cargo` ran none;
the four scripts above ran,
and two binaries built on the workstation ran under them
(`0.1.5-alpha.30` from `37170653dd` and the same version from this branch,
which is the version the crate still carries).

The branch was scanned before every push after the first
(`mise exec -- node package/mvm/cli/src/scan-a-branch.ts --base origin/main --backend ovh`,
`keep/the-branch-scans.log`),
and the first push was made by the commit that carried no machine's label,
without the scan having run first:
that is this round's lapse,
and it is in "What was not verified" below.

## What was not verified, what the brief did not decide, and what was not run

Not verified:

- that a real pass of this account ever meets the state:
  the state was built on a rented machine rather than waited for;
- a bind mount made by `/etc/fstab` at boot with `x-systemd.requires-mounts-for` or without it:
  the bind was made by hand with `mount --bind`;
- a bind of a *file* rather than of a folder;
- a bind made with `mount --bind --no-canonicalize`,
  and one whose source is reached through a symbolic link;
- what a pass does when the folder a bind leads into is itself a mount point of a live file system:
  the walk passes it over,
  which is what the control with the dataset mounted exercises,
  but no machine state was built with three file systems in one chain;
- the mend on a kernel that does not report `STATX_ATTR_MOUNT_ROOT`:
  both kernels here report it,
  and the mend adds no such dependency of its own;
- a machine whose table holds hundreds of bind mounts,
  for the cost.

Chosen by this round,
 where the brief did not decide,
with the way not taken:

- the fact is one the rule already had (`APassSawItMounted`,
   `ARegisterNamesIt`,
  or the table's own answer) rather than a new variant naming the bind,
  which would have needed a new sentence and a new remedy;
- every mount of a file system that places a bind's root is answered,
  rather than only the innermost,
  which loses a folder when a file system is mounted twice;
- the state's own constructor (`from_the_text_of_the_mount_table`) is in the shipped build,
  because a control may not write `/proc/self/mountinfo` and the state has to be built from the table's text;
  the alternative was a test-only switch beside the table,
  which is a second way of reading the same field.

Not run:

- no release,
   no publish,
  no workflow;
- no editor;
- no unit,
   container or guest of this account started,
  stopped or removed;
- nothing on this workstation mounted,
   no ZFS command,
  no `sudo` on the workstation;
- the account's own build folders were never read by a pass of this round.

The round's two lapses:

- the commit `e666c47824` was pushed by the automatic push before the branch's scan was run.
  The branch held no label of a machine and no address at that commit:
  the scan run after it answered `nothing of a refusing class`;
- the commit `db292457d0` carried `Closes #6843` although the issue's "Done means" did not yet hold on the branch,
  because the words and the rented run came after it.
  The line is in the history;
  this page is the correction,
  and the commit that ends this round carries `Closes #6843` only because every sentence holds at it.

No machine of this round's prefix stands:
the listing answered `no VM begins this round's prefix` after the destroy,
and again before this page's last sentence was written.
No process,
 unit,
container or guest this round started is left:
`ps` shows no process of this round's scripts,
`systemctl --user list-units` shows no unit of it,
and `mvm list --prefix vl-` answered the empty listing above.

## The checks

Run in the worktree on the tree that merged `origin/main` at `8a3e7841be`,
which is commit `419a56e5d3`,
each in its own `systemd-run --user --scope --slice=agent-work.slice`:

- `mise run //package/cargo-shadow/cli:lint`,
  which is `cargo check`:
  status 0;
- `mise run //package/cargo-shadow/cli:lint:clippy`,
  which is `cargo clippy --release --all-targets -- --deny warnings`:
  status 0;
- `mise run //package/cargo-shadow/cli:test` (`cargo nextest run --release`):
  `1405 tests run: 1405 passed, 28 skipped`,
  status 0.

Whole output:
`keep/the-check-clippy-and-whole-suite-on-the-merged-tree.log`.

An earlier run of the same three on the tree before that merge is
`keep/the-clippy-and-the-whole-suite-after-the-merge-of-the-words.log`:
the suite answered `1405 tests run: 1405 passed, 28 skipped` (status 0),
and clippy answered status 101 with one finding this round then mended,
`` `folder` shadows a previous, unrelated binding ``,
which was the name a local of the new arm reused:
the arm now destructures `named_folder`,
and the run on the merged tree is the one that answers 0.

The names of the tests this round added and of the two guards,
read from the suite's own output:
`lean_mounts::lean_mounts_tests::a_workspace_reached_through_a_bind_mount_of_a_folder_a_pass_saw_mounted_is_kept`,
`lean_mounts::lean_mounts_tests::a_workspace_reached_through_a_bind_mount_of_a_folder_mounted_now_is_still_gone`,
`lean_mounts::lean_mounts_tests::the_base_a_pass_reaches_through_a_bind_mount_of_a_folder_a_pass_saw_mounted_is_kept`,
`lean_idle_trees::lean_idle_trees_tests::a_tree_whose_workspace_is_reached_through_a_bind_mount_of_an_away_dataset_is_kept`,
`lean_idle_trees::lean_idle_trees_tests::a_tree_whose_workspace_is_reached_through_a_bind_mount_of_a_mounted_dataset_is_still_removed`,
and the eight of `lean_mounts::where_a_bind_mount_leads::where_a_bind_mount_leads_tests`.

The Markdown this round touched was linted with `mise exec -- monochromatic-lint`:
`README.md` has no finding in the passages this round wrote,
`doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md` has none at all,
and this page has none at all
(`keep/the-markdown-lint-of-the-readme.log`,
`keep/the-markdown-lint-of-the-three-files.log`).
Each of the three was rendered with `pandoc --from=gfm --to=html5` and read once.

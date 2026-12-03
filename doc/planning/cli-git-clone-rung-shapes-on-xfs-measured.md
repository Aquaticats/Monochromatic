# The clone rung's shapes measured on XFS with reflink

## Status

Measured 2026-12-01 in one rented `mvm` machine on OVHcloud (`c3-16-flex`),
which the round created,
used and destroyed through `mvm`:
the destroy's own last line reads `'ve-r1' is destroyed and nothing of it is left`,
and a listing of the round's own prefix answers `no VM begins this round's prefix`.
**Unapproved and non-final**:
only the owner declares completion.
The round changed no limit,
added no filesystem kind and changed no line of source:
`package/git-policy/cli/SPEC.md` gained one clause naming this page,
and nothing else of it moved.
It ran no whole container gate,
no mutation campaign and no release,
by `doc/decision/wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md`.

The branch is `docs/git-policy-cli-issue-6837-the-clone-rung-is-measured-against-gits-own-checkout-on-xfs-with-reflink`,
made from `main` at `2fd6822187` and carrying `main`'s `4a1a930181` merged in before the measurement.
It answers issue 6837.

## The question

The clone rung of the cheap-worktree ladder is tried on XFS,
because `may_clone` admits XFS through its own probe of the file system (`is_xfs`,
`package/git-policy/cli/src/native/subvolume/fs_kind.rs`),
while every limit of the rung reads `FilesystemKind`,
which has `Btrfs`,
`Overlayfs`,
`Zfs` and `Other`.
So an XFS source is `Other` and takes the limits measured on ZFS:
the whole-tree limit of 762,000,000 bytes and the mean edge of 2,600 bytes a file,
the two values of `package/git-policy/cli/src/native/worktree/worktree_clone_rung_limits.rs`.

The project decided that for a file system nobody measured:
`doc/decision/cli-git-clone-rung-partial-clone-of-a-dirty-source.md`,
under "No size rule on btrfs",
records the choice "Clone as main does on btrfs;
keep the rule on ZFS and on filesystems nobody measured."
What is missing is the measurement that would let XFS have limits of its own.
This page is that measurement,
and it changes no limit.

## The method, and where this round departs from it

The method is the one `doc/planning/cli-git-clone-rung-dirty-shapes-on-btrfs-measured.md` used,
read whole before anything was measured.
That page's method,
in its own terms:

- the shapes are this repository's tree with three tracked files rewritten and three files nobody tracks,
  ten thousand files of 2,600 bytes and ten thousand of 26,000 bytes with the same changes,
  twenty files of 8,000,000 bytes with one file nobody tracks,
  and the same twenty files with no change at all;
- the arms are the shipped wrapper,
  a measurement copy whose only difference is the whole-tree constant set to zero,
  an identical-binary control of that copy under another name,
  and the machine's own Git through a search path that holds no wrapper;
- the arms alternate in a Williams square of four:
  every arm takes each of the four positions once per block of four rounds and follows each other arm once,
  a warm-up round precedes each shape's counted rounds,
  two blocks are counted,
  and a third block runs only when the identical pair's median wall ratio falls outside 0.90 to 1.10,
  300 ms and a fresh branch name separating the arms of a round;
- every number is the arm's wall time over Git's own checkout's wall time in the same round,
  reported as a median with its range over the pooled counted rounds and the count of rounds at or below 1.0;
- the identical pair's per-round spread is the round's noise floor;
- outside the timed window every worktree is verified:
  `git status --porcelain` empty,
  and a `diff --recursive` against the Git arm's worktree of the same round empty,
  with each wrapper arm's own add record naming the route it took.

This round departs from that page in three places,
each for a reason the measurement gives:

1. The `usual` fixture is built from an archive of this round's tracked files pushed into the machine,
   not from a clone of the repository at GitHub.
   A clone is shallow,
   and a shallow source is one the clone rung declines as unproven:
   measured 2026-12-01 on that machine,
   the arm's own record reads `unproven: the object database has a layout the reader does not know`,
   which is the `.git/shallow` file `objects_are_replaced` refuses,
   in `package/git-policy/cli/src/native/repo_read/repo_read_odb.rs`.
   The cost of the archive is that the fixture holds the round's tracked tree with no history behind it,
   where the Btrfs page's fixture came from a checkout with its history.
2. A second measurement stands beside the square,
   and outside it:
   plain Git against plain Git with `-c checkout.workers=0` in front of the subcommand,
   in alternating order over six rounds per shape.
   The reason is measured and not supposed:
   the wrapper's own Git's checkout runs with that option,
   read in `package/git-policy/cli/src/native/worktree/checkout_workers.rs`,
   the Git arm does not,
   and on this machine the option alone is worth 0.29 and 0.40 of the Git arm's time.
   Without it the page could not say which side of a ratio is the clone and which is the checkout.
3. The spread on unchanged input was measured first,
   on the clean twin,
   before any shape's counted rounds:
   the harness's own first run on this machine is that shape,
   and it is named under "The spread on unchanged input".

Everything else,
the shapes,
the arms,
the square,
the stopping rule,
the warm-up round and the verification,
is that page's method unchanged.

## The machine and the file system

One machine,
`ve-r1`,
a `c3-16-flex` of 8 vCPUs and 16 GiB of memory,
made prepared and built through `mise run //package/git-policy/cli:native:rented:check -- ve-r1`.
The guest is Ubuntu 24.04 on kernel `6.8.0-136-generic`,
with the Git the preparation builds (2.56.1),
`mkfs.xfs` 6.6.0 from `xfsprogs` 6.6.0-1ubuntu2.1,
rustc and cargo 1.102.0-nightly,
and `cargo-nextest` 0.9.152.

The file system is one 16 GiB sparse file the round made on that machine's own root,
`/home/ubuntu/xfs-measure/shapes.img`,
formatted `mkfs.xfs -f -L xfs-shapes -m reflink=1`,
and mounted with `mount --options=loop` at `/home/ubuntu/xfs-measure/shapes`:

- `xfs_info` on the mount reads `reflink=1 crc=1 finobt=1 sparse=1 rmapbt=1 bigtime=1 inobtcount=1`,
  `bsize=4096`,
  `agcount=4`,
  `sectsz=512`,
  and an internal log of 16,384 blocks;
- the kernel's own mount line is `/dev/loop1` on `/home/ubuntu/xfs-measure/shapes`,
  type `xfs`,
  with the options `rw,relatime,attr2,inode64,logbufs=8,logbsize=32k,noquota`;
- reflink was proven before any fixture was made:
  `cp --reflink=always` of a 28,672-byte file wrote a second inode,
  and `filefrag -v` reports the copy's one extent `last,shared,eof`,
  with `Filesystem type is: 58465342` (the XFS magic);
- what backs the image is the machine's own root,
  `/dev/sda1` formatted `ext4` with `rw,relatime,discard,errors=remount-ro,commit=30`;
- every fixture,
  every arm's destination and the harness's own records sit on this one file system,
  so a clone's reflink and a worktree's destination stay inside one clone domain,
  and 14,404,014,080 bytes of the image were free before the first shape and 14,396,284,928 after the last.

Nothing of this ran on the workstation:
no image,
no loop device,
no mount and no `mkfs` was made there.

## The shapes and their fixtures

Each shape is a Git repository on that file system,
made once and measured by every arm of every round without being rebuilt:

- `usual`,
  this round's tracked tree:
  33,452 paths and 867,146,588 bytes recorded by the fixture's index,
  with three tracked files rewritten (one from each third of its text files,
  each with a line appended) and three files nobody tracks.
  The `filter=lfs` lines of the fixture's `.gitattributes` are removed before it is staged,
  as the Btrfs page's fixture did,
  so every byte is a byte the clone copies:
  the repository holds 1,578 files behind `filter=lfs`,
  counted with `git lfs ls-files` in this round's worktree on 2026-12-01,
  the fixture holds no LFS pointer in its working tree,
  and it sits 105,146,588 bytes above the 762,000,000-byte whole-tree limit.
  34 of the repository's tracked paths match its own ignore rules and are added with `--force`,
  which a plain `git add --all` would have skipped;
- `small2600`:
  10,001 paths and 26,000,028 bytes,
  ten flat directories of a thousand files of 2,600 bytes plus the 28-byte anchor,
  three rewrites and three files nobody tracks;
- `small26000`:
  the same shape with 26,000 bytes a file,
  260,000,028 bytes;
- `soak`:
  twenty random files of 8,000,000 bytes,
  160,000,000 bytes,
  and one file nobody tracks;
- `soak-clean`:
  the same twenty files with no change of any kind.

The state of each source is held fixed over all its rounds and settled before the first:
`sync --file-system`,
a pause of 1.7 s,
and `git update-index --really-refresh`.
A run whose source shows any other number of changed or untracked paths stops before its first round,
and none did.

## The arms and the binaries

Both binaries are release builds of the pushed tree in the machine,
made with `cargo build --release --locked --offline --jobs 8 --bin monochromatic-git-policy-cli`:

- `wrapper`,
  the shipped wrapper,
  no file changed,
  sha256 `6649cab7eb357ba1b4fb52f9ac6e1d450b75cd22307a0bb0865ee92c6966fc27`;
- `clone`,
  a measurement copy whose only difference is one line,
  `THE_FEWEST_TRACKED_BYTES_THAT_KEEP_THE_CLONE_RUNG` set from `762_000_000` to `0`,
  so the clone rung serves the dirty shapes the shipped limit would decline,
  sha256 `2cc8929cc5a4c39ef10b08ae12ce911d25cf35fab22002db43bc5ac16b2f6dd0`;
- `clone-control`,
  the same bytes as `clone` under another name,
  the identical-binary control,
  same sha256;
- `plain`,
  the machine's `/usr/bin/git` (2.56.1) through a search path that holds no wrapper.

The lowered line is edited in the machine's own copy of the pushed source and put back at once,
and the build's log prints the line before and after:
`keep/binaries-built-in-the-machine.log` (scratch,
deleted a day after its last change;
the page takes from it the two sha256 values,
the two cargo lines' lengths and the versions).
No file of the worktree changed for it.

Each arm runs the same words a person types,
`git worktree add --quiet -b <branch> <destination>`,
with its own search path first:
the shipped wrapper's folder,
the clone copy's,
the control's,
or a folder that holds only Git.

## The spread on unchanged input, measured first

The round's unchanged input is the identical pair:
two names for one binary,
so a ratio between them can only be the measurement's own movement.
It was measured before any shape's counted rounds,
on the clean twin,
in the harness's first run against this file system (`measure-xfs-soak-clean-20261201T183530.json`,
scratch,
deleted a day after its last change;
the page takes from it the four counted rounds,
the pair's spread and the arms' medians):

- the pair's per-round ratio read a median of 0.975 over four rounds (0.948 to 1.072);
- the clone arm read 0.220 of the Git arm (0.203 to 0.243) and the Git arm 124.4 ms.

Every shape's own pair spread,
measured in its counted rounds,
is reported with its figures below.
The rule the figures obey is the Btrfs page's:
a difference smaller than the pair's spread on that shape is noise and is not a finding,
and a pair median inside 0.90 to 1.10 is what lets a shape stop after two blocks.
Every shape's pair median lay inside that band,
so no shape took a third block.

## The shapes, ratio by ratio

Every ratio is the arm's wall time over the Git arm's wall time in the same round,
median with its range over the counted rounds,
and the count of rounds at or below 1.0.
The figures are read out of the harness's own records (`keep/run-2-records/measure-xfs-<shape>-<run>.json`,
scratch,
deleted a day after its last change;
the page takes every number,
range,
route and verification line in this section from them).

### Twenty files of 8,000,000 bytes, nothing changed (`soak-clean`)

160,000,000 bytes,
8 counted rounds:

- `clone` 26.3 ms,
  **0.208 of the Git arm** (0.177 to 0.385),
  at or below 1.0 in 8 of 8,
  route `clones`;
- the shipped `wrapper` 26.4 ms,
  **0.202** (0.185 to 0.217),
  8 of 8,
  route `clones`;
- its identical control 25.7 ms,
  0.203 (0.176 to 0.230),
  8 of 8;
- the Git arm 127.9 ms.

The pair's median is 1.019 (0.882 to 2.013).
The clone over the shipped wrapper is 0.999 in the median (0.960 to 1.943),
which is the same arm within the spread:
nothing separates them on this shape.

### The same twenty files with one untracked file (`soak`)

160,000,000 bytes,
8 counted rounds:

- `clone` 31.2 ms,
  **0.251 of the Git arm** (0.239 to 0.268),
  8 of 8,
  route `a partial clone`;
- the shipped `wrapper` 31.3 ms,
  **0.253** (0.244 to 0.267),
  8 of 8,
  route `a partial clone`;
- its identical control 31.1 ms,
  0.250 (0.248 to 0.257),
  8 of 8;
- the Git arm 123.8 ms.

The pair's median is 1.003 (0.938 to 1.077),
and the clone over the shipped wrapper is 1.001 in the median (0.927 to 1.069):
the same arm in practice.

### 10,001 files of 2,600 bytes, three changed paths (`small2600`)

26,000,028 bytes,
8 counted rounds:

- `clone` 368.6 ms,
  **0.630 of the Git arm** (0.614 to 0.692),
  8 of 8,
  route `a partial clone`;
- the shipped `wrapper` 239.1 ms,
  **0.416** (0.365 to 0.446),
  8 of 8,
  route `Git's checkout`;
- its identical control 366.3 ms,
  0.643 (0.580 to 0.685),
  8 of 8;
- the Git arm 579.9 ms.

The pair's median is 0.998 (0.913 to 1.164).
The clone over the shipped wrapper is **1.521** in the median (1.404 to 1.805),
above 1.0 in every counted round:
here the shipped wrapper's own Git's checkout is the quicker arm,
and two identical binaries cannot be separated beyond the pair's own spread.

### 10,001 files of 26,000 bytes, three changed paths (`small26000`)

260,000,028 bytes,
8 counted rounds:

- `clone` 351.7 ms,
  **0.450 of the Git arm** (0.421 to 0.492),
  8 of 8,
  route `a partial clone`;
- the shipped `wrapper` 270.6 ms,
  **0.337** (0.323 to 0.393),
  8 of 8,
  route `Git's checkout`;
- its identical control 349.9 ms,
  0.448 (0.396 to 0.480),
  8 of 8;
- the Git arm 790.1 ms.

The pair's median is 1.000 (0.938 to 1.221),
and the clone over the shipped wrapper is **1.335** in the median (1.238 to 1.390),
above 1.0 in every counted round.

### This repository's tree, three changed paths (`usual`)

33,452 paths,
867,146,588 bytes,
8 counted rounds:

- `clone` 1,583.7 ms,
  **0.375 of the Git arm** (0.343 to 0.508),
  8 of 8,
  route `a partial clone`;
- the shipped `wrapper` 1,553.9 ms,
  **0.362** (0.324 to 0.382),
  8 of 8,
  route `a partial clone`,
  which is the rung's clone above the limit;
- its identical control 1,542.2 ms,
  0.365 (0.335 to 0.372),
  8 of 8;
- the Git arm 4,256.7 ms.

The pair's median is 1.024 (0.986 to 1.411),
and the clone over the shipped wrapper is 1.037 in the median (0.971 to 1.413),
which is the same arm within the spread.

### The step split on this repository's tree

The add records of the two clone routes,
medians over the eight counted rounds,
`usual` first and `small2600` second;
`wrapper` is the shipped wrapper's record and `clone` the measurement copy's:

- `usual`,
  where both clone:
  `cloneEntries` 604.2 ms and 636.1 ms,
  `partClassify` 161.7 and 161.0,
  `git ls-files` 113.4 and 114.3,
  `git check-attr` 79.1 and 81.7,
  `git status` 66.8 and 68.5,
  `cloneIndex` 60.4 and 58.4,
  `git ls-tree` 56.3 and 54.3,
  `checkSource` 54.6 and 61.8,
  `conversionBesideTheClone` 55.7 and 57.9,
  `git check-ignore` 53.0 and 52.5,
  against a whole add of 1,542.3 ms and 1,572.7 ms and a Git arm of 4,256.7 ms;
- `small2600`,
  where the wrapper declines and the copy clones:
  the wrapper's whole add 234.1 ms holds `gitAdd` 164.5 ms,
  `copyIgnored` 18.3 and `git ls-files` 14.2;
  the clone copy's 362.8 ms holds `git ls-tree` 122.6 ms,
  `cloneEntries` 76.9,
  `partClassify` 40.4,
  `cloneIndex` 28.2 and `git ls-files` 14.4,
  which is the rung's fence reads costing what they cost whatever the tree holds.

## The shape that shows the harness can move

The clean twin is that shape.
The Btrfs page shows it moving (0.24 of Git's own checkout there),
and on this machine it read 0.208 (0.177 to 0.385),
8 of 8 rounds at or below 1.0,
against a pair whose per-round spread is 0.882 to 2.013 and whose median is 1.019.
A 4.8-fold difference with every round on the same side of parity,
where two identical binaries cannot separate at all,
is the harness showing a difference it can see.
The same holds on every other shape:
0.251,
0.630,
0.450 and 0.375,
each with 8 of 8 rounds at or below 1.0,
so no shape's verdict rests on a single round.

## What the Git arm is not

The Btrfs page's Git arm is a person's own `git worktree add` with nothing in front of it,
and this round's Git arm is the same.
The shipped wrapper's own Git's checkout is not that command:
it runs with `-c checkout.workers=0` in front of the subcommand,
which is Git's parallel checkout (`package/git-policy/cli/src/native/worktree/checkout_workers.rs`:
Git's default is one worker,
0 is one worker per logical CPU).

On this machine that one option is the difference between the two declines,
measured outside the square over six rounds per shape,
each round one arm in each order,
from `mechanism-xfs-small2600-20261201T191546.json` and `mechanism-xfs-usual-20261201T191558.json` (scratch,
deleted a day after its last change;
the page takes the two ratios,
their ranges and the two medians from them):

- `small2600`:
  167.7 ms with the option against 567.8 ms without,
  **0.292** (0.273 to 0.312),
  six of six rounds;
- `usual`:
  1,754.1 ms against 4,276.8 ms,
  **0.404** (0.386 to 0.431),
  six of six rounds.

So on XFS the shipped wrapper's decline is quicker than the Git arm because Git's own parallel checkout is quicker,
not because the wrapper does less work.
The two small trees are the shapes where that matters,
and it is why the clone loses to the shipped wrapper there while winning against the Git arm.

## Shape by shape: wins, loses or cannot be told

Against the Git arm,
the clone wins on every shape measured,
and the difference is outside the pair's spread on every one of them:

- `soak-clean` 0.208 (0.177 to 0.385),
  8 of 8;
- `soak` 0.251 (0.239 to 0.268),
  8 of 8;
- `small2600` 0.630 (0.614 to 0.692),
  8 of 8;
- `small26000` 0.450 (0.421 to 0.492),
  8 of 8;
- `usual` 0.375 (0.343 to 0.508),
  8 of 8.

Against the arm a person actually gets when the limit declines,
the shipped wrapper,
the answer divides:

- `small2600`:
  the clone **loses** at 1.521 (1.404 to 1.805),
  above 1.0 in every counted round,
  where the pair's own spread is 0.913 to 1.164;
- `small26000`:
  the clone **loses** at 1.335 (1.238 to 1.390),
  above 1.0 in every counted round,
  where the pair's spread is 0.938 to 1.221;
- `usual`:
  **cannot be told** at 1.037 (0.971 to 1.413),
  and here the shipped wrapper clones as well,
  so the two arms are the same route;
- `soak`:
  **cannot be told** at 1.001 (0.927 to 1.069),
  and both arms clone;
- `soak-clean`:
  **cannot be told** at 0.999 (0.960 to 1.943),
  and both arms clone.

## What a loop-backed image leaves unshown

### The layer under the file system

The image is one file on the machine's own `ext4` root,
so every write of every arm goes through the loop device and through `ext4` before it reaches the provider's disk.
Absolute times carry that layer.
Every ratio does not in the same way,
because both arms of a round pay it,
but a file system whose log sits on a real device may divide the arms differently.

### Free space behaviour

The image is fixed at 16 GiB and mounted without discard,
so the file system never hands blocks back to the device and never meets a device that is filling.
A real volume's allocation,
and the fragmentation a round of clones and removals leaves behind,
is not measured.

### One XFS configuration

The image was made once,
fresh,
with its default geometry plus `reflink=1`,
and mounted with the kernel's defaults.
`discard`,
a different `sunit`/`swidth`,
another allocation-group count,
a larger or smaller volume and a second mount all lie outside this page.

### One machine size

8 vCPUs and 16 GiB of memory hold much of these fixtures in the page cache,
and Git's parallel checkout is one worker per logical CPU,
so the two declines are the arms most likely to move on a smaller machine.
A four-vCPU machine would give a different reading of the same shapes.

### CPU frequency and neighbour load

The machine's steal time and its processor's frequency were not read,
and the arms alternate rather than waiting for a quiet machine,
so a round's absolute times can move with the host;
the pair's spread is what the page measures that movement with.

## What the measurement would support for XFS

A statement,
and not a change:

### The ground of the whole-tree limit does not hold against Git's own checkout

The limit's provenance is that a clone of a small dirty tree costs more than Git's write of it,
measured on ZFS at 1.30 and 1.32 for 26 MB and 260 MB (`worktree_clone_rung_limits.rs`,
`THE_FEWEST_TRACKED_BYTES_THAT_KEEP_THE_CLONE_RUNG`).
On this XFS the same two shapes cloned at 0.630 (0.614 to 0.692) and 0.450 (0.421 to 0.492) of that write,
8 of 8 rounds each,
and the largest shape at 0.375,
which is what the Btrfs page measured there (0.73,
0.55,
0.41).
So a later round could drop the whole-tree rule on XFS on the same ground the Btrfs round used.

### But dropping it would make two shapes slower for a person on this machine

The shipped wrapper's decline on XFS is Git's own checkout with parallel checkout,
and on 26 MB and 260 MB that is quicker than the clone by 1.521 and 1.335.
A limit is not a cost here;
it is the faster route,
and only because of Git's parallel checkout,
which is a different ground from the one the limit was pinned on.

### Nothing would move the mean edge of a clean source

The clean shape measured holds twenty files averaging 8,000,000 bytes and clones at 0.208.
No clean XFS tree of small files was measured,
so the 2,600-byte-a-file edge this file system takes from ZFS is neither supported nor refused here.

### The changed-file cut was not measured either

Every shape has three changed paths or none,
far below a quarter of any of these trees,
so nothing here says where the cut should sit on XFS.

What a later round would need to pin a limit of XFS's own is a new measurement,
whose arms are the clone and the shipped wrapper's decline,
on a bracket of sizes around where they cross,
with the parallel checkout either in both arms or in neither.
This page does not make that measurement and does not choose.

## What was done, what was checked, by whom, and what is open

Done by one round on the branch named at its head,
by the method above,
with every run a real invocation on that machine:

- the file system's own facts,
  printed by the script that made it;
- five shapes,
  each one warm-up round and two counted blocks of four rounds,
  with the Williams square alternating the arms;
- the pair's spread on unchanged input first,
  and every shape's own pair spread beside its figures;
- the mechanism measurement of Git's parallel checkout on two shapes;
- the verification of every round's worktrees,
  and the routes every wrapper arm recorded.

Checked:
every arm of every counted round exited 0,
every worktree's `git status --porcelain` was empty,
every `diff --recursive` against the Git arm's worktree was empty,
every wrapper arm's record named the route this page states,
and each shape's pair median lay inside 0.90 to 1.10.
The round's own check,
clippy and two filtered test runs were made on that machine against the branch's tree,
by the package's own tasks:
clippy exited 0,
the first test run passed 14 of the 15 controls it reached and failed the one control that asks for a ZFS fixture root,
`subvolume::fs_kind::tests::zfs_a_real_mount_answers_with_its_kind`,
which the package's guide lists as one a machine with no ZFS pool cannot run,
and the second,
with that control left out,
ran 18 controls and passed all 18.
After `main` was merged into the branch again the same three ran on a second machine of the round's prefix,
against the merged tree:
the check exited 0 (`Finished` in 1m 56s,
5,791 MiB) and clippy exited 0 (`Finished` in 1m 31s,
6,027 MiB),
and the filtered test run started 18 controls and passed all 18.

Also found,
and not the subject of this page:

### A shallow source is declined as unproven

The first `usual` fixture was a shallow clone of the repository,
and both clone arms recorded `unproven: the object database has a layout the reader does not know` for it,
which is the `.git/shallow` file the reader refuses.
The fixture was rebuilt from an archive and the decline disappeared.
That is the crate's own rule and no defect,
and it is worth a line in the page that reads the rung's refusals;

### The usual fixture's index

Building it from a clone left 240 MB of LFS pointers in the index (626,958,618 bytes rather than 867,146,588),
below the limit the shape is meant to sit above,
and `git add --all` skips such a path until `--renormalize` re-hashes it.
The fixture this page measured holds the bytes.

Open,
for the owner and for a later round:

- whether XFS takes no whole-tree rule,
  as Btrfs does,
  or keeps one for the reason this page measured (the shipped decline is quicker on small trees),
  which would be a limit for a different ground;
- whether the arm the limits are judged against should be Git's own checkout with the wrapper's own configuration,
  since that is what a declined add actually runs;
- overlayfs,
  which no round has measured and which takes the same edges XFS does;
- a second XFS configuration,
  a real volume,
  and a smaller machine,
  for each of which this page's "What a loop-backed image leaves unshown" says what is missing;
- a review of this page by another vendor,
  which this round did not have.

## Where the numbers come from

Every number in this page is read out of the harness's own records,
kept with the round (scratch:
the folder is deleted a day after its last change,
and the page carries what it takes):

- `keep/xfs-filesystem-made-2026-12-01.log`:
  the kernel,
  the tools,
  the image's size and `mkfs` options,
  the mount line,
  what backs the image and the reflink proof.
  The page takes those facts and no number that is not repeated in it;
- `keep/binaries-built-in-the-machine.log`:
  the two cargo lines,
  the three sha256 values and the versions;
- `keep/fixture-usual.log`,
  `keep/fixture-small2600.log`,
  `keep/fixture-small26000.log`,
  `keep/fixture-soak.log`,
  `keep/fixture-soak-clean.log`:
  each fixture's paths,
  bytes,
  changed paths and untracked files;
- `keep/measure-run-2-<shape>.log` and `keep/run-2-records/measure-xfs-<shape>-<run>.json`:
  every arm's wall time per round,
  the ratios,
  the pair's spread,
  the routes,
  the step split and the verification lines;
- `keep/mechanism-run-2-<shape>.log` and `keep/run-2-records/mechanism-xfs-<shape>-<run>.json`:
  the two ratios of Git's parallel checkout and their ranges;
- `keep/run-2-records/measure-xfs-soak-clean-20261201T183530.json`:
  the first run,
  which measured the spread on unchanged input before any shape's counted rounds;
- `keep/measure-run-1-*.log`:
  the round's first runs,
  which this page does not quote:
  the `usual` one is the shallow fixture the clone rung refused,
  and one clean-twin run lost four rounds to a branch name an earlier run had left behind.

## What the deciding comparison measured afterwards, 2026-12-02

Recorded 2026-12-02T07:40:00-05:00.
Every ratio on this page is the clone's time over **plain Git**,
with no wrapper and no option of the wrapper's.
The project's owner decided on 2026-12-02 that a limit is judged by the ratio to **the checkout a declined add runs**
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The run a clone limit is judged against"),
which is Git with the wrapper's own `-c checkout.workers=0` and so checks out in parallel,
with the ratio to plain Git reported beside it.
The round of issue 6885 made that measurement on a rented `c3-16-flex` machine,
on XFS,
btrfs and ZFS,
and its page is `doc/planning/cli-git-clone-rung-limits-judged-by-the-declined-adds-checkout-measured.md`.

On XFS the same shapes read,
clone over the deciding checkout first and over plain Git second
(median,
range,
counted rounds at or below 1.0):

- 10,002 paths of 26,002,607 bytes with three changed paths:
  **2.486** (2.121 to 2.928),
  0 of 8,
  and 0.943 (0.855 to 1.050),
  6 of 8;
- the same with 260,026,007 bytes:
  **2.060** (1.791 to 2.260),
  0 of 8,
  and 0.556 (0.526 to 0.599),
  8 of 8;
- this repository's tree,
  33,994 paths and 878,333,266 bytes,
  with three changed paths:
  **0.910** (0.849 to 0.960),
  8 of 8,
  and 0.356 (0.351 to 0.395),
  8 of 8;
- the clean 2,600-byte shape:
  **2.119** (1.748 to 2.552),
  0 of 8,
  and 0.767 (0.734 to 0.929),
  8 of 8;
- a clean tree of 10,002 paths averaging 26,000 bytes a file:
  **1.773** (1.589 to 2.068),
  0 of 8,
  and 0.522 (0.468 to 0.596),
  8 of 8.

That answers the question this page leaves open under "What the measurement would support for XFS"
("whether the arm the limits are judged against should be Git's own checkout with the wrapper's own configuration,
since that is what a declined add actually runs"):
it is,
and the answer moves two limits.
The whole-tree size does not move,
because the shapes below 762,000,000 bytes lose on both comparisons and the one
above it wins on both,
so the bracket the pin sits in is the same.
The mean edge and the changed-path cut do move,
because on the deciding comparison plain Git's parity at 6,000 changed
paths and at 26 KB a file is a loss,
and the values which rested on that parity are now pinned above the losses
(the source holds each value with its measurement).
For the cut that round measured this repository's tree at 250,
500,
1,000,
2,000 and 4,249 changed paths on XFS
(1.028,
1.089,
1.151,
1.223 and 1.236 of the deciding checkout) and on ZFS
(0.717,
0.923,
0.880,
0.956 and 0.936),
so XFS takes a hundredth of the tracked paths with a floor of 500,
and ZFS keeps the quarter it stood at before the round,
whose own measurement ran only up to 4,249 changed paths,
an eighth of that tree,
with the span from 4,250 to 8,498 unmeasured;
the cut is now per filesystem,
as the mean edge already was.
The page's other open point,
whether XFS takes a whole-tree rule or none,
keeps its answer:
it takes one,
and on the deciding comparison the rule's ground is stronger than this page could show,
because the copy loses by 2.1 to 2.5 times where plain Git showed only 1.3.

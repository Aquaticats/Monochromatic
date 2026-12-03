# The clone rung's limits judged by the checkout a declined add runs, measured

## Status

Measured 2026-12-02 in one rented `mvm` machine on OVHcloud (`c3-16-flex`),
which the round created,
used and destroyed through `mvm`;
no machine of the round's prefix stands.
**Unapproved and non-final**:
only the owner declares completion.
The round answers issue 6885.
Its branch is
`fix/git-policy-cli-issue-6885-the-clone-rungs-limits-are-judged-by-the-checkout-a-declined-add-runs-with-plain-git-reported-beside-it`,
made from `main` at `f2e05db225`.

It changed two of the three limits and left the third where it was,
each with the measurement beside it in
`package/git-policy/cli/src/native/worktree/worktree_clone_rung_limits.rs`,
and it changed no other rule:
the rung's fence,
its index and its routes are as they were.

## The question

Issue 6885:
the limits that decide when a worktree add is made as a file-system clone and when Git checks the files out
were judged against the machine's plain Git.
The project's owner decided on 2026-12-02
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The run a clone limit is judged against") that every limit is judged by the ratio to
**the checkout a declined add runs**,
and that the ratio to plain Git is reported beside it.
The words:

> Both,
> and the wrapper shouldn't look to the user as if the op didn't succeed,
> the wrapper should say what it did and still successfully do what the user asked.

So a limit's value moves when the deciding ratio says the copy is slower where the rule clones,
or quicker where the
rule declines,
and it stays when the deciding ratio agrees with it.
Every value here is a ratio of wall time,
median with its range over the counted rounds and the count of rounds at or
below 1.0,
as the two pages before this one report theirs.

## The deciding run, from the source

A limit's decline returns `Rung::Git` (`worktree/worktree_ladder_run_choose.rs`,
line 349),
and `Rung::Git` makes the add's first and only Git step `GitStep::Person`
(`worktree/worktree_ladder_run.rs`,
`first_step`,
line 379):
the person's own `git worktree add` words,
unchanged,
with Git's own checkout inside them.
`worktree_copying/worktree_copy_forward_step_runner.rs` (lines 194 to 201) and
`worktree/checkout_workers.rs` (`insert_parallel_checkout`,
line 251) put `-c checkout.workers=0` in front of the
subcommand when nothing the person set names the key,
and `invocation/hooks_off.rs` (`hooks_off_arguments`,
line 219) puts the hooks-off options there too.
A real invocation of the shipped binary against a source below the size limit,
with its children's `execve` recorded,
read exactly this
(`keep/records/declined-add-execve.txt`,
scratch:
it is not committed):

```text
/usr/bin/git -c checkout.workers=0 -c core.hooksPath=/dev/null/cli-git-no-hooks
  -c hook.applypatch-msg.enabled=false ... 28 hook events ...
  worktree add --quiet -b declined-probe /home/ubuntu/rung/xfs/worktrees/declined-probe
```

The wrapper also hands Git `core.lockfilePid=true` through `GIT_CONFIG_COUNT`,
`GIT_CONFIG_KEY_0` and `GIT_CONFIG_VALUE_0` (`invocation/child_environment.rs`,
`lockfile_pid_overlay`,
line 299),
and on btrfs it first makes the destination an empty subvolume
(`worktree/worktree_subvolume.rs`,
`prepare_subvolume_destination`,
line 101).
Of the four configuration values only `checkout.workers=0` changes a checkout's time;
the other three switch hooks off,
write a process number into lock files,
and name the real Git.

Plain Git,
the second comparison,
is the same words with none of them.

## The machine and the three file systems

One machine,
8 vCPUs,
15,613 MiB of memory,
Ubuntu 24.04.4 on kernel `6.8.0-136-generic`,
Git 2.56.1,
OpenZFS 2.4.4 (`keep/records/facts.txt`).

- **XFS**,
  a 24 GiB sparse file on the guest's own root,
  `mkfs.xfs -f -L rung-xfs -m reflink=1`,
  mounted with `mount --options=loop`:
  `reflink=1 crc=1 finobt=1 sparse=1 rmapbt=1 bigtime=1 inobtcount=1`,
  `bsize=4096`,
  `agcount=4`,
  and `cp --reflink=always` plus `filefrag -v` proved a shared extent.
  The code reads XFS as `FilesystemKind::Other`,
  so it takes the ZFS whole-tree limit and the safest mean edge.
- **btrfs**,
  the rented preparation's own 16 GiB image,
  `mkfs.btrfs`,
  mounted with `rw,relatime,discard=async,space_cache=v2,user_subvol_rm_allowed,subvolid=5,subvol=/`.
- **ZFS**,
  a pool on a 14 GiB sparse file:
  `zpool create -o cachefile=none -O mountpoint=none
  -O recordsize=128K -O compression=off rungpool`,
  one dataset `rungpool/shapes` mounted at the round's folder,
  so every source and every destination of a round stayed in one dataset;
  `cp --reflink=always` wrote a second inode with one block where the source had 57.

Nothing of this ran on the workstation:
no image,
no pool,
no mount and no `mkfs` was made there.

## The shapes

Every shape is one Git repository whose HEAD is one commit,
built once per file system and held fixed,
with `sync -f`,
a 1.7 s pause and `git update-index --really-refresh` before its first round.
The bytes below are the tree's,
read from each fixture's own index (`keep/records/facts.txt`):

- `small2600`:
  10,002 paths,
  26,002,607 bytes,
  ten flat directories of a thousand files of 2,600 bytes plus a
  7-byte anchor,
  three tracked files rewritten and three files nobody tracks;
- `small26000`:
  10,002 paths,
  260,026,007 bytes,
  the same changes;
- `clean2600`:
  10,002 paths,
  26,002,607 bytes,
  no change (mean 2,600 bytes a file);
- `clean2000`:
  10,002 paths,
  20,002,007 bytes,
  no change (mean 2,000 bytes a file);
- `rclean8000`:
  10,002 paths,
  80,008,007 bytes,
  no change,
  each file its own random bytes (mean 8,000);
- `rclean26000`:
  10,002 paths,
  260,026,007 bytes,
  no change,
  each file its own random bytes (mean 26,000);
- `rsmall26000`:
  10,002 paths,
  260,026,007 bytes,
  each file its own random bytes,
  three tracked rewrites and
  three files nobody tracks;
- `usual`:
  this repository's tracked tree at the branch's HEAD,
  33,994 paths and 878,333,266 bytes,
  extracted from a `git archive` and committed fresh,
  its `filter=lfs` lines removed before anything was staged so
  every byte is a byte a clone copies;
  measured at 3,
  250,
  500,
  1,000,
  2,000 and 4,249 rewritten tracked paths,
  with three untracked files throughout,
  and two paths never rewritten because the wrapper reads one and the other
  would move the fence's answers:
  `.gitattributes` and `monochromatic-git-policy-cli.config.jsonc`.

The first four shapes' content is a contiguous slice of one 1 MiB block of random bytes,
at a different offset in each
file:
distinct files with high entropy,
but Git stores them as deltas of one base,
so their inflate is cheaper than a
real source tree's.
The three `r`-shapes exist for that reason,
and where the two disagree this page says which it used:
on the 260 MB dirty shape the slice content gave 2.060 times the checkout's time and the random content 2.094,
so the content did not move that verdict.

## The arms and the order

Four arms in one Williams square each round,
0.3 s apart,
one warm-up round before the counted ones,
two blocks of four rounds with the second block's rows reversed
(each arm takes each position once a block and follows each other arm once):

1. `clone`:
   a wrapper built with all three limits disabled
   (`keep/harness/guest-build-clone.sh`,
   sha256 `45d7c3cc5ab6f5a045929f7c9bc58f1dd37724989a93b93819d9cab1696b646b`),
   run as `git worktree add --quiet -b <branch> <destination>` with its folder first on `PATH`;
2. `decide`:
   the deciding comparison of the section above;
3. `control`:
   a byte-identical copy of the `clone` binary under another name;
4. `plain`:
   the machine's own `/usr/bin/git`,
   the same words,
   with no wrapper and no `-c` on its search path.

Each round's worktrees were removed outside the timed window,
and every wrapper arm's add record named the route it
took (`a partial clone` or `clones`).
Every worktree every arm made passed `git status --porcelain` empty,
`HEAD` equal to its source's,
and `diff --recursive --no-dereference --exclude=.git` against the plain arm's worktree of
its own round empty,
in every counted round of every shape on every file system.

## The spread, measured first

The deciding comparison against itself,
on the clean 26 MB shape,
8 rounds,
the same words twice a round
(`keep/records/spread-xfs-clean2600.tsv`,
`keep/records/spread-zfs-clean2600.tsv`):

- XFS:
  median **0.952**,
  range **0.784 to 1.129**,
  over 8 rounds of 168.3 to 311.4 ms;
- ZFS:
  median **0.987**,
  range **0.860 to 1.157**,
  over 8 rounds of 203.0 to 280.1 ms.

Every shape's own pair,
the `clone` arm against the byte-identical `control` arm,
is reported beside its figures:
their medians lay between 0.957 and 1.090 and their per-round ranges between 0.640 and 1.670.
A difference inside those ranges is read as no difference.

The one configuration value the first shapes' `decide` arm left out,
`core.lockfilePid=true`,
was measured rather than
assumed:
the same words with and without it,
8 rounds,
gave a median of **1.038** (0.768 to 1.151),
inside the spread
(`keep/records/spreadlock-xfs-rclean8000.tsv`).

## XFS: the whole-tree limit holds, the mean edge moves

Ratios are `clone` over `decide` and `clone` over `plain`,
in the same round,
median with its range and the counted
rounds at or below 1.0.

### A source with changes, the whole-tree limit

- `small2600`,
  26,002,607 bytes,
  3 changed paths,
  8 rounds:
  clone 440.4 ms,
  decide 178.8 ms,
  plain 469.1 ms;
  **clone/decide 2.486** (2.121 to 2.928),
  0 of 8;
  clone/plain 0.943 (0.855 to 1.050),
  6 of 8;
  the pair's own ratio 1.068 (0.936 to 1.232).
- `small26000`,
  260,026,007 bytes,
  3 changed paths,
  8 rounds:
  clone 431.3 ms,
  decide 215.4 ms,
  plain 781.8 ms;
  **clone/decide 2.060** (1.791 to 2.260),
  0 of 8;
  clone/plain 0.556 (0.526 to 0.599),
  8 of 8;
  its pair 0.992 (0.862 to 1.153).
- `rsmall26000`,
  the same 260 MB with each file's own random bytes,
  8 rounds:
  clone 423.9 ms,
  decide 204.0 ms,
  plain 721.8 ms;
  **clone/decide 2.094** (1.805 to 2.374),
  0 of 8;
  clone/plain 0.597 (0.564 to 0.638),
  8 of 8.
- `usual`,
  878,333,266 bytes and 33,994 paths,
  3 changed paths,
  8 rounds:
  clone 1,859.8 ms,
  decide 2,058.8 ms,
  plain 5,061.3 ms;
  **clone/decide 0.910** (0.849 to 0.960),
  8 of 8;
  clone/plain 0.356 (0.351 to 0.395),
  8 of 8;
  its pair 0.996 (0.923 to 1.076).

The copy loses every counted round at 26 MB and at 260 MB,
and wins every counted round on this repository's tree,
which
sits 116,333,266 bytes above the pin.
That is the bracket the value was already pinned in,
so the deciding comparison
does not move it:
every measured size below 762,000,000 loses and the one measured size above it wins.

### A clean source, the mean edge

- `clean2600`,
  mean 2,600 bytes a file (the old edge),
  8 rounds:
  clone 365.1 ms,
  decide 172.3 ms,
  plain 459.6 ms;
  **clone/decide 2.119** (1.748 to 2.552),
  0 of 8;
  clone/plain 0.767 (0.734 to 0.929),
  8 of 8.
- `clean2000`,
  mean 2,000,
  8 rounds:
  **clone/decide 2.134** (1.809 to 2.554),
  0 of 8;
  clone/plain 0.757 (0.680 to 0.873),
  8 of 8.
- `rclean8000`,
  mean 8,000,
  8 rounds:
  clone 364.9 ms,
  decide 171.6 ms,
  plain 529.6 ms;
  **clone/decide 2.092** (1.927 to 2.315),
  0 of 8;
  clone/plain 0.686 (0.610 to 0.734),
  8 of 8.
- `rclean26000`,
  mean 26,000,
  8 rounds:
  clone 375.4 ms,
  decide 208.7 ms,
  plain 725.6 ms;
  **clone/decide 1.773** (1.589 to 2.068),
  0 of 8;
  clone/plain 0.522 (0.468 to 0.596),
  8 of 8.

So the edge of 2,600 cloned a tree that copied 2.1 times as long as the checkout,
and so did 8,000 and 26,000.
The XFS edge moves to the smallest whole number above the last mean the copy lost every round at:
26,001.

The cost this pins is named beside the value and here:
a clean tree of 33,994 paths averaging 25,838 bytes a file,
which is this repository's own tree,
would now be declined although the same tree with three changed paths measured
**0.910** of the checkout above.
The mean is a blunt scalar:
two trees with nearly the same mean,
25,838 with 33,994
paths and 26,000 with 10,002,
give opposite verdicts,
and no single mean places both.

## btrfs: the two rounds disagree, and nothing moves

btrfs takes neither size limit today,
and the deciding comparison moved nothing there:
on btrfs the parallel checkout
buys nothing at all on the small shapes,
so the checkout a declined add runs is plain Git's checkout
(`decide` over `plain`:
1.026 on `small2600`,
0.983 on `rclean8000`) and 0.574 on the 33,994-path tree.

- `small2600`:
  clone 744.4 ms,
  decide 597.0 ms,
  plain 581.8 ms;
  **clone/decide 1.296** (1.162 to 1.347),
  0 of 8;
  clone/plain 1.326 (1.183 to 1.453),
  0 of 8;
  its pair 1.013 (0.906 to 1.151).
- `small26000`:
  **clone/decide 1.148** (0.702 to 1.319),
  3 of 8;
  clone/plain 0.942 (0.664 to 1.100),
  5 of 8;
  its pair 1.012 (0.696 to 1.420).
- `clean2600`:
  **clone/decide 1.169** (1.058 to 1.382),
  0 of 8;
  clone/plain 1.229 (1.039 to 1.403),
  0 of 8.
- `rclean8000`:
  **clone/decide 1.073** (0.986 to 1.325),
  2 of 8;
  clone/plain 1.086 (0.923 to 1.334),
  2 of 8.
- `rclean26000`:
  **clone/decide 1.137** (0.768 to 1.330),
  3 of 8;
  clone/plain 0.915 (0.665 to 1.081),
  6 of 8.
- `rsmall26000`:
  **clone/decide 1.112** (0.695 to 1.360),
  3 of 8;
  clone/plain 0.946 (0.790 to 1.154),
  6 of 8.
- `usual`,
  3 changed paths:
  clone 2,980.9 ms,
  decide 3,395.1 ms,
  plain 5,916.4 ms;
  **clone/decide 0.882** (0.825 to 0.976),
  8 of 8;
  clone/plain 0.496 (0.449 to 0.543),
  8 of 8;
  its pair 1.000 (0.860 to 1.203).

The 26 MB dirty shape and the clean 26 MB shape lost every counted round here too,
but the round of 2026-11-24
(`doc/planning/cli-git-clone-rung-dirty-shapes-on-btrfs-measured.md`) measured the same comparison on the same shapes and
found the copy quicker:
0.73 at 26 MB and 0.24 on the clean twin.
Two rounds of the same comparison disagree by a factor
of about 1.8 on that shape,
and the plain arm's own time is where they part (581.8 ms here for 10,002 files against
889 ms there on four vCPUs).
This round does not re-decide an owner's answer on one contradictory reading,
so the btrfs exemptions stay as they are,
and the disagreement is named as the open point below.

## ZFS: the whole-tree limit holds, the mean edge moves

- `small2600`:
  clone 408.2 ms,
  decide 213.5 ms,
  plain 613.7 ms;
  **clone/decide 1.933** (1.768 to 3.028),
  0 of 8;
  clone/plain 0.658 (0.628 to 1.096),
  7 of 8;
  its pair 1.002 (0.909 to 1.631).
- `small26000`:
  clone 414.3 ms,
  decide 297.8 ms,
  plain 1,014.0 ms;
  **clone/decide 1.418** (0.400 to 2.257),
  3 of 8;
  clone/plain 0.408 (0.285 to 0.629),
  8 of 8;
  its pair 0.957 (0.891 to 1.670).
- `usual`,
  878,333,266 bytes and 33,994 paths,
  3 changed paths:
  clone 2,339.1 ms,
  decide 3,832.4 ms,
  plain 6,914.4 ms;
  **clone/decide 0.601** (0.461 to 0.826),
  8 of 8;
  clone/plain 0.348 (0.275 to 0.477),
  8 of 8;
  its pair 1.013 (0.771 to 1.205).
- `clean2600`,
  mean 2,600:
  clone 369.8 ms,
  decide 210.0 ms,
  plain 631.3 ms;
  **clone/decide 1.769** (1.593 to 1.836),
  0 of 8;
  clone/plain 0.579 (0.536 to 0.658),
  8 of 8.
- `rclean8000`,
  mean 8,000:
  clone 362.4 ms,
  decide 226.7 ms,
  plain 671.3 ms;
  **clone/decide 1.595** (1.335 to 1.704),
  0 of 8;
  clone/plain 0.528 (0.471 to 0.620),
  8 of 8.
- `rclean26000`,
  mean 26,000:
  clone 359.6 ms,
  decide 557.6 ms,
  plain 988.1 ms;
  **clone/decide 0.779** (0.319 to 1.374),
  4 of 8;
  clone/plain 0.358 (0.219 to 0.406),
  8 of 8;
  its pair 0.988 (0.753 to 1.223).
- `rsmall26000`,
  the 260 MB dirty shape with each file's own random bytes:
  clone 401.5 ms,
  decide 607.3 ms,
  plain 1,181.0 ms;
  **clone/decide 0.858** (0.352 to 1.513),
  4 of 8;
  clone/plain 0.358 (0.270 to 0.472),
  8 of 8.

The whole-tree limit holds here too:
1.933 at 26 MB,
1.418 at 260 MB,
and 0.601 on this repository's tree.
The mean edge moves:
the copy lost every counted round at 2,600 (1.769) and at 8,000 (1.595),
and at 26,000 it was not
told apart from parity (0.779,
4 of 8),
so ZFS's edge is the smallest whole number above 8,000,
which is 8,001.
That is also what the record of 2026-11-19 said in other words:
a clean ZFS add ran 1.33 times `main` at 2.6 KB a file,
1.18 at 8.8 KB,
parity at 26 KB and 0.64 on this repository's tree
(`package/git-policy/cli/SPEC.md`,
"A clean add of a tree of many small files is slower than on `main`").

## The changed-path cut

Measured on this repository's tree,
33,994 paths,
with the number of rewritten tracked paths as the shape.
btrfs has no size limit,
so it measures the cut alone;
the XFS arm measures it beside the size limits.

- 3 changed paths:
  **0.910** (0.849 to 0.960),
  8 of 8,
  on XFS;
  **0.882** (0.825 to 0.976),
  8 of 8,
  on btrfs;
- 250 changed paths,
  XFS:
  clone 2,099.4 ms,
  decide 2,047.4 ms;
  **1.028** (0.955 to 1.148),
  3 of 8;
- 500 changed paths,
  XFS:
  clone 2,212.1 ms,
  decide 2,062.2 ms;
  **1.089** (0.966 to 1.321),
  2 of 8;
- 1,000 changed paths,
  XFS:
  clone 2,334.2 ms,
  decide 2,010.0 ms,
  plain 5,010.9 ms;
  **1.151** (1.124 to 1.501),
  0 of 8;
- 2,000 changed paths,
  XFS:
  clone 2,439.1 ms,
  decide 2,004.4 ms;
  **1.223** (1.077 to 1.488),
  0 of 8;
- 4,249 changed paths,
  XFS:
  clone 2,539.4 ms,
  decide 2,072.3 ms;
  **1.236** (1.156 to 1.491),
  0 of 8;
- 4,249 changed paths,
  btrfs:
  clone 4,158.4 ms,
  decide 3,443.7 ms,
  plain 5,974.8 ms;
  **1.219** (1.110 to 1.315),
  0 of 8.

The same tree on ZFS,
where the deciding checkout took 3,832 ms for the 33,994 paths against XFS's 2,059:

- 3 changed paths:
  **0.601** (0.461 to 0.826),
  8 of 8;
- 250 changed paths:
  clone 2,534.0 ms,
  decide 3,598.3 ms,
  plain 6,589.2 ms;
  **0.717** (0.644 to 0.904),
  8 of 8;
- 500 changed paths:
  clone 2,949.9 ms,
  decide 3,310.7 ms;
  **0.923** (0.785 to 0.967),
  8 of 8;
- 1,000 changed paths:
  clone 3,027.9 ms,
  decide 3,335.0 ms;
  **0.880** (0.781 to 1.039),
  7 of 8;
- 2,000 changed paths:
  clone 3,141.6 ms,
  decide 3,297.6 ms;
  **0.956** (0.855 to 1.162),
  6 of 8;
- 4,249 changed paths:
  clone 3,384.8 ms,
  decide 3,554.3 ms;
  **0.936** (0.906 to 1.112),
  6 of 8.

What these readings cover is an eighth of this tree:
4,249 of its 33,994 paths.
No count the round measured lost every counted round on ZFS,
and the copy still took 0.88 to 0.96 of the checkout at 1,000,
2,000 and 4,249 changed paths.
The quarter the code keeps on ZFS,
8,498 changed paths,
is the value ZFS stood at before this round and the round did not
change it;
the span from 4,250 to 8,498 changed paths was not measured.

Between the round's two XFS states separated by 997 changed paths,
the copy paid about half a millisecond for each,
while the checkout it is judged against grows with the filesystem's own speed.
On XFS and on btrfs the old cut of a quarter let a tree with 1,000 changed paths through,
where the copy lost every
counted round,
so those filesystems take a hundredth of the tracked paths and never fewer than 500 changed paths:
the last counted count the copy did not clearly lose at,
500,
still clones and the first it lost every round at,
1,000,
declines.
ZFS keeps the quarter it stood at before this round:
the round measured it only up to an eighth of the tree,
and the span from 4,250 to 8,498 changed paths is unmeasured,
so the quarter rests on the earlier pin and not on this round's readings.
The floor exists because a share alone would decline a tree of few paths and many bytes at its first changed path,
where the copy wins:

- a 500-path tree with three changed paths would have a cut of five without the floor,
  so the floor is what keeps it
  cloning,
  and the round of 2026-12-01 measured why that matters:
  twenty files of 8,000,000 bytes with nothing changed
  copied at 0.208 of plain Git's checkout (`doc/planning/cli-git-clone-rung-shapes-on-xfs-measured.md`).

## What each value does now

- **The whole-tree size,
  762,000,000 bytes:
  unchanged.**
  Every measured size below it lost to the deciding checkout on XFS (2.486 at 26,002,607 bytes,
  2.060 at 260,026,007 and
  2.094 on the random-content twin) and on ZFS (1.933 and 1.418),
  and the one measured size above it won on both
  (0.910 and 0.601).
  The ground moved from plain Git's ratio,
  where the copy won at both small sizes,
  to the deciding
  comparison's,
  where it loses at both,
  and the placement of the pin is the same either way.
- **The mean edge:
  ZFS 2,600 to 8,001,
  and a filesystem nobody measured 2,600 to 26,001.**
  A clean tree copied 1.769 times the checkout's time at ZFS's old edge and 2.119 at XFS's,
  and 1.595 and 2.092 at
  8,000,
  so the edges sit above those losses;
  XFS's own last loss was at 26,000,
  hence 26,001 there.
  The safest edge a filesystem nobody measured takes is now the higher of the two.
- **The changed-path cut:
  a quarter of the tracked paths to a hundredth with a floor of 500 paths on XFS,
  btrfs,
  overlayfs and any filesystem nobody measured,
  and a quarter unchanged on ZFS.**
  On XFS the copy lost every counted round from 1,000 changed paths of 33,994 up,
  and on btrfs at the quarter,
  1.219;
  on ZFS the round measured up to 4,249 changed paths,
  an eighth of the tree,
  where no count lost every counted round and the copy took 0.717 to 0.936 of the checkout,
  and its checkout is the slower one there (3,832 ms against 2,059);
  the quarter it keeps is the value that stood before the round,
  and the span from 4,250 to 8,498 changed paths was not measured.

## What a person meets now

- A **dirty** source whose tree is below 762,000,000 bytes:
  unchanged,
  Git's own checkout,
  as before.
- A **dirty** source above it,
  on any filesystem but ZFS,
  with **more than a hundredth of its tracked paths changed
  and more than 500**:
  newly declined to Git's own checkout,
  where the copy took 1.151 to 1.236 times its time above
  1,000 changed paths.
  On this repository's tree that is 501 changed paths or more (a hundredth of 33,994 is 339,
  so the floor of 500 is the cut),
  where before the clone ran up to 8,498.
- A **dirty** source above it on ZFS:
  unchanged,
  because the quarter the code keeps there is the value it stood at before this round;
  the round measured up to 4,249 changed paths,
  an eighth of this tree,
  where the copy took 0.717 to 0.936 of the checkout,
  and the span from 4,250 to 8,498 changed paths was not measured.
- A **dirty** source above the byte limit with **500 changed paths or fewer**:
  still cloned,
  as before,
  and the clone there is quick:
  0.910 of the checkout with three changed paths and 1.089 at 500.
- A **clean** source on ZFS whose tracked files average **8,000 bytes a file or less**:
  newly declined (before:
  cloned from 2,600 bytes a file up).
- A **clean** source on XFS,
  overlayfs or any filesystem nobody measured whose files average **26,000 bytes a file or
  less**:
  newly declined (before:
  cloned from 2,600 bytes a file up).
  This repository's own clean tree averages 25,838 bytes a file,
  so a clean add of it is now declined although the
  same tree with three changed paths measured 0.910 of the checkout.
  That is the cost of the edge,
  stated above.
- A **clean** source with a mean above its filesystem's new edge:
  still cloned,
  and the clone is a measured win there.

## What this measurement does not show

- **The btrfs disagreement.**
  Two rounds of the same comparison part by about 1.8 on the 26 MB shape.
  Something differs
  between the two machines or fixtures that this round did not isolate:
  the plain arm's time for 10,002 files is
  581.8 ms here and 889 ms there,
  on four vCPUs.
- **A second shape for every mean.**
  The XFS edge of 26,001 rests on one tree of 10,002 paths at three means,
  and the
  repository's own clean tree at 25,838 bytes a file and 33,994 paths measured 0.910 of the checkout with three changes.
  The mean is not the quantity that decides,
  and this round did not find one that is.
- **Overlayfs.**
  It takes 26,001 bytes a file like XFS does,
  and nothing here measured it.
- **A machine of another size.**
  Eight vCPUs made the parallel checkout 0.276 to 0.409 of plain Git on XFS;
  a four-vCPU machine would move every deciding ratio,
  and the fields of the shapes' content (a delta-compressed slice
  against each file's own random bytes) moved the 260 MB dirty ratio by 0.034.
- **A real volume.**
  Every file system here is one file on the guest's own disk.

## Where the numbers come from

Every number is read out of the harness's own records,
kept with the round
(scratch,
deleted a day after its last change;
this page carries what it takes):

- `keep/records/facts.txt`:
  the shape bytes and paths,
  the fixtures' status entries,
  the ZFS pool's properties and the
  module's version;
- `keep/setup-facts.log` and `keep/setup-facts-zfs.log`:
  the XFS and btrfs images,
  their mount lines,
  reflink proofs and
  the ZFS pool's creation;
- `keep/records/measure-<fs>-<shape>.tsv`:
  every arm's wall time per round,
  exit status,
  route and verification,
  and the per-round `diff` of every worktree against the plain arm's;
- `keep/records/spread-xfs-clean2600.tsv`,
  `keep/records/spread-zfs-clean2600.tsv` and
  `keep/records/spreadlock-xfs-rclean8000.tsv`:
  the deciding comparison against itself,
  and with and without
  `core.lockfilePid`;
- `keep/records/declined-add-execve.txt`:
  the `execve` of one real declined add's children;
- `keep/build-clone.log` (inside `keep/guest-build-clone-run.log`):
  the three lines the measurement copy changed,
  the binary's sha256 before and after;
- `keep/sequence-btrfs-attempt-*.log`,
  `keep/after-zfs-attempt-1.log`,
  `keep/extra-run.log`:
  each file system's run,
  in order,
  with its START and END lines;
- `keep/records/measure-btrfs-usual8498.tsv`:
  the run this round's own fixture broke,
  kept as it failed
  (a rewrite of the wrapper's config file made the clone arm refuse with exit 2),
  and the fix above.

Three runs failed and are kept as they failed:
the first `small2600` run (a relative destination from the wrong working
directory,
exit 128),
the first ZFS spread (its fixture did not exist yet),
and the btrfs 8,498-changed run (the
fixture's config file rewritten by the round's own change generator).

# A build folder is copied at the first build of its package

A new worktree gets no copies of Cargo's build folders.
When a package is built there for the first time,
`cargo-shadow`,
which stands in front of every `cargo` call on the owner's computer,
copies the build folder this package has in the main checkout,
and then starts Cargo.
The Git program makes no such copies.

## Who decided

The owner chose "At the first build (Recommended)" from three options in the question tool on 2026-12-31 at 18:23 -05:00.
The question showed the numbers under "Why".

It replaces when the copies are made,
not why.
The owner's reason of 2026-12-24 for having them stays:

> one of the reasons we built the pre-copying is because agents frequently rebuild everything or simply declare blocked,
> which is worse.

## Why

Measured on 2026-12-31,
from 00:07 to 17:22
([the count](../audit/how-many-copied-cargo-build-folders-a-new-worktree-uses.md)):

- Every new worktree got the build folders of all packages:
  309 worktrees and 14.6 million copied files.
- 271 of these worktrees were gone the same evening.
  Whether they used their copies can no longer be seen.
- In the 38 that were left,
  92 of 865 copied folders were used afterwards.
- The first build came 26 minutes after the worktree was made (median),
  and in 3 of 26 worktrees it came before the copy:
  the copies stood in a queue of up to 77 minutes.
- The queue also held up the pushes of `main`
  ([issue 7387](https://github.com/Aquaticats/Monochromatic/issues/7387)).

What it costs:
the first build of a package in a worktree waits for one folder,
0.8 seconds in the median of that day and 6 to 28 seconds in its busiest hour.
A `cargo` that is started past `cargo-shadow` finds no copy and compiles everything.

What it saves was measured on 2027-01-01 with the tests of `package/git-policy/cli`,
first build in a fresh worktree,
two turns each:
a third of the processor time (201 s instead of 313 and 299)
and about 0.8 GB less written,
for about a second of filling.
The build ended no sooner (130 and 128 s against 130 and 118),
because that package's own crate compiles again in every worktree
([why, and what was tried](../audit/reusing-our-own-compiled-packages-in-a-new-worktree.md)).

## Options that were not chosen

- The same copies,
  but only once a worktree has existed for some minutes:
  short-lived worktrees cost nothing,
  but nine folders in ten are still copied for nobody,
  and a build in the first minutes starts from nothing.
- As before:
  no build waits once its copy is there,
  and all of the waste stays.

## What is still to be done

Written on 2026-12-31;
delete this section when all three are installed.
The order keeps every build filled:

1.  The copying becomes a package of its own that both programs can use.
2.  `cargo-shadow` copies at the first build.
3.  The Git program stops copying,
    once the new `cargo-shadow` is installed.
    That includes the build folders inside the repository,
    such as `package/ide/app/target`,
    which a ZFS clone brings along today:
    what a linker wrote there in the seconds before the clone arrives as zeros
    ([why](../troubleshooting/openzfs-a-snapshot-lacks-what-was-written-through-a-memory-map.md)).

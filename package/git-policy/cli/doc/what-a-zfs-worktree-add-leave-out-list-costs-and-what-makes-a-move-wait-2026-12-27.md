# What a ZFS worktree add's leave-out list costs and what makes a move wait

**Written by Claude**.
Unapproved and non-final.
The timing records are real invocations on the owner's computer;
the pool request cost is measured there,
and the batching change was not yet
measured on a rented ZFS guest when this was written.

## Why the list asked the pool for each object and why every add walked

The kept list is keyed by an earlier add's origin snapshot.
To follow it,
the add asks `ZFS_IOC_DIFF` for object-number ranges between
that snapshot and its own,
then `ZFS_IOC_OBJ_TO_STATS` for the later and the
earlier snapshot of every in-use object in those ranges.
The ranges hold unchanged neighbours from rewritten meta-dnode blocks,
so one changed file costs about 64 requests,
not two.
An object outside the metadata is skipped only after both answers agree on
path,
change time,
generation and object number.
The list write after a walk also asked one `ZFS_IOC_OBJ_TO_STATS` request
per left-out folder for its object number,
generation and mode.

On 2026-12-26 from 19:00 to 23:44,
98 ZFS adds of the main checkout
(release `0.6.1-alpha.148`) all walked and used the kept list none of the time.
The median add took 47.6 s,
161 s at the 90th percentile.
Asking the pool took 1,048 ms at the median,
4,878 ms at the 90th,
and once 20 s,
for a median 469 requests (2,655 at the 90th,
7,035 once):
about 2.2 ms per request,
sent one after another.
The walk itself took 5,624 ms at the median and 31,385 ms at the 90th,
about 67,000 folders,
16% of all add time.
The kept list always recorded a walk time from an earlier,
often quicker walk,
and the add gave the pool only a quarter of that recorded time.
At 2.2 ms a request that budget allowed about 240 requests,
all of which were
spent before the list answered,
so the walk ran and every request was lost.

One record at 23:54:08 while the disk was 99% busy showed the same split
under pressure:
the add took 435 s,
the leave-outs 138.5 s,
the walk 84.2 s,
the moves 48.4 s for 543 folders,
and asking the pool 1.1 s
before it gave up at the bound reckoned from an earlier,
quicker walk.
The snapshot took 47.9 s and the clone 47.4 s.

## What changed

`LiveTwoSnapshots::facts_many` sends object-fact requests eight at a time,
one cloned device descriptor per worker,
and the in-use phase asks later and
earlier facts in batches of eight with the budget still checked before each
batch and between the two phases.
A whole walk's list now asks its left-out folder identities through
`TreeOfTheSnapshot::identities_of`,
which batches the same way on the mounted
clone's own snapshot.
A stand-in still answers one by one;
the order of answers and every check
on them is unchanged.

## What makes a leave-out move wait

The moves are outside this change.
A move is one rename of one folder into the clone's trash,
and on the owner's computer 543 of them took 321 ms at the median
but 48.4 s under disk pressure (89 ms each) and 16 s at the 90th percentile
of the 98 adds (30 ms each against 0.6 ms).
Each rename commits its own ZFS transaction and waits for the pool's
dataset lock,
which another writer holds while it commits,
and the folder's metadata has to reach the pool before the next rename
progresses.
That is why a move costs 0.6 ms on an idle pool and tens of milliseconds
when something else keeps the pool busy.

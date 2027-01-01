# What was tried for a ZFS leave-out list, and why it does not pay

**Written by Claude**.
Unapproved and non-final.
Measurements on the owner's computer from 2026-12-26 and 2026-12-27;
the list and its records were removed by the same round.

## The idea

A ZFS add walks about 67,000 folders to find about 540 to leave out,
5,624 ms at the median and 84,200 ms under disk pressure.
An earlier add could keep its list of left-out folders keyed by its origin snapshot,
and the next add could ask `ZFS_IOC_DIFF` and `ZFS_IOC_OBJ_TO_STATS` for what changed
instead of walking the whole snapshot.
The list,
its proof,
the reconciler and the pool difference were built and run
(release `0.6.1-alpha.148`);
every one of 98 adds still walked,
because the pool asking took longer than the share of the recorded walk time allowed.

## The numbers

On the owner's real pool on 2026-12-27 a program reading only `ZFS_IOC_DIFF` and `ZFS_IOC_OBJ_TO_STATS`
between two real origin snapshots found:

- snapshots two minutes apart:
  difference 159 ms,
  2,692 records,
  2,748 in-use objects,
  so 5,496 object-fact requests;
  asking one side with eight workers took about 3 s,
  and both sides double it;
- 23 minutes apart:
  difference 1.6 s,
  24,166 records,
  28,918 objects,
  57,836 requests,
  one side with eight workers about 37 s;
- 2 hours 20 minutes apart:
  difference 5.5 s,
  85,222 records,
  113,697 objects,
  227,394 requests,
  one side with eight workers about 96 s.

The difference names whole blocks of object numbers,
and the object facts have to be asked one object at a time;
asking eight at once (or one,
two,
four or sixteen) does not change the number of requests.
Adds come about every three minutes in the evening,
so the question costs as much as the walk at a two-minute gap and five to ten times as much at longer gaps.
The walk is the cheaper answer in most real cases,
so the list,
its bytes on disk,
its asking and its tests are removed.

## Leftover files

`doctor` still recognizes `<slot>.leave-out-list.<guid>.<txg>` and
`.cli-git-leave-out-list-<hex>` files an earlier release left beside a slot's record;
a removal and the service's sweep remove them with their slot,
and no new list is written.

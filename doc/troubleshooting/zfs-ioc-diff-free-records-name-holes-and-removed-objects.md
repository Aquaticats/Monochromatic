# ZFS_IOC_DIFF free records name holes and removed objects

**Written by Claude**.
Unapproved and non-final.

## What happens

`ZFS_IOC_DIFF` writes 24-byte `dmu_diff_record_t` records of object number ranges.
A `DDR_FREE` record is not a list of removed objects only:
it names every free dnode slot in a meta-dnode block rewritten since the earlier snapshot,
including slots that were never allocated and holes between allocated objects.
A record can name enormous holes,
and on OpenZFS 2.4.1 a top-level meta-dnode hole produces the bogus record
`DDR_FREE first=0 last=18446744073709551615`.
`DDR_INUSE` ranges can also include unchanged objects that share a rewritten meta-dnode block,
and the start of the diff can be the earlier snapshot's own creation transaction.

## Reproduced on the rented guest

On the guest `git-wrapper-leave-outs-by-difference` (destroyed after the run),
with the guest's OpenZFS 2.4.1-1ubuntu5.1 module,
`zpool/src@s0` to `zpool/src@s1` wrote these records for one new file and one renamed folder:

```text
record type=4 first=0 last=0
record type=2 first=1 last=4
record type=4 first=5 last=31
record type=4 first=64 last=127
record type=2 first=128 last=130
record type=4 first=131 last=36028797018963967
record type=4 first=0 last=18446744073709551615
records=7 range_objects=36028797018963936
```

The same pair through `zfs diff -H` printed only
`M /zpool/src/keep`,
`R /zpool/src/keep/a /zpool/src/keep/b`
and `+ /zpool/src/keep/new.txt`.
`zpool/src@s2` to `zpool/src@s3` with no change wrote no records at all.
`zpool/src@s1` to `zpool/src@s2` wrote an `INUSE` range `1..4`,
whose objects had the same paths and change times in both snapshots.

## Cause and what zfs diff does

OpenZFS reports the full-space free range from `diff_cb` in `module/zfs/dmu_diff.c`,
where `DBP_SPAN` overflows for a level-5 meta-dnode hole;
the upstream issue is openzfs/zfs issue 19895.
`libzfs_diff.c` skips that record by setting `zc.zc_obj = dr->ddr_first - 1`,
which underflows to `UINT64_MAX` when `ddr_first` is zero.
For other free ranges `write_free_diffs` calls `ZFS_IOC_NEXT_OBJ` on the earlier snapshot
to visit only allocated objects in the range,
then asks `ZFS_IOC_OBJ_TO_STATS` for each.

## What this wrapper does

`worktree_leave_out_pool_changes.rs` skips the bogus `[0, UINT64_MAX]` free record,
walks other free ranges with `ZFS_IOC_NEXT_OBJ` over the earlier snapshot,
and compares an in-use object's two snapshots' path,
change time and identity before reporting it changed.
Each free range costs one `NEXT_OBJ` request when it holds no allocated object,
and two requests per removed object (`NEXT_OBJ` and `OBJ_TO_STATS`).

## What is not verified

The 2.4.4 module with BTF was not built on this guest for this run;
the observations above are on the guest's 2.4.1 module.
The bogus range was seen on that module and the upstream issue reports it on 2.3.9 and master.

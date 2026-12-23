# OpenZFS 2.4.5 refuses writes with ENOSPC on a single-disk pool while df shows gigabytes free

Checked on 2026-12-23 by the agent that wrote this page.
This page is unapproved and not final.
No reproduction guest was made and no command changed a ZFS setting,
dataset or snapshot.
No upstream filing was made.

## Symptom

The user journal records `ENOSPC` failures at `12:47:06-05:00` and at `13:25:25-05:00` on 2026-12-23.
The same error appears in the logs of `virtlogd`,
`virtqemud`,
`ivpn-ui` and `monochromatic-git-policy-cli-service`.
The bounded user journal read records the error strings verbatim.

```sh
# run from the repository root; user journal read at 2026-12-23T13:47:39-05:00
journalctl --user --no-pager --no-hostname --output=short-iso \
  --since "2026-12-23 12:47:00" --until "2026-12-23 12:47:10" --lines 500 \
  | grep -i -E "ENOSPC|no space"
```

```text
# excerpt of that read; one line per matching journal record
2026-12-23T12:47:07-05:00 node[2723]: logger internal error: file sink batch append failed: ENOSPC: no space left on device, write
2026-12-23T12:47:07-05:00 node[1310074]: Error: ENOSPC: no space left on device, open '/home/user/temp/agent/wfwc-design-round-2026-12-22/build21-allow-over-a-rule-finish/run/.summary.json.unfinished-9e1bedbb4d71b644'
2026-12-23T12:47:07-05:00 node[1310074]:   code: 'ENOSPC',
```

A minute after the `13:25:25-05:00` failures,
the incident record gives `14.9 GiB` from
`zfs get -Hpo value available zpcachyos/ROOT/cos/home` and `130 GiB` free from `zpool list`.
At `2026-12-23T14:02:46-05:00`,
the formula command in `What the formula gives for this pool` printed `17 GiB` available and `132 GiB` free;
live values move while other sessions write.

```sh
# run from the repository root; 2026-12-23T13:47:03-05:00
df --block-size=1G --output=source,size,used,avail,pcent,target /home
```

```text
Filesystem              1G-blocks  Used Avail Use% Mounted on
zpcachyos/ROOT/cos/home       979   961    19  99% /home
```

## Root cause

### What df reports and what the pool withholds

`df` on `/home` prints `dsl_dataset_space` output.
`dsl_dataset_space` calls `dsl_dir_space_available(ds->ds_dir, NULL, 0, TRUE)` in
`module/zfs/dsl_dataset.c:2913` to `2922` ([dsl_dataset.c][dsl-space]).
At the root directory,
`dsl_dir_space_available` sets `quota` from
`dsl_pool_adjustedsize(dd->dd_pool, ZFS_SPACE_CHECK_NORMAL)` and uses only `dd_used_bytes`
because `ondiskonly` is true in `module/zfs/dsl_dir.c:1193` to `1259` ([dsl_dir.c][dir-space]).

```c
// module/zfs/dsl_dir.c, zfs-2.4.5, lines 1219 to 1226
used = dsl_dir_phys(dd)->dd_used_bytes;
if (!ondiskonly)
    used += dsl_dir_space_towrite(dd);

if (dd->dd_parent == NULL) {
    uint64_t poolsize = dsl_pool_adjustedsize(dd->dd_pool,
        ZFS_SPACE_CHECK_NORMAL);
    quota = MIN(quota, poolsize);
}
```

`dsl_pool_adjustedsize` subtracts any checkpoint,
the `spa_deferred_bpobj` deferred frees and
`spa_get_slop_space` in `module/zfs/dsl_pool.c:897` to `947` ([dsl_pool.c][pool-adjusted]).
Its comment says the deferred frees it subtracts are the `spa_deferred_bpobj` entries from `spa_sync` pass 1,
not the `ms_defer` trees filled by `metaslab_sync_done`.

```c
// module/zfs/dsl_pool.c, zfs-2.4.5, lines 921 to 926
uint64_t spa_deferred_frees =
    spa->spa_deferred_bpobj.bpo_phys->bpo_bytes;

space = spa_get_dspace(spa)
    - spa_get_checkpoint_space(spa) - spa_deferred_frees;
resv = spa_get_slop_space(spa);
```

`spa_get_slop_space` computes the reserve as `MIN(space >> spa_slop_shift, spa_max_slop)`,
subtracts up to half of the embedded log space,
and floors at `spa_min_slop` in `module/zfs/spa_misc.c:1967` to `2000` ([spa_misc.c][spa-slop]).
`spa_slop_shift` is `5` in the same file at line 391,
and `man 4 zfs` calls it `1/32nd`
([spa_misc.c][spa-constants],
[zfs.4][man-slop]).
The comment beside `spa_slop_shift` at `module/zfs/spa_misc.c:353` to `389` says the last 3.2 percent is not consumed,
so unaccounted changes such as MOS changes do not make the pool completely read-only,
and that with less than that reserve free most ZPL operations return `ENOSPC`.

The measured module parameters are:

```sh
# run from the repository root
for p in spa_asize_inflation spa_slop_shift zfs_dirty_data_max \
  zfs_dirty_data_max_percent zfs_dirty_data_max_max zfs_delay_min_dirty_percent; do
  printf '%s=%s\n' "$p" "$(cat "/sys/module/zfs/parameters/$p")"
done
```

```text
spa_asize_inflation=24
spa_slop_shift=5
zfs_dirty_data_max=4294967296
zfs_dirty_data_max_percent=10
zfs_dirty_data_max_max=4294967296
zfs_delay_min_dirty_percent=60
```

The pool state read with `zpool list`,
`zpool get`,
`zfs get` and `zfs list` was:

```sh
# run from the repository root; state read at 2026-12-23T13:47:03-05:00
zpool get -Hpo name,property,value freeing,leaked,checkpoint,capacity,fragmentation,size,alloc,free zpcachyos
zfs get -Hpo name,property,value available,used,usedbysnapshots,usedbydataset,usedbychildren,usedbyrefreservation zpcachyos/ROOT/cos/home
zfs get -Hpo name,property,value copies,redundant_metadata,recordsize,compression,quota,refquota,reservation,refreservation zpcachyos/ROOT/cos/home
zpool get -Hpo value ashift zpcachyos
```

```text
zpcachyos       freeing        0
zpcachyos       leaked         0
zpcachyos       checkpoint     -
zpcachyos       capacity       96
zpcachyos       fragmentation  84
zpcachyos       size           3831110828032
zpcachyos       allocated      3688054857728
zpcachyos       free           143055970304
zpcachyos/ROOT/cos/home available          19472007168
zpcachyos/ROOT/cos/home used               1246752772096
zpcachyos/ROOT/cos/home usedbysnapshots    87380279296
zpcachyos/ROOT/cos/home usedbydataset     1031036960768
zpcachyos/ROOT/cos/home usedbychildren      128335532032
zpcachyos/ROOT/cos/home usedbyrefreservation               0
zpcachyos/ROOT/cos/home copies                  1
zpcachyos/ROOT/cos/home redundant_metadata      all
zpcachyos/ROOT/cos/home recordsize              32768
zpcachyos/ROOT/cos/home compression             zstd-3
zpcachyos/ROOT/cos/home quota                     0
zpcachyos/ROOT/cos/home refquota                  0
zpcachyos/ROOT/cos/home reservation               0
zpcachyos/ROOT/cos/home refreservation            0
12
```

Thus `zpool list` free (`132 GiB` at `14:02:46-05:00`) includes the slop reserve of
`119,722,213,376 bytes` (`111 GiB`),
and the space beyond the slop is about `21 GiB`;
the dataset `available` at `13:47:03-05:00` was `17 GiB`.
`zfs get available` is the number the `available` property returns through
`dsl_get_available` in `module/zfs/dsl_dataset.c:2655` to `2677`,
which also uses `ondiskonly=TRUE` ([dsl_dataset.c][dsl-available]).
This is why `df` and `zpool list` can both show gigabytes while the write reservation has little room beyond the slop.

### Reservation to refusal

A file write enters `zfs_write` in `module/zfs/zfs_vnops.c:864` to `880`,
holds the write with `dmu_tx_hold_write_by_dnode`,
and calls `dmu_tx_assign(tx, DMU_TX_WAIT)`
([zfs_vnops.c][zfs-write]).
File creation calls `dmu_tx_assign` with `DMU_TX_NOWAIT` in `module/os/linux/zfs/zfs_vnops_os.c:742` to `772`,
retries `ERESTART` after `dmu_tx_wait`,
and returns any other error,
including `ENOSPC`,
to the caller ([zfs_vnops_os.c][zfs-create]).

```c
// module/zfs/zfs_vnops.c, zfs-2.4.5, lines 867 to 879
dmu_tx_t *tx = dmu_tx_create(zfsvfs->z_os);
dmu_tx_hold_sa(tx, zp->z_sa_hdl, B_FALSE);
dmu_buf_impl_t *db = (dmu_buf_impl_t *)sa_get_db(zp->z_sa_hdl);
DB_DNODE_ENTER(db);
dmu_tx_hold_write_by_dnode(tx, DB_DNODE(db), woff, nbytes);
DB_DNODE_EXIT(db);
zfs_sa_upgrade_txholds(tx, zp);
error = dmu_tx_assign(tx, DMU_TX_WAIT);
if (error) {
    dmu_tx_abort(tx);
    if (abuf != NULL)
        dmu_return_arcbuf(abuf);
    break;
}
```

`dmu_tx_try_assign` sums each hold's `txh_space_towrite` into `towrite`,
converts it with `spa_get_worst_case_asize`,
and passes the result to `dsl_dir_tempreserve_space` in `module/zfs/dmu_tx.c:1132` to `1146` ([dmu_tx.c][tx-assign]).
`spa_get_worst_case_asize` in `module/zfs/spa_misc.c:1935` to `1941` returns
`MAX(lsize, 1 << spa_max_ashift) * spa_asize_inflation` ([spa_misc.c][worst-asize]).
`spa_asize_inflation` is `24` at `module/zfs/spa_misc.c:351`,
with the comment that the worst case is `(VDEV_RAIDZ_MAXPARITY + 1) * SPA_DVAS_PER_BP * 2 == 24`
([spa_misc.c][spa-constants]);
`man 4 zfs` describes the value as a worst-case estimate
and says lower values may be valid for a pool ([zfs.4][man-asize]).

```c
// module/zfs/spa_misc.c, zfs-2.4.5, lines 1935 to 1941
uint64_t
spa_get_worst_case_asize(spa_t *spa, uint64_t lsize)
{
    if (lsize == 0)
        return (0);  /* No inflation needed */
    return (MAX(lsize, 1 << spa->spa_max_ashift) * spa_asize_inflation);
}
```

Dirtying a buffer applies the same inflation again:
`dbuf_dirty` calls `dmu_objset_willuse_space(os, db->db.db_size, tx)`
in `module/zfs/dbuf.c:2462` to `2464` ([dbuf.c][dbuf-dirty]),
and `dmu_objset_willuse_space` computes `aspace = spa_get_worst_case_asize(os->os_spa, space)`
and adds it to `dd_space_towrite` through `dsl_dir_willuse_space`
in `module/zfs/dmu_objset.c:3046` to `3057` and `module/zfs/dsl_dir.c:1512` to `1534`
([dmu_objset.c][willuse],
[dsl_dir.c][dir-willuse]).

```c
// module/zfs/dmu_objset.c, zfs-2.4.5, lines 3047 to 3057
void
dmu_objset_willuse_space(objset_t *os, int64_t space, dmu_tx_t *tx)
{
    dsl_dataset_t *ds = os->os_dsl_dataset;
    int64_t aspace = spa_get_worst_case_asize(os->os_spa, space);

    if (ds != NULL) {
        dsl_dir_willuse_space(ds->ds_dir, aspace, tx);
    }

    dsl_pool_dirty_space(dmu_tx_pool(tx), space, tx);
}
```

`zfs_dirty_data_max` is `4,294,967,296` bytes (`4 GiB`) in the measured parameters,
and `dmu_tx_wait` waits while `dp_dirty_total` is at or greater than it in
`module/zfs/dmu_tx.c:1347` to `1365` ([dmu_tx.c][dirty-wait]).
Because dirtying records the inflated `aspace` in `dd_space_towrite`,
a full `4 GiB` dirty window is charged about `96 GiB` against the reservation.

`dsl_dir_tempreserve_space` first calls `arc_tempreserve_space` and then
`dsl_dir_tempreserve_impl` in `module/zfs/dsl_dir.c:1414` to `1468`
([dsl_dir.c][tempreserve]).
`dsl_dir_tempreserve_impl` computes `est_inflight` from `dsl_dir_space_towrite` plus `dd_tempreserved`,
and takes `used_on_disk` from `dd_used_bytes` in `module/zfs/dsl_dir.c:1287` to `1296` ([dsl_dir.c][tempreserve-impl]).
At the root directory it replaces `quota` with `dsl_pool_unreserved_space`,
which is `dsl_pool_adjustedsize` minus `metaslab_class_get_deferred`
in `module/zfs/dsl_pool.c:949` to `957` ([dsl_pool.c][pool-unreserved]),
and sets `ext_quota = quota >> 5`.

```c
// module/zfs/dsl_dir.c, zfs-2.4.5, lines 1337 to 1376
if (dd->dd_parent == NULL) {
    uint64_t avail = dsl_pool_unreserved_space(dd->dd_pool,
        (netfree) ?
        ZFS_SPACE_CHECK_RESERVED : ZFS_SPACE_CHECK_NORMAL);

    if (avail < quota) {
        quota = avail;
        retval = SET_ERROR(ENOSPC);
    }
}

ext_quota = quota >> 5;
if (quota == UINT64_MAX)
    ext_quota = 0;

if (used_on_disk >= quota) {
    if (retval == ENOSPC && (used_on_disk - quota) <
        dsl_pool_deferred_space(dd->dd_pool)) {
        retval = SET_ERROR(ERESTART);
    }
    /* Quota exceeded */
    mutex_exit(&dd->dd_lock);
    DMU_TX_STAT_BUMP(dmu_tx_quota);
    return (retval);
} else if (used_on_disk + est_inflight >= quota + ext_quota) {
    dprintf_dd(dd, "failing: used=%lluK inflight = %lluK "
        "quota=%lluK tr=%lluK\n",
        (u_longlong_t)used_on_disk>>10,
        (u_longlong_t)est_inflight>>10,
        (u_longlong_t)quota>>10, (u_longlong_t)asize>>10);
    mutex_exit(&dd->dd_lock);
    DMU_TX_STAT_BUMP(dmu_tx_quota);
    return (SET_ERROR(ERESTART));
}
```

`dmu_tx_assign` returns an error other than `ERESTART` immediately,
and for `ERESTART` with `DMU_TX_WAIT` it calls `dmu_tx_wait` and retries
in `module/zfs/dmu_tx.c:1250` to `1310` ([dmu_tx.c][tx-loop]).
The two outcomes from the source are therefore:

- `used_on_disk >= quota` returns `ENOSPC`,
  unless the shortfall fits within `dsl_pool_deferred_space`,
  in which case it becomes `ERESTART`.
- `used_on_disk + est_inflight >= quota + ext_quota` returns `ERESTART`,
  which a `DMU_TX_WAIT` caller turns into a wait for a transaction group sync and a retry.

`ENOSPC` on a file write therefore means the first branch held when the write entered `dmu_tx_assign`:
on-disk used was at or greater than the pool's unreserved quota at that instant,
not merely that `df` showed space at some other time.

### What the formula gives for this pool

The arithmetic in this section uses the measured `size`,
`free`,
`available`,
`spa_slop_shift`,
`spa_asize_inflation` and `zfs_dirty_data_max`.

```sh
# run from the repository root; 2026-12-23T14:02:46-05:00
pool=zpcachyos
ds=zpcachyos/ROOT/cos/home
size=$(zpool list -Hpo size "$pool")
free=$(zpool list -Hpo free "$pool")
avail=$(zfs get -Hpo value available "$ds")
shift=$(cat /sys/module/zfs/parameters/spa_slop_shift)
inflation=$(cat /sys/module/zfs/parameters/spa_asize_inflation)
dirty=$(cat /sys/module/zfs/parameters/zfs_dirty_data_max)
slop=$((size >> shift))
quota=$((size - slop))
ext=$((quota >> 5))
gib=1073741824
echo "date=$(date --iso-8601=seconds)"
echo "size=$size free=$free avail=$avail"
echo "slop=$slop quota=$quota ext_quota=$ext"
echo "asize_4K=$((4096 * inflation)) asize_32K=$((32768 * inflation))"
echo "dirty=$dirty dirty_times_inflation=$((dirty * inflation))"
echo "free_minus_slop_GiB=$(((free - slop) / gib)) avail_GiB=$((avail / gib))"
echo "slop_shift_6_GiB=$(((size >> 6) / gib)) extra_GiB=$((((size >> 5) - (size >> 6)) / gib))"
awk 'BEGIN { print "avail_14_9_GiB_div_24_MiB=" 14.9 * 1024 / 24 }'
```

```text
date=2026-12-23T14:02:46-05:00
size=3831110828032 free=142383833088 avail=18942525440
slop=119722213376 quota=3711388614656 ext_quota=115980894208
asize_4K=98304 asize_32K=786432
dirty=4294967296 dirty_times_inflation=103079215104
free_minus_slop_GiB=21 avail_GiB=17
slop_shift_6_GiB=55 extra_GiB=55
avail_14_9_GiB_div_24_MiB=635.733
```

The pool's `ashift` is `12`,
so the `1 << spa_max_ashift` term is `4096`.
`spa_get_worst_case_asize` therefore charges `max(lsize, 4096) * 24`:
a `4 KiB` write is charged `98,304` bytes and a `32 KiB` record (`recordsize=32768`) is charged `786,432` bytes,
`24` times its size.
The configured `zfs_dirty_data_max` of `4 GiB` is charged as `96 GiB` when the dirty window is full.
The pool has `132 GiB` free in `zpool list` at `14:02:46-05:00`,
of which `111 GiB` is the slop reserve,
leaving `21 GiB` beyond the slop and `17 GiB` in `available`.
The recorded `14.9 GiB` available reading works out to `635.733 MiB` of logical dirty data at `24` times,
before the `quota >> 5` extension of about `108 GiB` is counted.
Because the estimate is inflated by `24`,
a dirty burst reaches the reservation limit well before the pool has written that much actual space;
the `ERESTART` branch then makes writers wait for a transaction group sync,
and the `ENOSPC` branch fires when the on-disk accounting reaches the unreserved quota.

The `14.9 GiB` available reading was taken a minute after the `13:25:25-05:00` refusals,
so it does not show the pool state at the refusal.
The source branch that returns `ENOSPC` requires `used_on_disk >= quota` at that instant,
and the reading a minute after shows that space was back by the time of the record.
Which process freed that space in the interval is not established by the record.

### Where deleted space stays

Snapshots keep blocks that a live dataset deleted or overwrote.
In `module/zfs/dsl_dataset.c:294` to `361`,
`dsl_dataset_block_kill` frees a block only
when its birth transaction group is newer than `ds_prev_snap_txg`;
an older block goes on `ds_deadlist` with `dsl_deadlist_insert`,
and its space moves from `DD_USED_HEAD` to `DD_USED_SNAP` ([dsl_dataset.c][block-kill]).

```c
// module/zfs/dsl_dataset.c, zfs-2.4.5, lines 294 to 344 and 358 to 360
if (BP_GET_BIRTH(bp) > dsl_dataset_phys(ds)->ds_prev_snap_txg) {
    ...
    dsl_free(tx->tx_pool, tx->tx_txg, bp);
    ...
} else {
    dprintf_bp(bp, "putting on dead list: %s", "");
    ...
    dsl_deadlist_insert(&ds->ds_deadlist, bp, B_FALSE, tx);
    ...
    if (BP_GET_BIRTH(bp) > ds->ds_dir->dd_origin_txg) {
        dsl_dir_transfer_space(ds->ds_dir, used,
            DD_USED_HEAD, DD_USED_SNAP, tx);
    }
}
```

The `usedbysnapshots` property measures that space (`man 7 zfsprops` defines it as the
space that would be freed if all the dataset's snapshots were destroyed),
and it measured `87,380,279,296` bytes at `13:47:03-05:00`
([zfsprops.7][man-usedsnap]).
`zfs list -Ht snapshot` at `13:47:39-05:00` showed:

```sh
# run from the repository root; snapshot list at 2026-12-23T13:47:39-05:00
zfs list -Ht snapshot -o name,used,creation -s creation zpcachyos/ROOT/cos/home
```

```text
zpcachyos/ROOT/cos/home@before-checkout-migration-2026-12-13  52.1G  Sun Dec 13 16:08 2026
zpcachyos/ROOT/cos/home@autosnap_2026-12-23_18:00:00_hourly   29.1G  Wed Dec 23 13:00 2026
```

`/usr/local/sbin/zfs-space-guard` sets `LIMIT=85` and `KEEP=1` at lines 8 and 9,
selects only names matching `$DATASET@autosnap_` at line 44,
keeps the newest `KEEP` snapshots when no older autosnap is left at lines 45 to 47,
and destroys the oldest autosnap otherwise at line 50.
Its `wait_for_frees` function,
lines 23 to 35,
polls `zpool get -Hpo value freeing` and waits while it is nonzero.
At `13:25:00-05:00` the guard logged `pool at 96% (limit 85%)`,
and `only 1 snapshot(s) of zpcachyos/ROOT/cos/home left; keeping them`.
so the `29.1G` hourly snapshot stayed and the
manual `52.1G` snapshot is never a candidate because its name lacks `@autosnap_`.
Removing container images while that snapshot exists therefore frees no space until the
snapshot holding their blocks is destroyed.

Freed space also waits in two places before it is allocatable.
Metaslabs hold freed ranges in `ms_defer[txg % TXG_DEFER_SIZE]`
with `TXG_DEFER_SIZE` equal to `2` in `include/sys/txg.h:48` to `49`,
while `free_space > spa_get_slop_space(spa)` in `module/zfs/metaslab.c:4602` to `4668`
([txg.h][txg-defer],
[metaslab.c][metaslab-defer]).

```c
// module/zfs/metaslab.c, zfs-2.4.5, lines 4602 to 4619
defer_tree = &msp->ms_defer[txg % TXG_DEFER_SIZE];

uint64_t free_space = metaslab_class_get_space(spa_normal_class(spa)) -
    metaslab_class_get_alloc(spa_normal_class(spa));
if (free_space <= spa_get_slop_space(spa) || vd->vdev_removing ||
    vd->vdev_rz_expanding) {
    defer_allowed = B_FALSE;
}

defer_delta = 0;
alloc_delta = msp->ms_allocated_this_txg -
    zfs_range_tree_space(msp->ms_freed);

if (defer_allowed) {
    defer_delta = zfs_range_tree_space(msp->ms_freed) -
        zfs_range_tree_space(*defer_tree);
} else {
    defer_delta -= zfs_range_tree_space(*defer_tree);
}
```

`metaslab_class_get_deferred` at `module/zfs/metaslab.c:732` to `737` returns that deferred
space ([metaslab.c][get-deferred]);
`dsl_pool_unreserved_space` subtracts it from the write quota,
while `dsl_pool_adjustedsize` and therefore `df` do not subtract the `ms_defer` trees.
The second waiting place is the pool's `$FREE` directory:
`spa.c:512` to `524` reports its used bytes as `ZPOOL_PROP_FREEING`,
which is what `zpool get freeing` shows
([spa.c][freeing]);
it measured `0` at `13:47:03-05:00`.
The `zfs-space-guard` script waits for `freeing` to reach zero before it destroys another snapshot.

## Verification

Installed version:
`zfs version` reports `zfs-2.4.5-1` and `zfs-kmod-2.4.5-1`;
`uname --kernel-release` reports `7.3.9-2-cachyos`.
The source trace is from the `openzfs/zfs` tag `zfs-2.4.5`,
which resolves to commit `443d76f01410fe4e9365039b6950292a6a1d6119`;
every source link in this page is pinned to that commit and was opened in `agent-browser`.
No reproduction guest was made,
and no write was attempted on this host.
This page therefore rests on the source trace and the command outputs recorded here,
not on a reproduced refusal.

Refusal evidence:
the bounded journal read at `13:47:39-05:00` shows `ENOSPC` at `12:47:06` to `12:47:08`,
at `13:23:26` to `13:23:27`,
at `13:25:24` to `13:25:25`,
and at `13:28:09` to `13:28:10`.
The same read shows `file sink batch append failed: ENOSPC: no space left on device, write`
and `open` failures with `ENOSPC: no space left on device`.
Reading evidence:
the `df` command in `Symptom` shows `Avail` `19G`,
the state and formula commands in `Root cause` show `available` `17 GiB` and `zpool list` free `132 GiB`,
and the module-parameter command shows the values recorded in `Root cause`.

## Ways to have fewer refusals, and what each costs

No setting was changed;
these are options for the owner.

- More free room beyond the slop.
  Destroying or rotating snapshots that hold deleted blocks,
  or adding pool capacity,
  raises `available` and moves the on-disk quota farther away.
  Cost:
  destroying the `52.1G` manual snapshot or the `29.1G` hourly snapshot loses the
  restore point recorded by that snapshot;
  deleting a snapshot also consumes time and I/O
  while its blocks are freed.
  The `29.1G` hourly snapshot is kept by `KEEP=1` until a newer hourly snapshot exists and the guard destroys it;
  the manual snapshot is never touched by the guard.
- A smaller `spa_asize_inflation`.
  For this pool the source factors give `3`:
  no RAID-Z vdev means the `(VDEV_RAIDZ_MAXPARITY + 1)` term of `4` becomes `1`,
  and the `* 2` term was for `ddt_sync` ditto copies that `module/zfs/ddt.c:78` to `87` says are no longer written
  ([ddt.c][ddt-ditto]).
  `SPA_DVAS_PER_BP` is `3` in `include/sys/spa.h:362`,
  `VDEV_RAIDZ_MAXPARITY` is `3` in `include/sys/fs/zfs.h:932`,
  and the pool's MOS uses `spa_max_replication` = `3` while
  dataset metadata uses `copies=1` plus `redundant_metadata=all` for `2`
  (`module/zfs/dmu_objset.c:652`,
  `module/zfs/dmu.c:2400` to `2404` and `2542` to `2544`,
  `module/zfs/spa_misc.c:2227` to `2237`) ([spa.h][dvas],
  [zfs.h][raidz-max],
  [dmu_objset.c][mos-copies],
  [dmu.c][redundant],
  [dmu.c][copies-cap],
  [spa_misc.c][max-rep]).
  Cost:
  `spa_asize_inflation` is one module-wide parameter for every pool on the host;
  a lower value that fits this single-disk pool would under-reserve if a RAID-Z vdev,
  `copies>1`,
  deduplication or gang blocks appear,
  and the value is not per dataset.
  With `3`,
  a full `4 GiB` dirty window would be charged `12 GiB` instead of `96 GiB`.
- A different slop reserve.
  `spa_slop_shift` is `5`,
  so `size >> 5` is `119,722,213,376` bytes;
  `shift=6` gives `59,861,106,688` bytes and makes `55 GiB` more usable at the measured size
  (see `slop_shift_6_GiB` and `extra_GiB` in the formula output).
  Cost:
  the slop is the reserve that prevents unaccounted changes such as MOS changes from
  making the pool completely read-only,
  and it bounds worst-case allocation time;
  halving it halves that safety margin and the pool can approach a truly full state.
  This is also a module-wide parameter.
- Fewer writes at once.
  Lowering parallel writes,
  for example fewer concurrent build jobs,
  keeps `dd_space_towrite` and `dd_tempreserved` smaller;
  with `zfs_dirty_data_max=4 GiB` charged at `24` times,
  fewer dirty bytes mean the inflated `est_inflight` stays under the reservation threshold longer.
  Cost:
  lower write throughput and longer wall time for the same work.
  Lowering `zfs_dirty_data_max` itself (a module parameter at
  `module/zfs/dsl_pool.c:1473` to `1474`) would also shrink the dirty window but makes
  transaction groups sync more often and reduces batching;
  it does not add space
  ([dsl_pool.c][dirty-param]).

## What does not work

- Deleting the container images while the newest hourly snapshot holds their blocks frees no space;
  the measured `usedbysnapshots` and snapshot `used` values show the blocks stay charged to the snapshot,
  and the guard keeps that newest autosnap by `KEEP=1`.
  The separate failure of `podman image prune` on a full drive is recorded in
  [podman image prune fails with no space left on a full drive](podman-image-prune-fails-with-no-space-left-on-a-full-drive.md).
- Treating `zpool list` `FREE` as room for writes overstates usable room by the slop reserve;
  `df` and `zfs get available` exclude the slop but omit pending dirty space and
  the metaslab deferred frees that the write check includes.
- Reading the `14.9 GiB` available value a minute after `13:25:25-05:00` as the state at the refusal does not work;
  the `ENOSPC` branch in `dsl_dir_tempreserve_impl` requires `used_on_disk >= quota` at the instant of the call.
- Waiting for `zfs-space-guard` to free the `29.1G` hourly snapshot is not immediate;
  it only deletes older `@autosnap_` snapshots and keeps the newest one.

## Upstream filing decision

No upstream issue,
comment or draft was made.
No filing was requested,
and the behavior follows the documented worst-case estimate:
`man 4 zfs` states that the default `spa_asize_inflation` is a worst-case estimate and
that lower values may be valid for a given pool ([zfs.4][man-asize]).
The six-constraint audit,
recorded for completeness:

1. Is the refusal upstream's fault?
   No defect is claimed;
   the source documents the `24` factor as a worst-case estimate.
2. Can upstream fix it?
   A pool-specific estimate would be a design change,
   not a repair required here.
3. Does upstream support this use case?
   The man page explicitly discusses operating close to quota or capacity limits and choosing a more realistic factor.
4. Would the repository welcome a contribution?
   Not assessed because no filing or draft was made.
5. Would upstream likely fix it?
   Not assessed because no filing or draft was made.
6. Has a minimal fix been prototyped?
   No prototype was built because no filing was made.

`.out-of-scope/` was listed with `rg --files .out-of-scope`;
it holds no OpenZFS entry.
No upstream tracker search was run because no filing or draft was made.

[block-kill]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/dsl_dataset.c#L294-L361
[copies-cap]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/dmu.c#L2542-L2544
[dbuf-dirty]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/dbuf.c#L2460-L2464
[ddt-ditto]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/ddt.c#L78-L87
[dirty-param]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/dsl_pool.c#L1473-L1474
[dirty-wait]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/dmu_tx.c#L1347-L1365
[dir-space]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/dsl_dir.c#L1193-L1259
[dir-willuse]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/dsl_dir.c#L1512-L1534
[dsl-available]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/dsl_dataset.c#L2655-L2677
[dsl-space]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/dsl_dataset.c#L2913-L2922
[dvas]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/include/sys/spa.h#L362-L362
[freeing]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/spa.c#L512-L524
[get-deferred]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/metaslab.c#L732-L737
[man-asize]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/man/man4/zfs.4#L535-L542
[man-slop]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/man/man4/zfs.4#L575-L584
[man-usedsnap]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/man/man7/zfsprops.7#L385-L391
[max-rep]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/spa_misc.c#L2227-L2237
[metaslab-defer]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/metaslab.c#L4602-L4668
[mos-copies]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/dmu_objset.c#L646-L653
[pool-adjusted]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/dsl_pool.c#L897-L947
[pool-unreserved]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/dsl_pool.c#L949-L957
[raidz-max]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/include/sys/fs/zfs.h#L932-L932
[redundant]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/dmu.c#L2400-L2404
[spa-constants]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/spa_misc.c#L342-L393
[spa-slop]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/spa_misc.c#L1967-L2000
[tempreserve]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/dsl_dir.c#L1414-L1468
[tempreserve-impl]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/dsl_dir.c#L1287-L1376
[tx-assign]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/dmu_tx.c#L1132-L1146
[tx-loop]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/dmu_tx.c#L1250-L1310
[txg-defer]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/include/sys/txg.h#L48-L49
[willuse]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/dmu_objset.c#L3046-L3057
[worst-asize]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/spa_misc.c#L1935-L1941
[zfs-create]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/os/linux/zfs/zfs_vnops_os.c#L742-L772
[zfs-write]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/zfs_vnops.c#L864-L880

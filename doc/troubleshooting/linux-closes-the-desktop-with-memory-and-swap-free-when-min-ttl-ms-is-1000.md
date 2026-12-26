# CachyOS on kernel 7.3.9: the kernel closes desktop programs with memory and swap free when `min_ttl_ms` is 1000

Status:
**Written by Claude** on 2026-12-25.
The owner chose to set the value back to 100 that day
(question tool,
"Back to 100 (Recommended)").
Whether 100 prevents a repeat is not shown.

## Symptom

The owner,
at 16:46 on 2026-12-25:
"What just happened - looks like almost all of my odytty windows got closed."

Between 16:43:21 and 16:43:55 the kernel killed programs across the whole desktop:
both running odytty services with every terminal and Claude session in them,
Firefox,
Steam,
Telegram,
the Plasma panel,
the windows of IVPN and OpenSnitch,
CoolerControl,
pCloud and several agent runs.
That whole terminals closed for one killed program was systemd's doing,
and is mended
([its page](a-memory-kill-inside-a-terminal-closes-every-window-of-it.md)).
systemd logged for each service:

```text
The kernel OOM killer killed some processes in this unit.
Failed with result 'oom-kill'.
```

The kernel's own reports open with a line that names `kswapd0`,
the kernel's background reclaim thread,
and not a program that asked for memory:

```text
kswapd0 invoked oom-killer: gfp_mask=0xcc0(GFP_KERNEL), order=0, oom_score_adj=0
```

## Root cause

`/sys/kernel/mm/lru_gen/min_ttl_ms` was 1000.
The kernel documentation says of it:
[the OOM killer is triggered if this working set cannot be kept in memory][lru-thrash].

The code that does it is in `mm/vmscan.c`,
read at the tag `v7.3`
([lines 4229 to 4242][age-node]):

```c
// mm/vmscan.c, lru_gen_age_node
/*
 * The main goal is to OOM kill if every generation from all memcgs is
 * younger than min_ttl. However, another possibility is all memcgs are
 * either too small or below min.
 */
if (!reclaimable && mutex_trylock(&oom_lock)) {
	struct oom_control oc = {
		.gfp_mask = sc->gfp_mask,
	};

	out_of_memory(&oc);
```

Only `kswapd` runs this function
(`VM_WARN_ON_ONCE(!current_is_kswapd())` stands at its top),
and it looks at the age of the programs' pages,
not at how much memory or swap is free.
It is the file's only call of `out_of_memory`.
That is why the report names `kswapd0`,
and how a kill can come with memory and swap free.

The first report that was kept,
from 16:43:54,
shows that state:

- 12,325,492 kB free in the zone `Normal`,
  far over its high mark of 1,633,756 kB;
- 180,595,700 kB of 198,885,368 kB of swap free;
- about 4 GB of pages of programs in memory,
  anonymous and file pages together;
- about 22 GiB in kernel slabs.

ZFS held most of the rest.
Its cache read 26.9 GiB at 16:46:52,
17.8 GB of that metadata,
and `zfs_arc_max` was 0,
which sets no limit of ours.
With so few program pages left to age,
their generations turn over quickly,
so a guard that wants each to live a second trips early.
That last step is reasoning from the code and the numbers and was not measured.

This is shown for the kills whose reports were kept,
three opened by `kswapd0` from 16:43:54 on.
For the first ones,
which took the terminals,
Firefox and the panel from 16:43:21 on,
it is the best explanation and not proven,
because their reports are lost:
an ordinary shortage may have begun it.
At 16:40,
the last reading before,
4.5 GB of memory and 165 GB of swap were free.

### Where the value came from

An agent session raised it from 100 to 1000 on 2026-11-22,
after the desktop had frozen for about five minutes,
and the owner had it made permanent on 2026-11-24
([the freeze](desktop-freezes-while-many-agent-runs-thrash-zram-swap.md),
[the decision](../decision/memory-settings-persist-and-lfs-url-mask-shows-short-segments.md)).
Its effect was never shown.
The page on the freeze already warned that
"a one-second `min_ttl_ms` valve may kill an application to shed load".

## Verification

- Kernel `7.3.9-2-cachyos`;
  the source read is upstream's `v7.3`,
  not the distribution's patched tree.
- `cat /sys/kernel/mm/lru_gen/min_ttl_ms` read 1000 at 16:48.
- Kills whose report names `kswapd0`:
  three on 2026-12-25 at 16:43 and none before it in the kernel log since 2026-12-10,
  where every other report names the program that asked for memory.
- `atop` at 16:40:
  13.7 GB available,
  memory pressure 0%,
  no kill in the ten minutes before.

```sh
# doc/troubleshooting/linux-closes-the-desktop-with-memory-and-swap-free-when-min-ttl-ms-is-1000.md
# who asked for each kill: kswapd0 means this page, any other name an ordinary shortage
journalctl --dmesg --since "2 days ago" --no-pager | grep "invoked oom-killer"
cat /sys/kernel/mm/lru_gen/min_ttl_ms
```

### What took the memory

One `git worktree add` ran from 16:39:51 to 16:45:13
and copied 204,614 ignored files one by one,
by its own closing line.
It was started from another worktree and not from the main checkout.
The session whose command it was had a recorder running,
which kept ZFS's long write rounds from `/proc/spl/kstat/zfs/<pool>/txgs`:

```text
ROUND 998420 sync 57 s from 16:40:42 to 16:41:39, dirty 863 MB, read 6213 MB, written 1651 MB, reads 1022133, writes 108590
ROUND 998421 sync 135 s from 16:41:39 to 16:43:54, dirty 2318 MB, read 16264 MB, written 1680 MB, reads 1727375, writes 52762
```

All the kills fall into the end of the second round or the second after it.
The rounds added 289,326 and 362,947 entries to the pool's table of cloned blocks.
They hold everything written to the pool in that time,
not only this copy.
The 16 GB read fit the 17.8 GB of metadata read from the cache at 16:46:52.

Of the 197,342 files in the new worktree,
188,260 are at most 128 KiB and hold 1.1 of its 26.2 GiB.
A bound on such a copy in the Git wrapper is in work.

What is not known:

- How much memory was free at the first kill.
  The journal says `Missed 18765 kernel messages`,
  the first reports among them.
  The first report that was kept is 33 seconds younger than the first kill,
  when the terminals and Firefox had already gone.
- Whether the distribution's patches change `lru_gen_age_node`.

## Workaround in force

```sh
# doc/troubleshooting/linux-closes-the-desktop-with-memory-and-swap-free-when-min-ttl-ms-is-1000.md
echo 100 | sudo tee /sys/kernel/mm/lru_gen/min_ttl_ms
sudo rm -- /etc/tmpfiles.d/lru-gen-min-ttl.conf
```

Done on 2026-12-25 at 16:50:29-05:00 and read back as 100.
This kernel boots with 100 by itself,
so no file is needed to keep it.

What it gives up:
the desktop froze on 2026-11-22 with the value at 100,
and it may do so again under such a load.
A value of 0 would turn these kills off,
and was offered and not chosen.

After such a kill,
start the firewall's window again,
because a prompt nobody answers becomes a block:
`systemctl --user start 'app-opensnitch_ui@autostart.service'`.

## What does not work

- **More swap:**
  165 GB were free three minutes before the first kill,
  and about 180 GB at the first report that was kept.
- **Looking for the program that used the memory:**
  the programs held about 4 GB,
  and the ones killed were not the cause.
- **A fixed limit for the ZFS cache (`zfs_arc_max`),
  judged from a measurement and not tried:**
  ZFS already gives memory back by itself
  (`zfs_arc_sys_free` is 8 GiB here).
  Over one hour of ordinary work with several sessions on 2026-12-25
  (17:00 to 18:00,
  one reading a minute of `/proc/spl/kstat/zfs/arcstats`),
  the cache held 14.7 to 29.6 GiB.
  In the 7 readings in which ZFS had lowered its own target to the smallest value,
  1.9 GiB,
  it still held 15.5 to 21.7 GiB,
  almost all of it about files and folders and hardly any file contents.
  So a limit under about 15 GiB is one the cache was not seen to reach.
  The cache is no waste either:
  it answered 94% of the reads,
  and 5,354 times a second something was asked for that it had thrown out shortly before.
  Programs waited for memory during 0.38% of that hour.

## Upstream filing decision

Nothing to file.

1.  **Is it upstream's fault?**
    No:
    the documentation describes this kill,
    and the value was ours.
2.  **Can upstream fix it?**
    Not asked,
    since the first constraint fails.
3.  **Do they support this use?**
    Yes,
    the setting is documented.
4.  **Would they welcome a report?**
    Not looked up,
    for the same reason.
5.  **Would they likely fix it?**
    Not looked up,
    for the same reason.
6.  **Is there a prototype?**
    None is needed.

[lru-thrash]: https://github.com/gregkh/linux/blob/v7.3.5/Documentation/admin-guide/mm/multigen_lru.rst?plain=1#L71-L82
[age-node]: https://github.com/torvalds/linux/blob/c03c1a14507dfaf8b856c2608f9ac216021fc222/mm/vmscan.c#L4229-L4242

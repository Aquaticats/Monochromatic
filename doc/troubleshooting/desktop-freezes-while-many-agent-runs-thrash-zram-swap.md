# CachyOS on kernel 7.3.5: many agent runs push memory into compressed swap and the desktop freezes for minutes

Note 2026-12-16T23:25:58-05:00:
`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` left the tree on 2026-11-23 in `f0f870e305`.

Status:
of the two kernel settings described under "Workarounds applied at runtime and measured once without verification",
`vm.watermark_scale_factor` 125 is in force,
and `min_ttl_ms` went back to 100 on 2026-12-25,
because at 1000 it closed the desktop's programs
([what happened](linux-closes-the-desktop-with-memory-and-swap-free-when-min-ttl-ms-is-1000.md)).
Their effect is **unverified**:
one later reading under a lighter load is recorded here,
and the comparison that would show whether they prevent a repeat has not been made.
Nothing in this document is a verified workaround,
and nothing here is approved or final;
the project's owner declares the work complete.

Every figure in this document was measured on the machine on 2026-11-22 by the coordinating agent session.
That session recorded each one in its findings file,
and the later reading in its own counters file.
The few figures this document adds are each named with the read-only command that produced them,
and a figure derived from others is marked arithmetic.
Times are local,
UTC-05:00,
at the precision the measurement recorded.
Most carry seconds;
the atop samples and the 21:01 `/proc/vmstat` read carry minutes.

## Symptom

The owner,
at about 20:57:
"My system was just stuck for like 5 minutes.
Might be a us problem."
The desktop stopped answering for about five minutes and then came back.
Nothing crashed,
nothing was killed,
and no line in the `dmesg` reads named a failing program.
While it hung,
one coordinating session had this running,
all of it started by that session or its agents:
6 guest machines,
an uncounted number of whole container test gates of `package/git-policy/cli`
(the session recollected 3 to 4,
and the later reading records that the number was not counted),
several Rust builds,
7 Pi rounds and 9 Sonnet passes.

The person meets a machine that ignores input.
The machine shows the following.

### The pressure files

`/proc/pressure/memory`,
read at 2026-11-22T20:56:41-05:00:

```text
some avg10=5.28 avg60=33.46 avg300=47.05
full avg10=4.79 avg60=32.21 avg300=45.76
```

The kernel documentation defines the `full` line as
[the share of time in which all non-idle tasks are stalled on a given resource simultaneously][psi-full],
and calls time spent there thrashing.
It also calls the percentages [recent trends over ten, sixty, and three hundred second windows][psi-windows],
with the exact stalled time exported in microseconds as `total=`.
So `full avg300=45.76` is a 300-second trend ending at that read,
not an exact fraction of the freeze,
and no pair of `total=` readings brackets the freeze,
so the exact stalled time for it cannot be recovered from what was recorded.

The same second's I/O and CPU files read:

```text
/proc/pressure/io:  some avg300=48.45 full avg300=3.09
/proc/pressure/cpu: some avg300=22.35
```

Those numbers separate the resources only in `full`:
I/O's `full avg300` is 3.09 against memory's 45.76,
while I/O's `some avg300` 48.45 is slightly above memory's 47.05.
CPU `full` is defined as zero at system level,
so the CPU comparison is `some` only.
What the three files support is that the all-task stall was on memory.

`uptime` at the same second reported a load average of 156.76 over one minute,
208.56 over five minutes,
and 126.46 over fifteen.
`free --mebi` at the same second reported memory used 50343,
free 10109,
shared 14014,
available 12809,
and swap used 35687 of 63151.

### The activity log

`atopsar -r /var/log/atop/atop_20261122 -m` and `-s`,
ten-minute samples:

- 2026-11-22T20:50:00-05:00:
  memfree 1966M,
  cached 20899M,
  slab 4643M,
  swap free 21774M of 63151M,
  pagescan 65984/s,
  swapin 28182/s,
  swapout 35512/s,
  and commit space 141908M against a limit of 94728M.
- 2026-11-22T21:00:00-05:00:
  memfree 5108M,
  cached 11434M,
  swap free 24382M,
  pagescan 4681429/s,
  swapin 23063/s,
  swapout 29510/s,
  and commit space 124016M.

The 21:00 sample's page scan rate is in the millions per second,
while the 20:50 sample's is in the tens of thousands.

### The kernel's own "blocked for more than" lines

`journalctl --dmesg`,
at 2026-11-22T20:55:27-05:00:

```text
INFO: task worker:2986026 blocked for more than 123 seconds.
INFO: task worker:301926 blocked for more than 123 seconds.
```

Both are threads of `qemu-system-x86` (tgid 847644 and 3112795),
both in `fdatasync`.
From there the stack runs through `zpl_fsync` and `zfs_fsync` to `zil_commit_flags`,
then `zil_commit_impl`,
and waits in `cv_wait_common`.
So two guests' disk flushes waited over two minutes inside ZFS's intent log.
`systemd-journald` logged the same second:

```text
Under memory pressure, flushing caches.
```

### The swap device

Swap is zram only.
At 2026-11-22T20:56:41-05:00 `free --mebi` reported 35687 MiB of 63151 in use,
which is 57% of the swap (arithmetic).
At 2026-11-22T21:01-05:00 `zramctl --output-all` showed `/dev/zram0` alone:
zstd,
priority 100,
disk size 61.7G,
DATA 37.2G compressed to COMPR 14G,
TOTAL 14.3G,
MEM-USED peak 17.8G,
and a ratio of 2.5979,
which is 60% of the device in DATA (arithmetic).
At 2026-11-22T21:47:55-05:00 it held DATA 41.2G in TOTAL 13.7G,
which is 67% (arithmetic).
The device never filled.

### The signature, in one place

- `/proc/pressure/memory` with `full` tracking `some` closely over minutes:
  every task stalled,
  not a few.
- `journalctl --dmesg` "blocked for more than N seconds" lines for tasks that are not the desktop's own.
- `zramctl` and `/proc/swaps` showing a zram-only swap device carrying most of the machine's swapped data,
  with the machine's own programs' pages among the swapped.

## Root cause

The cause has two layers,
kept apart.
First,
what the running jobs asked of memory at that moment,
and what let the sum fit at all.
Second,
why the shortage turned into a frozen desktop instead of merely slow jobs.

### What the running jobs asked of memory

From atop's per-process records summed by program name at 2026-11-22T20:50:00-05:00,
by the coordinating session's script `sum-memory-by-program-from-the-activity-log.ts`:

- All processes together:
  resident 38383 MiB,
  swapped 14574 MiB.
- `qemu-system-x86`,
  6 guests:
  resident 19888 MiB,
  swapped 147 MiB.
- `rustc`,
  132 processes recorded in the interval:
  resident 4772 MiB,
  swapped 2157 MiB.
- A build script,
  the scanner's `build.rs`,
  removed on 2026-12-30:
  resident 2912 MiB,
  swapped 0 MiB.
- `helium`,
  the browser,
  41 processes:
  resident 2776 MiB,
  swapped 3596 MiB.
- `node-MainThread`:
  resident 1516 MiB,
  swapped 1222 MiB.
- `claude`:
  resident 1351 MiB,
  swapped 625 MiB.
- `pi`,
  6 processes:
  resident 1061 MiB,
  swapped 518 MiB.
- `git`,
  3788 processes recorded:
  resident 803 MiB,
  swapped 0 MiB.
- `mise`:
  631 MiB resident,
  82 MiB swapped.
- `cargo`:
  226 MiB resident,
  43 MiB swapped.
- `plasmashell`:
  166 MiB resident,
  311 MiB swapped.

Swap in use system-wide was 41377 MiB at that 20:50 sample,
of which those processes account for 14574 MiB.
The other 26803 MiB is in no process's own swap figure;
the findings attribute it to swapped shared memory,
guest memory and memory-backed file systems among them,
including the test gate's fixture file system,
and the split between those was not measured.

Summed,
the readings at 20:50 and 21:01 put physical use near the machine's 61.7 GiB:
resident process memory 38383 MiB,
which is 37.5 GiB,
and a sum of per-process figures,
so a shared page counts once per process that maps it;
kernel slab 4643M,
which is 4.5 GiB;
and zram's TOTAL 14.3G at 21:01 with MEM-USED peak 17.8G.
Taken with TOTAL the sum is about 55 GiB,
and taken with the peak about 59 GiB (arithmetic).
40.4 GiB was swapped at that moment (41377 MiB).

Commit space exceeded its limit at both atop samples:
141908M against a limit of 94728M at 20:50,
and 124016M at 21:00.
The machine runs `vm.overcommit_memory = 0` (`sysctl`,
read on 2026-11-23),
the default mode in which the kernel rejects only obvious overcommits,
so those samples are reported here and are not used as a shortage.

The numbers support one measured statement and one inferred one.

- Measured:
  40.4 GiB of swapped memory occupied 14.3G of zram TOTAL at 21:01,
  a ratio of 2.5979.
  Inferred:
  without compression,
  that data could not have stayed resident beside 37.5 GiB of resident memory and 4.5 GiB of slab on 61.7 GiB,
  so compressed swap is what made the workload fit.
- Measured:
  the browser had 3596 MiB swapped,
  `plasmashell` 311 MiB,
  and `opensnitch-ui` 985 MiB.
  Plausible and unmeasured:
  a person whose window manager's pages are being reclaimed sees a frozen desktop,
  because the programs that would draw a busy indicator need those pages back.

### Why the desktop froze instead of running slowly

`kswapd` is the kernel's background reclaim thread.
It frees memory ahead of allocations so that an allocating task rarely has to reclaim for itself,
and its headroom is set by `vm.watermark_scale_factor`.
The kernel's own documentation defines the unit and the default in the
[`watermark_scale_factor` section][vm-watermark]:

```text
The unit is in fractions of 10,000. The default value of 10 means the distances between watermarks are 0.1% of
the available memory in the node/system. The maximum value is 3000, or 30% of memory.
```

The same section names the signal this machine showed and the knob that answers it,
[under `watermark_scale_factor`][vm-allocstall]:

```text
A high rate of threads entering direct reclaim (allocstall) or kswapd going to sleep prematurely
(kswapd_low_wmark_hit_quickly) can indicate that the number of free pages kswapd maintains for latency reasons is
too small for the allocation bursts occurring in the system. This knob can then be used to tune kswapd
aggressiveness accordingly.
```

The kernel source shows the two paths those counters count.
When an allocation cannot be served from the free lists,
the slow path calls `__alloc_pages_direct_reclaim`,
which marks the task as stalled for PSI and then reclaims synchronously
([`mm/page_alloc.c` 4470 to 4482 at v7.3.5][page-alloc-direct]):

```c
// mm/page_alloc.c:4470-4482, linux v7.3.5
/* The really slow allocator path where we enter direct reclaim */
static inline struct page *
__alloc_pages_direct_reclaim(gfp_t gfp_mask, unsigned int order,
		unsigned int alloc_flags, const struct alloc_context *ac,
		unsigned long *did_some_progress)
{
	struct page *page = NULL;
	unsigned long pflags;
	bool drained = false;
	int reclaim_order = ac->reclaim_compact_order;

	psi_memstall_enter(&pflags);
	*did_some_progress = __perform_reclaim(gfp_mask, reclaim_order, ac);
```

Before that,
the same slow path asks the background thread to catch up with `wakeup_kswapd`
([`mm/page_alloc.c` 4520 to 4528][page-alloc-wakeup]):

```c
// mm/page_alloc.c:4520-4528, linux v7.3.5
	for_each_zone_zonelist_nodemask(zone, z, ac->zonelist, highest_zoneidx,
					ac->nodemask) {
		if (!managed_zone(zone))
			continue;
		if (last_pgdat == zone->zone_pgdat)
			continue;
		wakeup_kswapd(zone, gfp_mask, reclaim_order, highest_zoneidx);
		last_pgdat = zone->zone_pgdat;
	}
```

The synchronous reclaim those allocations enter is `try_to_free_pages`
([`mm/vmscan.c` 6779 to 6793][vmscan-ttfp]):

```c
// mm/vmscan.c:6779-6793, linux v7.3.5
unsigned long try_to_free_pages(struct zonelist *zonelist, int order,
				gfp_t gfp_mask, const nodemask_t *nodemask)
{
	unsigned long nr_reclaimed;
	struct scan_control sc = {
		.nr_to_reclaim = SWAP_CLUSTER_MAX,
		.gfp_mask = current_gfp_context(gfp_mask),
		.reclaim_idx = gfp_zone(gfp_mask),
		.order = order,
		.nodemask = nodemask,
		.priority = DEF_PRIORITY,
		.may_writepage = 1,
		.may_unmap = 1,
		.may_swap = 1,
	};
```

The watermarks those paths compare against were not read before the change.
At 2026-11-22T21:47:55-05:00,
with the factor at 125,
`/proc/zoneinfo` gave min 66 MiB,
low 855 MiB and high 1,645 MiB,
so kswapd wakes under about 855 MiB free and reclaims until about 1,645 MiB is free.
At the factor 10 the same rule gives a step of about 63 MiB,
so low about 129 MiB and high about 192 MiB,
which the reading file marks computed from the kernel's rule.
Whether about 129 MiB of low watermark is enough for this workload's allocation bursts is this document's inference;
it was not measured.

The counters recorded at 2026-11-22T21:01-05:00 are consistent with that reading,
and they are cumulative from boot (3 days 9 hours),
so they cannot show what happened during the five minutes:

- `pgscan_direct 7252497503` against `pgscan_kswapd 3998833981`:
  over the boot,
  allocating tasks scanned more pages themselves than the background thread did.
- `pgsteal_direct 2111178042` against `pgsteal_kswapd 2640168318`.
- `allocstall_normal 67950` and `allocstall_movable 49656`:
  allocation attempts that had to enter direct reclaim.
- `kswapd_low_wmark_hit_quickly 862758` against `kswapd_high_wmark_hit_quickly 96`:
  the background thread woke and went back to sleep almost every time without building a cushion,
  which is the second half of the documented signal.
- `compact_stall 91031` with `compact_fail 55725`,
  and `thp_fault_alloc 11278918` against `thp_fault_fallback 11369066`.
- `pswpin 2496422265`,
  `pswpout 3331029563`,
  and `oom_kill 14`.

That chain is a supported hypothesis rather than a shown cause:
it says direct reclaim dominated this boot,
not that every allocating task reclaimed during the freeze.
The nearest windowed evidence is the atop sample at 2026-11-22T21:00:00-05:00,
whose ten minutes contain the stall and whose page scan rate is 4681429/s.
What would show the mechanism during the incident is a delta of the same counters across it,
or a trace of direct reclaim while it runs,
and neither was taken.

The mechanism the documentation describes,
and this document infers,
is that when the background thread keeps too small a cushion,
allocations take the synchronous path,
and each such task's progress waits on page scans and on zram's compress and decompress path.
PSI's `full` line measures the resulting all-task stall directly,
and the slow path marks the stall at `psi_memstall_enter`,
but the readings taken do not tie a particular allocation to a particular stall.

### Nothing shed load

The multi-gen LRU's thrash valve was nearly shut.
`/sys/kernel/mm/lru_gen/min_ttl_ms` read 100.
No file under `/usr/lib` or `/etc` sets that value:
searching the `tmpfiles.d`,
`udev` and `systemd` files for `min_ttl` on 2026-11-22 finds nothing.
So the value the kernel boots with is the documented default of 0,
and 100 was already a runtime departure of unknown origin.
The kernel documentation's [thrashing-prevention section][lru-thrash] says what the number protects:

```text
Users can write N to min_ttl_ms to prevent the working set of N milliseconds from getting evicted. The OOM killer
is triggered if this working set cannot be kept in memory. In other words, this option works as an adjustable
pressure relief valve, and when open, it terminates applications that are hopefully not being used.

Based on the average human detectable lag (~100ms), N=1000 usually eliminates intolerable janks due to
thrashing. Larger values like N=3000 make janks less noticeable at the risk of premature OOM kills.

The default value 0 means disabled.
```

At 100 milliseconds the valve protected a tenth of a second of working set,
which is nothing against a five-minute stall,
and the associated kill never came:
`oom_kill` read 14 at 21:01 and 14 again at 21:07:19.

`systemd-oomd` never matched its thresholds on the samples taken.
Its `oomctl` output records a swap used limit of 90.00%,
memory pressure monitored only for `/system.slice` (80%,
30 s),
and every user slice monitored for swap use only.
Swap use never neared 90% (35687 of 63151 MiB at 2026-11-22T20:56:41-05:00),
and memory pressure was monitored for the system slice rather than the user's,
so no oomd action was selected on those samples.

The findings also record two guests' flushes waiting over two minutes inside ZFS's intent log,
the `dmesg` lines quoted in "Symptom".
Whether memory reclaim or the disk made ZFS that slow is not established,
so this document does not use those waits as cause.
The ZFS ARC was far below its ceiling at 21:00:
`size` 6123719120 against `c_max` 65146339328 and `c_min` 2069377536.
Its peak and its reclaim behaviour were not measured,
so that reading rules out a full cache rather than a cache contribution.
(Note of 2026-11-25:
a later reading measured the ARC giving back 17.6 GB while the kernel swapped;
see "`zfs_arc_sys_free`,
from 2.16 GiB to 8 GiB".)

### The owner's position, and the measurements beside it

The owner,
in the session's question tool:
"I am confident we have enough memory.
We have 64G of physical RAM.
There's no way that isn't enough.
We might have to change our swap or zram or whatever conf."

Beside that position the same session's measurements put these:

- Physical RAM really is 64G:
  `/proc/meminfo` reads `MemTotal: 64668048 kB`.
- Resident process memory at 2026-11-22T20:50:00-05:00 was 38383 MiB (37.5 GiB) and kernel slab 4643M (4.5 GiB),
  and 40.4 GiB was swapped out and held compressed in 14.3G of zram TOTAL.
- Commit space exceeded its limit at both atop samples (141908M against 94728M at 20:50,
  124016M at 21:00),
  in the default overcommit mode.
- Compressed swap is what carried the difference (inferred),
  so the owner's second sentence,
  "We might have to change our swap or zram or whatever conf",
  describes what was then changed:
  the two kernel settings in "Workarounds applied at runtime and measured once without verification".

## Verification

### Versions under test

- Kernel `7.3.5-1-cachyos` (`uname --kernel-release`,
  read on 2026-11-22).
- `systemd 262.2-1` and `zram-generator 1.2.1-1.1` (`pacman --query systemd zram-generator`).
- `cachyos-settings 1:1.4.5-1`,
  built 2026-11-20 (`pacman --query --info cachyos-settings`).
- Swap is zram only:
  `/proc/swaps` lists `/dev/zram0` alone,
  and `zramctl` reports zstd on a 61.7G device.

### The reads

```sh
# doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md
cat /proc/pressure/memory /proc/pressure/io /proc/pressure/cpu
cat /proc/vmstat
cat /proc/zoneinfo
free --mebi
uptime
zramctl --output-all
oomctl
journalctl --dmesg | rg 'blocked for more than'
atopsar -r /var/log/atop/atop_20261122 -m
atopsar -r /var/log/atop/atop_20261122 -s
sysctl vm.watermark_scale_factor vm.watermark_boost_factor vm.overcommit_memory
cat /sys/kernel/mm/lru_gen/min_ttl_ms
```

### Catalog: what the stall looked like

There is no clean catalog in this round:
no reading was taken with the machine at rest under a workload comparable to the freeze.
The catalogs here are the stall,
a baseline taken after it,
and one later reading under a lighter load.
The stall's discriminating values are:

- memory pressure `some avg300=47.05` and `full avg300=45.76` at 20:56:41,
  as 300-second trends;
- page scan 4681429/s and commit space 124016M at 21:00:00;
- `pgscan_direct 7252497503` above `pgscan_kswapd 3998833981`,
  with `kswapd_low_wmark_hit_quickly` 862758 against `kswapd_high_wmark_hit_quickly` 96,
  cumulative since boot at 21:01;
- two "blocked for more than 123 seconds" lines at 20:55:27;
- zram holding DATA 37.2G in TOTAL 14.3G at 21:01,
  60% of a 61.7G device (arithmetic),
  with no disk swap configured.

### Catalog: the baseline snapshot, taken at 2026-11-22T21:07:19-05:00

Recorded immediately before the two settings were applied,
so the next comparison subtracts it:

```text
pgsteal_kswapd 2652454685
pgsteal_direct 2115564415
pgscan_kswapd 4016504058
pgscan_direct 7259376568
pswpin 2509028963
pswpout 3344818944
allocstall_normal 68002
allocstall_movable 49708
pgmajfault 3330732813
kswapd_low_wmark_hit_quickly 865287
kswapd_high_wmark_hit_quickly 96
pageoutrun 891970
oom_kill 14
compact_stall 91079
some avg10=4.20 avg60=4.51 avg300=9.20 total=5378263857
full avg10=4.18 avg60=4.33 avg300=8.82 total=5254545044
some avg10=2.82 avg60=2.10 avg300=8.06 total=6510863605
full avg10=1.20 avg60=0.64 avg300=1.03 total=4813209115
```

The last four lines are the pressure counters in the order the file records them:
`/proc/pressure/memory` (some,
then full),
then `/proc/pressure/io` (some,
then full).

This snapshot is after the stall,
so it is a floor rather than a quiet baseline:
memory `full avg300` still reads 8.82 there,
and `allocstall_normal` rose from 67950 to 68002 between 21:01 and 21:07:19.
That is why it is the right number to subtract and a poor number to call "before".

### Catalog: the reading 2,436 seconds after the settings, at 2026-11-22T21:47:55-05:00

The coordinator read the same counters again 2,436 seconds after the baseline.
Differences against the 21:07:19 snapshot,
from `counters-forty-minutes-after-the-two-settings.txt`:

- kswapd did 80.9% of the scanning in this window:
  `pgscan_kswapd` +106,248,316 and `pgscan_direct` +25,149,865,
  against 35.6% cumulative before the change;
- memory `full` pressure over the window was 3.95% of the time,
  a `total=` delta of 96,200,010 microseconds,
  and `some` was 4.12%;
- `allocstall_normal` +1,015 and `allocstall_movable` +1,628,
  `kswapd_low_wmark_hit_quickly` +16,583 and `kswapd_high_wmark_hit_quickly` +3,
  and `oom_kill` +0;
- swap traffic stayed heavy:
  `pswpin` +59,812,740 and `pswpout` +74,167,231,
  24,554 and 30,446 pages a second,
  with zram holding DATA 41.2G in TOTAL 13.7G (67% of the device,
  arithmetic) and swap at 43,589 of 63,151 MiB;
- free memory 16,241 MiB,
  load average 24.68,
  30.11 and 33.62,
  and five guests and one gate running at the reading.

The watermarks in force at factor 125,
from `/proc/zoneinfo` at that reading:
min 66 MiB,
low 855 MiB,
high 1,645 MiB.
The same rule at factor 10 gives low about 129 MiB and high about 192 MiB,
a step of about 63 MiB,
which the file marks computed.

This is not the comparison in "The comparison that would verify the change".
The load is not shown comparable:
free memory was 16,241 MiB here against 1,966 MiB at 20:50,
and one gate ran here against six guests and an uncounted number of gates at the freeze.
The two settings were applied together,
so nothing here separates them.
What it shows is that the settings were in force under heavy swap traffic without a reported stall;
what it does not show is that they prevent a repeat.

### Catalog: a rising stall from one capped container, at 2026-11-24T19:20:00-05:00

The all-task memory stall rose while the host had memory to spare.
Readings of `/proc/pressure/memory`,
`some` line,
in order:
avg10 4.82,
avg60 3.91,
avg300 2.35;
then avg10 5.14,
avg60 4.84,
avg300 2.92;
then,
at 2026-11-24T19:23:08-05:00,
avg10 1.21,
avg60 2.79,
avg300 2.87,
falling.
`free --mebi` gave 27,529 to 30,132 MiB available across those readings,
and zram held 6.5G of swap.

One cgroup carried the stall.
Each user cgroup's own `memory.pressure` with a nonzero avg10 was listed:
the image build container of a whole wrapper gate
(`crun-buildah-buildah3181108216.scope`,
started by `podman build --memory=2g --cpu-quota=400000`)
read avg10 6.48 and avg60 4.79 at `memory.current` 2,047 MiB against `memory.max` 2,147,483,648 bytes,
while it compiled the crate's tests (`cargo nextest run --no-run`);
`app.slice` above it read 3.88 and 2.55 only because it contains that container,
and the only other nonzero reading was a Pi round's 0.01.
Running at the time:
that gate,
one guest of 7.8 GiB,
and five Pi rounds.

So the all-task figure rises when one container presses against its own cap,
with the host far from the 1,966 MiB free of the freeze.
A start check that reads only the all-task figure pauses for that stall too;
listing each cgroup's `memory.pressure` names where it comes from.
One Pi round was started inside this window,
by a command that read the figure and started the round in the same call,
so the reading could not stop it.
The 2 GiB cap of the gate's image build is the repository's shared test-container default
(`package/container-limit/core`),
and no measurement of that build's memory is recorded.
That measurement now exists,
and the cap it sized is gone from the build:
see "The capped build's stall,
measured and given its own bound,
2026-11-24T19:51-05:00" below.

### The capped build's stall, measured and given its own bound, 2026-11-24T19:51-05:00

The container the catalogue in section `The capped build's stall, measured and given its own bound, 2026-11-24T19:51-05:00` names is the gate's image build,
and its 2 GiB was the repository's shared test-container default rather than a measurement of that build.
Three arms of the same build,
one `podman build --no-cache` each at the gate's four compile jobs,
with every build container's own cgroup read every 250 ms,
measured what the steps need:

- Under a 10 GiB cap no step met,
  the compile of the wrapper's own sources peaked at 5,363.4 MiB with 0.1 s of stall in 87.2 s.
- Under the shared 2 GiB that same step sat at 2,048 MiB for 196 s:
  `memory.events` `max` 149,888,
  some avg10 22.33 at its highest,
  29.8 s of stall,
  and 197.1 s to finish.

The build now has a bound of its own,
8 GiB,
1.53 times that measured peak,
separate from the suite's and Clippy's 2 GiB,
and `--memory <size>` bounds both for a host that has less to give (issue 6455).
A second round measured the same 2 GiB killing rather than slowing a test compile it ran in a `podman run` container,
where the test `rustc` died with `signal: 9, SIGKILL` at `--cpus=4` and at `--cpus=2` and the same command
compiled and ran at `--memory=4g` (that round's comment on issue 6455,
2026-11-24),
so the shared default was too small for this compile on either side of the gate.
`doc/planning/git-policy-cli-cachyos-test-containers.md`,
"The image build's own memory bound,
measured 2026-11-24",
holds the arms,
their ratios and the arithmetic.

### A lib-test recompile under the gate's 2 GiB cap, at 2026-11-24T20:12:35-05:00

The gate's test image `localhost/git-policy-native-test:gate-main-f3b710cbc9` was built from `main` at `f3b710cbc9`,
and a run container of it mounted one worktree's crate sources read-only over the image's own,
so the wrapper's subject layer recompiled there as it does in a gate's image build.
With `--memory=2g`,
the `rustc` that compiles the crate's lib test was killed by the kernel (`signal: 9, SIGKILL`) before any test ran,
at `--cpus=4` and again at `--cpus=2`;
the same command with `--memory=4g --cpus=4` compiled and ran,
`Summary 8 tests run: 8 passed` under a filter for one module.
Two arms ran each way,
a control before its fix and after it,
and only the compile failed at the 2 GiB bound,
never a test.
Each run was its own `systemd-run --user` scope with a fixture tmpfs and `CLI_GIT_TEST_ROOT`,
the gate's own fixture layout.
The logs are in `~/temp/agent/fix-preflight-dirty-source-test-without-dev-zfs-2026-11-24/keep/`
(scratch,
deleted on 2026-11-27;
what this record uses from it is stated here).
What this does not measure is the gate's build itself:
that container's swap allowance and its own peak were not read here,
so the numbers bound a recompile in a run container and not the build.

### The comparison that would verify the change

No such comparison has been made.
This is the one that would settle it.
A start read of a lighter load was taken at 2026-11-23T19:26:55-05:00,
with both settings in force:
four guests,
one whole container gate,
and Rust builds inside several Pi rounds
(`counters-at-the-start-of-the-load-of-2026-11-23-evening.txt` in
`~/temp/agent/desktop-froze-under-agent-runs-memory-stall-2026-11-22/keep/`).
(scratch,
deleted on 2026-11-27;
what this record uses from it is stated here).
Its end read was taken at 2026-11-23T19:42:03-05:00,
just after the gate ended,
with both settings still in force
(`counters-at-the-end-of-the-load-of-2026-11-23-evening.txt` beside the start read;
the rates by `compare-two-reads-as-rates.ts` in the folder above,
kept as `rates-between-the-two-reads-of-2026-11-23-evening.txt`).
Over the 908 seconds:

- kswapd did 72.4% of the scans
  (`pgscan_kswapd` 37,438 per second against `pgscan_direct` 14,249);
- `allocstall_normal` rose by 45 and `allocstall_movable` by 77;
- `kswapd_low_wmark_hit_quickly` rose by 7,109 and `kswapd_high_wmark_hit_quickly` by 1;
- `pgsteal_kswapd` ran at 24,440 per second against `pgsteal_direct` 9,472;
- memory `full` stalled 3.02% of the interval and `some` 3.17%;
- `pswpin` and `pswpout` ran at 19,862 and 27,012 per second;
- `oom_kill` did not move,
  and none of the kernel log's 8 lines in the window is a "blocked for more than" line;
  no positive control was possible,
  since the journal keeps only the current boot (`journalctl --list-boots` lists one,
  from 2026-11-23T16:38:50-05:00),
  so 2026-11-22's lines,
  which held such lines,
  are gone.

This is not the comparison that would verify the change.
The load was lighter than 2026-11-22's
(four guests,
not six),
no arm without the settings ran beside it,
and the baseline's figures are totals since that boot,
not rates over a comparable load.
It shows the settings held under this load without a stall.
It does not show they caused it.

A heavier load began at 2026-11-23T20:33:24-05:00,
when the owner allowed up to 64 rounds at once
(`doc/decision/zfs-route-later-pieces-built-ahead-unwired-and-up-to-64-rounds-at-once.md`)
and five more build rounds started beside seven,
with six Claude agents building in their own worktrees.
Both settings were in force
(`min_ttl_ms` 1000,
`watermark_scale_factor` 125).
Its start read is `counters-before-the-build-ahead-wave.txt`,
and a read 137 seconds later is `counters-after-twelve-rounds-and-six-claude-agents.txt`,
both in the folder above.
Over those 137 seconds,
with three guests up and no whole gate:

- kswapd did 98.1% of the scans
  (`pgscan_kswapd` 32,420 per second);
- `allocstall_normal` rose by 13 and `allocstall_movable` by 1,048;
- `kswapd_low_wmark_hit_quickly` rose by 446 and `kswapd_high_wmark_hit_quickly` by 0;
- `pgsteal_kswapd` ran at 29,226 per second against `pgsteal_direct` 497;
- memory `full` stalled 3.31% of the interval and `some` 3.38%;
- `pswpin` and `pswpout` ran at 4,792 and 24,662 per second;
- `oom_kill` did not move,
  and the kernel log since 20:30 holds no "blocked for more than" line.

The interval is short and the load had not reached six guests or a whole gate,
so it is not the comparison either.

A read when the memory stall had eased
(`full` avg60 0.4,
at 2026-11-23T20:50:18-05:00) is `counters-when-the-wave-stall-eased.txt` beside the others.
Over the 1,014 seconds from the start read,
with twelve to thirteen rounds,
two or three guests and no whole gate:

- kswapd did 97.9% of the scans
  (`pgscan_kswapd` 37,570 per second);
- `allocstall_normal` rose by 25 and `allocstall_movable` by 2,098;
- `kswapd_low_wmark_hit_quickly` rose by 7,236 and `kswapd_high_wmark_hit_quickly` by 0;
- `pgsteal_kswapd` ran at 25,437 per second against `pgsteal_direct` 123;
- memory `full` stalled 2.56% of the interval and `some` 2.60%;
- `pswpin` and `pswpout` ran at 10,667 and 17,689 per second;
- `oom_kill` did not move,
  and the kernel log since 20:30 holds no "blocked for more than" line.

Against the 908-second read of the lighter load,
kswapd's share of the scans rose from 72.4% to 97.9%
and direct reclaim's steal fell from 9,472 to 123 pages a second,
the direction the settings are for.
It is still not the comparison:
no arm ran without the settings,
and six guests and a whole gate did not run in it.

The load of the night of 2026-11-23 reached the shape of 2026-11-22's.
A start read was taken at 2026-11-23T20:57:22-05:00 as one whole container gate of `package/git-policy/cli` began
(`counters-at-the-start-of-the-gate-of-the-night-wave.txt`),
with four guests up and about a dozen Pi rounds building Rust beside it,
and an end read at 21:52:20,
just after the gate ended,
with six guests up
(`counters-at-the-end-of-the-gate-of-the-night-wave.txt`;
the rates are `rates-across-the-gate-of-the-night-wave.txt`,
all in the folder above).
Both settings were in force throughout.
Over the 3,298 seconds:

- kswapd did 18.0% of the scans
  (`pgscan_kswapd` 47,836 per second against `pgscan_direct` 218,624);
- `pgsteal_kswapd` ran at 32,311 per second against `pgsteal_direct` 6,329;
- `allocstall_normal` rose by 51,270 and `allocstall_movable` by 171,954;
- `kswapd_low_wmark_hit_quickly` rose by 17,370 and `kswapd_high_wmark_hit_quickly` by 29;
- memory `full` stalled 5.99% of the interval and `some` 6.63%;
  `/proc/pressure/io` full 1.25%,
  and `/proc/pressure/cpu` some 25.18%;
- `pswpin` and `pswpout` ran at 22,007 and 31,292 per second;
- `oom_kill` did not move,
  and the kernel log from 20:57 holds no "blocked for more than" line;
- minutes after the end read,
  1,964 MiB of memory was available and 47.5 GiB of swap was in use.

`systemd-oomd` could not act in this window either way:
AppArmor denied it reading the cgroup folders it watches,
224 times for each folder,
so it chose no cgroup to kill
(`doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`,
"systemd-oomd reading the cgroup tree";
fixed after the window by a local read rule).

Against this section's criteria under "If the change works",
four moved the way the settings are for
and one did not.
The steal split moved:
direct reclaim stole 0.20 pages for each page kswapd stole,
against 0.80 in the baseline totals.
The watermark ratio narrowed:
`kswapd_low_wmark_hit_quickly` to `kswapd_high_wmark_hit_quickly` was 599 to 1,
against 9,013 to 1.
Memory `full` at 5.99% stayed far below the stall's 45.76 trend,
and no "blocked for more than" line appeared.
The scan split did not move:
kswapd's share of the scans was 18.0%,
below the baseline's 35.6%,
so direct reclaim scanned far more pages than it stole
(218,624 scanned a second for 6,329 stolen).
The allocation-stall rates (15.5 and 52.1 a second) cannot be set against the baseline,
whose figures are totals since a boot.

This is the first read under a load of the comparison's shape,
and it held without the freeze's signature.
It still does not show the settings caused that:
no arm ran without them under this load.

Take the same reads at the start and at the end of a load comparable to 2026-11-22's:
6 guests,
whole container gates of `package/git-policy/cli`,
Rust builds.
Express every counter as a rate over that interval,
and subtract the 21:07:19 snapshot to get the segment the change is measured on.
A reboot clears both settings,
so a comparison across a reboot compares two arms and cannot subtract counters:
both reads of one arm must have the settings in force.

If the change works,
these must move:

- the `pgscan_direct` rate falls,
  and `pgscan_kswapd` takes a larger share of the total scan (baseline `pgscan_direct` 7259376568 against
  `pgscan_kswapd` 4016504058);
- the `allocstall_normal` and `allocstall_movable` rates fall (baseline 68002 and 49708,
  both above their 21:01 values);
- the `kswapd_low_wmark_hit_quickly` rate falls,
  and its ratio to `kswapd_high_wmark_hit_quickly` narrows (baseline 865287 against 96);
- `pgsteal_direct` falls relative to `pgsteal_kswapd` (baseline 2115564415 against 2652454685);
- memory `full` stays far below the 45.76 trend of the stall,
  and no "blocked for more than N seconds" line appears for a guest thread.

These would not count as success:

- a lower pressure figure bought by running fewer jobs;
- a rise in `pswpin` and `pswpout`,
  which is expected because moving pages to zram faster is what the change is for;
- a rise in `oom_kill`,
  because a one-second `min_ttl_ms` valve may kill an application to shed load,
  which is relief rather than a fix;
- one read at one moment.
  Rates need two reads,
  and a single low `avg10` after a load has ended says nothing.

## Workarounds applied at runtime and measured once without verification

Nothing in this document is a verified workaround.
The two settings were applied at runtime on 2026-11-22.
The machine's restarts on 2026-11-23 returned them to their boot values
(the last boot began at 2026-11-23T16:38:50-05:00,
by `journalctl --list-boots`):
at 2026-11-23T19:2x-05:00 `sysctl vm.watermark_scale_factor` read 10 and `cat /sys/kernel/mm/lru_gen/min_ttl_ms` read 100.
The coordinating session applied both again with the commands under each heading,
since the owner's answer keeps both in force until a load like 2026-11-22's has been seen,
and read them back at 2026-11-23T19:26:27-05:00:
125 and 1000.
They have been measured once,
under a lighter load,
and the comparison that would show their effect does not exist.
Both were changed together,
so even a comparable-load success would not separate their effects.
Both are runtime values:
a reboot returns them to the stock values,
so anything that survives a reboot needs the draft under "The persistent form as a draft for the owner".

### `vm.watermark_scale_factor`, from 10 to 125

With the owner's decision,
after the baseline snapshot at 2026-11-22T21:07:19-05:00,
the coordinating session ran as root:

```sh
# doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md
sudo --non-interactive sysctl --write vm.watermark_scale_factor=125
```

Read back at 2026-11-22T21:07:36-05:00 with `sysctl vm.watermark_scale_factor`:
`125`.
Revert with the same command and `=10`.

Tradeoff:
this buys kswapd's headroom with memory that the jobs cannot use,
and the value chooses how much.
The documented unit makes 125 equal to 1.25% of memory against the stock 0.1%,
and the watermarks read at 2026-11-22T21:47:55-05:00 put low at 855 MiB and high at 1,645 MiB,
a step of about 790 MiB,
against about 129 and 192 MiB at the stock factor (computed).
This distribution shipped this exact value once and removed it for its memory use:
#55's message is "This causes an unnecessarily large increase in RAM consumption",
and a maintainer reported on [pull request #138][pr-138] that it "increased the ram usage (cache) like x2",
which covers the watermark pair rather than 125 alone.
Neither is a measurement of the effect here.
The owner was told that history and chose the option labelled "keep 125 for now (Recommended)",
which the question tool numbered A,
with both settings staying as they are until a load like 2026-11-22's has been seen again,
and the decision on persisting them following that comparison.

### `/sys/kernel/mm/lru_gen/min_ttl_ms`, from 100 to 1000

Undone on 2026-12-25:
at 1000 the kernel closed most desktop programs while memory and swap were free,
and the owner chose 100 again
([what happened](linux-closes-the-desktop-with-memory-and-swap-free-when-min-ttl-ms-is-1000.md)).
The file `/etc/tmpfiles.d/lru-gen-min-ttl.conf` is removed.
The text of this section describes the setting as it was applied.

At the same time,
after the same baseline snapshot:

```sh
# doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md
echo 1000 | sudo --non-interactive tee /sys/kernel/mm/lru_gen/min_ttl_ms
```

Read back at 2026-11-22T21:07:36-05:00 with `cat /sys/kernel/mm/lru_gen/min_ttl_ms`:
`1000`.
Revert with `echo 100 | sudo --non-interactive tee /sys/kernel/mm/lru_gen/min_ttl_ms`.

This is a runtime value under `/sys` rather than a sysctl key,
and a reboot starts it again from the kernel's boot value.
That boot value is 100 on this kernel,
not the documented default of 0:
it read 100 after the restarts of 2026-11-23.
What sets it is not found.
The kernel command line names no `lru_gen` parameter.
`/proc/config.gz` carries no default for it:
its only matching lines are `CONFIG_LRU_GEN=y`,
`CONFIG_LRU_GEN_ENABLED=y`
and `CONFIG_LRU_GEN_WALKS_MMU=y`.
A search for `min_ttl_ms` found no file in `/etc`,
`/usr/lib/systemd`,
`/usr/lib/udev`,
`/usr/share`
or `/usr/bin`,
though it skipped files it could not read.
A patch in the distribution's kernel is the place not yet read.
So reverting to 100 is reverting to the boot value.
At 100 the machine's valve was a tenth of a second;
at 1000 the kernel documentation's sentence applies:
"The OOM killer is triggered if this working set cannot be kept in memory",
with "Larger values like N=3000 make janks less noticeable at the risk of premature OOM kills."

Tradeoff:
this trades a stall for a possible kill.
The protected working set is one second of activity,
so a program that cannot get memory back can now be ended instead of the whole machine thrashing.
`oom_kill` read 14 at 21:01 and 14 again at 21:07:19,
so no kill had happened up to the moment of the change;
the later reading shows `oom_kill` +0 over its window.

### The persistent form as a draft for the owner

Draft only.
Nothing here is installed,
and this document installs nothing.
A file per setting,
for the owner to review and apply after the comparison in "The comparison that would verify the change".
Both take the mode and ownership of the vendor files they mirror,
`0644 root root` (`stat`,
read on 2026-11-22).

`/etc/sysctl.d/90-vm-watermark-scale-factor.conf`:

```ini
# /etc/sysctl.d/90-vm-watermark-scale-factor.conf
# kernel reclaim headroom: 1.25% of memory instead of the stock 0.1%
vm.watermark_scale_factor = 125
```

The `sysctl.d` page defines this form:
files are read at boot by `systemd-sysctl.service`,
hold `key = value` assignments,
and the entry in the file with the [lexicographically latest name takes precedence][sysctl-precedence],
which is why a 90-prefixed file in `/etc/` is read after the vendor's `70-cachyos-settings.conf`.
Precedence is decided per key:
the machine also carries `/usr/lib/sysctl.d/99-splitlock.conf`,
which sorts after that name but sets no watermark key,
so this assignment stands.
A `sysctl.d` file cannot carry the second setting,
because it writes `/proc/sys` keys only:
the page's own example is the assignment `kernel.domainname=foo`,
which it says will cause "foo" to be written to `/proc/sys/kernel/domainname`
([same page][sysctl-format]).

`/etc/tmpfiles.d/lru-gen-min-ttl.conf`:

```ini
# /etc/tmpfiles.d/lru-gen-min-ttl.conf
# one second of protected working set, applied once at boot
w! /sys/kernel/mm/lru_gen/min_ttl_ms - - - - 1000
```

The `tmpfiles.d` page defines the line type:
[`w` writes the argument parameter to a file, if the file exists][tmpfiles-w],
and "The argument parameter will be written without a trailing newline."
The `!` modifier makes the line boot-only.
The page's own sysfs example pairs the type with the `-` modifier,
`w- /proc/sys/vm/swappiness - - - - 10`,
which suppresses a failing line,
and a reader on a kernel without the node should use that form.
This distribution already writes a `/sys` node exactly this way,
in its `usr/lib/tmpfiles.d/thp.conf` [line 3][thp-conf],
so the pattern is one the machine's own boot already runs.
This draft waits,
by the owner's choice to keep 125 for now,
until the comparison in "The comparison that would verify the change" exists.

### `zfs_arc_sys_free`, from 2.16 GiB to 8 GiB

The owner,
on 2026-11-25 while many build rounds started at once:
"If you think ZFS ARC is the problem,
feel free to change ARC config."

What the ARC did,
read on 2026-11-25 with OpenZFS `2.4.4-1` (`/sys/module/zfs/version`),
46.2 hours after boot (`/proc/uptime` 166272.89):

- Its ceiling is almost all memory:
  `c_max` 65146327040 with `zfs_arc_max=0`,
  which the installed `man 4 zfs` defines as "The larger of all_system_memory - 1 GiB and 5/8 × all_system_memory".
- Its free-memory target was the default,
  `arc_sys_free` 2316412032 (2.16 GiB).
  The same page:
  "The target number of bytes the ARC should leave as free memory on the system."
- Since boot the kernel had swapped 1508725136 pages out and 1119591931 in (`/proc/vmstat` `pswpout`,
  `pswpin`),
  about 5.6 TiB and 4.2 TiB at 4 KiB a page,
  into the one swap device,
  `/dev/zram0` (zstd),
  whose `mm_stat` peak use of memory was 20963995648 bytes.
- Between two readings at 2026-11-25T13:21-05:00 and 13:23:43-05:00,
  the ARC fell from `size` 22414649728 to 4753788496
  while `pswpout` rose by 261970 pages (1.0 GiB):
  the kernel was compressing process memory into zram
  while the ARC still held cache it later gave back.
- Between 2026-11-25T13:19:12-05:00 and 13:21:08-05:00,
  `MemAvailable` read 24 GiB
  while every cgroup together held 12 GiB of 61 and the ARC held 18.5 GiB,
  so `MemAvailable` leaves the ARC out,
  and a guard that reads `MemAvailable` alone sees less room than there is.

The reading first drawn from these numbers was that the kernel and the ARC both began reclaiming
only once free memory was under about 2.2 GiB,
so the kernel's share went to swap while the ARC still held cache.
That reading was wrong as a cause of the swapping,
and the readings after the change disproved it:

- Between 2026-11-25T13:23:43-05:00 and 13:37:01-05:00,
  `pswpout` rose by 8069492 pages (30.8 GiB) while the ARC was down to 3.1 GiB and `MemFree` read 37.9 GiB.
- Over 120 seconds from 13:38:08-05:00 (`date +%s` 1795631888 to 1795632008),
  17.41 GiB went out to swap and 10.64 GiB came back,
  the ARC held 2.2 to 3.7 GiB,
  and `memory.events` `max` of `user.slice` did not move (7948604 both times),
  so no capped cgroup was reclaiming against its own limit either.
- Over 30 seconds at about 13:42-05:00,
  `pgsteal_kswapd` rose by 1213853 pages (4.63 GiB) and `pgsteal_direct` by 12,
  with `MemFree` at 36.5 GiB:
  the background reclaim thread did nearly all of it.

The Normal zone then held 9196486 free pages against a `high` watermark of 408439,
and `/proc/buddyinfo` showed no free block of order 9 or 10 (2 MiB and up).
That points at transparent hugepages instead;
see "Transparent hugepage defrag and proactive compaction,
2026-11-25".
The ARC setting stays,
by the owner's answer "Keep 8 GiB (Recommended)",
as room for one guest to start from free memory,
not as a fix for the swapping.

On 2027-01-01 the owner chose to try 2 GiB free in its place,
in turns with the 8 GiB,
and at the end for ten minutes a floor of 8 GiB for the cache as well.
The trial stopped itself when less than 2 GB were available or swapping jumped,
and it always put the old values back.
The owner left the judgement to the session
("If the new settings are fine (you judge) just use them").
What was asked of a new setting beforehand:
clearly fewer disk reads in both of its phases than in the old ones around them,
and no more swapping.

Means of the readings every five seconds,
each phase ten minutes after one minute to settle,
pages and reads a second:

- 8 GiB free:
  10,215 disk reads,
  1,993 pages swapped out,
  1,073 in.
- 2 GiB free:
  5,301 disk reads,
  5,403 out,
  2,289 in.
- 8 GiB free:
  12,768 disk reads,
  1,233 out,
  1,433 in.
- 2 GiB free:
  4,953 disk reads,
  9,095 out,
  4,494 in.
- 8 GiB free:
  11,359 disk reads,
  453 out,
  1,804 in.
- 2 GiB free and a floor of 8 GiB for the cache,
  two minutes of readings:
  about 13,300 disk reads,
  7,054 out,
  889 in.

With 2 GiB the disk read half as much,
and the system swapped several times as much,
so the setting stayed at 8 GiB.
The last phase says nothing about the floor after its third minute:
the session then started a Pants command in a unit with 8 GB of memory and no limit for swap.
It wanted 34 GB,
caused nearly all of the swapping
(144,801 of 145,414 pages a second when measured)
and set off the trial's stop at 07:07:43.
A limit on memory alone moves a runaway program into swap;
`MemorySwapMax` beside `MemoryMax` ends it.

The owner then agreed to one more trial with 4 GiB free,
by the same yardstick,
from 07:12 to 08:08 the same morning.
It ran through without a stop:

- 8 GiB free:
  15,912 disk reads,
  393 pages swapped out,
  724 in.
- 4 GiB free:
  20,455 disk reads,
  762 out,
  913 in.
- 8 GiB free:
  8,594 disk reads,
  374 out,
  273 in.
- 4 GiB free:
  5,818 disk reads,
  1,541 out,
  858 in.
- 8 GiB free:
  8,290 disk reads,
  2,197 out,
  1,396 in.

Swapping did not grow beyond its usual spread.
The disk reads were higher in one phase and lower in the other,
as the work of the agents went up and down,
so there is no clear gain,
and the setting stays at 8 GiB.
Less memory in use is what would leave more for files;
the setting only decides who gives way.

A floor under the cache (`zfs_arc_min`) is the other way to make it keep more,
and it was tried on 2026-11-29 with the 8 GiB kept free as today:
within two minutes of a floor of 8 GiB free memory fell to 0.3 GiB and swapping jumped,
so the session put it back after less than four minutes
([the readings](openzfs-linkat-of-an-unnamed-temporary-file-waits-for-a-transaction-group-sync-so-qt-programs-stall-when-they-save.md),
"A floor under the ZFS cache").
The ten minutes with both settings at once,
listed here last,
say nothing about the floor:
the cache's target stood above it the whole time.

On 2027-01-01 at 23:08 -05:00 a minute of readings showed what the cache lacks memory for:
it held 9.5 to 9.9 GiB with a target of 1.9 GiB,
nearly every one of its 14,000 misses a second was for something it had just thrown out,
and the disk was busy at 98 % with 17,755 reads a second.
What asks so much of it is mostly our own programs:
each commit looked at all 65,473 tracked files twice.
That is repaired first,
and the same minute read again,
before anybody asks the owner about this setting once more.

Applied at runtime at 2026-11-25T13:24:47-05:00 and read back:

```sh
# doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md
echo 8589934592 | sudo --non-interactive tee /sys/module/zfs/parameters/zfs_arc_sys_free
cat /sys/module/zfs/parameters/zfs_arc_sys_free
```

Both printed `8589934592`,
and `arc_sys_free` in `/proc/spl/kstat/zfs/arcstats` read the same.
8 GiB is one `mvm` guest's memory (7.75 GiB),
so a guest can start from free memory without the kernel reclaiming for it.
The ARC can still grow into whatever nothing else uses;
`zfs_arc_max` is unchanged.

For boots,
`/etc/tmpfiles.d/zfs-arc-sys-free.conf` holds,
under a comment naming these measurements,

```text
# /etc/tmpfiles.d/zfs-arc-sys-free.conf
w- /sys/module/zfs/parameters/zfs_arc_sys_free - - - - 8589934592
```

and `sudo systemd-tmpfiles --create /etc/tmpfiles.d/zfs-arc-sys-free.conf` exited 0 with the value unchanged.
The line has no `!`,
because the installed `man 5 tmpfiles.d` says lines without it "are presumed to be safe to execute at any time",
and writing this target is;
the `-` keeps a boot where the module has not loaded from failing the line.
The ZFS module options in `/etc/modprobe.d/zfs.conf` reach the boot through the initramfs (`mkinitcpio` `modconf` hook),
so a line there would take effect only after the initramfs is rebuilt;
the `tmpfiles.d` line needs no rebuild.

What has not been shown:
whether swap traffic and the memory stall fall under the same load.
The comparison owed is the one "The comparison that would verify the change" describes,
with these counters (`pswpout`,
`allocstall_*`,
`/proc/pressure/memory` `total`,
the ARC's `size`) read over windows of comparable work before and after 13:24:47.
To undo it,
write the old value back (`2316412032`) and remove the `tmpfiles.d` file.

### Transparent hugepage defrag and proactive compaction, 2026-11-25

What the host ran:
`/sys/kernel/mm/transparent_hugepage/enabled` `[always]`,
`defrag` `[defer+madvise]` (set by CachyOS's `/usr/lib/tmpfiles.d/thp.conf` line 3,
under the comment "Improve performance for applications that use tcmalloc"),
and `vm.compaction_proactiveness` 0,
which no file in `/etc/sysctl.d`,
`/usr/lib/sysctl.d` or `/etc/sysctl.conf` sets,
so this kernel boots with it.
The kernel's own text at v7.3,
`Documentation/admin-guide/mm/transhuge.rst`:
`defer+madvise` "will enter direct reclaim and compaction like ``always``,
but only for regions that have used madvise(MADV_HUGEPAGE);
all other regions will wake kswapd in the background to reclaim pages and wake kcompactd to compact memory";
and `Documentation/admin-guide/sysctl/vm.rst`:
"Setting it to 0 disables proactive compaction."
Since boot,
7685445 of 9661022 hugepage faults had fallen back to small pages (`thp_fault_fallback`,
`thp_fault_alloc`),
and at about 2026-11-25T13:43-05:00 `/proc/buddyinfo` held no free Normal-zone block of order 9 or 10.

The owner chose "Madvise and compaction" (`defrag` `madvise`,
`compaction_proactiveness` 20) from a question that ranked `madvise` alone first,
with the condition that it is kept only if the reclaim and swap rates drop.
Four windows of 120 seconds,
each after five seconds on its setting,
alternated the host's setting (A) and the chosen one (B);
the raw readings are in `~/temp/agent/thp-defrag-and-compaction-measured-2026-11-25/keep/`
(scratch,
deleted on 2026-11-27;
what this record uses from it is stated here):

1.  A from 13:45:51-05:00:
    `pgsteal_kswapd` 23.70 GiB,
    `pswpout` 18.22 GiB,
    `pswpin` 12.17 GiB,
    stall 5.0 s,
    hugepage faults 7659 allocated and 59520 fallen back,
    4448 order-9 blocks free at the end.
2.  B from 13:47:56-05:00:
    `pgsteal_kswapd` 0.16 GiB,
    `pswpout` 0.03 GiB,
    `pswpin` 1.99 GiB,
    stall 0.0 s,
    42681 allocated and 17658 fallen back,
    3286 free at the end.
3.  A from 13:50:02-05:00:
    `pgsteal_kswapd` 0.00 GiB,
    `pswpout` 0.00 GiB,
    `pswpin` 0.73 GiB,
    stall 0.0 s,
    68677 allocated and 0 fallen back,
    3309 free at the end.
4.  B from 13:52:07-05:00:
    `pgsteal_kswapd` 0.47 GiB,
    `pgsteal_direct` 0.16 GiB,
    `pswpout` 0.00 GiB,
    stall 0.4 s,
    30588 allocated and 16798 fallen back,
    683 compaction stalls,
    216 free at the end.

What the windows show:
the reclaim and swap stopped when the setting changed,
and the third window,
the host's setting again,
stayed quiet because writing a nonzero `compaction_proactiveness` "will immediately trigger the proactive compaction"
(`vm.rst`),
which had left 2 MiB blocks free,
so no hugepage fault missed (0 fallen back) and nothing woke kswapd.
So the churn follows the missing 2 MiB blocks under `defer+madvise`.
What they do not show:
which half of the change carries the effect,
because compaction's result outlasts its window and makes A after B no control;
and whether the rates stay down as builds fragment memory again over hours.

One longer reading under the chosen setting,
from 2026-11-25T13:59:11-05:00 to 14:29:11-05:00 (1800 s,
eight build rounds running,
`keep/long-window.txt`):
`pgsteal_kswapd` 19.39 GiB,
`pgsteal_direct` 3.51 GiB,
`pswpout` 9.53 GiB,
`pswpin` 3.87 GiB,
stall 5.3 s,
5987 compaction stalls,
and 296285 hugepage faults allocated against 588196 fallen back.
Per 120 seconds that is about 1.29 GiB reclaimed by kswapd and 0.64 GiB swapped out,
against window 1's 23.70 GiB and 18.22 GiB;
the load differs between the two readings,
so this is a reading beside window 1 and not a ratio to a control.

Persisted for boots:
`/etc/tmpfiles.d/thp.conf`,
which replaces the distribution's file of the same name,
holds `w! /sys/kernel/mm/transparent_hugepage/defrag - - - - madvise` under a comment naming these readings,
and `/etc/sysctl.d/90-vm-compaction-proactiveness.conf` holds `vm.compaction_proactiveness = 20`.
`sudo systemd-tmpfiles --create --boot /etc/tmpfiles.d/thp.conf` and
`sudo sysctl --load /etc/sysctl.d/90-vm-compaction-proactiveness.conf` both exited 0,
and `systemd-tmpfiles --cat-config` lists the `/etc` line for that path.
To undo it,
delete both files and write `defer+madvise` and `0` back.

## What does not work

### Disk swap today

The owner asked for disk swap in the same decision that authorized the two settings:
"Apply both now,
and 2 also make some disk act as additional swap.
If you think 2 is a bad idea because of zfs,
then ask again."
The coordinator asked again,
as instructed,
and the owner chose option A,
"no disk swap for now (Recommended)".

The reasons,
with what each rests on:

- The fast drive is the pool.
  `lsblk` shows `nvme1n1` at 3.5T,
  holding `nvme1n1p1` (4G vfat,
  mounted at `/boot`) and `nvme1n1p2` (3.5T,
  `zfs_member`);
  `zpool list` shows `zpcachyos` at 3.48T size,
  read on 2026-11-22.
  There is no free partition to give to swap.
- A ZFS volume as swap is the documented deadlock risk.
  The OpenZFS FAQ's swap section warns:
  ["**CAUTION:** for now swap on zvol may lead to deadlock, in this case please send your logs here"][openzfs-swap],
  pointing at `openzfs/zfs` issue 7734.
- A swap file on ZFS has no support in its source.
  The kernel's swap-file path needs the `swap_activate` member of `struct address_space_operations`
  ([`include/linux/fs.h` 437 to 440 at v7.3.5][fs-aops]):

  ```c
  // include/linux/fs.h:437-440, linux v7.3.5
  	/* swapfile support */
  	int (*swap_activate)(struct swap_info_struct *sis, struct file *file,
  				sector_t *span);
  	void (*swap_deactivate)(struct file *file);
  ```

  ZFS's `zpl_address_space_operations` initializer sets a read member,
  a read-folio or readpage member,
  `.writepage`,
  `.writepages`,
  `.direct_IO`,
  `.set_page_dirty`,
  `.dirty_folio`,
  and `.migrate_folio`,
  and sets neither `.swap_activate` nor `.swap_deactivate`
  ([`module/os/linux/zfs/zpl_file.c` 1394 to 1421 at commit `a1daebfe`][zpl-aops]),
  and a search of that file for `swap` returns nothing.
- The other drives are held read-only by the owner's rule until the migration is done:
  `sda` (3.6T,
  `crypto_LUKS`) and `nvme0n1` (1.9T,
  `crypto_LUKS` partitions) are the old drives,
  kept unwiped,
  so nothing on them may be repartitioned now.
- It would not have been used that night.
  zram carries swap priority 100 and held DATA 37.2G of a 61.7G device at 2026-11-22T21:01-05:00,
  so a lower-priority disk swap would have stayed untouched while zram still had room.
  Disk swap added behind a higher-priority zram changes nothing until zram fills.

### Limiting the concurrent runs

The project rejected limiting how many agent runs go at once,
and treats the freeze as a matter of swap configuration.
The owner's words:
"I am confident we have enough memory.
We have 64G of physical RAM.
There's no way that isn't enough.
We might have to change our swap or zram or whatever conf."
No limit is in force.
This is a rejected approach rather than a measured failure:
the record holds no measurement of a lower job count,
and a lower pressure figure bought by running fewer jobs would answer a different question from the one
"The comparison that would verify the change" asks.

## zram writeback to the old NVMe, set up 2026-11-25

The plan this heading held until 2026-11-25 read:
"a raw swap partition on the released drive,
with zram writing its idle pages back to it,
or zswap in front of it.
Neither exists today."
On the owner's answers "Shrink p6 by 64 GiB" and "zram writeback (Recommended)",
the first of those now exists.

### The partition

The old NVMe (`nvme0n1`,
an SPCC M.2 drive at 3% used after 111 TB written and 11,119 power-on hours,
`smartctl --attributes`) held a two-device btrfs (`bazzite_bazzite`,
`p6` and `p2`,
both LUKS2) with 7 GiB unallocated.
From 2026-11-25T14:30:24-05:00,
in a root unit with private mounts:
`btrfs balance start -musage=20` moved 59 of 1796 chunks (devid 1 then 19.02 GiB unallocated,
at 14:50:05),
and `btrfs filesystem resize 1:-66G` moved 46 data chunks at about 21 s each
and printed `Resize device id 1 (/dev/dm-0) from 881.10GiB to 815.10GiB` at 15:06:34.
Before the table changed:
devid 1's superblock read `total_bytes 875207589888`
and the device tree held no extent at or beyond it.
`btrfs filesystem show --raw` is no progress reading during a shrink,
because it reads the on-disk superblock,
which the shrink writes only at its end.
`sfdisk` refuses a disk with any open mapping ("This disk is currently in use"),
so both mappings were closed before the new table went in:
`p6` keeps its start (2152962048) with 1713616896 sectors,
and `p7` is 134217728 sectors (64 GiB) from 3866578944,
PARTUUID `4762e2b4-dd7b-4505-8161-6e989d53e40c`,
type Linux data,
so nothing swaps on it raw.
`p6` reopened maps 877355073536 bytes over btrfs's 875207589888,
superblock checksum `[match]`.
The tables before,
intended and as written,
and the LUKS2 header area,
are in `~/temp/agent/old-nvme-p6-shrink-for-zram-writeback-2026-11-25/keep/`
(scratch,
deleted on 2026-11-27;
what this record uses from it is stated here).

### The encrypted writeback device

`/etc/crypttab` maps `p7` as `old-nvme-zram-writeback` in plain mode with a key from `/dev/urandom` at every boot
(`plain,cipher=aes-xts-plain64,size=512,sector-size=4096,nofail`),
so nothing written back outlives a power-off.
`systemctl start 'systemd-cryptsetup@old\x2dnvme\x2dzram\x2dwriteback.service'` set it up from that line at 15:12:30.

### A second zram device now, zram0 itself from the next boot

zram0 held 31.41 GiB of pages in 11.04 GiB of RAM at 15:02,
and a backing device is set only on an unsized device,
so giving zram0 one now needs a `swapoff` that pulls all of it back into RAM.
Instead `zram1` was added (`hot_add`) with `backing_dev` the mapping,
`compressed_writeback` on,
`zstd`,
zram0's size,
and swap priority 110 over zram0's 100,
so new swap-outs land where idle pages can leave RAM while zram0 drains as its pages are read.
A positive control wrote zram1's pages back through the mapping:
`bd_stat` went from `0 0 0` to `723160 3517 726722` (pages of 4 KiB),
and the budget left read 321854 of 1048576.

For the next boot,
`/etc/systemd/zram-generator.conf.d/50-zram0-writeback-to-old-nvme.conf` sets zram0's `writeback-device`,
and `/etc/systemd/system/systemd-zram-setup@zram0.service.d/50-compressed-writeback.conf` turns on
`compressed_writeback` before the generator sizes the device
(the kernel takes it only on an unsized device,
`Documentation/admin-guide/blockdev/zram.rst` at v7.3,
and zram-generator 1.2.1 has no option for it).
The generator run into a scratch folder makes zram0's setup `BindsTo=` and `After=`
`dev-mapper-old\x2dnvme\x2dzram\x2dwriteback.device` (`src/generator.rs` `handle_zram_bindings` at v1.2.1),
so a boot without the old drive's mapping sets up no zram swap at all:
that is the cost of this order.
The first boots with the mapping,
on 2026-11-29,
did the same,
as "The boots of 2026-11-29 waited 90 s for the mapping and came up without zram0" tells.

### The boots of 2026-11-29 waited 90 s for the mapping and came up without zram0 (found 2026-11-29T05:01:04-05:00)

#### Symptom

At the boot of 2026-11-29 the console showed
"A start job is running for /dev/mapper/old-nvme-zram-writeback (52s / 1min 30s)",
and the owner saw it run out its 1 min 30 s.
After the boot:

- `zramctl` listed `zram0` with a disk size of `0B`,
  and `/sys/block/zram0/backing_dev` read `none`;
- `swapon --show` listed only the swap partition (`/dev/dm-1`,
  128G,
  priority 10);
- `systemd-cryptsetup@old\x2dnvme\x2dzram\x2dwriteback.service` was `active (exited)` since 04:54:53 with status 0,
  while `dev-mapper-old\x2dnvme\x2dzram\x2dwriteback.device`,
  `systemd-zram-setup@zram0.service` and `dev-zram0.swap` were all `inactive (dead)`;
- `systemctl --failed` listed no unit,
  and `systemd-analyze` read `1min 49.913s (userspace)`.

#### Root cause

The mapping opened,
but udev's record of it (`udevadm info --name=/dev/mapper/old-nvme-zram-writeback`) held `SYSTEMD_READY=0`
beside `DM_UUID=CRYPT-PLAIN-old-nvme-zram-writeback` and no `ID_FS_USAGE` or `ID_PART_TABLE_TYPE`.
The value comes from `/usr/lib/udev/rules.d/99-systemd.rules` lines 33 to 35 (systemd `262.2-1`),
the same lines as [`rules.d/99-systemd.rules.in` at the `v262.2` tag][systemd-crypt-not-ready-rule]:

```udev
# /usr/lib/udev/rules.d/99-systemd.rules
# Ignore encrypted devices with no identified superblock on it, since
# we are probably still calling mke2fs or mkswap on it.
SUBSYSTEM=="block", ENV{DM_UUID}=="CRYPT-*", ENV{ID_PART_TABLE_TYPE}=="", ENV{ID_FS_USAGE}=="", ENV{SYSTEMD_READY}="0"
```

`systemd.device(5)` on `SYSTEMD_READY=`:
"If set to 0,
systemd will consider this device unplugged even if it shows up in the udev tree."
This mapping gets a fresh random key at every boot and zram writes to it raw,
so no superblock ever appears and no later event lifts the flag.
The swap mapping on the same drive is not caught:
`lsblk` shows a `swap` signature on it,
which the `swap` option of its `/etc/crypttab` line writes at every boot.

zram-generator `1.2.1` binds zram0's setup to the writeback device's unit
([`handle_zram_bindings` in `src/generator.rs` at `v1.2.1`][zram-generator-bindings]),
and the drop-in it generated here reads:

```ini
# /run/systemd/generator/systemd-zram-setup@zram0.service.d/bindings.conf
[Unit]
BindsTo=dev-%i.swap dev-mapper-old\x2dnvme\x2dzram\x2dwriteback.device
After=dev-mapper-old\x2dnvme\x2dzram\x2dwriteback.device
```

So the start job for a device unit that could never start ran out the default device timeout,
and zram0 was never sized.

The crypttab line and the generator's configuration date from 2026-11-25 and were applied then without a reboot
("The encrypted writeback device" and "A second zram device now,
zram0 itself from the next boot").
The machine did not start again until after its power-off at 2026-11-29T03:08:12-05:00:
read at 2026-11-29T01:28:40-05:00,
it had been up since 2026-11-23 15:11:32,
and the coordinating session's swap listings at 2026-11-28T16:25:21-05:00 and 22:55:12-05:00 still show `zram1` at priority 110,
a device only the hand-made setup of 2026-11-25 created.
So two boots have run this configuration:
the one whose journal runs from 04:19:19 to 04:45:13,
and the observed one,
whose userspace began at 04:54:52.
By the rule,
the first waited the same way and had no zram swap;
that is inference,
because the journal cannot show it:
it holds no line from PID 1 for that boot,
nor before 04:56:24 for the observed one.
Why those lines are missing is a separate incident,
not looked into here.

#### The fix, applied 2026-11-29T05:06:35-05:00

`/etc/udev/rules.d/99-zram-writeback-mapping-on-old-nvme-is-ready.rules`,
with a comment naming this record:

```udev
# /etc/udev/rules.d/99-zram-writeback-mapping-on-old-nvme-is-ready.rules
SUBSYSTEM=="block", ENV{DM_NAME}=="old-nvme-zram-writeback", ENV{SYSTEMD_READY}="1"
```

udev reads all rules files in one lexicographic order whatever their folder (`udev(7)`),
so this file runs after `99-systemd.rules` and overrides its value;
a name such as `99-old-nvme-…` would sort before it and be overridden instead.
The rule has no other condition on purpose:
zram0's setup is `BindsTo=` the device unit,
so any event that marked the mapping unready while zram0 holds pages would swap zram0 off.
What it gives up:
systemd counts the mapping ready whenever it has a name,
including a moment in which device-mapper has it suspended;
nothing but zram uses it.
Asked at 2026-11-29T05:17:53-05:00 whether to keep this rule or drop the writeback instead,
the owner answered "Keep the udev rule (Recommended)".
What it leaves as it was:
zram swap still depends on the old NVMe's `p7`,
so a boot without that partition still waits 90 s and has no zram.

Then `udevadm control --reload`,
and a restart of the cryptsetup unit,
which repeats the boot's own sequence of events
(the mapping was unused:
zram0 unsized,
`/sys/block/dm-0/holders/` empty).
At 05:06:39 the mapping came back with a new `DISKSEQ` (8),
`SYSTEMD_READY=1`,
and the device unit `active (plugged)`.
`systemctl start dev-zram0.swap` returned in 0.243 s at 05:06:43:
`zram0` `zstd` 61.7G at priority 100,
`backing_dev` `/dev/dm-0`,
`compressed_writeback` `1`.

#### What the next boot must show

No start job for the mapping on the console,
and then:

```sh
# the zram swap is up, writing back to the mapping
systemctl is-active dev-zram0.swap
cat /sys/block/zram0/backing_dev
swapon --show
# compare the userspace part with the 1min 49.913s of 2026-11-29
systemd-analyze
```

The owner's restart of 2026-11-29 showed it,
read at 2026-11-29T05:20:20-05:00:
userspace began at 05:19:13,
and at 05:19:15 the mapping's device unit and `dev-zram0.swap` were both active;
the mapping read `SYSTEMD_READY=1`;
`backing_dev` named `/dev/dm-1`,
which is `/dev/mapper/old-nvme-zram-writeback` at this boot
(the two old-NVMe mappings swapped numbers,
so a check reads the name under `/dev/mapper/`,
not the number);
`compressed_writeback` read `1`;
`swapon --show` listed `/dev/zram0` 61.7G at priority 100 beside the partition at 10;
`systemctl list-jobs` held no job,
and `systemd-analyze` read `21.619s (userspace)` against the `1min 49.913s` of the boot before the fix.

#### What does not work, or was not taken

- `udevadm trigger --action=change` alone:
  it shows the rule matches a synthetic event,
  not the attach a boot makes,
  so the cryptsetup unit's restart was used instead.
- A signature written onto the mapping at each boot (the crypttab `tmp=` option):
  it would format a device whose only user writes to it raw,
  and the signature would describe contents that are not there.
- Setting `backing_dev` from an `ExecStartPre=` of our own instead of zram-generator's `writeback-device=`:
  it would avoid the device unit,
  but it duplicates what zram-generator owns
  and gives up the shutdown ordering the generator adds for a writeback device
  ("We need to shut down the zram device to disconnect the writeback device",
  `src/generator.rs` line 221 at `v1.2.1`).

#### Upstream filing decision

Not filed.
The draft at the end of this section is kept as a record and is not to be filed as it stands,
since constraint 3 fails.
`.out-of-scope/` holds no entry for systemd or zram-generator (checked 2026-11-29).

1.  Upstream's fault:
    in part.
    systemd's rule is a deliberate guess whose comment names the case it serves,
    a mapping on which `mke2fs` or `mkswap` is still running;
    for a random-key mapping used raw it never clears.
2.  Can upstream fix it:
    yes,
    for example by letting systemd-cryptsetup mark a mapping it will not format as ready.
3.  Supported use case:
    no.
    `crypttab(5)` documents a random key for swap:
    "For swap encryption,
    /dev/urandom may be used as key file,
    resulting in a randomized key."
    Its random-key uses,
    `swap` and `tmp`,
    both write a signature.
    `zram-generator.conf(5)` gives a partition or a zvol as the example `writeback-device=`,
    not an encrypted mapping.
4.  Contributions welcome:
    not checked,
    since constraint 3 fails.
5.  Likely to fix:
    not checked,
    since constraint 3 fails.
6.  Prototype:
    not attempted,
    since constraint 3 fails.

The duplicate search on 2026-11-29 found nothing:
`gh search issues --repo systemd/systemd` for `SYSTEMD_READY crypt superblock`
and for `plain dm-crypt urandom device never ready`,
and `gh search issues --repo systemd/zram-generator` for `writeback crypt` and for `SYSTEMD_READY`,
each returned no issue.

The draft,
do not file as-is:

~~~md
Title: udev: a random-key plain dm-crypt mapping that is never formatted is never marked ready

Labels: udev, cryptsetup

`99-systemd.rules` sets `SYSTEMD_READY=0` on every `CRYPT-*` mapping that shows neither a partition table nor a file system, "since we are probably still calling mke2fs or mkswap on it" ([rules.d/99-systemd.rules.in at v262.2](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/rules.d/99-systemd.rules.in#L33-L35)).

A crypttab line with a `/dev/urandom` key and neither `swap` nor `tmp` is never formatted, so its device unit never starts. zram-generator 1.2.1 binds `systemd-zram-setup@zramN.service` to the unit of its `writeback-device=` ([src/generator.rs at v1.2.1](https://github.com/systemd/zram-generator/blob/c2685d18e596c5843b7d9027f6b8379168d753dc/src/generator.rs#L178-L206)), so an encrypted writeback device makes every boot wait out the device timeout and leaves zram unset.

Reproduction (systemd 262.2, zram-generator 1.2.1):

1. `/etc/crypttab`: `wb /dev/disk/by-partuuid/<partition> /dev/urandom plain,cipher=aes-xts-plain64,size=512,sector-size=4096,nofail`
2. `/etc/systemd/zram-generator.conf.d/wb.conf`: `[zram0]` then `writeback-device = /dev/mapper/wb`
3. Boot. The console shows "A start job is running for /dev/mapper/wb" for 90 s; `udevadm info --name=/dev/mapper/wb` shows `SYSTEMD_READY=0`; `zramctl` shows `zram0` unsized.

Suggested fix: hold back only the mappings that something will format. For example, systemd-cryptsetup could mark the mappings it opens without `swap`, `tmp` or a pending makefs as ready, and the rule in `rules.d/99-systemd.rules.in` could skip them.
~~~

[systemd-crypt-not-ready-rule]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/rules.d/99-systemd.rules.in#L33-L35
[zram-generator-bindings]: https://github.com/systemd/zram-generator/blob/c2685d18e596c5843b7d9027f6b8379168d753dc/src/generator.rs#L178-L206

### The hourly writeback and its budget

`zram-idle-writeback.timer` runs `zram-idle-writeback.service` 15 minutes after boot and every 15 minutes after
(hourly with a 4 GiB budget until 2026-11-25T15:27-05:00,
shortened so idle pages leave RAM sooner at the same daily ceiling),
on every zram device with a backing device:
the budget refilled to 262144 pages (1 GiB),
`echo 900 > idle` marking pages untouched for 15 minutes,
then `echo idle > writeback`.
At most 96 GiB a day is about 35 TB a year,
about 1% of this drive's life at the wear rate `smartctl` reads.
The positive control's `echo all > idle` also wrote back pages that were still in use:
by 15:27 `bd_stat` read `57639 278410 726722`,
so 278410 of the 726722 pages written had been read back from disk;
an age threshold is what keeps hot pages in RAM.

What writeback does not do is raise how many builds fit at once.
At 2026-11-25T15:25:14-05:00,
with seven build rounds running,
`MemAvailable` was 1928 MiB and the stall rising,
but the largest user was a one-off `btrfs check` at its 16 GiB cap;
once it stopped,
at 15:27:04,
`MemAvailable` read 22343 MiB and the stall avg10 0.02.
The rounds then sat at 0.03 to 2.40 GiB each and had peaked at 7.15 to 7.97 GiB while compiling (`memory.peak`).
That compile peak is the limit:
memory the compiler needs at once,
which swap cannot stand in for without slowing the build,
and zram's own RAM (5.73 GiB on zram0,
which gets no backing device until a reboot,
and 4.16 GiB on zram1) is the most writeback can return.

The largest holder is neither builds nor zram.
At 2026-11-25T15:52-05:00 `/proc/meminfo` read `Shmem: 26250 MiB` while every visible tmpfs held about 380 MiB and SysV
segments 0.02 GiB;
the cgroups' `memory.stat` `shmem` field put 26.28 GiB of it in `user@1000.service/app.slice/mvm-libvirt-session.service`,
and `mvm` listed four guests,
each of a live round.
A guest gets 8 GiB (`package/mvm/cli/README.md`),
a guest with a virtiofs shared directory gets shared memory backing
(the same README),
and the rounds build the wrapper inside the guest (a 7.45 GiB build peak,
the round guest note),
so each guest held about 6.57 GiB of the host for its round's whole life.
What would return it is measured by its own round (`pi-mvm-guest-memory-held-for-a-rounds-life`):
free page reporting,
dropping the guest's cache after an arm,
smaller guests running a host-built binary,
guests without virtiofs so KSM could merge pages,
and destroying guests between arms.

A build's peak is one process.
Read-only sampling between 2026-11-25T15:44:03-05:00 and 15:56:20-05:00 of builds other sessions ran
(a same-vendor research pass,
not an independent review)
put the largest `rustc` of a round at the wrapper crate's test harness (`--test --emit=dep-info,link`),
6147 to 6562 MiB resident;
the same unit in check mode peaked at 4084 to 4192 MiB,
clippy's at 4295 to 4379 MiB,
the crate without its tests in check mode at 1621 to 1657 MiB,
and,
before the `forbidden-strings` build script was removed on 2026-12-30,
its run at 3756 MiB in every worktree where its output was not fresh.
From the Cargo,
rustc and sccache sources it read,
it inferred that `sccache` refuses a test unit (no crate type)
and that a shared build directory shares nothing for this crate,
whose unit ids hash its path dependencies outside the workspace by absolute path;
that fewer jobs can act only on code generation,
since the front end is serial;
and that only compiling less of the crate per round acts on the front end.
The dev profile already sets `debug = "line-tables-only"` and `incremental = false`,
and the linker is already `rust-lld`.
These effects are inferred,
not measured;
`pi-rust-build-memory-peak-arms` measures them one build at a time against an interleaved control,
into `package/git-policy/cli/doc/development-profile-measurements.md`.

### Swap capacity was never short; the writeback to disk was capped (2026-11-25T16:20-05:00 to 16:40-05:00)

At 16:20 `MemAvailable` read 13 MiB and memory pressure "full" avg10 7.45,
yet `swapon --show` gave zram1 (the only swap) 63151 MiB with 28381 MiB used,
so capacity was not the limit.
zram keeps swapped pages compressed in RAM:
zram1 held 26944 MiB of pages in 7025 MiB of RAM.
The writeback that moves idle pages to the old NVMe ran at most 1 GiB (262144 pages) every 15 minutes:
`bd_stat` writes rose by exactly 262144 a run (988866,
1251010,
1513154),
and each run ended with `echo: write error: Input/output error`,
which is the kernel ending a writeback whose `writeback_limit` reached 0,
not a device fault.
One run at 4 GiB freed 1640 MiB of zram's RAM (7472 to 5832 MiB);
then,
on the owner's "Don't worry about wear to the old nvme.
I can buy new drives when it breaks.",
`/etc/systemd/system/zram-idle-writeback.service` dropped the limit (`writeback_limit_enable` 0)
and writes every page idle for 5 minutes,
every 5 minutes (`zram-idle-writeback.timer`).
Its first unlimited run,
ending about 16:45,
took zram1's RAM from 5859 MiB to 2469 MiB with 19934 MiB of its 28685 MiB of pages then on the NVMe,
and `MemAvailable` read 20170 MiB after it,
against 13 MiB at 16:20.

The caps were per unit,
never total:
each round's service had `MemoryMax=24G`,
and the build scopes rounds start sat in `app.slice`,
outside it.
`~/.config/systemd/user/agent-work.slice` now holds every round,
gate and agent scope
(the round launcher and gate runner pass `--slice=agent-work.slice`,
and the writer-round rules tell agents to),
so agent work is counted in one place.
Until 2026-12-06 the round launcher did not pass that word,
and every round's own unit ran in `app.slice` (issue 6749).
`cc97bf8de6` made it pass `--slice=agent-work.slice` for a round's unit and a batch's unit,
and once the driver's built launcher was rebuilt from `main` at 2026-12-06T13:31:34-05:00,
the first round started after it (2026-12-06T13:35:58-05:00) ran in `agent-work.slice`.
It carried `MemoryHigh=30G` for about fifteen minutes;
the owner removed it ("I paid for the whole machine,
I'm going to use the whole machine"),
and it has no ceiling now.

### A stall at 20:12 was memory, with the writeback in its wake (2026-11-25T20:12-05:00 to 20:30-05:00)

The owner saw the whole desktop stall and suspected writeback to the old NVMe.
At 20:12 `MemAvailable` read 4444 MiB,
the ARC sat at `c_min`,
memory "full" avg60 was 26.94 and IO "full" avg60 25.98,
load 107.
Ordinary file writeback was not it:
`Dirty` 16 MiB,
`Writeback` 0.
The largest user was the read-only btrfs check of the old NVMe's data partition,
20479 MiB at its `MemoryMax` plus 15318 MiB in zram,
`memory.max` reached 341460 times,
and it caused 30759 of the host's 48119 swap-ins a second (its `workingset_refault_anon` against `/proc/vmstat` `pswpin`,
over 5 s).
Over the partition's life to 20:13 the zram backing partition had served 26746226 reads at a mean wait of 0.29 ms
and 41804838 writes at 0.92 ms,
and a 5 s sample outside a writeback run showed the old drive 8% busy.
While the check thrashed,
each writeback run took 17 to 43 s and wrote 1.8 to 3.1 GiB
(`bd_stat` writes 41328082 at 20:08:43 to 41804838 at 20:13:19,
and 821869 pages in the run before),
and read back up to 1552772 pages between two runs.
On the owner's answer the check was stopped at about 20:21;
`MemAvailable` read 21918 MiB minutes later and memory "full" avg10 0.00,
and the runs after it wrote 20759 and then 289 pages,
each finishing within the second it started.
So the stall was memory,
and how much the heavy writeback runs added to it is not shown by these numbers:
the means span hours and the 5 s sample fell between runs.
A sampler records the minute after each run's start and a control minute 150 s later,
for three hours from 20:31,
in `~/temp/agent/zram-writeback-stall-sampling-2026-11-25/keep/writeback-runs-and-control-minutes.log`
(scratch,
deleted on 2026-11-27;
what this record uses from it is stated here),
so the next heavy runs real load brings are measured against their own control.
By 21:09 it held seven runs,
which wrote between 56 thousand and 1.4 million pages each (`bd_stat` writes 43211870 at 20:34:03 to 46312496 at 21:04:17).
Over the 467 sampled seconds of run minutes,
IO "full" avg10 averaged 1.89 against 0.50 over 420 seconds of control minutes,
and memory "full" 1.11 against 0.43;
the old drive was 45% busy against 15%,
and 90 to 99% busy in the seconds a run wrote 47 to 68 MiB/s,
when IO "full" read 2.2 to 2.4.
The largest reading,
IO "full" 42.16 at 21:03:52,
fell inside the run that ended 21:04:17 but in a second when the partition wrote nothing and the old drive was 3% busy,
so the drive's own writes do not explain it;
what does is not measured (one reading:
the writeback holding zram1 while swap-ins wait on it,
which these counters cannot show).
Control minutes peaked at 5.17.

The sampler ended at 2026-11-25T23:32:05-05:00 with 36 run minutes,
each followed by its control minute
(2111 sampled seconds of run minutes and 2160 of control minutes;
from 21:13:23 each line also holds the main drive's write rate and busy time).
Over the whole span IO "full" avg10 averaged 1.16 in run minutes against 0.66 in control minutes,
and memory "full" 1.35 against 1.17,
while the seconds with memory "full" at 5 or more were 52 in run minutes and 87 in control minutes.
Pair by pair,
the run minute read the higher IO "full" in 21 of the 36 pairs and the higher memory "full" in 17,
splits that chance alone gives this often
(21 or more of 36 by chance is about one time in five),
and the largest stalls of the span fell in both kinds of minute:
memory "full" 32.80 in the run minute from 21:18:04 and 18.32 in the control minute from 21:13:04.
So the writeback to the old drive's partition shows no stall these readings can tell from the minutes without it;
the earlier seven-run difference was the spread of a short sample,
and the machine's stalls come from memory pressure whichever minute they fall in.

A misreading to avoid:
`systemctl --user show <scope> --property=MemoryMax` prints `infinity` for a scope that has already ended,
because it reports defaults for a unit it no longer has;
read `memory.max` in the scope's cgroup instead.

### What AppArmor would have stopped

Two refusals in the `zram-generator` profile would each have left the next boot with no zram swap,
and only a dry run and a probe found them:
it could not read `/etc/systemd/zram-generator.conf.d/` (`Permission denied (os error 13)` from the generator),
and the kernel's open of the mapping when `--setup-device` writes `backing_dev` was denied as `open /dev/dm-0 wr`.
A throwaway `zram2` with a config line only under `/run` showed the second:
error 13 before the rule,
and error 16 (busy,
since `zram1` holds the mapping) after it.
Both rules are the eleventh batch's,
in `doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`.

### Left

`btrfs check --readonly` of the old filesystem and growing devid 1 into its 2 GiB margin run from a waiting command,
after this step,
on the owner's word.

### A page coming back from the backing device, timed on 2026-11-29

The owner suspected the writeback device when Spectacle was slow to open.
A probe paged its own memory out,
let the writeback unit move it to the old NVMe,
and timed each page fault:
0.13 ms a page on average,
7,400 pages a second,
against 4 to 8 microseconds for a page still in zram,
with the device answering a read in 0.07 to 0.1 ms,
also during a writeback burst of 584 MiB a second.
`vm.page-cluster` at 3 changed that by a quarter at most,
because the fault path skips readahead for a synchronous swap device.
At that hour 17.2 GiB of swap sat on the device,
20.5 GiB of all swap belonged to `app.slice` and 0.4 GiB to the compositor and shell.
The slowness had another cause;
the probe,
its output and that cause are in
`doc/troubleshooting/openzfs-linkat-of-an-unnamed-temporary-file-waits-for-a-transaction-group-sync-so-qt-programs-stall-when-they-save.md`,
under "What does not work".

## A swap partition on the old NVMe, set up 2026-11-28

Recorded by the coordinating session.
Unapproved and non-final.
The owner chose the partition and its size,
and afterwards approved how it is encrypted;
both answers are in `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"Swap on the old NVMe".

### Why

On the night of 2026-11-27 to 2026-11-28 swap ran nearly full twice with many rounds and guests alive:
`SwapFree` read 3,280,544 kB of 64,667,644 kB at 2026-11-28T02:44:23-05:00,
with zram as the only swap.

### What was changed, step by step

1.  The Btrfs file system on the old NVMe was shrunk by 128 GiB on its device 1,
    mounted in a private mount namespace.
    It ended at 2026-11-28T03:36:53-05:00 with the device at 737,768,636,416 bytes.
2.  The partition table of `/dev/nvme0n1` was rewritten at 03:40:00 with `sfdisk --no-reread --no-tell-kernel --force`,
    and the kernel was told with `partx`.
    Two things changed and nothing else:
    partition 6 went from 1,713,616,896 sectors to 1,445,181,440,
    at the same start,
    2,152,962,048;
    and a new partition 8 begins at sector 3,598,143,488 for 268,435,456 sectors
    (128 GiB),
    type Linux swap,
    named `old-nvme-plain-swap`.
    Partition 7,
    the zram writeback device,
    was in use throughout and was not touched.
    Partition 6 was closed before the write and reopened read-only after it:
    its mapping holds 739,916,120,064 bytes,
    more than the file system's device.
3.  Partition 8 is opened as plain dm-crypt,
    `aes-xts-plain64` with a 512-bit key read from `/dev/urandom` each time it opens and a sector size of 4096,
    which is the setup the writeback partition beside it already has.
    Nothing on it survives a reboot,
    and there is no key to keep.
4.  `mkswap`,
    then `swapon --priority 10`,
    at 03:40:32,
    behind zram's priority of 110.
    No AppArmor denial was met.

The two lines that make it come back at boot:

```text
# /etc/crypttab
old-nvme-plain-swap /dev/disk/by-partuuid/<partition 8's PARTUUID> /dev/urandom swap,cipher=aes-xts-plain64,size=512,sector-size=4096,nofail

# /etc/fstab
/dev/mapper/old-nvme-plain-swap none swap pri=10,nofail 0 0
```

### The bridge that was used meanwhile

While the shrink ran,
a 64 GiB swap file on the 860 drive's Btrfs file system carried the overflow,
from 02:45:46.
Two AppArmor profiles had to be widened for it
(`doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`,
nineteenth batch).
It was switched off and deleted between 03:40:54 and 03:50:05,
so `mount-860.service` can be stopped again.
The `swapoff` took nine minutes,
because the pages it held had to go somewhere else.

### What it did and did not change

At 03:50:06 swap read 198,885,368 kB in all with 136,179,540 kB free,
so swap no longer runs out.
The machine still stalled:
at 03:51:23 `MemAvailable` read 0 kB and `/proc/pressure/memory` read `some avg10=63.81` and `full avg10=49.62`,
with a load of 101,
eight compilers,
nine guests and twenty rounds alive,
and `Shmem` at 30.5 GB.
A whole container gate that ran through that minute ended with four tests failed at their bounds.
So room to swap into is not what was short at that moment.
What holds that much `Shmem` was read at the next stall:
it is the guests' memory,
as the section "The guests' unit at its own memory cap,
2026-11-28" records.

### How to undo it

1.  `swapoff /dev/mapper/old-nvme-plain-swap`,
    then `cryptsetup close old-nvme-plain-swap`.
2.  Remove the two lines from `/etc/crypttab` and `/etc/fstab`.
3.  Delete partition 8 and give partition 6 its sectors back:
    partition 6 at start 2,152,962,048 with 1,713,616,896 sectors,
    with partition 6's mapping closed while the table is written.
4.  Grow the file system on device 1 again with `btrfs filesystem resize 1:max`.

The owner has said every partition of the old NVMe that this system does not need is to be formatted after its data has moved,
so the undo is here for the time before that.

## The guests' unit at its own memory cap, 2026-11-28

Recorded by the coordinating session.
Unapproved and non-final.
This is a second incident of the same morning and is kept apart from the one at 03:51:23,
when `MemAvailable` read 0 kB for the whole machine.

### What was read

From 05:23:27 to 05:38:03 the machine's own pressure line,
`full` in `/proc/pressure/memory`,
read between 55 and 88 over sixty seconds,
while `MemAvailable` read between 7.7 GB and 13.8 GB;
no compiler was running at 05:23:27,
the one moment that was read for it.
One control group accounts for it.

- Every guest `mvm` starts runs inside `mvm-libvirt-session.service`,
  and `mvm` gives that unit a `MemoryMax` of half the machine's memory
  (`package/mvm/cli/src/session-daemon-memory.ts`,
  the project's choice of 2026-11-21 for issue 6338):
  33,109,835,776 bytes here.
- Each guest's domain asks for 8 GiB,
  backed by a shared `memfd`
  (`memory-backend-memfd`,
  `share` on,
  8,589,934,592 bytes),
  so what a guest touches is charged to that unit as shared memory.
- Eight guests were alive.
  At 05:29:55 the unit held 30,301 MiB,
  29,797 MiB of it shared memory,
  with 26,933 MiB more in swap.
  Its `memory.events` counted 1,322,141 meetings with its `max`,
  and 1,367,471 by 05:38:03.
  Its own `memory.pressure` read `full avg60=74.71`.
- In the same reading `agent.slice`,
  `session.slice` and `system.slice` each read `full avg60=0.00`,
  the machine had 13,208,452 kB in `MemFree`,
  and the machine-wide line read `full avg60=60.47`.
- At 05:38:03:
  eight guests,
  31,575 MiB held and 27,983 MiB in swap,
  59,558 MiB between them,
  which is 7,445 MiB (7.3 GiB) a guest on average.
- A guest's own share cannot be read from its QEMU process's `smaps_rollup`.
  Read over all eight at 05:34:38,
  `Rss` plus `Swap` summed to 29,535 MiB while the unit held 59,561 MiB:
  the read counts the pages swapped out
  (28,559 MiB,
  against the unit's 27,986 MiB of swap) and the pages mapped at that instant
  (976 MiB),
  and leaves out the shared memory that is in memory and unmapped,
  about 30.6 GiB of the unit's.
  `doc/planning/mvm-guest-memory-held-for-a-rounds-life.md` used that same read as a guest's charge.

So eight guests that between them had touched 58.2 GiB sat in a unit allowed 30.8 GiB,
and the unit swapped against its own limit while memory stood free outside it.
The machine-wide pressure line reads that unit's stall as the machine's.

### What followed from it

- A test that reads the machine-wide pressure line says nothing about memory for a build or a gate on the host.
  A whole container gate had waited behind such a test from 05:14 and was restarted at 05:37:50 behind a test on `MemAvailable`,
  and a measurement round had waited 1,323 s behind the same test.
- Under that swap the guests' own work is what slows:
  rounds of that night report crate builds inside a guest of 30 to 39 minutes,
  builds cut by their own bounds,
  and a guest agent that stopped answering.
- The session had told rounds to create a guest only when fewer than nine were alive.
  That number was never set against the unit's limit.
- `package/mvm/cli/README.md` gives the limit's basis as a measurement of 2026-11-21 in which a unit with one 8 GiB guest was charged 990 MB.
  A guest that builds the wrapper's crate inside itself touches several times that.

### After the limit was raised

The owner chose three quarters of the machine's memory for the unit,
applied to the running unit
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"The guests' memory").
`systemctl --user set-property --runtime mvm-libvirt-session.service MemoryMax=47364M` ran at 05:45:26
and moved the unit's `memory.max` from 33,109,835,776 to 49,664,753,664 bytes.
The readings of a sampler that wrote one line a minute:

- 05:45:10,
  before:
  the unit `full avg10=88.29`,
  the machine `full avg10=82.37`,
  the count of meetings with `max` at 1,409,996 and rising by thousands a minute.
- 05:46:11:
  the unit `full avg10=1.70`,
  the machine `full avg10=1.71`,
  the count at 1,411,196.
- 05:47:12:
  both `full avg10=0.00`,
  the count still 1,411,196,
  the unit holding 35,664 MiB with 24,491 MiB in swap.
- 05:50:15,
  with seven guests alive:
  the unit at 33,930 MiB with 20,333 MiB in swap,
  both `full avg60` under 1,
  the count unchanged,
  and `MemAvailable` at 6,276,260 kB.

So the stall ended within two minutes of the limit moving,
and the machine-wide line followed the unit's to zero.
What the larger limit costs the rest of the machine is not read yet:
`MemAvailable` moved between 4.0 GB and 9.8 GB in those minutes.

### Six of the eight guests could not give memory back

Free page reporting was decided and shipped on 2026-11-25
(`doc/decision/mvm-guests-report-free-pages.md`,
commit `269b812807`).
The six guests made between 2026-11-27T21:25 and 2026-11-28T01:08 were defined with `<memballoon model='virtio'>` alone;
the two made at 04:53 and 05:16 carry `freePageReporting='on'`.
The built `mvm` that made the six did not hold the change:
no file of two rounds' own `package/mvm/cli/dist` folders names `freePageReporting`,
though their source does,
and the main checkout's build names it since it was built again on 2026-11-28.
What the six guests would have returned with it is not measured.

### Not known

- How many guests fit the limit without the unit swapping:
  the average says four at 7.3 GiB each (29.1 GiB of the 30.8 GiB),
  and four guests that have each touched all of their 8 GiB are 1.2 GiB over.
- Whether the stall at 03:51:23 had the same unit at its centre:
  nobody read the unit's own counters then.

## A freeze of 2026-12-20 with a different cause

The freeze of 2026-12-20 from about 16:31 to 16:43 (offset -05:00) looked like the ones this doc records,
but its memory went to one program:
OpenSnitch's daemon grew to 40 GiB resident while an agent's runaway chain of waiting shell processes stood.
Its record is
[`opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth.md`](opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth.md).

## What is not known

Each of these is a question with the measurement that answers it.

1.  Do the two settings prevent a repeat?
    Measure:
    the two-read rate comparison in "The comparison that would verify the change",
    on a load comparable to 2026-11-22's.
2.  What did the counters do during the five minutes themselves?
    Measure:
    a pair of `/proc/vmstat` and `/proc/pressure` reads bracketing a stall,
    or a trace of direct reclaim while one runs,
    since every counter quoted here is cumulative from boot.
3.  Why did ZFS's intent log make two guests wait over two minutes?
    Measure:
    `zpool iostat -v` for the pool and per-dataset ZIL commit latency during a whole-gate run,
    with `/proc/pressure/io` read at the same seconds.
    The recorded stack shows `zil_commit_impl` waiting,
    not what it waited on.
4.  How does the 26803 MiB of swapped shared memory split between the guests and the gates' fixture file systems,
    and how much does one whole gate hold?
    Measure:
    run one gate alone with the guests stopped,
    reading `memory.swap.current` per cgroup and zram's DATA before and after.
    Partly answered on 2026-11-23:
    a gate's fixture file system is one `tmpfs` per suite container,
    mounted `rw,size=768m,mode=1777`
    (`package/git-policy/cli/bin/native-gate-fixture-root.ts`,
    whose own comment says its pages count against the container's memory),
    so one gate's fixtures hold at most 768 MiB,
    resident or swapped.
    One reading of a whole gate on `main` (run `native-RxZa1T`,
    at test 9,320 of 9,957,
    other sessions' guests and rounds running) found the suite container's cgroup at 277 MiB,
    77 MiB of it swapped and 76 MiB of it `shmem`
    (`~/temp/agent/apparmor-rules-for-the-wrapper-work-2026-11-23/keep/gate-container-memory-native-RxZa1T-reading-1.jsonl`,
    read by `read-a-gate-runs-container-memory.ts` beside it).
    (scratch,
    deleted on 2026-11-27;
    what this record uses from it is stated here).
    That is one reading late in a run,
    not the gate's peak,
    and how many gates ran at the freeze is not recorded here.
    Read across a whole run on 2026-11-23
    (run `native-klGxVR` on `main` at `25d719bc6f`,
    from 2026-11-24T00:20:14Z to 00:41:19Z,
    every 30 seconds,
    30 reads,
    with four guests and the Pi rounds' builds running beside it):
    the gate's two containers peaked at 2,184 MiB resident together,
    1,855 MiB of it anonymous,
    169 MiB file and none `shmem`,
    with 956 MiB more in swap at that read;
    the most swapped at once was 1,724 MiB,
    at 2,165 MiB resident
    (`gate-container-memory-native-klGxVR-across-the-run.jsonl` in the same `keep/`,
    written by `sample-a-gate-runs-container-memory-until-it-ends.ts` beside it).
    So one gate asks for about 3.9 GiB at its peak,
    resident and swapped,
    and its fixtures' `tmpfs` was not a visible part of it at the peak.
    The guests stopped is the half of the measurement still owed.
5.  Where did `min_ttl_ms = 100` come from?
    Measure:
    search every source that can set it (`/usr/lib` and `/etc` `tmpfiles.d`,
    udev rules,
    sysctl files,
    units;
    a search of those on 2026-11-22 found no writer),
    then the shell history of the session that wrote it.
    Partly answered on 2026-11-23:
    it read 100 again after the restarts of 2026-11-23,
    so it is this kernel's boot value,
    and nothing a session wrote;
    a wider search found no writer
    (under the heading that names `/sys/kernel/mm/lru_gen/min_ttl_ms`).
    The distribution's kernel patch set is the place not yet read.
6.  Where did `vm.watermark_boost_factor = 0` come from,
    when the kernel [documents a default of 15,000][vm-boost]?
    Measure:
    the distribution's kernel patch set (`gh search code --repo CachyOS/kernel-patches watermark_boost_factor`
    finds patches for 5.15 through 6.17 and none under `7.x`),
    the kernel command line (read on 2026-11-22,
    with no watermark parameter),
    and the history of whichever session wrote the runtime value.
7.  What does transparent huge pages set to `always` cost here?
    Measure:
    `thp_fault_alloc` against `thp_fault_fallback`,
    and `compact_stall` against `compact_fail`,
    over a comparable load and again with `/sys/kernel/mm/transparent_hugepage/enabled` at `madvise`.

## Upstream filing artifact

### Upstream filing decision

The settings package is `cachyos-settings` (`pacman --query --owns` names it for both files),
whose upstream is [`CachyOS/CachyOS-Settings`][cachyos-repo].
What it ships,
read at commit `7de0e214f4fa0daa697f8133c29f5f67acdf95fd`:

- `usr/lib/sysctl.d/70-cachyos-settings.conf` sets [`vm.swappiness = 100`][sysctl-swappiness] and
  [`vm.page-cluster = 0`][sysctl-page-cluster],
  the two zram values that are sysctl keys.
  Its 47 lines carry no `vm.watermark_scale_factor` line.
- `usr/lib/udev/rules.d/30-zram.rules` [lines 13 and 14][zram-rules] set `SYSCTL{vm.swappiness}="150"` when
  `zram0` initialises,
  and disable zswap.
  The rule's comment lines 1 to 12 give the reason:
  with zram,
  only anonymous pages should be paged out,
  and the page cache should stay hermetic because reading it back from disk is expensive.
  A `SYSCTL` assignment here runs after `systemd-sysctl`,
  which is why the live value is 150 and not the file's 100.
- `usr/lib/systemd/zram-generator.conf` [lines 1 to 5][zram-generator-conf] set `zstd`,
  `zram-size = ram`,
  `swap-priority = 100`,
  and `fs-type = swap`.
- The package used to set the value this document applied,
  at commit `fb5130d0d671c51fc0601d66fed83dc312eb1a9c`
  ([the rule at that commit][zram-rules-before-55]).
- It was removed on purpose,
  merged as [commit `1e65d4696d`][drop-commit],
  for pull request [`CachyOS/CachyOS-Settings#55`][pr-55].

The rule's former lines are quoted from that commit:

```text
# Optimal value for games, so sets not too aggressive, but also not too weak
# kswapd behavior, as described there:
# https://www.reddit.com/r/linux_gaming/comments/vla9gd/comment/ie1cnrh/
SYSCTL{vm.watermark_scale_factor}="125"
SYSCTL{vm.watermark_boost_factor}="0"
```

The removal commit's message,
with the middle of it omitted:

```text
udev/zram: Drop tuning for watermark values  (#55)
...
This causes an unnecessarily large increase in RAM consumption.
```

The owner was told that history and chose the option labelled "keep 125 for now (Recommended)",
which the question tool numbered A,
with both settings staying as they are until a load like 2026-11-22's has been seen again.
The tradeoff that choice accepts is recorded under
"Workarounds applied at runtime and measured once without verification".

The value is proposed again and not merged.
[`CachyOS/CachyOS-Settings#138`][pr-138] proposes using the Arch wiki's zram rules and has been open since
2025-03-10 with no merge.
At its head commit `429f0379b00d3acc3970ce3e129244ed36bd674b` the rule adds
[`SYSCTL{vm.swappiness}="180"` on line 12 and `SYSCTL{vm.watermark_scale_factor}="125"` on line 15][pr-138-diff],
citing the Arch wiki's zram page,
whose four values are `vm.swappiness = 180`,
`vm.watermark_boost_factor = 0`,
[`vm.watermark_scale_factor = 125`][arch-zram],
and `vm.page-cluster = 0`,
described there as "what Pop!_OS uses".
Of those four the machine already ran page-cluster 0 from the vendor file and swappiness 150 from the udev rule,
and it read 0 for the boost factor (see "What is not known");
125 was the one not set.

The Arch wiki and the kernel documentation agree that a high swappiness is right for in-memory swap,
[in the `swappiness` section][swappiness]:

```text
For in-memory swap, like zram or zswap, as well as hybrid setups that have swap on faster devices than the
filesystem, values beyond 100 can be considered.
```

Three positions are on record on #138.
1Naim wrote on 2025-03-10:

```text
I think I'm generally fine with it, considering some other distro is shipping it. Can you move it to the sysctl file tho?
```

ptr1337 replied the same day:

```text
We have removed this since this increased the ram usage (cache) like x2
```

ventureoo wrote on 2025-03-12:

```text
Probably we just need to pick a some reasonably balanced value, as we have done with other non-obvious parameters.
```

Searches run on 2026-11-22,
recorded so the next session does not repeat them:

- `gh search code --repo CachyOS/CachyOS-Settings watermark_scale_factor`:
  0 hits on the default branch at commit `7de0e21`,
  so no file there sets it
  (the rule at `fb5130d0` and the head of pull request #138 do,
  as quoted in this section).
- `gh api 'search/issues?q=repo:CachyOS/CachyOS-Settings+watermark'`:
  3 results,
  the open pull request [#138][pr-138],
  the closed pull request [#55][pr-55],
  and closed pull request [#30][pull-30],
  which tuned the ZRAM rules for performance and where the value came from a Reddit comment recommending it
  for games.
  The queries `zram` and `swappiness` return 25 and 9;
  #30,
  #55 and #138 were read in full,
  including their review threads.
- Open work in progress:
  `gh api 'repos/CachyOS/CachyOS-Settings/pulls?state=open&per_page=30'` returned 10 open pull requests on 2026-11-22,
  including #138,
  so the change this document applied is already proposed upstream and stalled.
- Maintainer churn on the files:
  `gh api 'repos/CachyOS/CachyOS-Settings/commits?path=usr/lib/udev/rules.d/30-zram.rules&per_page=5'`
  returns a latest commit on 2025-06-07 that reworks the ZRAM rule,
  and the same query for `usr/lib/sysctl.d/70-cachyos-settings.conf` returns 2026-11-09,
  which changes dirty ratios and writeback limits,
  neither touching a watermark key.
- Trust and contribution policy:
  the repository tree holds `CONTRIBUTING.md` and `README.md` and no `.github/` directory
  (the contents API returns 404 for it);
  a path filter over the whole tree for `vouch`,
  `trust`,
  `block`,
  `deny` and `allow` names finds nothing.
  `CONTRIBUTING.md` [asks contributors to discuss a change via issue or email first][contributing] and sets no
  AI-assistance rule,
  so no policy bans a filing,
  and none permits one unasked either.
- `.out-of-scope/` in this repository was read:
  no entry covers kernel or distribution configuration
  (the nearest are package managers,
  harnesses and build tools),
  so no exemption applies.

Walking the six constraints:

1.  Is it really upstream's fault?
    No.
    The shipped files do what their authors chose,
    the 0.1% headroom is the kernel's documented default rather than a defect,
    the freeze is an interaction between this workload and a configuration the project keeps on purpose,
    and upstream removed this exact value deliberately,
    with its cost written down.
2.  Can upstream fix it?
    Yes,
    and it did once:
    two `SYSCTL` lines,
    or one line in the sysctl file that a reviewer asked #138 to use instead.
    Capability is not the obstacle.
3.  Are they supporting this use case?
    Only partly.
    The package tunes zram for a desktop and gaming,
    and nothing in it addresses bursty many-guest,
    many-build pressure;
    no doc,
    example or test covers that load.
4.  Would the repo welcome our contribution?
    Yes,
    by its own written process:
    `CONTRIBUTING.md` asks for a discussion via issue or email before a change,
    and sets no template,
    no AI ban and no trust list.
    Absence of a policy is not a fail;
    it would require disclosing that an agent wrote the report and naming what a human checked.
5.  Will they likely fix it?
    Mixed,
    so this constraint does not decide it.
    #55 removed the value as merged policy with "an unnecessarily large increase in RAM consumption" as the reason.
    The three positions quoted here from 1Naim,
    ptr1337 and ventureoo are mixed:
    one is fine with the value if it moves to the sysctl file,
    one reports the RAM cost as the reason it went,
    and one asks for a balanced value.
    The pull request is still open and unmerged on 2026-11-23.
    A thread leaning two ways with no merge is not a clean won't-do,
    so this constraint is uncertain rather than failed.
6.  Have we prototyped a minimal fix compatible with their architecture?
    Not reached,
    because constraint 1 fails on its own.
    The fix is a configuration line rather than code,
    and no patch is kept.

Decision:
**do not file**.
Constraint 1 fails on its own:
the shipped files do what their authors chose,
0.1% is the kernel's documented default rather than a defect,
and the freeze is a workload interaction with a configuration this project keeps on purpose.
Constraint 5 does not settle it either way,
and the skill's default is not to file.
No issue,
comment or draft is furnished here,
and nothing was posted anywhere.

No fenced artifact is kept.
The skill keeps a draft whatever the decision,
and this document says explicitly that no artifact exists yet:
the only artifact a later session would need is a comment on #138,
and it cannot be drafted until the comparison in "The comparison that would verify the change" exists.

There is also nothing to add to the open #138 today.
That thread already carries the Arch wiki values,
the claim about kswapd and page cache,
and the RAM cost objection;
what this session could add is the before measurement,
and the after reading covers a lighter load.
If a future session finishes the comparable-load comparison,
the additive comment goes on #138 and its content is that comparison,
not the wiki quote again.

Risk to the poster,
stated next to the decision:
filing puts the owner's GitHub account in front of maintainers who have already declined this value once.
A maintainer can read an agent-written re-request as low effort,
and this repository's contributors have no trust-list standing to spend.
Filing is the owner's decision,
and this document recommends against it.

[vm-watermark]: https://docs.kernel.org/admin-guide/sysctl/vm.html#:~:text=The%20default%20value%20of%2010%20means%20the%20distances%20between%20watermarks%20are%200.1%25%20of%20the%20available%20memory
[vm-allocstall]: https://docs.kernel.org/admin-guide/sysctl/vm.html#:~:text=A%20high%20rate%20of%20threads%20entering%20direct%20reclaim
[vm-boost]: https://docs.kernel.org/admin-guide/sysctl/vm.html#:~:text=The%20default%20value%20of%2015%2C000
[swappiness]: https://docs.kernel.org/admin-guide/sysctl/vm.html#:~:text=values%20beyond%20100%20can%20be%20considered
[psi-full]: https://github.com/gregkh/linux/blob/v7.3.5/Documentation/accounting/psi.rst?plain=1#L48-L58
[psi-windows]: https://github.com/gregkh/linux/blob/v7.3.5/Documentation/accounting/psi.rst?plain=1#L60-L62
[lru-thrash]: https://github.com/gregkh/linux/blob/v7.3.5/Documentation/admin-guide/mm/multigen_lru.rst?plain=1#L71-L82
[page-alloc-direct]: https://github.com/gregkh/linux/blob/v7.3.5/mm/page_alloc.c?plain=1#L4470-L4482
[page-alloc-wakeup]: https://github.com/gregkh/linux/blob/v7.3.5/mm/page_alloc.c?plain=1#L4520-L4528
[vmscan-ttfp]: https://github.com/gregkh/linux/blob/v7.3.5/mm/vmscan.c?plain=1#L6779-L6793
[fs-aops]: https://github.com/gregkh/linux/blob/v7.3.5/include/linux/fs.h?plain=1#L437-L440
[zpl-aops]: https://github.com/openzfs/zfs/blob/a1daebfec3f5ca46ac261ef339efdf0dbeae997c/module/os/linux/zfs/zpl_file.c#L1394-L1421
[sysctl-precedence]: https://www.freedesktop.org/software/systemd/man/latest/sysctl.d.html#:~:text=the%20entry%20in%20the%20file%20with%20the%20lexicographically%20latest%20name%20will%20take%20precedence
[sysctl-format]: https://www.freedesktop.org/software/systemd/man/latest/sysctl.d.html#:~:text=kernel.domainname%3Dfoo
[tmpfiles-w]: https://www.freedesktop.org/software/systemd/man/latest/tmpfiles.d.html#:~:text=Write%20the%20argument%20parameter%20to%20a%20file%2C%20if%20the%20file%20exists
[openzfs-swap]: https://openzfs.github.io/openzfs-docs/Project%20and%20Community/FAQ.html#:~:text=swap%20on%20zvol%20may%20lead%20to%20deadlock
[arch-zram]: https://wiki.archlinux.org/title/Zram#:~:text=vm.watermark_scale_factor%20%3D%20125
[cachyos-repo]: https://github.com/CachyOS/CachyOS-Settings
[sysctl-swappiness]: https://github.com/CachyOS/CachyOS-Settings/blob/7de0e214f4fa0daa697f8133c29f5f67acdf95fd/usr/lib/sysctl.d/70-cachyos-settings.conf#L4
[sysctl-page-cluster]: https://github.com/CachyOS/CachyOS-Settings/blob/7de0e214f4fa0daa697f8133c29f5f67acdf95fd/usr/lib/sysctl.d/70-cachyos-settings.conf#L20
[zram-rules]: https://github.com/CachyOS/CachyOS-Settings/blob/7de0e214f4fa0daa697f8133c29f5f67acdf95fd/usr/lib/udev/rules.d/30-zram.rules#L13-L14
[zram-generator-conf]: https://github.com/CachyOS/CachyOS-Settings/blob/7de0e214f4fa0daa697f8133c29f5f67acdf95fd/usr/lib/systemd/zram-generator.conf#L1-L5
[zram-rules-before-55]: https://github.com/CachyOS/CachyOS-Settings/blob/fb5130d0d671c51fc0601d66fed83dc312eb1a9c/etc/udev/rules.d/30-zram.rules#L16-L20
[drop-commit]: https://github.com/CachyOS/CachyOS-Settings/commit/1e65d4696d0836b4b727ce61f3a29376a11e99a7
[pr-55]: https://github.com/CachyOS/CachyOS-Settings/pull/55
[pr-138-diff]: https://github.com/CachyOS/CachyOS-Settings/blob/429f0379b00d3acc3970ce3e129244ed36bd674b/usr/lib/udev/rules.d/30-zram.rules#L12-L15
[contributing]: https://github.com/CachyOS/CachyOS-Settings/blob/7de0e214f4fa0daa697f8133c29f5f67acdf95fd/CONTRIBUTING.md?plain=1#L3-L4
[pr-138]: https://github.com/CachyOS/CachyOS-Settings/pull/138
[pull-30]: https://github.com/CachyOS/CachyOS-Settings/pull/30
[thp-conf]: https://github.com/CachyOS/CachyOS-Settings/blob/7de0e214f4fa0daa697f8133c29f5f67acdf95fd/usr/lib/tmpfiles.d/thp.conf#L3

## Moved from the old handover

From lines 43501 to 43503 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

facts read at 2026-11-22T15:50-05:00,
for whoever reads a guest timing:
swap is zram (61.7 G,
36 G used) at `vm.swappiness` 150;
three guests held 0.9 G resident and 23 G in zram (unit peak 23.7 G of 33.1 G);
the ZFS cache was at 2.1 G of 60.7 G;
memory pressure about 4 percent;
30 processors at a load of 17 to 25.
Three notes went to running rounds

From lines 43553 to 43559 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

newer in its guest,
since every guest figure of this branch so far is from 2.43.0.
MORE RUNS AT ONCE:
the owner asked "Can we parallelize more?"
after the 6344 round's start.
Measured between then and 2026-11-22T17:16:54-05:00:
eight Pi runs and one Sonnet check going against a standard pool that takes 20;
29 GiB of memory available;
three guests of 8 GiB each
(mvm's default) holding 2.5 GiB resident and 30 GiB of swap in a unit capped at 33 GiB;
swap 44 of 63 GiB used (zram held 35.1 GB in 12.7 GB);
load 19 to 27 on 30 processors.
What held work back was the order of work and not the machine:
none of the designs the plan marks as blocking steps 10 to 19 was written.
Step 10's "Depends on" (steps 2,
3,
6 and 8) is met,
but its "Open items" block it on the add-time Git lock,
and its binding record has no home (plan lines 1479 and 2864

From lines 1364 to 1372 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

- The freeze's troubleshooting document:
  its revision after the short review is merged.
  A reading taken at 2026-11-23T04:20:03-05:00 while these rounds ran is in the freeze's scratch folder,
  `keep/counters-during-the-rounds-of-the-early-morning-of-2026-11-23.txt`:
  over the night kswapd did 73.1% of the scanning and tasks were stalled on memory 1.97% of the time,
  with free memory at 6,572 MiB at the read.
  It is an average over a night nobody watched,
  not the comparison under a load like the freeze's,
  which is still owed (task 463).

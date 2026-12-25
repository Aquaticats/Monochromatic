# What makes a write cycle of the pool take half a minute

2026-12-24T18:00:00-05:00.

Status:
unapproved and non-final.
Written by Claude,
an agent round with no owner acceptance,
rejection or edits.
Done and checked:
the 204 s worktree add record,
the commit service journal of 2026-12-24T17:07 to 17:12,
a live read-only watch of the pool's transaction groups from 17:24:52 to 17:54:54,
the block reference table counters,
a guest of the `cachyos-7.3.5-1-zfs-2.4.4` template that was created and destroyed in this round,
and OpenZFS tag `zfs-2.4.5`,
the module version this host reports.
Open:
the guest runs OpenZFS `2.4.4-1` and kernel `7.3.5-1-cachyos`,
not the host's `2.4.5-1` and `7.3.9-2-cachyos`;
the guest has one vCPU and 3 GiB,
so its times are a single-threaded lower bound beside this busy host;
and no option in the ranked list was built or measured.

## What a write cycle is

OpenZFS groups dirty data and metadata into a transaction group,
which its source and its statistics call a txg.
The pool opens a txg,
lets writers assign transactions to it,
quiesces it,
syncs it with `spa_sync`,
and commits it.
`/proc/spl/kstat/zfs/zpcachyos/txgs` holds the last 100 txgs
(`zfs_txg_history` is 100 in `module/zfs/spa_stats.c:42`).
The header of the file names its columns:

```text
# /proc/spl/kstat/zfs/zpcachyos/txgs, first two lines at 2026-12-24T17:29:07-05:00
txg      birth            state ndirty       nread        nwritten     reads    writes   otime        qtime        wtime        stime
968050   419509465356137  C     195311104    21590016     85155840     2894     1356     2264552465   20360        3980         254423865
```

State `C` is `TXG_STATE_COMMITTED`;
`stime` is the time from wait-for-sync to synced,
which is the time `spa_sync` ran
(`module/zfs/spa_stats.c:207` to `:247`).
A snapshot or clone request runs `dsl_sync_task`,
whose common end calls `txg_wait_synced`
(`module/zfs/dsl_synctask.c:101`);
the snapshot calls it at `module/zfs/dsl_dataset.c:1991`
and the clone at `module/zfs/dsl_dataset.c:3413`.
So a snapshot or clone request waits for its txg to finish its write cycle.

## The add of 17:08:48 and the service beside it

The worktree add that took 204 s is one line of the add timing file.
Its steps and work over one second are:

```sh
# /home/user/Monochromatic/.git/monochromatic-git-policy-cli-worktree-add-timing.jsonl
jq --raw-output 'select(.startMillis == 1798150128057)
  | "time \(.time) totalMs \(.totalMs) release \(.release)",
    ((.steps + .work) | to_entries[] | select(.value.ms > 1000)
     | "\(.key) \(.value.ms) ms, \(.value.calls) calls")' \
  /home/user/Monochromatic/.git/monochromatic-git-policy-cli-worktree-add-timing.jsonl
```

```text
# /home/user/Monochromatic/.git/monochromatic-git-policy-cli-worktree-add-timing.jsonl, output of the jq command
time 2026-12-24T22:12:11.617Z totalMs 203559.921 release 0.6.1-alpha.142
git ls-files 36596.001 ms, 7 calls
git check-ignore 7766.327 ms, 1 calls
git status 3265.108 ms, 1 calls
zfsPreflight 11170.552 ms, 1 calls
zfsRegistration 2053.351 ms, 1 calls
zfsSnapshot 56682.400 ms, 1 calls
zfsClone 47123.664 ms, 1 calls
zfsMount 10066.028 ms, 1 calls
zfsProof 2019.920 ms, 1 calls
zfsLeaveOuts 15603.533 ms, 1 calls
git checkout-index 7471.057 ms, 1 calls
zfsFinish 1157.654 ms, 1 calls
untrackedScan 7775.812 ms, 1 calls
cargoMetadataWorktree 15844.237 ms, 86 calls
cargoMetadataSource 13485.422 ms, 80 calls
cargoRepairWorkspace 14174.217 ms, 80 calls
repairCargo 1163.072 ms, 1 calls
```

`zfsSnapshot` and `zfsClone` are the two steps that each call `dsl_sync_task`
and wait for a txg.
The commit service beside the add spent its housekeeping time and had prewarm items queued:

```sh
# user journal, 2026-12-24T17:07:00 to 17:12:30
journalctl --user --no-hostname --output=short-iso-precise \
  --since '2026-12-24T17:07:00' --until '2026-12-24T17:12:30' --lines 20000 \
  | rg 'housekeeping items|subvolume .* could not be deleted|package state .* relinked' \
  | cut --characters=1-240
```

```text
# output of the journalctl command above
2026-12-24T17:07:10.690368-05:00 monochromatic-git-policy-cli-service[3381687]: the round leaves 4 housekeeping items of /home/user/Monochromatic/.git for a later round, because it spent 70965 ms of its 30000 ms on housekeeping: maintenance-22c032a29fbdfaa0af0cf4fc98e7c48641c65cf3, maintenance-9425d0566a4dbcf4699b454ec1f193ea3d205412, landed-sweep-e19a8f967f3e6a2776afab1e97a2d759536ef25e3e7e96818b
2026-12-24T17:08:45.456303-05:00 monochromatic-git-policy-cli-service[3381687]: the round leaves 4 housekeeping items of /home/user/Monochromatic/.git for a later round, because it spent 94765 ms of its 30000 ms on housekeeping: prewarm-8f32de69232ef51902042ccef87e0692331f6c34, prewarm-466923dd94b3a41135e397620ac54a1c84a97767, prewarm-0c9b07bdc8b07598a0f82882ee602653910ce2c1, subvolume-delete-1a1f
2026-12-24T17:11:26.256655-05:00 monochromatic-git-policy-cli-service[3381687]: the round leaves 1 housekeeping items of /home/user/Monochromatic/.git for a later round, because it spent 160799 ms of its 30000 ms on housekeeping: subvolume-delete-1a1f49c1ff35418f77b2a6f0bda2f31a403050b48170852af284e3cee31fd686-684b370563480d8b at_ms=1798150286256
2026-12-24T17:11:45.454270-05:00 monochromatic-git-policy-cli-service[3381687]: the subvolume /home/user/Monochromatic/.claude/worktrees/ci-every-workflow-follows-the-repository-rules could not be deleted: the worktree was left in place, and the next command of this repository names it: the branch refs/heads/fix/ci-every-workflow-follows-the-repository-rules no longer has the same tip merged into 
2026-12-24T17:12:17.435606-05:00 monochromatic-git-policy-cli-service[3381687]: the package state of /home/user/Monochromatic/.claude/worktrees/perf-git-policy-cli-a-restarted-add-reads-change-times-side-by-side was relinked relink_ms=6893 at_ms=1798150337435
```

The round that ended at 17:11:26 spent 160,799 ms on housekeeping
and had the three prewarm items before it,
while the subvolume deletion still stood as the one item left.
The subvolume deletion at 17:11:45 reported that the worktree was left in place.
So the work in 17:08:45 to 17:11:26 was the prewarm items.
What a prewarm item does is copy source build directories into the new worktree's
build directories,
file by file,
through `copy_file_exclusive`
(`package/git-policy/cli/src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_stage_file_copying.rs:129`),
which asks the filesystem for a clone with `FICLONE`
(`package/git-policy/cli/src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_stage_file_copying.rs:83`)
and falls back to `std::io::copy`
(`package/git-policy/cli/src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_stage_file_copying.rs:298` to `:299`)
when the filesystem refuses.
`cargo clean` cleans the worktree's own crates out of the copy afterward
(`package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_prewarm_job_filling.rs:203` and `:388`).

## What counts as written and what costs sync time

A block clone gives the destination file a block pointer to the source's existing block.
`dmu_brt_clone` holds the destination buffers
(`module/zfs/dmu.c:2769`),
overrides each destination block pointer with the source's,
and calls `brt_pending_add` for each non-hole,
non-embedded block (`module/zfs/dmu.c:2830`).
Holding the destination buffers calls `dmu_buf_hold_array`,
which calls `zfs_racct_write` (`module/zfs/dmu.c:597`),
and on Linux that calls `task_io_account_write`
(`module/os/linux/zfs/zfs_racct.c:41`).
So a process's `/proc/<pid>/io` `write_bytes` counts cloned logical bytes,
not bytes the drive received.
The host's source checkout and this worktree's clone dataset have the same properties
and the same key,
and the pool's clone counters at 18:00 were:

```sh
# host properties and clone counters, 2026-12-24T18:00-05:00
zpool get -H -o property,value bcloneused,bclonesaved,bcloneratio zpcachyos
zfs get -H -o name,property,value recordsize,compression,encryption,encryptionroot,keyguid,atime,xattr,dnodesize,special_small_blocks,checksum \
  zpcachyos/ROOT/cos/home/monochromatic-git-checkout \
  zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets/docs-git-policy-cli-why-a-worktree-add-waits-half-a-minute-for-the-pool
```

```text
# output of the zpool and zfs get commands above
bcloneused	29.3G
bclonesaved	1.04T
bcloneratio	37.47x
zpcachyos/ROOT/cos/home/monochromatic-git-checkout	recordsize	32K
zpcachyos/ROOT/cos/home/monochromatic-git-checkout	compression	zstd-3
zpcachyos/ROOT/cos/home/monochromatic-git-checkout	encryption	aes-256-gcm
zpcachyos/ROOT/cos/home/monochromatic-git-checkout	encryptionroot	zpcachyos
zpcachyos/ROOT/cos/home/monochromatic-git-checkout	keyguid	8038883697157838946
zpcachyos/ROOT/cos/home/monochromatic-git-checkout	atime	off
zpcachyos/ROOT/cos/home/monochromatic-git-checkout	xattr	sa
zpcachyos/ROOT/cos/home/monochromatic-git-checkout	dnodesize	legacy
zpcachyos/ROOT/cos/home/monochromatic-git-checkout	special_small_blocks	0
zpcachyos/ROOT/cos/home/monochromatic-git-checkout	checksum	on
zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets/docs-git-policy-cli-why-a-worktree-add-waits-half-a-minute-for-the-pool	recordsize	32K
zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets/docs-git-policy-cli-why-a-worktree-add-waits-half-a-minute-for-the-pool	compression	zstd-3
zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets/docs-git-policy-cli-why-a-worktree-add-waits-half-a-minute-for-the-pool	encryption	aes-256-gcm
zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets/docs-git-policy-cli-why-a-worktree-add-waits-half-a-minute-for-the-pool	encryptionroot	zpcachyos
zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets/docs-git-policy-cli-why-a-worktree-add-waits-half-a-minute-for-the-pool	keyguid	8038883697157838946
zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets/docs-git-policy-cli-why-a-worktree-add-waits-half-a-minute-for-the-pool	atime	off
zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets/docs-git-policy-cli-why-a-worktree-add-waits-half-a-minute-for-the-pool	xattr	sa
zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets/docs-git-policy-cli-why-a-worktree-add-waits-half-a-minute-for-the-pool	dnodesize	legacy
zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets/docs-git-policy-cli-why-a-worktree-add-waits-half-a-minute-for-the-pool	special_small_blocks	0
zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets/docs-git-policy-cli-why-a-worktree-add-waits-half-a-minute-for-the-pool	checksum	on
```

The service at 17:29:07 had:

```sh
# /proc/3381687/io at 2026-12-24T17:29:07-05:00
awk '/^(rchar|wchar|syscr|syscw|read_bytes|write_bytes)/' /proc/3381687/io
```

```text
# output of the awk command above
rchar: 194571711202
wchar: 3722613432
syscr: 30818831
syscw: 1372730
read_bytes: 45846833664
write_bytes: 3546011071211
```

During one slow cycle the service's `write_bytes` grew tens of gigabytes
while its `wchar` stayed tiny.
The block reference table has counters of its own in `/proc/spl/kstat/zfs/brtstats`:

```text
# cat /proc/spl/kstat/zfs/brtstats at 2026-12-24T17:28:51-05:00
name                            type data
addref_entry_not_on_disk        4    87531870
addref_entry_on_disk            4    179177125
decref_entry_in_memory          4    52856215
decref_entry_loaded_from_disk   4    408728078
decref_entry_not_in_memory      4    571230159
decref_entry_read_lost_race     4    27831
decref_entry_still_referenced   4    278460612
decref_free_data_later          4    181236802
decref_free_data_now            4    1914710
decref_no_entry                 4    162474250
```

## The live watch of the pool

The watch read `/proc/spl/kstat/zfs/zpcachyos/txgs` every two seconds
for half an hour,
recorded every committed cycle,
and kept each cycle whose `stime` reached 3 s
together with the process I/O counters that grew during it
and the `/proc/spl/kstat/zfs/brtstats` deltas.
The watch ran in a systemd-run user scope from 17:24:52 to 17:54:54:

```sh
# command run at 2026-12-24T17:24:52-05:00
systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
  --property=CPUQuota=50% --property=MemoryMax=512M --property=TasksMax=64 \
  --property=IOWeight=1 --property=RuntimeMaxSec=1900 \
  -- /usr/bin/python3 /home/user/temp/agent/resume-codex-session-01a295da-2026-12-22/match-old-tests-with-rust-tests/why-write-cycles-take-half-a-minute/scratch/watch_pool_txgs.py
```

Its script was:

```python
#!/usr/bin/env python3
# watch_pool_txgs.py, run at 2026-12-24T17:24:52-05:00
"""Read /proc/spl/kstat/zfs/zpcachyos/txgs every 2 s for 30 min.
Record every committed transaction group (state C), and for each cycle
whose sync time is over 3 s, record the processes whose I/O counters and
CPU time grew the most during that cycle."""
import os
import time

TXGS = "/proc/spl/kstat/zfs/zpcachyos/txgs"
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "live-pool-watch.txt")
SLOW_NS = 3_000_000_000
RUN_SECONDS = 1800
TICK = 2.0

def boot_epoch():
    now = time.time()
    with open("/proc/uptime") as f:
        up = float(f.read().split()[0])
    return now - up

def read_txgs():
    rows = {}
    with open(TXGS) as f:
        for line in f:
            p = line.split()
            if len(p) != 12 or not p[0].isdigit():
                continue
            rows[int(p[0])] = {
                "birth": int(p[1]),
                "state": p[2],
                "ndirty": int(p[3]),
                "nread": int(p[4]),
                "nwritten": int(p[5]),
                "reads": int(p[6]),
                "writes": int(p[7]),
                "otime": int(p[8]),
                "qtime": int(p[9]),
                "wtime": int(p[10]),
                "stime": int(p[11]),
            }
    return rows

BRT = "/proc/spl/kstat/zfs/brtstats"

def read_brt():
    out = {}
    try:
        with open(BRT) as f:
            for line in f:
                p = line.split()
                if len(p) == 3 and p[1] == "4":
                    try:
                        out[p[0]] = int(p[2])
                    except ValueError:
                        pass
    except OSError:
        pass
    return out

def sample_procs():
    out = {}
    for name in os.listdir("/proc"):
        if not name.isdigit():
            continue
        pid = int(name)
        try:
            with open(f"/proc/{pid}/io") as f:
                io = {}
                for line in f:
                    k, _, v = line.partition(":")
                    io[k] = int(v)
            with open(f"/proc/{pid}/comm") as f:
                comm = f.read().strip()
            with open(f"/proc/{pid}/stat") as f:
                st = f.read().rsplit(")", 1)[1].split()
            # after comm: state is index 0, utime field 14 => index 11, stime field 15 => index 12
            cpu = int(st[11]) + int(st[12])
            out[pid] = (comm, io.get("rchar", 0), io.get("wchar", 0),
                        io.get("read_bytes", 0), io.get("write_bytes", 0),
                        io.get("syscw", 0), cpu)
        except (OSError, IndexError, ValueError):
            continue
    return out

def main():
    log = open(OUT, "a", buffering=1)
    log.write(f"=== watch start {time.strftime('%Y-%m-%dT%H:%M:%S%z')} pid={os.getpid()} ===\n")
    start = time.monotonic()
    first = True
    logged = set()
    history = []  # (monotonic, sample, brt)
    while time.monotonic() - start < RUN_SECONDS:
        tick_start = time.monotonic()
        now_wall = time.strftime('%Y-%m-%dT%H:%M:%S%z')
        try:
            rows = read_txgs()
        except OSError as e:
            log.write(f"ERROR reading txgs: {e}\n")
            time.sleep(TICK)
            continue
        be = boot_epoch()
        if first:
            # Mark only the rows already committed as seen; a row still open
            # will be logged when it commits.
            logged = {t for t, r in rows.items() if r["state"] == "C"}
            first = False
        for txg in sorted(rows):
            r = rows[txg]
            if r["state"] != "C" or txg in logged:
                continue
            logged.add(txg)
            start_w = be + r["birth"] / 1e9
            end_w = start_w + (r["otime"] + r["qtime"] + r["wtime"] + r["stime"]) / 1e9
            log.write(
                "CYCLE txg=%d start=%s end=%s otime_ms=%.1f qtime_ms=%.1f "
                "wtime_ms=%.1f stime_ms=%.1f ndirty_mib=%.1f nread_mib=%.1f "
                "nwritten_mib=%.1f reads=%d writes=%d\n" % (
                    txg,
                    time.strftime('%H:%M:%S', time.localtime(start_w)),
                    time.strftime('%H:%M:%S', time.localtime(end_w)),
                    r["otime"] / 1e6, r["qtime"] / 1e6, r["wtime"] / 1e6,
                    r["stime"] / 1e6,
                    r["ndirty"] / 1048576.0, r["nread"] / 1048576.0,
                    r["nwritten"] / 1048576.0,
                    r["reads"], r["writes"]))
            if r["stime"] >= SLOW_NS:
                lookback = (r["otime"] + r["qtime"] + r["wtime"] + r["stime"]) / 1e9 + 8.0
                cut = tick_start - lookback
                old = None
                old_brt = None
                for t_mono, s, b in history:
                    if t_mono >= cut:
                        old = s
                        old_brt = b
                        break
                cur = history[-1][1] if history else {}
                cur_brt = history[-1][2] if history else {}
                if old is None and history:
                    old = history[0][1]
                    old_brt = history[0][2]
                old = old or {}
                old_brt = old_brt or {}
                if old_brt and cur_brt:
                    parts = []
                    for k in sorted(cur_brt):
                        d = cur_brt[k] - old_brt.get(k, 0)
                        if d:
                            parts.append(f"{k}={d}")
                    log.write("  BRT_DELTA " + " ".join(parts) + "\n")
                deltas = []
                for pid, (comm, rchar, wchar, rbytes, wbytes, syscw, cpu) in cur.items():
                    o = old.get(pid)
                    if o is None:
                        continue
                    drchar = rchar - o[1]
                    dwchar = wchar - o[2]
                    drbytes = rbytes - o[3]
                    dwbytes = wbytes - o[4]
                    dsys = syscw - o[5]
                    dcpu = cpu - o[6]
                    if dwchar or dwbytes or dcpu or drbytes:
                        deltas.append((dwbytes + dwchar + drbytes, dwbytes, dwchar,
                                       drbytes, drchar, dsys, dcpu, pid, comm))
                deltas.sort(reverse=True)
                log.write("SLOW txg=%d read_at=%s\n" % (txg, now_wall))
                for _, dwb, dwc, drb, drc, dsys, dcpu, pid, comm in deltas[:20]:
                    log.write("  TOP pid=%d comm=%s d_write_bytes=%d d_wchar=%d "
                              "d_read_bytes=%d d_rchar=%d d_syscw=%d d_cpu_ticks=%d\n"
                              % (pid, comm, dwb, dwc, drb, drc, dsys, dcpu))
        sample = sample_procs()
        brt = read_brt()
        history.append((tick_start, sample, brt))
        while history and history[0][0] < tick_start - 150.0:
            history.pop(0)
        elapsed = time.monotonic() - tick_start
        if elapsed < TICK:
            time.sleep(TICK - elapsed)
    log.write(f"=== watch end {time.strftime('%Y-%m-%dT%H:%M:%S%z')} ===\n")
    log.close()

if __name__ == "__main__":
    main()
```

The summary reads each cycle and its BRT delta and top processes:

```python
#!/usr/bin/env python3
# summarize_slow_cycles.py, run at 2026-12-24T17:54:54-05:00
"""Print one line per committed cycle with stime over 3 s, plus totals.
Reads the file whose path is the first argument."""
import re
import sys

path = sys.argv[1]
cycles = []
cur = None
for line in open(path, errors="replace"):
    m = re.match(r"CYCLE txg=(\d+) start=(\S+) end=(\S+) .*stime_ms=([0-9.]+) "
                 r"ndirty_mib=([0-9.]+) nread_mib=([0-9.]+) "
                 r"nwritten_mib=([0-9.]+) reads=(\d+) writes=(\d+)", line)
    if m:
        cur = {
            "txg": int(m.group(1)), "start": m.group(2), "end": m.group(3),
            "stime": float(m.group(4)), "nread": float(m.group(6)),
            "nwritten": float(m.group(7)), "reads": int(m.group(8)),
            "writes": int(m.group(9)), "addref": 0, "decref": 0,
            "top": None, "svc": 0,
        }
        cycles.append(cur)
        continue
    if line.startswith("  BRT_DELTA") and cur is not None:
        for token in line.split()[1:]:
            k, _, v = token.partition("=")
            try:
                n = int(v)
            except ValueError:
                continue
            if k in ("addref_entry_on_disk", "addref_entry_not_on_disk"):
                cur["addref"] += n
            if k == "decref_entry_loaded_from_disk":
                cur["decref"] += n
    if line.startswith("  TOP") and cur is not None:
        mm = re.match(r"  TOP pid=(\d+) comm=(\S+) d_write_bytes=(\d+)", line)
        if mm:
            row = (int(mm.group(3)), mm.group(2), int(mm.group(1)))
            if cur["top"] is None:
                cur["top"] = row
            if row[2] == 3381687:
                cur["svc"] = row[0]

slow = [c for c in cycles if c["stime"] >= 3000.0]
print("C  txg     start    end      stime_ms nread_mib nwritten_mib reads   "
      "addref   decref   svc_write_bytes top_comm top_pid")
for c in slow:
    top = c["top"]
    print("C  %-7d %s %s %7.1f %8.1f %10.1f %7d %8d %8d %13d %s %s" % (
        c["txg"], c["start"], c["end"], c["stime"], c["nread"],
        c["nwritten"], c["reads"], c["addref"], c["decref"], c["svc"],
        top[1] if top else "-", top[2] if top else "-"))
print("TOTAL committed=%d slow_over_3s=%d over_10s=%d over_20s=%d over_30s=%d" % (
    len(cycles), len(slow),
    sum(1 for c in slow if c["stime"] >= 10000),
    sum(1 for c in slow if c["stime"] >= 20000),
    sum(1 for c in slow if c["stime"] >= 30000)))
print("SLOW addref>=100000=%d decref>=100000=%d either>=100000=%d" % (
    sum(1 for c in slow if c["addref"] >= 100000),
    sum(1 for c in slow if c["decref"] >= 100000),
    sum(1 for c in slow if c["addref"] >= 100000 or c["decref"] >= 100000)))
print("SLOW top_is_service_3381687=%d top_is_other=%d" % (
    sum(1 for c in slow if c["top"] and c["top"][2] == 3381687),
    sum(1 for c in slow if c["top"] and c["top"][2] != 3381687)))
```

```sh
# python3 summarize_slow_cycles.py live-pool-watch.txt
/usr/bin/python3 /home/user/temp/agent/resume-codex-session-01a295da-2026-12-22/match-old-tests-with-rust-tests/why-write-cycles-take-half-a-minute/scratch/summarize_slow_cycles.py /home/user/temp/agent/resume-codex-session-01a295da-2026-12-22/match-old-tests-with-rust-tests/why-write-cycles-take-half-a-minute/scratch/live-pool-watch.txt
```

```text
# output of summarize_slow_cycles.py on live-pool-watch.txt
C  txg     start    end      stime_ms nread_mib nwritten_mib reads   addref   decref   svc_write_bytes top_comm top_pid
C  968076  17:24:19 17:25:11 49063.9   6718.3      893.5  865256     3939        0   11008003510 monochromatic-g 3563234
C  968077  17:24:22 17:25:38 26760.0   2545.7     2089.0  342765   770807      678   35491654824 monochromatic-g 3563234
C  968078  17:25:11 17:26:17 38720.3   4680.6     1544.7  474830   984756   125306   26707241839 monochromatic-g 3563234
C  968079  17:25:38 17:26:29 12133.5    379.7     1422.1   88485   452633   398449    9567139645 monochromatic-g 3381687
C  968147  17:28:27 17:28:35  3242.6    430.9     1162.1   63752    59389      443  200487002781 monochromatic-g 3381687
C  968148  17:28:32 17:29:22 44375.2   4170.4     1155.5  656412   213669      441  234748260512 monochromatic-g 3381687
C  968149  17:28:37 17:29:27  5184.9    677.1     1643.7   76701   280391    79508  217350019856 monochromatic-g 3381687
C  968150  17:29:22 17:29:43 16597.7   2837.9      713.5  347849    91583   180719   18943296067 monochromatic-g 3381687
C  968151  17:29:27 17:29:52  8465.3   1095.2      618.2  130355   104549   186896   18945236641 monochromatic-g 3381687
C  968165  17:30:06 17:30:12  4835.2    647.4      784.1   94406        0   423299       2465753 monochromatic-l 3844040
C  968168  17:30:13 17:30:25  9300.1   1350.6      239.9  194658    19267   147647       2596624 claude 1298572
C  968187  17:30:57 17:31:28 25871.3   4850.4      862.2  826870    28539        0  235077017644 monochromatic-g 3381687
C  968188  17:31:02 17:32:12 44727.2   4958.5     1539.9  744095   286622        0  252107164652 monochromatic-g 3381687
C  968189  17:31:28 17:32:25 12320.8   1470.8     1373.4  219983   287338    28970   20196587036 claude 1099928
C  968193  17:32:27 17:32:31  3015.8    411.8      447.6   57049     4280   141007    1350499889 monochromatic-g 3381687
C  968195  17:32:31 17:32:36  3259.5    446.5      690.8   50244     4280   220817    1350499889 monochromatic-g 3381687
C  968221  17:33:01 17:33:36 30218.4   3059.0     1085.3  480654   259351        0  237123320827 monochromatic-g 3381687
C  968222  17:33:06 17:33:40  3460.3    582.1     1151.7   61541   261263   153501  153556221031 monochromatic-g 3381687
C  968225  17:33:43 17:33:54  9085.6   1157.8      852.0  156590    31505   689954   11593898443 monochromatic-g 3381687
C  968257  17:34:15 17:34:24  3623.3    202.2     1095.5   25142   333285   249049  155035411178 monochromatic-g 3381687
C  968258  17:34:20 17:34:34 10217.5   1177.9      960.5  115328   420638   427464  135806548370 monochromatic-g 3381687
C  968260  17:34:34 17:34:42  5295.5    533.2      830.9   61778    43944   565737   10148748156 monochromatic-g 3381687
C  968319  17:35:47 17:36:22 29773.3   3348.8     1125.7  525275   297310      297  127095108715 monochromatic-g 3381687
C  968320  17:35:52 17:36:25  3469.2    450.3     1217.9   56454   287603    23537   79904832332 monochromatic-g 3381687
C  968324  17:36:28 17:36:33  4692.1    530.4      830.7   66162        0   331902             0 bash 3836068
C  968339  17:36:38 17:36:45  4523.1    703.9      138.0   95040    11425    55723     763566518 monochromatic-g 3381687
C  968349  17:36:48 17:37:02 12262.0   1813.6      651.6  281327    34061      982  104281917026 monochromatic-g 3381687
C  968350  17:36:49 17:37:39 37476.5   5238.7     1464.8  693063   245607      982  126728840518 monochromatic-g 3381687
C  968351  17:37:02 17:37:42  3262.3    181.0     1587.7   22928   257905   223336   61070904880 monochromatic-g 3381687
C  968353  17:37:42 17:37:48  3517.7    415.3      177.5   47080    46453   348829             0 bash 3836068
C  968365  17:37:58 17:38:06  5324.6    542.4      916.6   71433   120635    15093  113829621406 monochromatic-g 3381687
C  968366  17:38:01 17:38:10  3309.5    222.5     1015.5   28583   272587        0  117257175560 monochromatic-g 3381687
C  968415  17:40:10 17:40:49 33890.8   4539.8      944.7  471736    59971        0  116580979890 monochromatic-g 3381687
C  968416  17:40:16 17:41:09 19486.3   2560.2     1942.4  290045   291751        0  117257175560 monochromatic-g 3381687
C  968419  17:41:12 17:41:18  4385.7    376.7      854.4   45639    27976   318377    9636008708 monochromatic-g 3381687
C  968425  17:41:24 17:41:34  9259.3   1312.3      261.1  168600    13430    37031   20129938278 monochromatic-g 3381687
C  968426  17:41:25 17:41:38  3819.4    309.9      905.3   44445    88620    83294   87875162816 monochromatic-g 3381687
C  968427  17:41:34 17:41:42  4061.4    376.1      893.4   46701   257064    77913  111866562964 monochromatic-g 3381687
C  968430  17:41:47 17:41:57  7902.4    742.9      782.2  106742    88476   266994   11539209069 monochromatic-g 3381687
C  968572  17:47:20 17:47:30  4198.9    305.1     1037.6   43168    56008    64232   95355584588 monochromatic-g 3381687
C  968573  17:47:25 17:47:38  7673.1    516.8     1032.3   83464   213607    79769  117093051332 monochromatic-g 3381687
C  968574  17:47:30 17:48:15 37248.2   4464.5      926.8  521037   296629    96359   97883965455 monochromatic-g 3381687
C  968578  17:48:19 17:48:25  3038.1    526.8      613.3   57521    27538   165397       7851675 claude 1298572
C  968580  17:48:25 17:48:31  4518.1    579.6      799.7   65761        0   366240       6830398 claude 1298572
C  968581  17:48:27 17:48:36  4696.8    406.6      626.4   65099        0   398552       6830398 bash 340196
C  968582  17:48:31 17:48:43  7624.6    767.7      678.9  104384        0   401354       6988333 claude 3956874
C  968583  17:48:36 17:48:53  9185.4   1089.5      670.9  111549        0   235899       6987562 claude 3956874
C  968585  17:48:53 17:48:58  3924.7    337.4      302.4   35092        0    82173             0 claude 1099928
C  968593  17:49:09 17:49:13  3054.9    310.6      128.7   40540        0    88197         12525 cargo-shadow 407106
C  968594  17:49:10 17:49:20  6920.3   1009.1      494.1  109687        0   103030          4826 claude 1099928
C  968595  17:49:13 17:49:24  3854.2    327.3      720.8   39575        0   171839          4826 claude 1099928
C  968627  17:50:24 17:50:34  6501.6    698.9      788.6  108557    50020       58  100995923598 monochromatic-g 3381687
C  968628  17:50:27 17:50:48 14799.5   1540.6     1003.1  262618   220807       56  126943626893 monochromatic-g 3381687
C  968629  17:50:34 17:50:52  3928.0    348.2     1117.9   37482   282340   152665   98763531441 monochromatic-g 3381687
C  968630  17:50:48 17:51:01  9075.4   1295.2      785.4  149030    67262   382325    7310506695 monochromatic-g 3381687
TOTAL committed=636 slow_over_3s=55 over_10s=18 over_20s=11 over_30s=8
SLOW addref>=100000=24 decref>=100000=27 either>=100000=43
SLOW top_is_service_3381687=38 top_is_other=17
```

The watch saw 636 committed cycles in the half hour,
55 of them over 3 s,
18 over 10 s,
11 over 20 s and 8 over 30 s.
Of the 55 slow cycles,
43 moved 100,000 or more BRT addref entries or loaded-from-disk decref entries.
The commit service,
pid 3381687,
was the cycle's largest write_bytes grower in 38 of them;
in 17 the largest was another process,
including pid 3563234 (`monochromatic-g`) at 17:24 to 17:26
and Claude and `cargo-shadow` at 17:48 to 17:49.
The slow cycles came in runs:
17:24 to 17:26,
17:28 to 17:34,
17:35 to 17:38,
17:40 to 17:42 and 17:47 to 17:51,
with cycles of a fraction of a second between them.
The largest was txg 968076 at 17:24:19 to 17:25:11,
49.1 s of `stime` with 6,718 MiB read
and only 3,939 BRT addrefs,
whose top process was pid 3563234 (`monochromatic-g`).
The cycle cited beside the 17:25 work is txg 968078 at 17:25:11 to 17:26:17:
38.7 s of `stime`,
1,544.7 MiB written,
984,756 BRT addrefs and 125,306 decrefs loaded from disk,
with the service's `write_bytes` up 26,707,241,839 bytes in it.

## The guest measurement

A guest of the `cachyos-7.3.5-1-zfs-2.4.4` template was created for this measurement
and destroyed through `mvm` when the measurement ended;
`mvm --backend libvirt list --prefix why-txg-` then said
`no VM begins this round's prefix`.

```sh
# guest creation and destruction commands at 2026-12-24T17:28:33-05:00 and 17:44:18-05:00
mvm --backend libvirt create --image cachyos-7.3.5-1-zfs-2.4.4 --vcpus 1 --memory 3 why-txg-guest-20261224-a
mvm --backend libvirt destroy why-txg-guest-20261224-a
```

```text
# outputs of the two mvm commands above
this guest gets 1 vCPUs, 3072 MiB (3.00 GiB) of memory, a 50G disk
VM why-txg-guest-20261224-a is ready
VM why-txg-guest-20261224-a destroyed
no VM begins this round's prefix
```

The guest reported kernel `7.3.5-1-cachyos` and OpenZFS `2.4.4-1`.
It created its own pool `zbrt` on a 4 GiB file with these settings:

```text
# guest output for zfs get on zbrt/src, 2026-12-24T17:36
recordsize 32K
compression zstd-3
encryption aes-256-gcm
encryptionroot zbrt
atime off
xattr sa
dnodesize legacy
special_small_blocks 0
bclone_enabled 1
```

The source build tree held 1,000 files of 32 KiB each,
which are 1,000 blocks of the 32 KiB recordsize with random bytes that zstd cannot shrink.
The source dataset and the worktree dataset were a snapshot-clone pair,
so the guest printed the same `keyguid` for both:

```text
# guest output of zfs get keyguid on zbrt/src and zbrt/wt
KEYGUIDS zbrt/src 16419885319989432855 zbrt/wt 16419885319989432855
```

### What the guest did

Two scripts were put in the guest's shared folder and run with `mvm --backend libvirt exec`:

```sh
# guest experiment 1 command
mvm --backend libvirt exec why-txg-guest-20261224-a -- python3 /mnt/shared/guest_brt_experiment.py
```

Each copied file followed the wrapper's path:
it asked for `FICLONE`,
recorded the refusal,
and used `copy_file_range` as `std::io::copy` does.
The first experiment's output follows.

```text
# output of guest_brt_experiment.py, 2026-12-24T17:36, systemd-run line omitted
GUEST kernel=7.3.5-1-cachyos zfs=zfs-2.4.4-1
zfs-kmod-2.4.4-1
bclone_enabled=1
recordsize	32K
compression	zstd-3
encryption	aes-256-gcm
encryptionroot	zbrt
atime	off
xattr	sa
dnodesize	legacy
special_small_blocks	0
PREP source_files=1000 source_bytes=32768000 wall_s=0.337
KEYGUIDS zbrt/src 16419885319989432855 zbrt/wt 16419885319989432855
ARM IDLE_SYNC wall_s=1.005 base_txg=22
CYCLE txg=23 otime_ms=4.2 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.1 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
CYCLE txg=24 otime_ms=0.1 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
CYCLE txg=25 otime_ms=0.0 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
SUM cycles=3 stime_ms=0.1 nwritten_mib=0.0 nread_mib=0.0 reads=0 writes=0
BRT_DELTA 
PROPS bcloneused=0 bclonesaved=0 bcloneratio=1.00x
CLONE_ONE_DONE ficlone_ok=0 ficlone_exdev=1000 cfr_bytes=32768000
ARM CLONE_ONE_COPY_1000_BLOCKS wall_s=1.070 base_txg=25
CYCLE txg=26 otime_ms=1048.6 qtime_ms=0.0 wtime_ms=0.0 stime_ms=26.5 ndirty_mib=1.2 nread_mib=0.0 nwritten_mib=1.7 reads=0 writes=204
CYCLE txg=27 otime_ms=26.5 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.1 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
CYCLE txg=28 otime_ms=0.1 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.1 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
SUM cycles=3 stime_ms=26.6 nwritten_mib=1.7 nread_mib=0.0 reads=0 writes=204
BRT_DELTA 
PROPS bcloneused=31.2M bclonesaved=31.2M bcloneratio=2.00x
CLONE_NINE_DONE ficlone_ok=0 ficlone_exdev=9000 cfr_bytes=294912000
ARM CLONE_NINE_MORE_COPIES_9000_REFS wall_s=1.469 base_txg=28
CYCLE txg=29 otime_ms=1359.3 qtime_ms=0.0 wtime_ms=0.0 stime_ms=116.3 ndirty_mib=5.7 nread_mib=0.0 nwritten_mib=10.3 reads=0 writes=464
CYCLE txg=30 otime_ms=116.3 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
CYCLE txg=31 otime_ms=0.1 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
SUM cycles=3 stime_ms=116.4 nwritten_mib=10.3 nread_mib=0.0 reads=0 writes=464
BRT_DELTA addref_entry_on_disk=1000
PROPS bcloneused=31.2M bclonesaved=312M bcloneratio=11.00x
FREE_CLONE_CMD_DONE wall_s=0.251
ARM FREE_10_CLONED_TREES_10000_REFS wall_s=1.347 base_txg=31
CYCLE txg=32 otime_ms=1264.0 qtime_ms=0.0 wtime_ms=0.0 stime_ms=89.1 ndirty_mib=5.6 nread_mib=0.0 nwritten_mib=1.1 reads=0 writes=91
CYCLE txg=33 otime_ms=89.1 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
CYCLE txg=34 otime_ms=0.0 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
SUM cycles=3 stime_ms=89.2 nwritten_mib=1.1 nread_mib=0.0 reads=0 writes=91
BRT_DELTA decref_entry_in_memory=9000 decref_entry_loaded_from_disk=1000 decref_entry_not_in_memory=1000 decref_entry_still_referenced=9000 decref_free_data_later=1000
PROPS bcloneused=0 bclonesaved=0 bcloneratio=1.00x
ARM AFTER_CLONE_FREE_SETTLE wall_s=4.007 base_txg=34
CYCLE txg=35 otime_ms=4013.5 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
CYCLE txg=36 otime_ms=0.0 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
CYCLE txg=37 otime_ms=0.0 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
SUM cycles=3 stime_ms=0.0 nwritten_mib=0.0 nread_mib=0.0 reads=0 writes=0
BRT_DELTA 
PROPS bcloneused=0 bclonesaved=0 bcloneratio=1.00x
PLAIN_CMD_DONE bytes=327680000 wall_s=1.779
ARM PLAIN_COPY_10_TREES_10000_BLOCKS wall_s=3.295 base_txg=37
CYCLE txg=38 otime_ms=1197.3 qtime_ms=0.0 wtime_ms=0.0 stime_ms=508.5 ndirty_mib=59.3 nread_mib=0.0 nwritten_mib=60.0 reads=0 writes=592
CYCLE txg=39 otime_ms=508.5 qtime_ms=0.0 wtime_ms=0.0 stime_ms=631.1 ndirty_mib=95.9 nread_mib=0.0 nwritten_mib=97.2 reads=0 writes=867
CYCLE txg=40 otime_ms=635.7 qtime_ms=0.0 wtime_ms=0.0 stime_ms=411.9 ndirty_mib=59.5 nread_mib=0.0 nwritten_mib=60.3 reads=0 writes=561
CYCLE txg=41 otime_ms=411.9 qtime_ms=0.0 wtime_ms=0.0 stime_ms=442.5 ndirty_mib=89.4 nread_mib=0.0 nwritten_mib=90.7 reads=0 writes=814
CYCLE txg=42 otime_ms=442.5 qtime_ms=0.0 wtime_ms=0.0 stime_ms=107.5 ndirty_mib=17.3 nread_mib=0.0 nwritten_mib=17.4 reads=0 writes=230
CYCLE txg=43 otime_ms=107.6 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.4 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
CYCLE txg=44 otime_ms=0.4 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.1 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
SUM cycles=7 stime_ms=2101.8 nwritten_mib=325.5 nread_mib=0.0 reads=0 writes=3064
BRT_DELTA 
PROPS bcloneused=0 bclonesaved=0 bcloneratio=1.00x
ARM FREE_10_PLAIN_TREES wall_s=1.305 base_txg=44
CYCLE txg=45 otime_ms=1235.7 qtime_ms=0.0 wtime_ms=0.0 stime_ms=74.5 ndirty_mib=5.6 nread_mib=0.0 nwritten_mib=0.4 reads=0 writes=87
CYCLE txg=46 otime_ms=74.5 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
CYCLE txg=47 otime_ms=0.1 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.1 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
SUM cycles=3 stime_ms=74.6 nwritten_mib=0.4 nread_mib=0.0 reads=0 writes=87
BRT_DELTA 
PROPS bcloneused=0 bclonesaved=0 bcloneratio=1.00x
ARM AFTER_PLAIN_FREE_SETTLE wall_s=4.006 base_txg=47
CYCLE txg=48 otime_ms=4012.1 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
CYCLE txg=49 otime_ms=0.0 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
CYCLE txg=50 otime_ms=0.0 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
SUM cycles=3 stime_ms=0.1 nwritten_mib=0.0 nread_mib=0.0 reads=0 writes=0
BRT_DELTA 
PROPS bcloneused=0 bclonesaved=0 bcloneratio=1.00x
SMALL_CREATE_DONE wall_s=0.277
ARM CREATE_10000_SMALL_FILES wall_s=2.211 base_txg=50
CYCLE txg=51 otime_ms=1291.4 qtime_ms=0.0 wtime_ms=0.0 stime_ms=924.9 ndirty_mib=45.3 nread_mib=0.0 nwritten_mib=50.1 reads=0 writes=3900
CYCLE txg=52 otime_ms=924.9 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
CYCLE txg=53 otime_ms=0.1 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
SUM cycles=3 stime_ms=924.9 nwritten_mib=50.1 nread_mib=0.0 reads=0 writes=3900
BRT_DELTA 
PROPS bcloneused=0 bclonesaved=0 bcloneratio=1.00x
ARM FREE_10000_SMALL_FILES wall_s=1.369 base_txg=53
CYCLE txg=54 otime_ms=1284.7 qtime_ms=0.0 wtime_ms=0.0 stime_ms=92.3 ndirty_mib=5.6 nread_mib=0.0 nwritten_mib=0.4 reads=0 writes=87
CYCLE txg=55 otime_ms=92.3 qtime_ms=0.0 wtime_ms=0.1 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
CYCLE txg=56 otime_ms=0.2 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
SUM cycles=3 stime_ms=92.3 nwritten_mib=0.4 nread_mib=0.0 reads=0 writes=87
BRT_DELTA 
PROPS bcloneused=0 bclonesaved=0 bcloneratio=1.00x
ARM AFTER_SMALL_FREE_SETTLE wall_s=4.006 base_txg=56
CYCLE txg=57 otime_ms=4012.2 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
CYCLE txg=58 otime_ms=0.0 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
CYCLE txg=59 otime_ms=0.0 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
SUM cycles=3 stime_ms=0.0 nwritten_mib=0.0 nread_mib=0.0 reads=0 writes=0
BRT_DELTA 
PROPS bcloneused=0 bclonesaved=0 bcloneratio=1.00x
ARM DESTROY_DATASET_HOLDING_10_CLONED_TREES wall_s=1.128 base_txg=67
CYCLE txg=68 otime_ms=1040.1 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.1 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
CYCLE txg=69 otime_ms=15.1 qtime_ms=0.0 wtime_ms=0.0 stime_ms=55.1 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.3 reads=0 writes=75
CYCLE txg=70 otime_ms=62.9 qtime_ms=0.0 wtime_ms=0.0 stime_ms=8.8 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.3 reads=0 writes=82
CYCLE txg=71 otime_ms=8.8 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.1 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
CYCLE txg=72 otime_ms=0.1 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
SUM cycles=5 stime_ms=64.1 nwritten_mib=0.6 nread_mib=0.0 reads=0 writes=157
BRT_DELTA decref_entry_in_memory=9000 decref_entry_loaded_from_disk=1000 decref_entry_not_in_memory=1000 decref_entry_still_referenced=9000 decref_free_data_later=1000
PROPS bcloneused=0 bclonesaved=0 bcloneratio=1.00x
ARM AFTER_DATASET_DESTROY_SETTLE wall_s=4.007 base_txg=72
CYCLE txg=73 otime_ms=4019.3 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
CYCLE txg=74 otime_ms=0.0 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
CYCLE txg=75 otime_ms=0.0 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
SUM cycles=3 stime_ms=0.1 nwritten_mib=0.0 nread_mib=0.0 reads=0 writes=0
BRT_DELTA 
PROPS bcloneused=0 bclonesaved=0 bcloneratio=1.00x
FINAL_BRT addref_entry_not_on_disk=0 addref_entry_on_disk=1001 decref_entry_in_memory=18000 decref_entry_loaded_from_disk=2000 decref_entry_not_in_memory=2000 decref_entry_read_lost_race=0 decref_entry_still_referenced=18000 decref_free_data_later=2000 decref_free_data_now=0 decref_no_entry=0
EXPERIMENT_DONE
```

The second guest experiment measured 10,000 distinct clone blocks
and their free with the BRT seeded with entries in every 16 MiB region:

```sh
# guest experiment 2
mvm --backend libvirt exec why-txg-guest-20261224-a -- python3 /mnt/shared/guest_brt_experiment2.py
```

```text
# output of guest_brt_experiment2.py, 2026-12-24T17:39
GUEST kernel=7.3.5-1-cachyos zfs=zfs-2.4.4-1
zfs-kmod-2.4.4-1
PREP source_files=1000 source_bytes=327680000 blocks=10000 wall_s=2.062
KEYGUIDS zbrt/src 5062458371826647492 zbrt/wt 5062458371826647492
AFTER_SEED bcloneused=6.25M bclonesaved=6.25M bcloneratio=2.00x
CLONE_UNIQUE_DONE ficlone_ok=0 ficlone_exdev=1000 cfr_bytes=327680000
ARM CLONE_10000_UNIQUE_BLOCKS wall_s=1.542 base_txg=32
CYCLE txg=33 otime_ms=1130.9 qtime_ms=0.0 wtime_ms=0.0 stime_ms=275.0 ndirty_mib=59.4 nread_mib=1.9 nwritten_mib=5.3 reads=489 writes=1056
CYCLE txg=34 otime_ms=275.0 qtime_ms=0.0 wtime_ms=0.0 stime_ms=141.5 ndirty_mib=67.5 nread_mib=0.0 nwritten_mib=6.7 reads=0 writes=1338
CYCLE txg=35 otime_ms=141.5 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.1 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
CYCLE txg=36 otime_ms=0.1 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
SUM cycles=4 stime_ms=416.6 nwritten_mib=12.0 nread_mib=1.9 reads=489 writes=2394
BRT_DELTA addref_entry_not_on_disk=8216 addref_entry_on_disk=200
PROPS bcloneused=312M bclonesaved=319M bcloneratio=2.02x
ARM FREE_10000_UNIQUE_CLONED_BLOCKS wall_s=1.246 base_txg=36
CYCLE txg=37 otime_ms=1029.9 qtime_ms=0.0 wtime_ms=0.0 stime_ms=150.8 ndirty_mib=59.3 nread_mib=0.0 nwritten_mib=2.3 reads=0 writes=148
CYCLE txg=38 otime_ms=150.9 qtime_ms=0.0 wtime_ms=0.0 stime_ms=72.2 ndirty_mib=67.7 nread_mib=0.0 nwritten_mib=2.2 reads=0 writes=278
CYCLE txg=39 otime_ms=72.3 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.1 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
CYCLE txg=40 otime_ms=0.1 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
SUM cycles=4 stime_ms=223.2 nwritten_mib=4.6 nread_mib=0.0 reads=0 writes=426
BRT_DELTA decref_entry_loaded_from_disk=10000 decref_entry_not_in_memory=10000 decref_entry_still_referenced=200 decref_free_data_later=9800
PROPS bcloneused=6.25M bclonesaved=6.25M bcloneratio=2.00x
ARM AFTER_FREE_SETTLE wall_s=4.007 base_txg=40
CYCLE txg=41 otime_ms=4013.6 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
CYCLE txg=42 otime_ms=0.1 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
CYCLE txg=43 otime_ms=0.0 qtime_ms=0.0 wtime_ms=0.0 stime_ms=0.0 ndirty_mib=0.0 nread_mib=0.0 nwritten_mib=0.0 reads=0 writes=0
SUM cycles=3 stime_ms=0.1 nwritten_mib=0.0 nread_mib=0.0 reads=0 writes=0
BRT_DELTA 
PROPS bcloneused=6.25M bclonesaved=6.25M bcloneratio=2.00x
FINAL_BRT addref_entry_not_on_disk=8216 addref_entry_on_disk=1201 decref_entry_in_memory=18000 decref_entry_loaded_from_disk=12000 decref_entry_not_in_memory=12000 decref_entry_read_lost_race=0 decref_entry_still_referenced=18200 decref_free_data_later=11800 decref_free_data_now=0 decref_no_entry=0
EXPERIMENT2_DONE
```

### The rates the guest gives

From those outputs,
the sync times per 1,000 blocks are:

- Cloning 1,000 blocks once:
  26.5 ms of `stime` (experiment 1,
  `CLONE_ONE_COPY_1000_BLOCKS`).
- Cloning 10,000 distinct blocks once:
  416.6 ms of `stime`,
  or 41.7 ms per 1,000 blocks (experiment 2,
  `CLONE_10000_UNIQUE_BLOCKS`).
- 9,000 more references to the same 1,000 blocks:
  116.3 ms of `stime`,
  or 12.9 ms per 1,000 references (experiment 1,
  `CLONE_NINE_MORE_COPIES_9000_REFS`).
- Freeing 10,000 references to 1,000 blocks:
  89.1 ms of `stime`,
  or 8.9 ms per 1,000 references (experiment 1,
  `FREE_10_CLONED_TREES_10000_REFS`).
- Freeing 10,000 distinct cloned blocks:
  223.2 ms of `stime`,
  or 22.3 ms per 1,000 blocks (experiment 2,
  `FREE_10000_UNIQUE_CLONED_BLOCKS`).
- Plain copying the same 10,000 blocks (325.5 MiB written):
  2,101.8 ms of `stime` over five cycles,
  or 210.2 ms per 1,000 blocks,
  with a largest single cycle of 631.1 ms (experiment 1,
  `PLAIN_COPY_10_TREES_10000_BLOCKS`).
- Freeing 10,000 plain blocks:
  74.6 ms of `stime`,
  or 7.5 ms per 1,000 blocks (experiment 1,
  `FREE_10_PLAIN_TREES`).
- Creating 10,000 small files of 4 KiB (50.1 MiB written):
  924.9 ms of `stime`,
  or 92.5 ms per 1,000 files (experiment 1,
  `CREATE_10000_SMALL_FILES`).
- Freeing 10,000 small files:
  92.3 ms of `stime`,
  or 9.2 ms per 1,000 files (experiment 1,
  `FREE_10000_SMALL_FILES`).
- Destroying a dataset that holds ten cloned copies of 1,000 blocks:
  64.1 ms of `stime` with 10,000 decrefs (experiment 1,
  `DESTROY_DATASET_HOLDING_10_CLONED_TREES`).

Freeing 10,000 distinct clone blocks cost 223.2 ms of `stime`,
about three times the 74.6 ms that freeing 10,000 plain blocks cost;
freeing 10,000 shared clone references cost 89.1 ms,
14.5 ms more than freeing 10,000 plain blocks (89.1 against 74.6 ms).
The cause was made to happen and not to happen in the same guest:
the clone arms moved BRT counters and stretched their cycles,
while the plain-copy and small-file arms moved no BRT counter,
and the first cycle after each clone tree was freed and settled took 0.0 ms of `stime`.
Cloning 1,000 distinct blocks costs 42 ms of sync for 1.2 MiB of metadata written (experiment 2),
where writing 1,000 blocks plainly costs 210 ms for 32 MiB.
For the host's 17:25 cycle of 38.7 s
the watch observed 984,756 BRT addref entries
(`addref_entry_on_disk=841791` plus `addref_entry_not_on_disk=142965`).
At 41.7 ms per 1,000 blocks that is 41 s of sync work,
which is the same order as the 38.7 s the pool reported.
The service's `write_bytes` grew by 26,707,241,839 bytes in that cycle,
and the guest's clone work wrote only 1.2 MiB of metadata per 1,000 blocks.

### What the guest does not cover

The guest's BRT started empty and fitted in its ARC;
its BRT cycles reported no disk reads except 1.9 MiB in one cycle of experiment 2,
where the host cycles reported hundreds of thousands of reads because the host's
BRT is large and other programs used the pool at the same time.
The guest ran one vCPU and OpenZFS `2.4.4-1`,
while the host runs `2.4.5-1` on three CPUs under heavy other work.
The times per 1,000 blocks agree in order of magnitude with the host,
not to a measured ratio.

## What the OpenZFS source explains

The host runs kernel `7.3.9-2-cachyos` and OpenZFS `2.4.5-1`,
and the source citations are from tag `zfs-2.4.5`:

```sh
# host versions and source checkout, 2026-12-24T17:57-05:00
uname --release
zfs version
git -C /home/user/temp/agent/resume-codex-session-01a295da-2026-12-22/match-old-tests-with-rust-tests/why-write-cycles-take-half-a-minute/scratch/openzfs-2-4-5 describe --tags --always
```

```text
# output of the three commands above
7.3.9-2-cachyos
zfs-2.4.5-1
zfs-kmod-2.4.5-1
zfs-2.4.5
```

The block reference table keeps one entry per cloned block and top-level vdev:
a 64-bit offset and a 64-bit reference count (`module/zfs/brt.c:72` to `:85`).
Each top-level vdev is divided into 16 MiB regions
(`include/sys/brt_impl.h:51`),
and each region has a 16-bit count in memory (`module/zfs/brt.c:107` to `:119`).
`brt_maybe_exists` returns false when a region's count is zero so that a free
skips the table lookup (`module/zfs/brt.c:906` to `:924`).

Cloning a block range enters through `zfs_clone_range`,
which requires both objects in one pool (`module/zfs/zfs_vnops.c:1660` to `:1665`),
requires block cloning enabled (`:1672` to `:1676`),
and for encrypted objects requires equal keys (`:1688` to `:1696`).
`dmu_brt_clone` then holds destination buffers and calls `brt_pending_add`
for each non-hole,
non-embedded source block (`module/zfs/dmu.c:2756` to `:2837`),
which records the block in the txg's pending tree (`module/zfs/brt.c:1192`).
At the start of `spa_sync`,
`brt_pending_apply` walks every pending entry of every vdev
(`module/zfs/spa.c:10986`,
`module/zfs/brt.c:1351`).
For each entry whose 16 MiB region already has a BRT entry it calls
`brt_vdev_lookup` and `zap_lookup_uint64_by_dnode` to read the old count
(`module/zfs/brt.c:1302`,
`:1311`);
then it updates the reference count and the region count (`module/zfs/brt.c:736`).
After the datasets sync,
`brt_sync` writes the table changes (`module/zfs/spa.c:10799`,
`module/zfs/brt.c:1434`).
`brt_sync_table` calls `brt_sync_entry` once per dirty entry,
which does a `zap_update_uint64_by_dnode` or `zap_remove_uint64_by_dnode` for that key
(`module/zfs/brt.c:1367` to `:1388`).
When the region counts changed,
`brt_vdev_sync` rewrites the whole count array instead of the dirty blocks,
a TODO still in the source (`module/zfs/brt.c:811` to `:819`).
So every cloned block costs one lookup during the pending pass
and one ZAP update or remove at sync,
and a free of a cloned block costs the same pair through a different path.

Freeing a cloned block takes the deferred route first:
`dsl_dataset_block_kill` checks `brt_maybe_exists` and puts such blocks on
`dp_free_bpobj` instead of calling `dsl_free`,
so millions of free ZIOs do not pile up
(`module/zfs/dsl_dataset.c:304` to `:318`).
`spa_sync` calls `dsl_scan_sync` (`module/zfs/spa.c:10801`),
which calls `dsl_process_async_destroys`;
that iterates the free list and calls `brt_sync` afterward
(`module/zfs/dsl_scan.c:3819` to `:3902`,
called at `:4457`).
Inside the ordinary free pipeline,
`zio_brt_free` runs `brt_entry_decref` (`module/zfs/zio.c:3449` to `:3466`).
`brt_entry_decref` looks in the in-memory tree;
when the entry is not there it calls `brt_entry_lookup` and loads it from the ZAP
(`module/zfs/brt.c:1089`,
`:882`),
decrements the count and the region count
(`module/zfs/brt.c:1127`),
and returns whether the data block itself can be freed.
`dsl_pool_sync` is where the dirty dataset syncs run inside `spa_sync`
(`module/zfs/dsl_pool.c:677`,
called at `module/zfs/spa.c:10778`).
Both directions therefore add one BRT lookup and one ZAP update per distinct cloned block
inside the pool's write cycle,
which is the work the guest's 42 ms and 22 ms per 1,000 blocks measure.

## Other causes weighed

- **The ZFS snapshot timer.**
  The system journal shows the `Snapshot ZFS Pool` timer running every 15 minutes:
  at 17:00 it took 56 s,
  at 17:15 it took 3.2 s,
  at 17:30 it took 0.35 s,
  and at 17:45 it took 2.1 s.
  None ran during 17:08 to 17:12.
  The 17:30 run finished at 17:30:00.700,
  six seconds before txg 968165 began at 17:30:06,
  and the other slow cycles fall between runs.
  A long snapshot run can stretch a cycle beside it,
  but these 15-minute runs do not explain
  the 17:08:48 add or the watch's slow cycles.

```sh
# system journal, 2026-12-24T17:00:00 to 17:55:00
journalctl --no-hostname --output=short-iso-precise \
  --since '2026-12-24T17:00:00' --until '2026-12-24T17:55:00' --lines 200000 \
  | rg 'Starting Snapshot ZFS Pool|sanoid\[[0-9]+\]: INFO: (taking|pruning) snapshots|sanoid-prune.service: Deactivated' \
  | cut --characters=1-200
```

```text
# output of the journalctl command above
2026-12-24T17:00:00.289375-05:00 systemd[1]: Starting Snapshot ZFS Pool...
2026-12-24T17:00:00.590271-05:00 sanoid[2075070]: INFO: taking snapshots...
2026-12-24T17:00:55.231385-05:00 sanoid[2148083]: INFO: pruning snapshots...
2026-12-24T17:00:56.768976-05:00 systemd[1]: sanoid-prune.service: Deactivated successfully.
2026-12-24T17:15:00.023989-05:00 systemd[1]: Starting Snapshot ZFS Pool...
2026-12-24T17:15:01.788819-05:00 sanoid[3082487]: INFO: taking snapshots...
2026-12-24T17:15:03.228247-05:00 sanoid[3084527]: INFO: pruning snapshots...
2026-12-24T17:15:03.230651-05:00 systemd[1]: sanoid-prune.service: Deactivated successfully.
2026-12-24T17:30:00.345890-05:00 systemd[1]: Starting Snapshot ZFS Pool...
2026-12-24T17:30:00.608109-05:00 sanoid[3858477]: INFO: taking snapshots...
2026-12-24T17:30:00.697166-05:00 sanoid[3858735]: INFO: pruning snapshots...
2026-12-24T17:30:00.700329-05:00 systemd[1]: sanoid-prune.service: Deactivated successfully.
2026-12-24T17:45:04.015565-05:00 systemd[1]: Starting Snapshot ZFS Pool...
2026-12-24T17:45:05.275681-05:00 sanoid[333196]: INFO: taking snapshots...
2026-12-24T17:45:06.144184-05:00 sanoid[335706]: INFO: pruning snapshots...
2026-12-24T17:45:06.146561-05:00 systemd[1]: sanoid-prune.service: Deactivated successfully.
```
- **A dataset or many files being destroyed.**
  The journal line at 17:08:45 named three prewarm items and one `subvolume-delete`;
  the round ending at 17:11:26 had only the `subvolume-delete` left,
  and the 17:11:45 line says the worktree could not be deleted and stayed in place.
  So no dataset was destroyed inside the 17:08:48 to 17:11:26 window.
  A dataset holding cloned files can stretch a cycle too:
  the guest's destroy of a dataset with ten cloned copies took 64.1 ms for 10,000 references,
  and freeing 10,000 distinct clone blocks took 223.2 ms.
  Many small files without clones are cheap:
  10,000 small-file removals cost 92.3 ms of `stime`.
  The watch does contain cycles with many `decref_entry_loaded_from_disk` entries
  (txg 968165 had 423,299,
  txg 968419 had 318,377),
  so worktree removal with cloned build folders is a second way the pool can be stretched,
  separate from the prewarm's addrefs.
- **The drive being slow at that moment.**
  The host cycle 968078 wrote 1,544.7 MiB in 38.7 s (about 40 MiB/s)
  while the guest's plain copy wrote 325.5 MiB in 2.1 s of sync (about 155 MiB/s)
  with the same recordsize,
  compression and encryption.
  The time tracked the count of BRT addrefs (984,756 in that cycle),
  not the bytes written,
  and the drive wrote far less than it can in 38.7 s.
- **Encryption and compression.**
  Both the clone arms and the plain-copy arm ran in the same guest dataset with
  `encryption aes-256-gcm` and `compression zstd-3`.
  The plain-copy arm of the same bytes took 2.1 s of `stime` over its cycles;
  the clone arm took 0.42 s for 10,000 distinct blocks with a similar logical size
  but 12 MiB written.
  `dmu_brt_clone` copies block pointers and never encrypts the data.
  A clone between two encrypted datasets whose keys differ returns `EXDEV`
  (`module/zfs/zfs_vnops.c:1688` to `:1696`);
  the source and worktree datasets here share one `keyguid`,
  as the guest printed for its snapshot-clone pair.
- **`cargo-shadow` deleting build folders or a slow test run.**
  The journal's `cargo-shadow` test starts at 17:06:16 and 17:07:06 wrote under
  `/mnt/encrypted`,
  which `findmnt` reports as btrfs on `/dev/mapper/crypt_sda`,
  not the ZFS pool.

```sh
# user journal and findmnt, 2026-12-24T17:07:10-05:00
journalctl --user --no-hostname --output=short-iso-precise \
  --since '2026-12-24T17:06:00' --until '2026-12-24T17:08:00' --lines 10000 \
  | rg 'package/cargo-shadow/cli' | cut --characters=1-220 | head --lines 3
findmnt -T /mnt/encrypted -o TARGET,SOURCE,FSTYPE
```

```text
# outputs of the journalctl and findmnt commands above
2026-12-24T17:06:16.154508-05:00 systemd[2607]: Started [systemd-run] /usr/bin/env CARGO_BUILD_BUILD_DIR=/mnt/encrypted/temp/agent/build-of-podman-leftover-tool bash -o pipefail -c "cd package/cargo-shadow/cli && cargo b
2026-12-24T17:07:06.514524-05:00 systemd[2607]: Started [systemd-run] /usr/bin/env CARGO_BUILD_BUILD_DIR=/mnt/encrypted/temp/agent/build-of-podman-leftover-tool bash -o pipefail -c "cd package/cargo-shadow/cli && cargo b
TARGET         SOURCE                FSTYPE
/mnt/encrypted /dev/mapper/crypt_sda btrfs
```
  Deleting build folders that hold cloned files inside a worktree would still be
  a clone-free cost like the guest's `FREE_10_CLONED_TREES_10000_REFS` arm;
  no journal line in the 17:08 to 17:12 window names a `cargo-shadow` command
  in a ZFS worktree.

## How many of the filled folders are used

Added by the coordinating session at 2026-12-24T18:25:00-05:00,
after the ranking had been written without it.

Cargo keeps a build folder per workspace path,
here below `~/.cargo/build`,
so a filled folder that a build used holds folders younger than its delivery,
because the filling had cleaned the workspace's own packages out of it.
Of the worktrees between two and twenty-three hours old,
ten were drawn at random,
and `cargo metadata` named the build folder of each of their workspaces.
The service had filled 38 of them.
**One was used.**

- `package/git-policy/cli.container-tests`:
  used once in 9 fillings,
  212,000 blocks of 32 KiB each;
- `package/git-policy/cli.mutation`:
  never in 5,
  76,000 blocks each;
- `package/chromapm/cli`:
  never in 9,
  5,300 blocks each;
- `package/async-prompt/cli`:
  never in 6,
  2,500 blocks each;
- `package/zfs/request-to-openzfs-kernel-device`:
  never in 9,
  860 blocks each.

So 2.1 million blocks were cloned for nothing beside 0.25 million that a build used.
The 80 calls the add records are its questions to Cargo;
only a workspace whose source checkout holds a build is filled,
between three and five for each of these worktrees.

What a filling saves was measured for the largest of them,
`package/git-policy/cli.container-tests`,
with `cargo test --no-run --jobs 8` on eight processors:
215 s with an empty build folder and 295 packages to compile,
76 s with only the workspace's own packages to compile.

The sample is one day on which most writers build in a folder of their own
(`CARGO_BUILD_BUILD_DIR`) or on a rented machine;
a person who builds in a new worktree by hand uses a filling more often than this count says.

## Removing a filled worktree costs the same kind of cycle

Written by the session on 2026-12-24T20:58-05:00.
The internal history of the pool (`zpool history -i`) holds four worktree clones destroyed one after another by the commit
service,
each with its hourly snapshots and its origin snapshot:

- 20:49:50 `ci-test-tasks-that-test-nothing`
- 20:50:38 `ci-window-programs-are-started`
- 20:50:52 `ci-typescript-packages-pass-their-type-check-on-every-change`
- 20:51:15 `ci-the-website-is-tested-before-it-is-published`

The write cycle that opened at 20:53:07 (972835) then took 142.5 s and read 2,442,471 blocks,
and the one after it 61.3 s and 1,013,469.
A file of a few kilobytes that a program wrote to the home folder at 20:54:59 was on disk at 20:56:47.

A destroy itself answers within a second and frees the blocks afterwards,
so nothing in the wrapper's own log shows the cost.
That these cycles are the frees of the four clones follows from their place in time and from the rates of the guest
("The rates the guest gives");
it was not shown by a trace.
Beside them the service had 49 items of housekeeping open,
fillings among them.

A worktree that is filled with 47,392 blocks in place of 1,967,003 has as much less to free when it goes.
Worktrees filled before that release keep the old cost until the last of them is gone.

## What the Git wrapper could do, ranked

Each option says how it works,
what it costs,
what it gives up,
and what the user would see.
None of these options was built or measured.

### Option A: Pace the prewarm so one write cycle carries fewer BRT entries

How it works:
the service would clone and clean one workspace at a time,
or stop a prewarm record after a fixed number of new BRT entries and continue in a later txg.
At the guest rate of 41.7 ms per 1,000 cloned blocks,
a cap of 50,000 entries per txg would keep that prewarm's extra sync work to about
2.1 s per cycle,
and the 984,756 entries of the 17:25 cycle would spread over about twenty txgs.
The visible result is a worktree that still gets warm build directories,
but in smaller pieces over more cycles.

- Pros:
  it directly bounds the largest measured term in the 38.7 s cycle;
  it keeps every workspace's warm build;
  it needs no new datasets or mounts;
  it also covers a worktree removal that frees many clone blocks if the wrapper
  paces files removed from a staged folder the same way.
- Cons:
  prewarm finishes later,
  and a build that starts in the worktree first makes the destination exist and
  causes the staged copy to be dropped
  (`package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_prewarm_job_filling.rs:377` to `:381`),
  so the cloning spent so far can be wasted;
  the snapshot and clone waits unchanged when a cycle is already busy.
- Gives up:
  the prompt warming of every build directory in one burst.

### Option B: Hold each worktree's build directories in a ZFS dataset clone

How it works:
the source checkout's target directories would live in ZFS datasets of their own,
snapshotted for a new worktree,
and each worktree's target directory would be a ZFS clone of that snapshot
mounted where Cargo expects it.
The blocks are shared by the dataset clone,
not by per-block BRT references,
so prewarm creates no BRT entry and removing the worktree destroys a dataset
instead of decrementing BRT references.
The visible result is that a new worktree's target directories are mounted datasets,
and `bcloneused` and `bclonesaved` do not grow during prewarm.

- Pros:
  removes both the clone side and the free side of the measured BRT work
  for build directories;
  keeps warm builds and needs no delay.
- Cons:
  creates nested datasets and mountpoints inside every worktree;
  removal and trash must unmount and destroy them in order;
  the source target dataset needs snapshots and pruning,
  or space holds until snapshots go;
  existing worktrees need a migration;
  Cargo writes into a dataset clone normally with copy on write.
- Gives up:
  target directories as ordinary folders in the worktree dataset,
  and adds ZFS dataset and snapshot lifetime to the wrapper's worktree handling.

### Option C: Fill fewer workspaces

How it works:
an add would hand over only the workspaces a build will need,
or only the ones whose dependency builds cost the most,
instead of the 80 calls the 17:08 add recorded in `cargoRepairWorkspace`
and the 86 in `cargoMetadataWorktree`.
The BRT entries per prewarm fall in proportion to the workspaces left out.
The visible result is a warm build for the chosen workspaces and a cold first build
for the others.

- Pros:
  small change to the prewarm payload;
  no new datasets;
  directly reduces the number of cloned blocks per cycle when fewer are chosen.
- Cons:
  unfilled workspaces compile their dependencies on first build,
  which is the cost prewarm was made to avoid;
  filling all 80 still produces the full burst,
  so this only helps where the selection is actually small.
- Gives up:
  a warm build for every workspace in a new worktree.

### Option D: Ask for the snapshot and clone in one channel program and drop the third pool sync

How it works:
OpenZFS exposes `snapshot` and `clone` in the `zfs.sync` library of a channel program
(`module/zfs/zcp_synctask.c:118` and `:603` to `:615`).
One channel program could create the snapshot and the clone in one syncing context
so the add waits for one cycle rather than two.
After the clone the add calls `sync_pool`
(`package/git-policy/cli/src/extra_working_folders_for_one_project/what_one_zfs_add_asks_the_pool_proves_and_writes_down/add_zfs.rs:287`),
also at
`package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_proof_fresh_clone.rs:281`,
which sends `ZFS_IOC_POOL_SYNC`
(`package/zfs/request-to-openzfs-kernel-device/src/kernel_device/read_requests.rs:126` to `:134`)
and waits for a whole-pool sync;
removing or narrowing that third wait would cut the add's waits further.
The visible result is an add whose snapshot and clone steps wait once instead of
up to three times,
while the pool's 38.7 s cycle itself is unchanged.

- Pros:
  targets the add's own wait directly;
  keeps prewarm and warm builds;
  is an implementation change in the ZFS requests the wrapper already sends.
- Cons:
  it does not make the write cycle shorter,
  so commits and other adds still wait for it;
  removing `sync_pool` weakens the written-since check the fresh-clone proof uses
  (`package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_proof_fresh_clone.rs:280` to `:289`),
  unless another proof replaces it;
  whether a snapshot made in the same syncing context is visible to `zfs.sync.clone`
  needs a guest measurement.
- Gives up:
  the whole-pool sync proof as it stands,
  and portability to features without channel programs.

### Option E: Remove prewarm and warm the worktree at its first build

How it works:
the wrapper would stop handing build-directory filling to the service
and let the worktree's first `cargo build` compile dependencies itself.
The visible result is no prewarm records and no BRT entries from prewarm,
but the first build in a worktree takes the compile time of its dependencies.

- Pros:
  removes the whole prewarm BRT cost;
  no new datasets or mounts;
  removes the service's prewarm housekeeping from the commit service.
- Cons:
  gives up the reason prewarm exists:
  the previous page measured a workspace's build-directory clone as the heaviest repair step
  (`package/git-policy/cli/src/the_background_commit_helper/repairs_the_service_runs_for_a_new_worktree/package_repair_prewarm.rs` top doc),
  and the first build now pays that compile;
  worktree removal of existing cloned build folders would still free clone blocks.
- Gives up:
  warm build directories for new worktrees.

### Option F: Copy the build directories as plain bytes

How it works:
the wrapper's `copy_file_exclusive_with` already falls back to `std::io::copy` when the clone
refuses
(`package/git-policy/cli/src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_stage_file_copying.rs:298` to `:299`);
prewarm could pass a clone that always refuses.
The visible result is normal data blocks instead of BRT entries,
and `bclonesaved` stops growing.

- Pros:
  no BRT entries from prewarm.
- Cons:
  the guest's plain rate is 210 ms per 1,000 blocks against 42 ms for cloning,
  so a 985,000-block worktree would need about 207 s of sync work
  and write its whole build tree instead of 1.2 MiB of metadata per 1,000 blocks;
  it gives up the space saving the pool reports as `bclonesaved` 1.04 TiB.
- Gives up:
  the space and time saving of block cloning.

### Hard links left out

Hard links cannot replace the clone across datasets:
`zfs_link` returns `EXDEV` when source and destination have different superblocks
(`module/os/linux/zfs/zfs_vnops_os.c:3595` to `:3598`),
and the worktree is its own dataset.
Within one dataset a hard link would share the source build artifact's inode,
so a build that truncates or writes the file would change the source artifact.

### Option G: Fill one workspace when somebody asks for it

How it works:
the add fills nothing,
and a command of the wrapper fills the build folder of one named workspace before a build.

- Pros:
  nothing is cloned that nobody uses;
  the build that asks starts as warm as today.
- Cons:
  somebody has to know the command and type it before the first build.
- Gives up:
  a warm folder without asking.

### Ranking

Ranking:
E > G > B > C > A > D > F.
The agent's own ranking put B first and E last but one;
it had no count of the fillings that are used.

- E before G:
  the one filling in 38 that was used would have been asked for only by somebody who thinks of it first.
- G before B:
  B makes several more datasets and mounts for each worktree and keeps old build data alive in their snapshots,
  for folders of which nearly none is used.
- B before C:
  B needs no entry per block at all,
  and C has to guess which workspace somebody will build.
- C before A:
  A still clones every block that nobody uses and only spreads the work.
- A before D:
  A shortens the cycles,
  and D leaves them as they are for everybody but the add.
- D before F:
  F writes every build folder whole.

E is a change a person notices,
a slower first build in a new worktree,
so it waits for the owner's answer.

## What is open

- The host's 984,756-entry cycle and the guest's per-1,000-block rates agree in order of magnitude,
  not by a measured ratio on the same kernel and load.
- The guest measured with OpenZFS `2.4.4-1` and one vCPU;
  the host runs `2.4.5-1` on three vCPUs under other heavy work.
- The watch saw cycles with hundreds of thousands of `decref_entry_loaded_from_disk` entries
  and cycles with many reads from other programs;
  this page attributes the 17:08:48 event and the 17:25 addref cycle from the journal,
  the service process I/O and the BRT deltas,
  and does not claim every slow cycle in the half hour has only this cause.
- No option in the ranked list was built or measured.

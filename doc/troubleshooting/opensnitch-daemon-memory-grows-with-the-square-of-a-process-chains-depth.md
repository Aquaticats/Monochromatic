# OpenSnitch 1.8.0 (master `a1353848`), eBPF process monitor: a deep parent-to-child process chain grows the daemon's memory with the square of the chain's depth, to 40 GiB, and freezes the desktop

**Current status.**
The [patched daemon](#local-package-installed-on-2026-12-20t191734-0500) runs on the workstation.
The [public test][repro] reproduces the unpatched behavior on both affected revisions.

## Symptom

On 2026-12-20 the desktop froze from about 16:31 to about 16:43 (offset -05:00).
The pointer and windows stopped answering,
and the journal shows the compositor and the real-time scheduler daemon starving:

```text
# doc/troubleshooting/opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth-evidence/incident-reads-2026-12-20.txt
kwin_wayland[5531]: The main thread was hanging temporarily!
rtkit-daemon[6408]: The canary thread is apparently starving. Taking action.
kernel: Out of memory: Killed process 1686194 (helium) total-vm:1521379164kB, anon-rss:13908kB, file-rss:2704kB, shmem-rss:4kB, UID:1000 pgtables:4436kB oom_score_adj:300
systemd-journald[1012]: /dev/kmsg buffer overrun, some messages lost.
```

The kernel's out-of-memory killer ran at 16:34:22 and 16:35:35 and again at 16:43:08,
and each time took browser processes (`oom_score_adj` 300),
not the program that held the memory.

The program that held the memory was the OpenSnitch daemon.
atop's two samples around the freeze (fields `rsize` and `vswap`,
in KiB) read:

- 16:30:00,
  `opensnitchd` (pid 145231):
  201,864 KiB resident,
  6,092 KiB swapped.
- 16:40:00,
  same process:
  42,116,816 KiB (40.17 GiB) resident,
  10,686,252 KiB (10.19 GiB) swapped,
  with 13,818,646 minor and 12,079,552 major page faults in those ten minutes.

`systemctl show opensnitchd.service` read at 16:48 gives `MemoryPeak=45370269696` (42.3 GiB)
and `MemorySwapPeak=12916379648` (12.0 GiB),
under `MemoryMax=infinity`.
By 16:48 the daemon had come back to 1.8 GB on its own,
without a restart (`NRestarts=0`).

The whole machine,
in atop's sample for 16:30 to 16:40:
1.2 GiB free and 1.4 GiB available of 61.7 GiB,
the ZFS cache squeezed from 13.7 GiB to 2.0 GiB,
compressed swap use up from 8.3 GiB to 25.8 GiB,
and memory pressure ("full") at 67% averaged over the ten minutes.

During those ten minutes the one unusual process on the machine was a chain of `/bin/sh` processes,
each started by the one before it and each still waiting for its child.
atop's cgroup record at 16:40:00 lists 5,825 processes in the scope the chain ran in,
and 5,824 of them have their parent in the same scope:
one chain,
about 5,800 deep at that moment.
It grew to tens of thousands of processes before it was ended at 16:42:29,
and the desktop came back within a minute.

Every line quoted in this section is kept in
[`incident-reads-2026-12-20.txt`](opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth-evidence/incident-reads-2026-12-20.txt),
with the commands that read it.

The owner requested "/troubleshooting-doc opensnitch bug (or at least lack of prevention against misuse)".

## Root cause

### How the chain arose (this repository's side)

A Pi agent run (`landing-tool-and-send-back-mend-what-their-first-afternoon-showed-1`) wrote a reproduction probe at 16:30:38.
The probe put a stand-in `git` shell script first on `PATH`.
The script printed the Git wrapper's notices with `echo` inside double quotes,
and the notice text holds backticks:

```sh
# ~/temp/agent/repro-sendback-add-xjb6CS/bin/git, as the run's transcript shows it with cat at 16:38:00
echo "monochromatic-git-policy-cli: `git worktree add` is still running after 1 seconds; ..." >&2
```

Inside double quotes the shell runs a backtick span as a command,
so every call of the stand-in ran `git worktree add`,
which reached the stand-in again:
an unbounded parent-to-child chain.
The probe ran as `timeout 120 systemd-run --user --scope --slice=agent-work.slice ... -- node run.ts`.
That scope carried no `TasksMax`,
`MemoryMax` or `CPUQuota`
(atop's cgroup record shows `memory.max` and `cpu.max` unset),
and `timeout` ended only `node`:
the chain was reparented to the user's service manager and kept growing inside the scope.
The run's own attempts to stop it with `pkill` raced the chain
(each killed child let its parent's script go on and start a new chain),
until it wrote `1` to the scope's `cgroup.kill` at 16:42:29.
The request was "Coordinate with the other sessions for fixes."
The fixes on this side landed on `main` at 2026-12-20T17:43:37-05:00
(commit `a142a82f49d`,
round `driver-guard-holds-every-scope-an-agent-starts-to-caps-and-a-deadline`,
`package/pi-shared/subagent-driver`):
a Pi run's guard refuses a `systemd-run --user` scope or service that lacks `TasksMax`,
`MemoryMax`,
`CPUQuota` or `RuntimeMaxSec`,
and names each missing property;
the guard records every unit a run starts,
and the driver ends each of them through `cgroup.kill` when the run ends.
The package's README names the guard's limit:
an absolute path to `/usr/bin/systemd-run`,
or a direct bus client,
still goes around it.

A chain of that depth is also what any unprivileged account can start on purpose,
so the rest of this section is about why OpenSnitch's daemon turns it into tens of gigabytes.

### What the daemon does on each exec

Source:
`evilsocket/opensnitch` at commit `a1353848ba1b660320e90cefea782c3fba272c00`,
the head of `master` on 2026-12-20 and the source of the incident package.
With `ProcMonitorMethod` `ebpf`,
the daemon passes received exec events to `processExecEvent` when the worker queue has room.

1.  The new process takes its parent's whole ancestor list and prepends itself
    ([`daemon/procmon/ebpf/events.go` lines 265 to 279](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/ebpf/events.go#L265-L279)):

    ```go
    // daemon/procmon/ebpf/events.go
    	itemParent, pfound := procmon.EventsCache.IsInStoreByPID(proc.PPID)
    	if pfound {
    		proc.Parent = &itemParent.Proc
    		proc.Tree = itemParent.Proc.Tree
    		proc.TreeInsertItem(proc.Path, proc.ID)
    		log.Debug("[eBPF exec event] reusing parent tree: %v, proc: %v", itemParent.Proc.Tree, proc.Tree)
    	}

    	item, needsUpdate, found := procmon.EventsCache.IsInStore(int(event.PID), proc)
    	if !found {
    		procmon.EventsCache.Add(proc)
    		getProcDetails(event, proc)
    		procmon.EventsCache.UpdateItem(proc)
    ```

    `TreeInsertItem` builds a new slice each time,
    one entry longer than the parent's
    ([`daemon/procmon/details.go` lines 82 to 91](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/details.go#L82-L91)):

    ```go
    // daemon/procmon/details.go
    func (p *Process) TreeInsertItem(path string, pid int) {
    	p.Lock()
    	defer p.Unlock()

    	p.Tree = append(
    		[]*protocol.StringInt{{
    			Key: path, Value: uint32(pid),
    		}},
    		p.Tree...)
    }
    ```

    So the record of the process at depth d holds a slice of d + 1 entries of its own,
    and a chain of depth N holds about N squared over two entries in all.

2.  `getProcDetails` then walks the ancestors again
    ([`daemon/procmon/ebpf/events.go` lines 334 to 339](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/ebpf/events.go#L334-L339)):

    ```go
    // daemon/procmon/ebpf/events.go
    func getProcDetails(event *execEvent, proc *procmon.Process) {
    	proc.GetParent()
    	proc.BuildTree()
    	proc.ReadCwd()
    	proc.ReadEnv()
    }
    ```

    `GetParent` reads the parent's pid from `/proc`,
    takes the parent's cached record,
    and calls itself on it,
    up to the top of the chain
    ([`daemon/procmon/details.go` lines 31 to 56](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/details.go#L31-L56)):

    ```go
    // daemon/procmon/details.go
    	p.ReadPPID()
    	if p.PPID == 0 {
    		return
    	}
    	it, found := EventsCache.IsInStoreByPID(p.PPID)
    	if found {
    		p.Parent = &it.Proc
    		p.Parent.GetParent()
    		return
    	}

    	p.mu.Lock()
    	p.Parent = NewProcessEmpty(p.PPID, "")
    	p.mu.Unlock()
    	p.Parent.ReadPath()

    	// get process tree
    	p.Parent.GetParent()
    ```

    `IsInStoreByPID` returns the cached item by value
    ([`daemon/procmon/cache_events.go` lines 237 to 251](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/cache_events.go#L237-L251)),
    and `GetParent` keeps the address of that copy in `p.Parent`.
    Each exec at depth d therefore leaves a fresh chain of d copies of the `Process` struct behind its new record,
    and does d reads of `/proc`:
    time and memory per exec grow with the depth,
    and a whole chain costs the square of its depth.
    An ancestor missing from the cache costs more,
    since `NewProcessEmpty` allocates two maps and four other objects per process
    ([`daemon/procmon/process.go` lines 124 to 139](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/process.go#L124-L139)).

3.  Ancestors go missing when the event workers fall behind.
    The ring buffer is drained into a channel of `QueueEventsSize` (0 here) read by `EventsWorkers` (8 here) goroutines
    ([`daemon/procmon/ebpf/events.go` lines 157 to 161](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/ebpf/events.go#L157-L161)),
    and a record that finds no free worker is dropped together with everything queued
    ([lines 194 to 199](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/ebpf/events.go#L194-L199)).
    Work that grows with depth makes the workers fall behind as the chain deepens.

4.  Nothing removes a live process from the cache.
    `DeleteOldItems` deletes only items whose time to live has passed and whose process is gone
    ([`daemon/procmon/cache_events.go` lines 283 to 294](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/cache_events.go#L283-L294)),
    and `Delete` runs only on an exit event.
    Every process of a waiting chain is alive,
    so every record and everything it points to stays until the chain ends.

The scale fits,
as an estimate,
not a measurement:
a chain about 5,800 deep at 16:40 holds about 17 million ancestor entries across its records,
and 40 GiB over 17 million is about 2.5 KB per entry,
the order of one copied `Process` struct and its slice slot,
with Go's collector set to let the heap reach twice its live size (`GCPercent` 100 in `/etc/opensnitchd/default-config.json`).
The section "Verification" measures the growth against depth directly.

Rules do not need the copied `Tree`:
`process.parent.path` walks the `Parent` pointers
([`daemon/rule/operator.go` lines 518 to 525](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/rule/operator.go#L518-L525)).

### What it is not

- Not the user interface's database growth of [#1030](https://github.com/evilsocket/opensnitch/issues/1030)
  and the comments on [#1690](https://github.com/evilsocket/opensnitch/issues/1690):
  the process that grew is `/usr/bin/opensnitchd`,
  pid 145231,
  in atop's per-process record.
- Not this machine's mended eBPF program.
  The objects in `/usr/lib/opensnitchd/ebpf/` were replaced on 2026-12-19 with the patch of
  [`opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.md`](opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.md),
  which changes how the kernel program keys its exec table and when it reports an exit,
  and leaves the Go code walked in "What the daemon does on each exec" as it is.
  The source-level test in "Verification" shows the growth in the Go handler with no kernel program at all.
- Not the compressed-swap thrash of
  [`desktop-freezes-while-many-agent-runs-thrash-zram-swap.md`](desktop-freezes-while-many-agent-runs-thrash-zram-swap.md),
  although the freeze took that doc's shape once the daemon's pages went to swap.

### Readings that turned out wrong

The first reading of the kernel's out-of-memory task list
(thousands of tasks named `git` with 1,378 pages of address space each)
was this repository's Git wrapper calling itself through `PATH`.
The run's transcript disproves it:
`ps` at 16:35:48 lists each process as `/bin/sh /home/user/temp/agent/repro-sendback-add-xjb6CS/bin/git worktree add`,
a shell running the stand-in,
and the name `git` comes from the script's file name.

The Git wrapper's processes stuck for over 245 seconds in `zfs_clone_range` waiting on `txg_wait_synced`,
which kernel hung-task lines at 16:34:00 and 16:35:43 show,
were a consequence:
they started after memory pressure had begun,
and ZFS's transaction sync slowed with the rest of the machine.

## Verification

### Versions under test

- Daemon:
  `/usr/bin/opensnitchd` from the AUR package `opensnitch-git` `1.8.0.r224.a1353848-1`,
  built and installed on this machine on 2026-11-18,
  that is `evilsocket/opensnitch` commit `a1353848ba1b660320e90cefea782c3fba272c00`.
- eBPF objects:
  the mended build of 2026-12-19 named in "What it is not".
- Configuration:
  `ProcMonitorMethod` `ebpf`,
  `Ebpf.EventsWorkers` 8,
  `Ebpf.QueueEventsSize` 0,
  `Internal.GCPercent` 100,
  `FwOptions.QueueBypass` true.
- Kernel `7.3.9-2-cachyos`,
  61.7 GiB of memory,
  ZFS 2.4.5,
  compressed swap with writeback to disk.

### The incident's reads

The lines in [`incident-reads-2026-12-20.txt`](opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth-evidence/incident-reads-2026-12-20.txt) came from these commands,
run on 2026-12-20 between 16:44 and 16:58:

```sh
# doc/troubleshooting/opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth.md
atop -r /var/log/atop/atop_20261220 -b 16:25 -e 16:45 -Z -P PRM | awk '$8 == "opensnitchd" && $7 == $22'
atop -r /var/log/atop/atop_20261220 -b 15:50 -e 16:45 -P MEM,SWP,PSI
atop -r /var/log/atop/atop_20261220 -b 16:25 -e 16:45 -P CGR | rg 'run-p2193381'
systemctl show opensnitchd.service --property=MemoryPeak,MemorySwapPeak,MemoryMax
journalctl --since=2026-12-20T16:00:00 --output=short-iso-precise
```

### Source-level reproduction, and the prototype's test

Run 2026-12-20 between 17:03 and 17:11 by the agent run `pi-opensnitch-process-tree-copy-fix-prototype-1`,
in a disposable clone of `a1353848` inside a capped container
(`podman run --cpus 2 --memory 4g --pids-limit 1000 --network none`,
Go 1.27.4,
`golang:1.27` plus `libnetfilter-queue-dev`).
The test it added,
`daemon/procmon/ebpf/events_tree_growth_test.go` in [the patch](opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth.patch),
starts a real chain of waiting `/bin/sh` processes,
builds an `execEvent` for each from `/proc`,
and calls `processExecEvent` from root to leaf,
the daemon's own handler without the kernel program in front of it.

```sh
# doc/troubleshooting/opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth.md
# in the clone, with the patch's test file applied; daemon/ is the Go module
podman run --rm --cpus 2 --memory 4g --pids-limit 1000 --network none \
  --volume "$PWD":/src:rw --workdir /src/daemon <golang 1.27 image with libnetfilter-queue-dev> \
  go test -count=1 -v -run TestProcessTreeCopyGrowth ./procmon/ebpf
```

A fresh clone also needs the generated `daemon/ui/protocol` files and the Go modules before this command runs;
the public reproduction in "Readiness check" does both inside the container.

Before the change
([log](opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth-evidence/prototype-test-before-the-change.txt)),
for chains 100,
200 and 400 deep:

- Ancestor entries held across the chain's records:
  5,350,
  20,700 and 81,400,
  each doubling of depth multiplying them by about 3.9.
- Heap in use after `runtime.GC`:
  5.61 MiB,
  14.99 MiB and 50.86 MiB.
- Time to handle the chain's exec events:
  79 ms,
  303 ms and 1.35 s.
- The test fails on its own check that entries grow no more than threefold per doubling.

Since the handler alone shows the growth with no kernel program involved,
the mended eBPF objects named in "What it is not" are not part of the cause.

An estimate from those numbers,
not a measurement:
about 314 bytes of live heap per depth squared,
so 10.5 GB live for a chain 5,800 deep and 41 GB for one 11,500 deep,
before the collector's headroom (`GCPercent` 100 lets the heap reach twice its live size).
The run's own count reached 11,510 processes at 16:40:29.

### Daemon-level reproduction in a guest

Run 2026-12-20 between 21:57Z and 22:27Z by the agent run `pi-opensnitch-daemon-memory-against-process-chain-depth-in-a-guest-1`,
in a disposable virtual machine (`mvm --backend libvirt`,
Ubuntu 24.04.5,
kernel 6.8.0-147,
4 processors,
8 GiB,
no swap),
destroyed at the end.
The daemon was built from `a1353848` with the stock eBPF programs compiled in the guest,
`ProcMonitorMethod` ebpf,
8 workers,
queue size 0,
no user interface,
and restarted before every case.
Each generator ran in its own capped unit and was ended through its cgroup.
Everything kept is in [`guest-reproduction-2026-12-20/`](opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth-evidence/guest-reproduction-2026-12-20/):
the generators,
the daemon's configuration and unit,
one file of raw readings per case,
and the run's whole report.

Growth of the daemon's resident memory over its baseline of about 98 MiB,
read while the processes stood:

- A chain 250 deep:
  +39.0 MiB.
  The same number of siblings under one parent:
  +5.6 MiB.
- 500 deep:
  +113.2 MiB.
  Siblings:
  +4.3 MiB.
- 1,000 deep:
  +349.7 MiB,
  with 30.4 s of the daemon's processor time.
  Siblings:
  +8.2 MiB and 1.3 s.
- 2,000 deep:
  +493.7 MiB.
  Siblings:
  +8.3 MiB.

From 250 to 1,000 each doubling of depth multiplied the growth by about three,
while siblings stayed within a few MiB.
From 1,000 to 2,000 it grew by less,
because the daemon dropped exec events:
it logged 792 exec events for the 2,002 processes of the deepest chain,
and 1,845 "events queue full" lines.
Memory stayed at its standing level after each chain was ended.

Two limits on these numbers:
the daemon ran with debug logging,
which the queue-full line needs and which prints each process's whole tree,
so it adds work of its own and makes drops likelier
(this machine runs `LogLevel` 2,
which prints no debug lines);
and no depth beyond 2,000 was run,
so these guest samples do not reach the resident memory measured during the incident.

Never start a chain generator on this machine itself:
the host's own daemon pays for it,
which is the failure this doc records.

### Catalog: shapes that stay cheap

Measured in the guest for the first shape,
expected from the source for the second:

- Many processes side by side under one parent (a build tool's workers,
  a shell loop):
  each record holds its parent's short list,
  so memory grows with the count.
- A deep chain whose members exit soon:
  exit events delete the records two seconds later.

### Catalog: shapes that grow with the square of the depth

- A parent-to-child chain whose members all wait:
  100,
  200 and 400 deep in the source-level test,
  at 5.61,
  14.99 and 50.86 MiB of heap;
  about 5,800 deep in the incident,
  at 40.17 GiB resident plus 10.19 GiB swapped.
  250,
  500,
  1,000 and 2,000 deep against the whole daemon in a guest,
  at +39,
  +113,
  +350 and +494 MiB of resident memory.

## Verified workarounds

### Local package installed on 2026-12-20T19:17:34-05:00

The recorded choice was "Build now (Recommended)".
Codex rebuilt the daemon in `opensnitch-git 1.8.0.r224.a1353848-1.1`
with the `daemon/procmon/details.go` change from [the patch][daemon-patch].
The [Git profile change][git-access] let Git read the saved revisions.
The local AUR recipe was at `11785740`,
the upstream source at `a1353848`.
The build used Go 1.27.5,
the saved Go protocol bindings and the original package for the non-daemon files.
`makepkg` checked the input hashes and `go mod verify` passed.
Extracting both packages and running `diff --recursive --brief` found differences in `.BUILDINFO`,
`.MTREE`,
`.PKGINFO` and `usr/bin/opensnitchd` only.
The dependencies in `go version -m` matched.
The new binary was built from a checksum-verified source archive and has no embedded Git revision.

Codex ran the same `TestProcessTreeCopyGrowth` as in [the public reproduction][repro]
on stock source and on the package build tree inside isolated containers.
The public image runs the test directly.
The ancestor counts differ from the runs under the Go tool.
At depths 100,
200 and 400 the stock test failed with 5,050,
20,100 and 80,200 distinct parent objects.
The patched test passed with 100,
200 and 400.
The maximum displayed tree length was 32 entries **including the process itself**.
Parent-path rules still walk the full cached chain.
The test checked every parent ID and nonempty path in the chain.
A cached chain can still reflect an old parent after reparenting.
The incident workload was not repeated on the workstation.

`sudo pacman --upgrade` installed the package.
The [old daemon timed out during shutdown][stop].
After the restart:

- `sha256sum` of the running process's `/proc/<pid>/exe` matched both the unpacked binary and `/usr/bin/opensnitchd`.
  `pacman --query --check --check opensnitch-git` reported `706 total files, 0 altered files`.
  Its backup-file messages covered the two already customized JSON files.
- SHA-256 matched before and after for the 215 sorted rule names and contents,
  `default-config.json`,
  `system-fw.json`,
  the systemd override,
  the three eBPF objects and `nft --stateless list table inet opensnitch`.
  Inbound and forwarded packets still had default drop policies.
  `bpftool --json perf list` showed 18 entries owned by the daemon in both samples.
- The UI log reported a connection.
  `curl` to the upstream GitHub page returned HTTP 200.
  Queue zero's sequence advanced from 97 to 109 across that request with no drops.
  Other programs could contribute to that count.
  `ivpn status` showed `CONNECTED` before and after.
  This does not verify continuous coverage during the restart or restoration of transient decisions.

The build inputs,
checksums and both packages are in `~/aur/opensnitch-git-process-cache-2026-12-20/`.
An AUR update can replace the local patch.
Compare the next source against the patch and rerun the regression test in a guest before carrying it forward.
Rollback restores the old memory behavior and interrupts filtering during restart.
These are the rollback commands,
kept for recovery and not run.

```sh
# doc/troubleshooting/opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth.md
cd -- "$HOME/aur/opensnitch-git-process-cache-2026-12-20" &&
  sha256sum --check SHA256SUMS &&
  sudo pacman --upgrade opensnitch-git-1.8.0.r224.a1353848-1-x86_64.pkg.tar.zst &&
  sudo systemctl restart opensnitchd.service
```

[git-access]: cachyos-apparmor-enforcement-workload-tuning.md#reading-the-opensnitch-aur-revisions-on-2026-12-20t191347-0500
[stop]: opensnitch-daemon-stop-timeout-during-the-process-cache-upgrade.md
[daemon-patch]: opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth.patch
[repro]: https://github.com/Aquaticat/opensnitch-process-chain-memory-reproduction

### Other controls and their limits

- **Keep chains from forming on this machine's agent work** (this repository's boundary):
  the guard round named in "How the chain arose" refuses an uncapped scope,
  so a runaway chain stops at its `TasksMax`.
  Costs:
  every agent command must size its caps;
  a chain inside one scope's limit still costs the daemon the square of its depth,
  and nothing here covers chains started outside agent work.
- **Cap the daemon's memory** with a drop-in on `opensnitchd.service`
  (needs root,
  so it is the owner's to apply):
  `MemoryMax=` lets the kernel end the daemon at the cap,
  and `Restart=always` brings it back two seconds later.
  With `QueueBypass` true,
  connections pass unfiltered while it is down,
  and the restarted daemon has lost its process cache and its in-memory rules.
  `MemoryHigh=` instead throttles the daemon,
  which delays the verdict on every new connection of the machine while it is over.
  The cap's value has to come from a measurement of the daemon's normal peak,
  not yet taken.

## What does not work

- `pkill` against a growing chain:
  the run's loops took over 60 seconds per pass across 11,510 processes and missed children started meanwhile.
  Writing `1` to the scope's `cgroup.kill` ended it at once.
- `timeout` in front of `systemd-run --scope`:
  it signals only the scope's first process.
  `--property=RuntimeMaxSec=` on the scope ends its whole cgroup.
- `systemd-oomd` as configured here:
  it logged nothing.
  It watches `/system.slice` at an 80% pressure limit for 30 seconds,
  and the agent slices at 80%,
  and kills only inside the cgroup it watches.
- The kernel's out-of-memory killer:
  it scores by size plus `oom_score_adj`,
  and the browser's renderers carry 300 while the daemon carries 0,
  so it took the browser three times.

## Upstream filing decision

The owner chose "File the issue and tested pull request with AI disclosure (Recommended)".
Codex posted [issue #1729][issue] at 2026-12-20T19:42:33-05:00
and [pull request #1730][pr] at 2026-12-20T19:42:35-05:00 from `Aquaticat`.
Both describe AI assistance.
The pull request references the issue without closing it.

Codex verified the head `e524a9d` against `master` at `a1353848`.
The file hashes from GitHub's pull request files endpoint matched the tested production file and test.
The fork's commit used the account's noreply address.
The upstream FAQ and daemon known problems named no matching case.
`opensnitchd -check-requirements` marked all listed groups with check marks.

The [upstream build][build] returned `action_required` with no jobs.
GitHub displayed "This workflow is awaiting approval from a maintainer in #1730".
The account has read access there.
Codex also ran `go test -v -count=1 ./procmon/ebpf` on the same sources in an isolated container.
`TestProcessTreeCopyGrowth` passed and 15 integration tests skipped.
The local run did not exercise upstream's privileged suite.
The issue and pull request were open at verification.

[issue]: https://github.com/evilsocket/opensnitch/issues/1729
[pr]: https://github.com/evilsocket/opensnitch/pull/1730
[build]: https://github.com/evilsocket/opensnitch/actions/runs/50702646410

### `.out-of-scope/`

Read 2026-12-20:
no file there names OpenSnitch or the daemon's process cache.

### Duplicate search

`gh search issues --repo evilsocket/opensnitch` ran on 2026-12-20 with each of these queries:
"memory leak",
"high memory usage",
"process tree",
"fork bomb",
"many processes memory",
"TreeInsertItem",
"GetParent",
"process tree memory",
"opensnitchd memory",
"OOM",
"out of memory".
The results that touch the daemon's memory or its process tracking:

- [#1690](https://github.com/evilsocket/opensnitch/issues/1690) "[Bug] Big memory leak(s)",
  open:
  gigabytes after a week of uptime on 1.7.2,
  with no process named in the report;
  its comments point at the user interface and cap the interface's database.
  It does not describe depth or chains.
- [#1030](https://github.com/evilsocket/opensnitch/issues/1030),
  closed:
  the user interface.
- [#1706](https://github.com/evilsocket/opensnitch/issues/1706) and its pull request
  [#1707](https://github.com/evilsocket/opensnitch/pull/1707),
  open since 2026-11-07 with no maintainer reply:
  processor time on the `proc` monitor's exec path in `daemon/procmon/activepids.go`.
  The pull request says "The `ebpf` exec path and the events cache (2 s exit delay,
  20 s TTL) are untouched."
  Not a duplicate;
  a prototype here must stay independent of it.

No other result names the daemon's memory against process depth.

### Work in progress

- Open pull requests touching `daemon/procmon` on 2026-12-20:
  #1707 (the `proc` path),
  #1658 (container awareness),
  #1345 (typos).
- Latest commits on the files:
  `daemon/procmon/details.go` 2026-07-05,
  `daemon/procmon/ebpf/events.go` 2025-12-30;
  the head of `master` is from 2026-07-26.
- This account's own open filings from 2026-12-19,
  [#1727](https://github.com/evilsocket/opensnitch/issues/1727) and
  [#1728](https://github.com/evilsocket/opensnitch/pull/1728),
  are about the kernel program's exec table and have no reply yet.

### The six constraints

1.  **Upstream's fault:**
    yes.
    The growth is the daemon's own data structure,
    walked in "What the daemon does on each exec";
    the chain is only the input.
2.  **Upstream can fix it:**
    yes.
    Bounding the copied list,
    reusing the parent's list instead of copying it,
    or not re-walking ancestors that already have a parent are local changes to three functions.
3.  **They support the use case:**
    yes.
    The daemon runs as root on desktops and servers to judge every connection,
    and `process.parent.path` rules depend on the parent chain;
    a workload with deep process chains is ordinary input for such a daemon.
4.  **They would welcome the contribution:**
    no ban found.
    Read 2026-12-20:
    the repository root has no `CONTRIBUTING.md`,
    `.github/ISSUE_TEMPLATE/bug_report.md` asks for version,
    OS,
    window manager,
    kernel and steps,
    the README names maintainers and links contributors,
    and pull requests #1707 and #1728 disclose AI assistance and are open,
    not closed.
5.  **They will likely fix it:**
    no signal either way.
    No maintainer has commented on the open filings named in "Work in progress",
    and `master` has had no commit since 2026-07-26.
6.  **Prototype:**
    yes,
    [`opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth.patch`](opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth.patch),
    written by the agent run `pi-opensnitch-process-tree-copy-fix-prototype-1` (DeepSeek V4.1 Flash)
    and read whole by this session (Claude,
    another vendor) on 2026-12-20.
    It changes `daemon/procmon/details.go` alone:
    `GetParent` stops when the parent already carries its own chain,
    so a new process keeps one copy of its parent and shares the rest;
    and `BuildTree` and `TreeInsertItem` keep at most 32 entries in `Tree`.
    After it
    ([log](opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth-evidence/prototype-test-after-the-change.txt)),
    the same chains hold 2,794,
    5,994 and 12,394 entries (linear),
    with 2.30,
    2.73 and 3.49 MiB of heap,
    handled in 13 ms,
    25 ms and 28 ms,
    and the test passes.
    The test also asserts on the ancestor copies,
    which "Readiness check" item 1 records.
    `go test -count=1 ./procmon/... ./rule/...` without the new test passes before and after
    ([before](opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth-evidence/upstream-tests-before-the-change.txt),
    [after](opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth-evidence/upstream-tests-after-the-change.txt));
    `-race` was not run,
    because pull request #1707 records four of those tests racing on unmodified `master`.
    What it gives up,
    from this session's reading:
    the tree sent to the interface and logs is capped at 32 entries including the process;
    `process.parent.path` rules keep the whole chain,
    since they walk `Parent`,
    and the test checks that chain;
    and `GetParent` no longer re-reads the parent of a process whose chain is already known,
    so a process reparented after its record was made keeps its old chain,
    as cached records already did before the change.
    The cap of 32 is a value for upstream to choose or make configurable.

### Trust and blocklist systems

Searched 2026-12-20:
`.github/workflows` holds `build_ebpf_modules.yml`,
`generic_validations.yml` and `go.yml`,
and a code search for "vouch" finds nothing.
Search again on the day of any posting.

### Risk to the poster

Filing puts the account's name in front of the maintainers and anyone reading the tracker,
and a report a maintainer judges low-effort can follow the account.
The owner accepted this risk with the filing decision.
The test and patch support the report,
with the limits in "The six constraints".

### Issue text as filed

The title is "[Bug Report] OpenSnitch's process cache grows quadratically with process depth".

~~~markdown
## Describe the bug

With the eBPF monitor enabled, a deep chain of waiting processes causes the daemon to retain many copies of the same ancestors. During the desktop freeze the kernel killed browser processes. The daemon went from 201,864 KiB resident to 42,116,816 KiB resident plus 10,686,252 KiB swapped within ten minutes. One sample showed about 5,800 waiting processes in a single chain that was still growing.

- OpenSnitch version: master `a1353848` (daemon reports 1.9.0). The ancestor copy growth also occurs on `v1.8.0`.
- OS: CachyOS Linux
- OS version: rolling
- Window Manager: KDE Plasma on Wayland
- Kernel version: 7.3.9-2-cachyos

[The exec handler](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/ebpf/events.go#L265-L279) takes the parent's tree when available. [TreeInsertItem](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/details.go#L82-L91) copies that slice. [getProcDetails](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/ebpf/events.go#L334-L339) also calls [GetParent](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/details.go#L31-L56), which walks the ancestor chain and retains a new copy of each [cache lookup by value](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/cache_events.go#L237-L251). This repeats for each live descendant.

## To Reproduce

Use the [test repository](https://github.com/Aquaticat/opensnitch-process-chain-memory-reproduction) in a disposable Linux VM with Podman. From its root run the following. The test exercises the Go handler without loading the firewall.

```sh
# README.md
podman build --tag localhost/opensnitch-cache-test-20261220 .
podman run --rm --network none --cpus 2 --memory 4g --pids-limit 1000 --blkio-weight 10 \
  localhost/opensnitch-cache-test-20261220
```

[Run one](https://github.com/Aquaticat/opensnitch-process-chain-memory-reproduction/actions/runs/50699623187) and [run two](https://github.com/Aquaticat/opensnitch-process-chain-memory-reproduction/actions/runs/50699684240) test both pinned revisions. The test checks every parent ID and requires a nonempty path, then compares retained objects at depths 100, 200 and 400. On both versions the number of distinct parent objects grows from 5,050 to 20,100 to 80,200. On master the number of tree entries also grows from 5,150 to 20,300 to 80,600.

## Post error logs

No corresponding daemon error was recorded at log level 2. The system journal and the test show the symptoms.

```text
# Kernel journal (process ID redacted) and TestProcessTreeCopyGrowth
kernel: Out of memory: Killed process <pid> (helium) total-vm:1521379164kB, anon-rss:13908kB, file-rss:2704kB, shmem-rss:4kB, UID:1000 pgtables:4436kB oom_score_adj:300
distinct Parent Process pointers grew superlinearly with depth: depth 200 has 20100, depth 400 has 80200 (limit 60300)
```

## Expected behavior (optional)

A chain of waiting processes should require approximately linear total cache storage.

## Screenshots

The measurements are in the linked test logs.

## Additional context

There is [prior work on reusing cached ancestors](https://github.com/evilsocket/opensnitch/commit/01edd361fe8de88ac0fe05e549203a01a6b7a778). A local prototype reuses the cached parent chain when present and bounds the tree used for display to 32 entries including the current process. The limit is a proposal. [Parent path rules](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/rule/operator.go#L518-L525) still walk the full linked chain. In the same container layout the patched build tree held 400 parent objects at depth 400. A shared cached chain can retain the old ancestry after reparenting.

AI agents assisted with the investigation, test, patch, verification and report.
~~~

### Readiness check

Items 1,
2,
4 and 6 ran on 2026-12-20 between 17:30 and 17:41 (offset -05:00)
in the agent run `pi-opensnitch-process-chain-readiness-check-1`;
its report and raw outputs are in [`readiness-check-2026-12-20/`](opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth-evidence/readiness-check-2026-12-20/).
Codex and Pi completed the remaining checks on 2026-12-20.

1.  **Release lines:**
    `v1.8.0` (tag commit `b404c4c`,
    published 2025-12-15) is the latest release,
    and `master` is the only branch with recent commits;
    the `1.4.0`,
    `1.5.0` and `1.6.0` branches have had none since 2025-04-27 and were not tested.
    On `master` the test fails as recorded.
    On `v1.8.0` it passes,
    yet the release's heap still grows with the square of depth
    (6.7,
    16.3 and 53.3 MB after collection at depth 100,
    200 and 400,
    [output](opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth-evidence/readiness-check-2026-12-20/release-v1.8.0-test-only-output.txt)):
    the release has no `TreeInsertItem`,
    which commit `42600fc` added on 2025-12-30,
    so its trees stay three entries long and only `GetParent`'s copies grow.
    The test's first assertion,
    on tree entries alone,
    was therefore a false green on the release.
    The test now also counts the distinct ancestor copies the cache holds through `Parent`:
    5,250,
    20,500 and 81,000 at depth 100,
    200 and 400 on both `master` and `v1.8.0` before the change,
    so it fails on both
    ([master](opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth-evidence/test-with-the-ancestor-copy-assertion-2026-12-20/followup-master-test-only.txt),
    [v1.8.0](opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth-evidence/test-with-the-ancestor-copy-assertion-2026-12-20/followup-v1.8.0-test-only.txt)),
    and 102,
    202 and 402 after it,
    so it passes on both
    ([master](opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth-evidence/test-with-the-ancestor-copy-assertion-2026-12-20/followup-master-fixed.txt),
    [v1.8.0](opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth-evidence/test-with-the-ancestor-copy-assertion-2026-12-20/followup-v1.8.0-fixed.txt)).
    The full patch does not apply to `v1.8.0` (its `TreeInsertItem` hunk);
    its `GetParent` and `BuildTree` hunks do,
    saved as [`opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth-for-v1.8.0.patch`](opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth-for-v1.8.0.patch),
    and make the release linear
    ([output](opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth-evidence/readiness-check-2026-12-20/release-v1.8.0-with-hunks-1-to-4-output.txt)).
2.  **Prior art:**
    every change to `GetParent`,
    `BuildTree`,
    `TreeInsertItem` and `processExecEvent` since 2023 is a direct push by the maintainer,
    with no pull request.
    The maintainer's own words in commit `19d376a` (2023-10-03):
    "Deoptimizing GetParents() until we figure out how to do it without leaking mem."
    and in commit `01edd36` (2024-01-18):
    "When discovering the hierarchy of a process,
    reuse components of the tree if they're already on cache,
    to improve speed and reduce mem allocs."
    So the memory cost of the ancestor walk is a known concern upstream,
    and the draft should present the fix as finishing that work,
    not as an oversight.
    No statement gives a reason for an unbounded tree or a maximum depth.
3.  **Intake:**
    `.github/ISSUE_TEMPLATE/bug_report.md` asks for version,
    OS,
    OS version,
    window manager,
    kernel,
    steps to reproduce and the last log lines;
    the draft records these fields and reports the absence of a corresponding error at `LogLevel` 2.
    There is no pull request template and no `CONTRIBUTING.md`,
    and blank issues are allowed.
4.  **Automation:**
    no workflow runs on issues;
    the bug template adds the label `bug`.
    A pull request from a fork that touches `daemon/**` runs `go.yml`,
    which builds and runs `sudo PRIVILEGED_TESTS=1 NETLINK_TESTS=1 go test ./...` on `ubuntu-latest` with Go 1.23.0.
5.  **Searches on 2026-12-20.**
    The Pi run `opensnitch-process-cache-upstream-readiness-and-draft-2026-12-20`
    checked open and closed issues and pull requests with the "Duplicate search" terms plus `processExecEvent`,
    `IsInStoreByPID`,
    `process chain`,
    `parent chain`,
    `chain depth`,
    `process cache`,
    `EventsCache`,
    `quadratic`,
    `process depth` and `memory grows`.
    It checked recent branches,
    forks and changes to the cited files.
    Issues #1526 and #1315 cover attribution.
    It found no matching issue or active fix,
    no trust list or AI ban,
    and confirmed the source selections and bug template at `a1353848`.
    Check again on the actual posting date.
6.  **Run as written.**
    Codex ran the Podman commands in "Issue text as filed".
    The checksum and build passed.
    `TestProcessTreeCopyGrowth` failed on the assertions quoted in the draft.
    The package build tree passed the same test.
7.  **Clean runner and public repository.**
    The recorded choice was "Create it (Recommended)".
    Codex created [the reproduction][repro] privately at 2026-12-20T18:55:03-05:00.
    At commit `f8cc0d2` the [push run][first] and [manual run][second]
    verified the source checksums and built both revisions successfully.
    All four jobs failed only at `Assert bounded process cache growth`.
    Each reported `depth 200 has 20100, depth 400 has 80200 (limit 60300)`.
    Codex read every file,
    the sole commit message,
    author and committer,
    verified the account's noreply email and compared the GitHub tree with the local blobs.
    The switch to public completed at 2026-12-20T19:18:50-05:00.
    The repository and both run summaries opened without login.
8.  **Verdict.**
    The evidence supports filing an issue with the tested fix.
    Publication could draw criticism under the poster's account,
    especially over AI assistance and the display limit.
    The owner authorized the issue and pull request separately from the repository.

[first]: https://github.com/Aquaticat/opensnitch-process-chain-memory-reproduction/actions/runs/50699623187
[second]: https://github.com/Aquaticat/opensnitch-process-chain-memory-reproduction/actions/runs/50699684240

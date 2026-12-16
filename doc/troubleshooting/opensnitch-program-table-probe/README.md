# The probe that shows a forked child judged as its parent

Unapproved and non-final.
The owner declares completion.

This folder is the reproduction for
[the OpenSnitch record](../opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.md).
That record traces why the daemon can name a program that is not the one making a connection,
and it keeps a patch to the kernel program that mends one of the causes.
The programs and the runner in this folder are what showed the fault and counted it,
so the record's counts can be made again by someone who was not there.

The probe was written and run on a rented OVHcloud machine on 2026-11-30.
It then lived in a session's scratch folder,
which expires.
It lives here so that it does not.

## What it needs

A machine whose root the probe may change.
It installs the daemon's kernel programs under `/usr/lib/opensnitchd/ebpf/`.
It writes a configuration and two rules under `/root/osprobe`,
and it runs a daemon as root.
Never run it on a workstation whose firewall is in use.

It also needs:

- a checkout of `evilsocket/opensnitch` at the commit or release under test;
- `opensnitchd` built from that checkout,
  and installed at `/usr/local/bin/opensnitchd`;
- `gcc` for the probe's own programs;
- `python3` for its listener;
- `bpftool` for reading the daemon's table of programs;
- `jq` for one count;
- `nft` for waiting on the firewall's own table;
- kernel headers at `/usr/src/linux-headers-$(uname -r)/`;
- a kernel build tree at `/lib/modules/$(uname -r)/build`.

The daemon's own build needs `golang-go`.
It needs `clang` and `llc`.
It needs `protoc` with `protoc-gen-go` and `protoc-gen-go-grpc`.
It needs `libnetfilter-queue-dev` and `pkg-config`.
The record's "Verification" section names the versions one machine had.

The three programs and the listener an arm shares with the reproduction are one copy each,
under `../opensnitch-forked-child-judged-as-its-parent-reproduction/`:
`sources/parent.c`,
`sources/child.c`,
`scripts/listener.py`,
the two build scripts and the patch for the release `v1.8.0`.
`install-probe.sh` copies them from there,
so neither folder holds a second copy.

## Running it

```sh
# doc/troubleshooting/opensnitch-program-table-probe/README.md
# 1. the probe's programs and its two rules, under /root/osprobe
PROBE_DIR=/root/osprobe bash scripts/install-probe.sh

# 2. the daemon's configuration: its own shipped file, with
#    Internal.FlushConnsOnStart set false
bash scripts/config-write.sh

# 3. one kernel program: the file as upstream wrote it, or with a patch
#    (kernel-program.sh and build-kernel-programs.sh live with the reproduction,
#    which needs them too, so there is one copy of each)
bash ../opensnitch-forked-child-judged-as-its-parent-reproduction/scripts/kernel-program.sh /root/os-stock stock
bash ../opensnitch-forked-child-judged-as-its-parent-reproduction/scripts/kernel-program.sh /root/os-stock patched /root/a1353848.patch
bash ../opensnitch-forked-child-judged-as-its-parent-reproduction/scripts/kernel-program.sh /root/os-v180 patched ../opensnitch-forked-child-judged-as-its-parent-reproduction/patches/on-v1.8.0.patch

# 4. the four arms, each starting its own daemon with an empty table
bash scripts/arms.sh stock-at-a1353848
bash scripts/arms.sh patched-at-a1353848
```

`/root/a1353848.patch` is the file beside the record,
`opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.patch`.
It applies to `ebpf_prog/opensnitch-procs.c` at `a1353848` and nowhere else.
The release `v1.8.0` holds a different version of that file,
so a run against the release needs the patch at
`../opensnitch-forked-child-judged-as-its-parent-reproduction/patches/on-v1.8.0.patch`.
The two patches make the same two changes to that file.
They differ only in the context of two hunks,
which is what the release's version of the file needs.

Each arm writes `logs/<label>.log`,
which is the daemon's own debug log.
It writes `logs/<label>.plain`,
which is the same with its colour codes off.
It writes `logs/<label>.tries`,
which is the child's own words for every try.
It appends one line to `logs/arms-summary.txt`.
That line names the table's type and size at the moment the tries began.
It names the number of tries,
the count of connections the daemon judged as the program that forked the child,
and the count it judged as the child.

## The draft's steps, end to end

The reproduction has a folder of its own,
[the reproduction repository](../opensnitch-forked-child-judged-as-its-parent-reproduction/README.md),
which is file for file what a public repository would hold:
its workflow,
the scripts,
the two sources and the patch.
A run of it is one command per arm there:
`scripts/reproduce-on-a-clean-machine.sh <tree> <stock|patched> [patch]`.
The probe's own arms above stay here,
because they measure the leak and the four table shapes,
which a reproduction repository does not need.

The patch for the release `v1.8.0` is one file,
kept with the reproduction at `patches/on-v1.8.0.patch` there,
and this folder names it by that path.

No run of that workflow on GitHub was watched yet.
What was run from a fresh machine image,
on which image,
and where the output is kept,
is in the record's "Readiness check",
item 7,
with the whole output at `../opensnitch-forked-child-judged-as-its-parent-reproduction-runs-2026-11-30/README.md`.

Copying the reproduction's folder to the root of a new repository is what would make the workflow run.
Nothing here creates that repository.

## The release's Makefile

`v1.8.0` carries an `ebpf_prog/Makefile` from before the kernel 6.19 header change.
On an image whose kernel is 6.19 or later its three programs do not compile.
clang stops with `no member named '__ns_ref_active' in 'struct ns_common'`.
The commit `a1353848` carries a Makefile that passes `-Wno-microsoft-anon-tag -fms-extensions` for such a kernel,
and the release's own sources compile with it unchanged.
The arms recorded for the release were built with that Makefile copied in:

```sh
# doc/troubleshooting/opensnitch-program-table-probe/README.md
cp /root/os-stock/ebpf_prog/Makefile /root/os-v180/ebpf_prog/Makefile
```

## What the probe does

`parent <child-path> <env-bytes> <failed-tries> <port>` forks one child.
The child makes `<failed-tries>` `execve` calls of a path that does not exist.
It then execs `<child-path>` with an environment of about `<env-bytes>` bytes.
Before the fork,
`parent` drops the child's own file from the page cache with `posix_fadvise(fd, 0, 0, POSIX_FADV_DONTNEED)`,
so the kernel's read of its header comes from the disk.
Both of those widen the `execve`.
That is what gives the daemon time to read `/proc/<pid>/exe` before the child's new image is in place.

`child <port>` connects once to the loopback address.
It prints `connect ok` or `connect failed: errno N (text)`.

`threadexec <program>` calls `execve` from a `pthread` that is not the process's leader.
That is the shape that leaves an entry in the daemon's table.

`spawnexec <program>` starts a program through `posix_spawn`.
That call must leave no entry,
so it is the control for `threadexec`.

`spin` burns one processor and makes no system call.
Four of them on two processors is the contention the record names.

The daemon runs with `-debug`.
It runs with the probe's own configuration file,
with `-rules-path` at the probe's two rules,
and with `-log-file` at the arm's log.
Its workers and its event queue are the shipped ones.

## The two rules

`scripts/install-probe.sh` writes them:

- `10-reject-parent` rejects every connection the daemon judges as the program `/root/osprobe/bin/parent`.
- `20-allow-child` allows every connection it judges as the program `/root/osprobe/bin/child`.

A reject ends the socket at once.
A deny only drops the packet,
and it holds the connect for up to the prompt's timeout.
So no arm needs anyone to answer a prompt.
The daemon's own `DefaultAction` is `allow`.
That is what lets the one control try through before the table is filled.

The two rule files name paths under `/root/osprobe`.
A run that changes `PROBE_DIR` from that default has to change both files with it.
Otherwise every connection is judged by the default action,
and no arm counts anything.

## The positive control

Every arm runs one try before anything is filled.
Its summary line carries that try's status as `control=`.
An arm whose control was not allowed counts nothing.
Its zero would mean the probe could not see an allowed connection at all,
and not that the daemon judged rightly.

## What it measured

The record's "The arms and their counts" section holds the counts,
arm by arm.
It holds them for the commit `a1353848` and for the three candidate changes.
The same four arms were run against the release `v1.8.0`,
stock and patched,
and the record holds those counts beside the commit's.

## What it does not do

- It does not answer a prompt.
  The two rules cover both programs,
  so every connection is decided by a rule.
- It does not measure the daemon's own store of processes.
  It measures the kernel program's table,
  which is what `bpftool map dump name execMap` reads.
- It leaves the installed kernel program where the last run put it.
  The reproduction's `scripts/kernel-program.sh <tree> stock` puts the stock one back.

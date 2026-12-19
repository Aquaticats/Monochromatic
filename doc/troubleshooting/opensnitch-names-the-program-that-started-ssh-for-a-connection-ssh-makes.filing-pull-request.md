# fix(ebpf): key the exec table by process id and remove an entry at the last thread

## Problem

`ebpf_prog/opensnitch-procs.c` keys `execMap` with `bpf_get_current_pid_tgid()`:
the thread group's id in the high half and the running thread's id in the low half ([the table, lines 16 to 21](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L16-L21),
[the inserts, lines 136 to 138](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L136-L138) and [lines 200 to 201](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L200-L201)).
When a program calls `execve` from a thread that is not its leader,
Linux makes that thread the group leader with the group's id ([`de_thread()`, lines 950 to 1004](https://github.com/torvalds/linux/blob/v6.16/fs/exec.c#L950-L1004)),
so the entry was stored under `(group, old thread id)`,
while the `sched_process_exit` tracepoint looks up `(group, group)` and finds nothing ([the exit tracepoint and its only delete, lines 66 to 87](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L66-L87)).
Each such program therefore leaves one entry until the daemon exits.

With the table capped at 1024 entries of 9264 bytes,
it fills.
A refused insert sends the exec event immediately,
before `exec_mmap` replaces the calling task's image ([the refused-insert send, lines 136 to 160](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L136-L160),
[`exec_mmap()`, lines 845 to 905](https://github.com/torvalds/linux/blob/v6.16/fs/exec.c#L845-L905)),
and `daemon/procmon/ebpf/events.go` turns the event into a process by reading `/proc/<pid>/exe` first ([lines 299 to 308](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/ebpf/events.go#L299-L308)),
which still names the program that forked the child.
The child is stored under its parent's path,
connections are matched through the process cache ([`findConnProcess`, lines 190 to 205](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/ebpf/find.go#L190-L205)),
and the rules are asked about that stored path ([the verdict, `daemon/main.go`, lines 541 to 554](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/main.go#L541-L554)).

`sched_process_exit` also fires for every task that ends ([`do_exit()`, lines 917 to 941](https://github.com/torvalds/linux/blob/v6.16/kernel/exit.c#L917-L941)),
so changing the key alone deletes a live process's entry when any thread exits;
the fix therefore removes and reports an entry only when the exiting task is its thread group's last.

The full source trace,
reproduction,
measurements and x86_64 scope are in the bug report filed alongside this pull request,
`[Bug Report] eBPF exec table full: the daemon names a forked child as the program that forked it`,
and in the public reproduction [Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction](https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction).

## Change

- In `ebpf_prog/opensnitch-procs.c`,
  change `execMap` from `BPF_MAP_TYPE_HASH` to `BPF_MAP_TYPE_LRU_HASH`,
  so an insert can no longer be refused and a full table evicts an entry instead.
- Add `exec_key()` returning `bpf_get_current_pid_tgid() >> 32`,
  the thread group's id alone,
  and use it in the `execve` and `execveat` inserts,
  in `__handle_exit_execve`,
  and in `tracepoint__sched_sched_process_exit`,
  so the inserts and the exit tracepoint agree.
- Add `ends_thread_group()` and return from `tracepoint__sched_sched_process_exit` after the `execMap` lookup and its `NULL` check,
  before the heapstore lookup,
  exit event and delete,
  unless the exiting task is its thread group's last.
  From `6.16.0` it reads the tracepoint's `group_dead` field ([`sched_process_exit` in v6.16, lines 335 to 359](https://github.com/torvalds/linux/blob/v6.16/include/trace/events/sched.h#L335-L359));
  before `6.16` it reads `current->signal->live` through two `bpf_probe_read` calls,
  which is zero only for the group's last task because `do_exit()` decrements it before the tracepoint fires ([lines 917 to 941](https://github.com/torvalds/linux/blob/v6.16/kernel/exit.c#L917-L941)).

The diff is one file,
70 insertions and 5 deletions from `master` at `a1353848b`.

## Evidence

The public reproduction has two jobs,
`stock` and `patched`,
that run the same steps and differ in one argument;
`patched` applies [the mended patch for `master` at `a1353848`](https://raw.githubusercontent.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/ea06b7894c2a3ad3f2482644507b7b8d697ce240/patches/on-a1353848ba1b660320e90cefea782c3fba272c00.patch#:~:text=ends_thread_group) (the same change as this pull request).
Its two runs with the mended patches,
both on `v1.8.0`,
are:

- [Run 31](https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/50544995474) at commit `6cacdc920e6e92b7a29708117e7ef614cc2d436f`:
  `stock` misjudged the child on 10 of 10 full-table tries at 1024 entries and failed the asserting step;
  `patched` misjudged it on 0 of 10 and passed,
  with 793 entries in the `lru_hash` table.
- [Run 32](https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/50549518546) at commit `ea06b7894c2a3ad3f2482644507b7b8d697ce240`,
  whose only change from `6cacdc9` is the README:
  `stock` misjudged the child on 10 of 10 full-table tries at 1024 entries and failed the asserting step;
  `patched` misjudged it on 0 of 10 and passed,
  with 618 entries in the `lru_hash` table.

Runs 1 to 30 used the earlier two-change patch in `patched` and ran on `v1.8.0`,
`v1.7.2` and `master` at `a1353848`.
On 2026-12-01 the `stock` job reached the asserting step in ten runs and showed the fault in six of them,
on 20 of 100 tries (5 of 30 on `v1.7.2`,
6 of 30 on `master` and 9 of 40 on `v1.8.0`),
and the `patched` job reached it in twelve runs and showed the fault on none of 120 tries.
The full counts,
per-run table entries and setting are in the bug report and the reproduction README.

The mended patch was measured in four shapes on rented machines on 2026-12-01,
on `master` at `a1353848` and on `v1.8.0`:
a second thread ending while the process lives (the entry is kept),
the leader ending first with `pthread_exit` while another thread runs on (the entry is kept),
a single-threaded process ending (the entry is removed),
and a non-leader thread calling `execve` (the daemon receives the exec event naming the program the thread became and the connection is allowed;
the earlier patch lost the event and the connection failed with `errno 103`).
It built in 63 of the 72 cells of upstream's build matrix across three refs,
three variants and eight processor cells:
the nine `loongarch64` cells failed in the kernel tree's own header for stock and mended alike,
and the nine `i386` cells built against a 32-bit tree,
not against a tree configured with the 64-bit default.
No cell failed for the mended file and not for stock,
and every building cell also compiled the tracepoint form.

On the filing date,
2026-12-19,
the Linux 6.0 headers were prepared in an Ubuntu 26.04 container and the patch was built in a throwaway folder against them,
compiling the pre-6.16 `signal->live` form;
the patch was also built in a throwaway folder against kernel 7.3.9 headers with LLVM 22 and `-DCC_USING_FENTRY`,
compiling the `group_dead` tracepoint form.
The stock file built in the 7.3.9 configuration.
Only the tracepoint form was ever loaded,
because every machine of the measurement ran a kernel from 6.16 on.

## Limits and what the patch gives up

- Entries are evicted by least recent use,
  so a live program's entry can be evicted;
  an evicted program's exit event never arrives,
  and the daemon keeps its process id until it is both 20 seconds old and no longer alive,
  about 30 seconds after the program ends.
  A program whose entry was evicted is attributed by reading `/proc/<pid>/exe` at its connection,
  which is right only for a program that has not exec'd again.
- The failed-`execve` path is unchanged:
  the events are intended ([opensnitch#1315, comment 2828723890](https://github.com/evilsocket/opensnitch/issues/1315#issuecomment-2828723890)),
  and the patch does not stop a failed event from overwriting a newer one for the same process.
- The last-thread condition adds a compile-time version test,
  one event-struct declaration and two forms to keep in step.
  Only the tracepoint form was loaded in every measured machine;
  the form for kernels before 6.16 was compiled and never run.
- Measured on x86_64 only.
  Since commit [`41525b83`](https://github.com/evilsocket/opensnitch/commit/41525b8303a4ca43bb316fc60e1bff25ee3faa75) (2026-02-17),
  `master` sends the exec event and skips the insert on arm,
  i386 and aarch64,
  while `v1.8.0` inserts on x86_64,
  arm and i386.
- The larger table (16384 places) is deliberately not in the patch:
  it costs 146 MiB,
  mends nothing the other parts do not,
  and the source's own value size makes it the wrong lever.

## Test plan

- The public reproduction's workflow runs the same steps for `stock` and `patched` on `v1.8.0`,
  `v1.7.2` and `master-a1353848`;
  both mended runs passed the `patched` job and failed the `stock` job on the asserting step.
- `build_ebpf_modules.yml`,
  triggered by a pull request touching `ebpf_prog/*`,
  checks out `v1.7.2`,
  `v1.8.0` and `master` (not the pull request's commit) and builds the eBPF modules;
  the mended file was built in its matrix and in the checks above.
- No daemon code changes,
  so `go.yml` is not triggered by this diff.

## AI assistance

This pull request,
the bug report,
source trace,
prototype patch and public reproduction were prepared by AI coding agents (`Pi` rounds) under the `Aquaticat` account.
The AI agents traced the source,
wrote and measured the patch on rented machines and in the public workflow,
and checked the selection links against the pinned source commits in `agent-browser`;
a second AI reviewer (a Sonnet gate read) checked the draft on 2026-12-19.
No human independently re-ran the measurements;
the `Aquaticat` account owner authorized filing the issue and pull request.
The form for kernels before 6.16 was compiled and never run.

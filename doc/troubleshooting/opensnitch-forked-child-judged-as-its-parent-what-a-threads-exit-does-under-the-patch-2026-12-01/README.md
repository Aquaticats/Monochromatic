# A thread that is not the leader exits: what OpenSnitch's program-table patch does to a live process

Note 2026-12-19:
the record's patch file is now the mended patch in [the mended folder](../opensnitch-forked-child-judged-as-its-parent-the-patch-mended-to-remove-an-entry-at-a-programs-last-thread-2026-12-01/README.md),
which answers this folder's finding.
This folder measured the earlier patch, kept there as `patches/the-patch-as-it-stands/on-master-a1353848.patch`.

Unapproved and non-final.
The owner of this repository declares completion.

Written 2026-12-01T08:30:16-05:00 by one Pi round on a rented machine of its own,
to answer item 13 of a gate read of 2026-12-01:
whether the patch to OpenSnitch's kernel program deletes a live process's entry
when a thread that is not the leader exits.

The patch this folder measured is
[`the patch as it stood`](../opensnitch-forked-child-judged-as-its-parent-the-patch-mended-to-remove-an-entry-at-a-programs-last-thread-2026-12-01/patches/the-patch-as-it-stands/on-master-a1353848.patch),
its record is
[`opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.md`](../opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.md),
and this folder changes neither.
No recommendation to file anything upstream is made here;
that is the owner's decision and no round's.

## What was measured, and on what

One rented OVHcloud instance,
made and destroyed by this round,
of the size that was asked for:
2 virtual CPUs,
7746 MiB of memory,
50 GB of disk,
the plain `Ubuntu 26.04` image,
kernel `7.0.0-28-generic`
(`#28-Ubuntu SMP PREEMPT_DYNAMIC Sun Jun 21 01:01:36 UTC 2026`,
`x86_64`).

OpenSnitch was built from `a1353848ba1b660320e90cefea782c3fba272c00`,
the commit the record's patch applies to,
and `opensnitchd -version` prints `1.9.0`.
The two kernel-program objects this folder measured are the ones the record measured:

- stock,
  `sha256sum /usr/lib/opensnitchd/ebpf/opensnitch-procs.o`
  `650be167115139dca3707fe0cd2d128e818711b1ed455d9bf08cf0b74a41279b`,
  a `hash` table with `max_entries 1024`;
- patched,
  with the record's patch applied to that file,
  `0f7d7c4a4f905b18ab86d8334712477a51b2a04c271e101ce79e5c79ff278ab1`,
  an `lru_hash` table with `max_entries 1024`.

Both values are the record's own,
so this measurement is of the same two objects its counts are.

The program measured is this folder's [`sources/a-thread-exits.c`](sources/a-thread-exits.c).
Its main thread stays alive throughout.
It makes one connection to a listener on the loopback address,
then a second thread,
made at its start,
ends,
then it makes a second connection,
then it ends.
A second shape of the same program makes no second thread:
that is the control,
in which the only task that can end is the process itself.

For each shape and each arm the measurement reads:

- the kernel's own table of programs,
  `bpftool --json map dump name execMap`,
  reduced to its keys and the entry's filename by [`scripts/table-key.py`](scripts/table-key.py);
- the daemon's own debug log,
  `-debug`,
  from which the exit events and the verdicts are read by their own fields,
  never by a search of the whole log
  ([`scripts/analyze.py`](scripts/analyze.py));
- the probe's own `connect ok` or `connect failed: errno N` line.

The two rules the arm loads make the verdict readable without the log:

- `10-reject-probe` rejects every connection judged as `/tmp/threadexit/bin/a-thread-exits`;
- `20-allow-any` matches everything and allows it,
  so every connection,
  whatever program the daemon judges it as,
  prints a verdict line naming that program.

So a connection the daemon judges as the probe itself ends with `errno 103`,
and one it judges as anything else does not.

Each arm started one daemon per shape,
so each reading began with a nearly empty table.
Each shape's program ran once;
this is a measurement of what happens,
not a rate.

## Where the kernel fires `sched_process_exit`

The machine runs Ubuntu's `7.0.0-28-generic`,
whose mainline base is the tag `v7.0`.
The files below were fetched with `gh api` from `torvalds/linux` at `028ef9c96e96197026887c0f092424679298aae8`,
the commit `v7.0` names.
Ubuntu's own delta on top of that tag was not read,
and nothing here rests on it.

`do_exit()` is the one path every task leaves through,
whether it is a process's leader or a thread of one:

```c
// kernel/exit.c, v7.0, lines 896, 923 and 947
// https://github.com/torvalds/linux/blob/028ef9c96e96197026887c0f092424679298aae8/kernel/exit.c#L896
// https://github.com/torvalds/linux/blob/028ef9c96e96197026887c0f092424679298aae8/kernel/exit.c#L923
// https://github.com/torvalds/linux/blob/028ef9c96e96197026887c0f092424679298aae8/kernel/exit.c#L947
void __noreturn do_exit(long code)
	group_dead = atomic_dec_and_test(&tsk->signal->live);
	trace_sched_process_exit(tsk, group_dead);
```

The counter is decremented before the tracepoint fires,
so at the tracepoint `group_dead` is true only when that task was its thread group's last live thread.
The tracepoint's own declaration carries that value:

```c
// include/trace/events/sched.h, v7.0, lines 335 to 339
// https://github.com/torvalds/linux/blob/028ef9c96e96197026887c0f092424679298aae8/include/trace/events/sched.h#L335-L339
TRACE_EVENT(sched_process_exit,

	TP_PROTO(struct task_struct *p, bool group_dead),

	TP_ARGS(p, group_dead),
```

So the tracepoint fires for every exiting task,
and not only for the last thread of a process.
The kernel OpenSnitch's own build workflow pins is `6.0`,
and there the declaration has no such value:

```c
// include/trace/events/sched.h, v6.0, lines 333 to 335
// https://github.com/torvalds/linux/blob/4fe89d07dcc2804c8b562f6c7896a45643d34b2f/include/trace/events/sched.h#L333-L335
DEFINE_EVENT(sched_process_template, sched_process_exit,
	     TP_PROTO(struct task_struct *p),
	     TP_ARGS(p));
```

The gate read said its sentence on the tracepoint was recall and not read.
It is confirmed by the two excerpts in section `Where the kernel fires sched_process_exit`:
every thread's exit fires it.

## What the kernel program does with it

The stock program keys its table with `bpf_get_current_pid_tgid()`,
which is the thread group's id in the high half and the running thread's id in the low half,
and the exit tracepoint looks the entry up with that same call and then deletes it:

```c
// ebpf_prog/opensnitch-procs.c at a1353848, lines 66 to 70
// https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L66-L70
SEC("tracepoint/sched/sched_process_exit")
int tracepoint__sched_sched_process_exit(struct pt_regs *ctx)
{
    u64 pid_tgid = bpf_get_current_pid_tgid();
    struct data_t *proc = (struct data_t *)bpf_map_lookup_elem(&execMap, &pid_tgid);
```

```c
// ebpf_prog/opensnitch-procs.c at a1353848, lines 83 to 85
// https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L83-L85
    bpf_ringbuf_output(&events, data, sizeof(*data), 0);

    bpf_map_delete_elem(&execMap, &pid_tgid);
```

The table and the insert are:

```c
// ebpf_prog/opensnitch-procs.c at a1353848, lines 16 to 21
// https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L16-L21
struct {
    __uint(type, BPF_MAP_TYPE_HASH);
    __type(key, u64);
    __type(value, struct data_t);
    __uint(max_entries, 1024);
} execMap SEC(".maps");
```

```c
// ebpf_prog/opensnitch-procs.c at a1353848, lines 136 to 138
// https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L136-L138
    u64 pid_tgid = bpf_get_current_pid_tgid();
    // in case of failure adding the item to the map, send it directly
    if (bpf_map_update_elem(&execMap, &pid_tgid, data, BPF_ANY) != 0) {
```

The record's patch key change is one helper and its four uses:

```c
// the record's patch, the lines it adds after the table's declaration
// ../opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.patch
static __always_inline u64 exec_key(void)
{
    return bpf_get_current_pid_tgid() >> 32;
}
```

with `u64 pid_tgid = exec_key();` at the `execve` insert,
at the `execveat` insert,
at the `execve` result,
and at the exit tracepoint.
So with the patch the insert is keyed by the process id alone,
and the exit tracepoint,
which fires for every thread,
finds and deletes that key when any thread of the process exits.
That is the consequence the gate read named and this folder measures.

The program's result handler keeps its own key use,
and its lookup finds nothing when another thread's exit has already deleted the entry:

```c
// ebpf_prog/opensnitch-procs.c at a1353848, lines 46 to 49
// https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L46-L49
    u64 pid_tgid = bpf_get_current_pid_tgid();
    struct data_t *proc = (struct data_t *)bpf_map_lookup_elem(&execMap, &pid_tgid);
    // don't delete the pid from execMap here, delegate it to sched_process_exit
    if (proc == NULL) { return; }
```

## What the daemon does with an exit event for a process that is alive

An exit event becomes a debug line and a scheduled deletion:

```go
// daemon/procmon/ebpf/events.go at a1353848, lines 341 to 344
// https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/ebpf/events.go#L341-L344
func processExitEvent(event *execEvent) {
	log.Debug("[eBPF exit event] pid: %d, ppid: %d", event.PID, event.PPID)
	procmon.EventsCache.Delete(int(event.PID))
}
```

The deletion is scheduled,
and it happens only when the process is not alive:

```go
// daemon/procmon/cache_events.go at a1353848, lines 269 to 275
// https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/cache_events.go#L269-L275
	time.AfterFunc(exitDelay, func() {
		e.mu.Lock()
		defer e.mu.Unlock()
		if !ev.Proc.IsAlive() {
			log.Trace("[cache delete] deleted %d: %s", key, ev.Proc.Path)
			delete(e.eventByPID, key)
		}
	})
```

```go
// daemon/procmon/details.go at a1353848, lines 488 to 491
// https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/details.go#L488-L491
// IsAlive checks if the process is still running
func (p *Process) IsAlive() bool {
	return core.Exists(p.pathProc)
}
```

So an exit event for a live process is logged,
and the daemon's own store of processes keeps the process.
What it loses is the kernel's table entry,
which the kernel program deleted before the daemon ever saw the event.

## The measurement

### The thread shape

Present readings are the probe's own process id in the table,
before anything else happens,
after the second thread has ended and been joined,
after the second connection,
and after the process itself has ended.
"Entries" is the whole table's count at that reading.

Stock object,
`hash`,
process `12269`:

- before the first connection:
  `present (12269,12269) entries=3`;
- after the second thread ended:
  `present (12269,12269) entries=3`;
- after the second connection:
  `present (12269,12269) entries=3`;
- after the process ended:
  `absent entries=2`.

Patched object,
`lru_hash`,
process `13273`:

- before the first connection:
  `present (13273,0) entries=3`;
- after the second thread ended:
  `absent entries=2`;
- after the second connection:
  `absent entries=2`;
- after the process ended:
  `absent entries=2`.

The key's two halves are printed low first.
Upstream stores `(12269,12269)`:
the thread group and the running thread are the same task,
which is the leader.
The patch stores `(13273,0)`:
the whole key is the process id,
so its low half is that id and its high half is zero.

The daemon's log adds the second reading.
The exit event is the daemon's own `[eBPF exit event]` line,
and the verdict is its own rule line for the second connection:

```text
# stock arm, thread shape, from outputs/stock/daemon-thread.plain
[2026-12-01 13:07:10]  DBG  ✘ /tmp/threadexit/bin/a-thread-exits -> 44084:<address> => <address>:18080, mark: 0 (10-reject-probe)
[2026-12-01 13:07:12]  DBG  [eBPF exit event] pid: 12269, ppid: 12215
```

```text
# patched arm, thread shape, from outputs/patched/daemon-thread.plain
[2026-12-01 13:17:33]  DBG  [eBPF exec event] type: 1, ppid: 13214, pid: 13273, uid: 0, /tmp/threadexit/bin/a-thread-exits -> [/tmp/threadexit/bin/a-thread-exits /tmp/threadexit/gate-thread 18080 thread]
[2026-12-01 13:17:34]  DBG  [eBPF exit event] pid: 13273, ppid: 13214
[2026-12-01 13:17:35]  DBG  [ebpf conn] not in cache, but in execEvents, pid: 13273, uid: 0 -> /tmp/threadexit/bin/a-thread-exits -> [/tmp/threadexit/bin/a-thread-exits /tmp/threadexit/gate-thread 18080 thread]
[2026-12-01 13:17:35]  DBG  ✘ /tmp/threadexit/bin/a-thread-exits -> 48706:<address> => <address>:18080, mark: 0 (10-reject-probe)
```

In the stock arm the one exit event for the process comes after the second connection's verdict:
it is the process's own end.
In the patched arm it comes before that verdict,
in the second after the exec event and while the process is alive:
the probe made its second connection at `13:17:35`,
and ended only after the gate that follows it.
The second connection in the patched arm is still judged as the program,
and the daemon says where it got the process:
`[ebpf conn] not in cache, but in execEvents` is the daemon reading its own store,
not the kernel's table.

### The control, a single thread that ends

The same program with no second thread,
so the only task that ends is the process itself,
`single` in both arms:

- stock,
  process `12354`:
  `present (12354,12354) entries=3` before,
  `present` after the gate that would have ended a second thread,
  `present` after the second connection,
  `absent entries=2` after the process ended;
  one exit event,
  at `[2026-12-01 13:07:23]`,
  after the second connection's verdict;
- patched,
  process `13357`:
  `present (13357,0) entries=3` before,
  `present` after the same gate,
  `present` after the second connection,
  `absent entries=2` after the process ended;
  one exit event,
  at `[2026-12-01 13:17:48]`,
  after the second connection's verdict.

So a process's own exit does remove its entry in both arms,
and the patched arm is not simply a table that never deletes.

### What the readings show

1.  Under the patch,
    the exit of a thread that is not the leader deletes the live process's entry from the kernel's table.
    The entry is `absent` after the thread's end and stays absent while the process makes its second connection.
    Under the stock program the entry stays until the process itself ends.
2.  The daemon logs an exit event for that live process,
    before the second connection,
    and receives it from a tracepoint that fired for a thread that is not the process's last.
3.  The connection after the thread's end is still judged as the program itself in both arms.
    The daemon's store keeps a live process,
    and `cache_events.go` deletes an item only when the process is not alive,
    so this shape produces no wrong judgment.
4.  The control shows an exit removing an entry in both arms,
    so the absence in the thread shape of the patched arm is the thread's exit
    and not a table that cannot hold the process.

### What the readings do not show

- A connection judged as another program.
  This shape does not produce one under either arm.
  The gate read's worry is confirmed for the table and for the event,
  and not for the judgment this shape makes.
- A rate,
  or a race.
  Each shape ran once per arm.
  A thread that exits while another thread of the same process is between its
  `execve` insert and that call's result would delete the entry before the result handler looks it up,
  and the exec event would then never reach the daemon,
  which is a path to the wrong image this record is about.
  That is read from the excerpts in section `What the readings do not show` and was not measured.
- Any other kernel or architecture.
  This is `7.0.0-28-generic` on `x86_64`,
  and Ubuntu's delta from `v7.0` was not read.
- The daemon's store beyond what its own log says.
  The `[cache delete]` line is a trace-level line and is not in the saved logs,
  so the store's retention is shown by the verdict that follows the event,
  not by watching the store itself.
- The record's leak.
  That a program which execs from a thread leaves an entry behind is the record's own measurement and is cited,
  not repeated here.
- The table's eviction under the patch.
  The table in these readings held three entries or fewer,
  so no entry was evicted by least recent use.

## The smallest change to the patch, not made

The patch deletes on every thread's exit because its exit tracepoint keeps no
test of whether the exiting task is the thread group's last.
The smallest change is one test there,
before the lookup and the delete,
that sends the event and deletes the entry only when the group is dead.
The four `exec_key()` uses stay as they are.

On the kernel this machine runs,
`do_exit()` already computes that value and hands it to the tracepoint (`group_dead = atomic_dec_and_test(...)` at `kernel/exit.c` line 923,
`trace_sched_process_exit(tsk, group_dead)` at line 947),
so the test is the value the tracepoint carries.
On the kernel OpenSnitch's own build workflow pins,
`6.0`,
the tracepoint carries no such value,
so the same test has to be read from the task itself:
`tsk->signal->live` is decremented before the tracepoint fires,
and it is zero only for the group's last thread.
Either form is one condition in `tracepoint__sched_sched_process_exit`;
a version-dependent definition is the cost of using the tracepoint's own argument.

A cheaper-looking test is not enough:
"delete only when the exiting task is the leader" would still delete a live
process's entry when its leader ends first and its other threads run on,
which a process that calls `pthread_exit` in its main thread does.

This folder does not change the patch.
The record's draft asks,
in its "Expected behavior":

```text
an entry should be removed when its program ends, whatever thread called `execve`
```

Under the patch the entry is removed at the end of the program's first thread rather than at the end of the program,
so that sentence is not what the patch does for a multi-threaded program,
and the record's own text is for another round to change.

What leaving the test out costs,
as far as this measurement goes:
a live program's entry is missing from the table from its first thread's exit,
every later connection of that program is attributed from the daemon's store,
and an exec event can be lost to a sibling thread's exit (not measured).
The daemon's live-process test keeps the process itself,
so the cost is not a wrong judgment in the shape measured here.

## `opensnitchd -check-requirements`

Run on the same clean machine,
as root,
before any arm was started,
with the daemon built from `a1353848`:

```sh
# on the machine
/usr/local/bin/opensnitchd -check-requirements
```

The whole output,
with its colour codes taken off for reading,
is `outputs/prepare/check-requirements-plain.txt`;
the file `outputs/prepare/check-requirements.txt` is the same output as it was captured,
colour codes included.
No address and no host name stands in either:
the check prints the kernel version and the kernel's configuration paths.

```text
	Checking system requirements for kernel version 7.0.0-28-generic
------------------------------------------------------------------------------

	Checking => CONFIG_KPROBES=y
	Checking => CONFIG_KPROBES_ON_FTRACE=y
	Checking => CONFIG_HAVE_KPROBES=y
	Checking => CONFIG_HAVE_KPROBES_ON_FTRACE=y
	Checking => CONFIG_KPROBE_EVENTS=y

	* kprobes	  ✔

	Checking => CONFIG_UPROBES=y
	Checking => CONFIG_UPROBE_EVENTS=y

	* uprobes	  ✔

	Checking => CONFIG_FTRACE=y

	* ftrace	  ✔

	Checking => CONFIG_HAVE_SYSCALL_TRACEPOINTS=y
	Checking => CONFIG_FTRACE_SYSCALLS=y
	Checking => CONFIG_TRACING=[my]
	Checking => CONFIG_EVENT_TRACING=[my]

	* syscalls	  ✔

	Checking => CONFIG_NETFILTER_NETLINK_QUEUE=[my]
	Checking => CONFIG_NFT_QUEUE=[my]
	Checking => CONFIG_NETFILTER_XT_TARGET_NFQUEUE=[my]

	* nfqueue	  ✔

	Checking => CONFIG_NETFILTER_NETLINK=[my]
	Checking => CONFIG_NETFILTER_NETLINK_QUEUE=[my]
	Checking => CONFIG_NETFILTER_NETLINK_ACCT=[my]
	Checking => CONFIG_PROC_EVENTS=[my]

	* netlink	  ✔

	Checking => CONFIG_INET_DIAG=[my]
	Checking => CONFIG_INET_TCP_DIAG=[my]
	Checking => CONFIG_INET_UDP_DIAG=[my]
	Checking => CONFIG_INET_DIAG_DESTROY=[my]

	* net diagnostics	  ✔

	* tracefs mount	  ✔
```

## Where each quotation comes from

Every file below is one this repository does not own.
Its link is pinned to the commit that was fetched,
and it lands on the line range the quotation's own label names.
The `sha256sum` is of the file as fetched at that commit,
so a reader can tell a changed file from the quoted text.
The links were not opened in `agent-browser`.
[scripts/check-quotes.py](scripts/check-quotes.py) checked every quoted word against the fetched file,
and its header carries the commands that fetch each file again.

- [the kernel's `do_exit`][src-kernel-do-exit],
  [the `group_dead` counter][src-kernel-group-dead] and [the tracepoint call][src-kernel-trace]:
  `kernel/exit.c` at Linux `v7.0`,
  lines 896,
  923 and 947,
  `sha256 b76cee0df63eca5fd64bfa5ff82db64241415b37366a707ba41986fc1122cf3a`.
- [the tracepoint's declaration][src-kernel-tracepoint]:
  `include/trace/events/sched.h` at Linux `v7.0`,
  lines 335 to 339,
  `sha256 74696c2fe55e3bf012eb29f65489d1557d5462e59aa446cb68205896187f0e51`.
- [the same declaration at 6.0][src-kernel-tracepoint-6]:
  `include/trace/events/sched.h` at Linux `v6.0`,
  lines 333 to 335,
  `sha256 14dfbdabe0cd0e012fe2f2ff63274c2c0d6e19a814e7ea712babe2bbcccebd30`.
- [the table][src-table],
  [the result handler][src-exit-handler],
  [the exit tracepoint's key][src-exit-key],
  [the delete][src-exit-delete] and [the insert][src-insert]:
  `ebpf_prog/opensnitch-procs.c` at `a1353848`,
  `sha256 cf21d9e68df84dbbcf7058e5ce863c8ea98f4d81e1f763ec91a9455c7613916f`.
- [the patch's key helper][src-patch-key]:
  the record's own patch beside this folder.
- [the daemon's cached deletion][src-cache-delete]:
  `daemon/procmon/cache_events.go` at `a1353848`,
  lines 269 to 275,
  `sha256 d62a662b0caf54ee4fde73bdcc9c5f0a4b0d0bafa27ffce878c54c607e9a96ef`.
- [the daemon's exit-event handler][src-exit-event]:
  `daemon/procmon/ebpf/events.go` at `a1353848`,
  lines 341 to 344,
  `sha256 0a57a95a7dd64018b9df095c5f5680e58a853bc9be60a387c6e67ad0f9f71a0b`.
- [the daemon's live-process test][src-isalive]:
  `daemon/procmon/details.go` at `a1353848`,
  lines 488 to 491,
  `sha256 101f1a6c8545cd44c1e4a56f1cd5f1b9daa935f52bfe92b88bd2153b6ec312d5`.

[src-kernel-do-exit]: https://github.com/torvalds/linux/blob/028ef9c96e96197026887c0f092424679298aae8/kernel/exit.c#L896
[src-kernel-group-dead]: https://github.com/torvalds/linux/blob/028ef9c96e96197026887c0f092424679298aae8/kernel/exit.c#L923
[src-kernel-trace]: https://github.com/torvalds/linux/blob/028ef9c96e96197026887c0f092424679298aae8/kernel/exit.c#L947
[src-kernel-tracepoint]: https://github.com/torvalds/linux/blob/028ef9c96e96197026887c0f092424679298aae8/include/trace/events/sched.h#L335-L339
[src-kernel-tracepoint-6]: https://github.com/torvalds/linux/blob/4fe89d07dcc2804c8b562f6c7896a45643d34b2f/include/trace/events/sched.h#L333-L335
[src-table]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L16-L21
[src-exit-handler]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L46-L49
[src-exit-key]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L66-L70
[src-exit-delete]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L83-L85
[src-insert]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L136-L138
[src-patch-key]: ../opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.patch
[src-cache-delete]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/cache_events.go#L269-L275
[src-exit-event]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/ebpf/events.go#L341-L344
[src-isalive]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/details.go#L488-L491

## What the folder holds

- `sources/a-thread-exits.c`:
  the program measured,
  its two shapes and the gates each step waits on.
- `scripts/prepare.sh`:
  the packages,
  the clone at `a1353848`,
  the daemon,
  the rules,
  the configuration and the requirement check,
  once per machine.
- `scripts/measure.sh`:
  one arm,
  both shapes,
  one daemon per shape.
- `scripts/table-key.py`:
  reads the table's dumps for one process id.
- `scripts/analyze.py`:
  reads a saved arm's logs by their own fields.
- `scripts/rules/`:
  the two rules the daemon loads.
- `outputs/stock/` and `outputs/patched/`:
  each arm's `measurements.txt`,
  the two shapes' daemon logs,
  the probe's own output,
  and the table's keys at the three moments.
  Every address in the daemon logs is replaced by `<address>`.
- `outputs/prepare/`:
  the requirement check's two copies.
  The setup log that ran before them is not kept:
  it names the update mirrors this image reads,
  which are host names a file here may not hold.
  What it shows that this measurement rests on is in each arm's `measurements.txt`.

The table dumps themselves are not kept here:
each entry's value is 9264 bytes and the value's filename and `comm` are the
only fields a reader of this measurement needs.
`outputs/<arm>/table-<shape>-keys.txt` holds every entry of every dump as
`entries=N key=(<low>,<high>) comm=<comm> filename=<filename>`,
nothing dropped but the argument bytes the measurement does not read.

## What was not run, and why

- No other release or commit of OpenSnitch:
  the patch and its object are the record's,
  and the object hashes match the record's,
  so the two arms are the two objects the record measured.
- No other kernel and no other processor type.
- No `v1.7.2`,
  `v1.7.1` or `1.6.0` build.
- No test of the patch with the guard this section proposes:
  the patch is not this round's to change.
- No wrong judgment was produced or searched for beyond these four readings.
- `agent-browser` was not used to open the source links;
  each quoted line was checked against the file fetched at that commit by
  [`scripts/check-quotes.py`](scripts/check-quotes.py),
  whose own header carries the commands that fetch each file again.
  Each file's `sha256sum` is in "Where each quotation comes from".

## What this round did not decide

- The machine's size was the one the brief named,
  `b3-8-flex`,
  and the daemon and both kernel programs built on it.
- The arms run the same daemon binary built from `a1353848`,
  and only the kernel program changes between them,
  because the record's patch is a change to that program alone.
- The probe's rules make "judged as itself" a reset rather than an allowed connection,
  which is the record's own probe's way of making a judgment visible without reading the log.
- The thread shape makes the second thread at the program's start and ends it
  after the first connection,
  so the entry is present for the first connection and the thread's exit happens with the process alive.

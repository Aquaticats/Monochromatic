# A mended program-table patch: an entry leaves only when a program's last thread ends

Note 2026-12-19:
the record's patch file is now the mended `patches/on-master-a1353848.patch` from this folder,
and the record keeps this folder's measurements.
The patch this folder measured as its starting patch is `patches/the-patch-as-it-stands/on-master-a1353848.patch`.

Unapproved and non-final.
The owner of this repository declares completion.
Written 2026-12-01 by one Pi round on a rented machine of its own.
The round's first session was ended by a provider's server errors and resumed,
so the machine it rented kept running while nothing of the round did;
its clock readings are the guest's own.

This folder answers one question the measurement of 2026-12-01 left open:
whether OpenSnitch's kernel program can keep what the patch mends and stop what that measurement found.
The patch under test starts from [`the patch as it stood`](patches/the-patch-as-it-stands/on-master-a1353848.patch),
which was the record's patch file until 2026-12-19;
the record's patch file is now this folder's [`patches/on-master-a1353848.patch`](patches/on-master-a1353848.patch),
and the record carries its measurements.
Its record is [`opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.md`](../opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.md),
the measurement that found the defect is [the thread-exit folder](../opensnitch-forked-child-judged-as-its-parent-what-a-threads-exit-does-under-the-patch-2026-12-01/README.md),
the build matrix is [the matrix folder](../opensnitch-forked-child-judged-as-its-parent-the-patch-built-across-upstreams-matrix-2026-12-01/README.md),
and the public reproduction is [the reproduction folder](../opensnitch-forked-child-judged-as-its-parent-reproduction/README.md).

This folder changes none of those files.
It holds two mended patches,
the probes that measured them,
every arm's output,
and this text.
No recommendation to file anything upstream is made here;
that is the owner's decision and no round's.

## What was measured, and on what

One rented OVHcloud instance of the size a guest round takes,
named with this round's own prefix and destroyed by this round,
of 2 virtual CPUs and about 7746 MiB of memory,
running the provider's plain `Ubuntu 26.04` image with kernel `7.0.0-28-generic` on `x86_64` ([`outputs/the-machine/machine.txt`](outputs/the-machine/machine.txt)).

Its toolchain,
from [`outputs/the-machine/toolchain.txt`](outputs/the-machine/toolchain.txt):
clang 21.1.8,
llc 21.1.8,
gcc 15.2.0,
GNU Make 4.4.1,
go 1.26.8,
bpftool 7.7.0,
Python 3.14.4,
and a cross compiler for each processor type the matrix names.

The daemon is one build,
from upstream's `master` at `a1353848ba1b660320e90cefea782c3fba272c00`,
and `opensnitchd -version` prints `1.9.0`;
the capture of that command's standard output is empty because the daemon writes the version to standard error.
Every arm of the four shapes runs that one daemon,
so the kernel program is the only thing that differs between arms.

The kernel programs are built against the running kernel's headers with the public reproduction's own `build-kernel-programs.sh`,
which is copied here byte for byte under [`scripts/run-on-the-rented-machine/from-the-public-reproduction/`](scripts/run-on-the-rented-machine/from-the-public-reproduction/).
Six of them are built,
for three variants and two upstream refs,
each with its own SHA-256 ([`outputs/the-machine/objects.tsv`](outputs/the-machine/objects.tsv)):

- `master` stock:
  `1938179fce52db117ee2b0947acac93ad4815b2e0eafe4f75335381725ec2bb3`;
- `master` with the patch as it stands:
  `7297f06def1a03f4dcee944f6871298d0dfc922a93749cf6fddcf0ab7d46b486`;
- `master` with the mended patch:
  `195a9327bda375c81bb2d55b5428b284ea92699d76fa3934dd1387fb0c1b7c2b`;
- `v1.8.0` stock:
  `cbc0cd75566c606e2e66ed0efbf0ccd303925477b37aa2e1b485da59167b65f3`;
- `v1.8.0` with the patch as it stands:
  `b1584d4d7f2e5109e91da717ce654e52f4ad31cec26dff90aa426e7343d3c6e2`;
- `v1.8.0` with the mended patch:
  `335eb445ac8334f9e8caaf2791f251cfacf83df0240b1d557a883075d5676dab`.

The source file the second of those was built from has the SHA-256 `575c44a010b9526aac9fbb4cce0810191da879d83a74209f9240c9c67591e1e1`,
which is the value the thread-exit folder records for the patched file it measured,
so that arm is the same program that folder ran ([`outputs/the-machine/arm-source-sha256.txt`](outputs/the-machine/arm-source-sha256.txt)).

Every arm and every shape reads three things:

- the kernel's own table of programs,
  `bpftool --json map dump name execMap`,
  reduced by [`scripts/table-entry.py`](scripts/table-entry.py) to the key's two halves and the value's `comm` and `filename`;
- the daemon's own debug log,
  from which the exec events,
  the exit events,
  the verdict lines and the store reads are taken by their own fields by [`scripts/read-one-daemon-log.py`](scripts/read-one-daemon-log.py);
- the probe's own words on standard output.

The key's two halves are printed as `(group, thread)`,
because a bare pair of numbers cannot say which is which:
the stock program stores `bpf_get_current_pid_tgid()`,
whose high half is the thread group's id,
and the patch stores the group id alone,
which little-endian puts in the low half.

Three rules make a judgment readable without the log ([`scripts/probe-rules/`](scripts/probe-rules/)):
one reject rule for each of the three programs a shape is judged as when the daemon stores its first image,
and `20-allow-any`,
which allows everything else.
So a connection judged as one of those three programs ends with `errno 103`,
and a connection judged as the program a thread becomes is allowed.
The reject rules name the folder `/root/threadtable`,
which is where the round put its files in the guest;
the paths are in the guest's own build folder and name nothing of this machine.

Each shape ran once per arm,
on a daemon of its own,
so every reading started from a nearly empty table.
This is a measurement of what happens,
not a rate.

## Which value tells the group's last task, on each kernel

The tracepoint that OpenSnitch's exit handler attaches to fires for every task that ends,
leader or not,
and the question the mended patch asks is whether the task now ending is its thread group's last.
The answer is in `do_exit()`,
and it is not the same on every kernel.

### The kernel this machine ran, `v7.0`

`v7.0` computes the answer,
decrements the group's count of live threads into it,
and hands it to the tracepoint:

```c
// kernel/exit.c at Linux v7.0, lines 923 and 947
	group_dead = atomic_dec_and_test(&tsk->signal->live);
	trace_sched_process_exit(tsk, group_dead);
```

The tracepoint carries it as an argument,
and writes it into the entry:

```c
// include/trace/events/sched.h at Linux v7.0, lines 335 to 339
TRACE_EVENT(sched_process_exit,

	TP_PROTO(struct task_struct *p, bool group_dead),

	TP_ARGS(p, group_dead),
```

The counter is decremented before the tracepoint fires,
so `group_dead` is true only for the group's last task.
The running kernel says the same thing about its own entry:
the field is `group_dead` at offset 32,
after `comm`,
`pid` and `prio` ([`outputs/the-run/00-exit-tracepoint-format.txt`](outputs/the-run/00-exit-tracepoint-format.txt),
read from the kernel's own `events/sched/sched_process_exit/format`).

### The kernel from which the tracepoint carries it, `v6.16`

The value the tracepoint carries was added in the merge window of `v6.16`:
`include/trace/events/sched.h` at `v6.15` still holds the plain event,
and the same file at `v6.16` holds the extended one.

```c
// include/trace/events/sched.h at Linux v6.15, lines 331 to 332
DEFINE_EVENT(sched_process_template, sched_process_exit,
	     TP_PROTO(struct task_struct *p),
```

```c
// include/trace/events/sched.h at Linux v6.16, lines 335 to 337
TRACE_EVENT(sched_process_exit,

	TP_PROTO(struct task_struct *p, bool group_dead),

```

and `kernel/exit.c` at `v6.16` passes it,
at lines 917 and 941,
in the same form `v7.0` uses.
The change is `sched/tracepoints: Move and extend the sched_process_exit() tracepoint` (`3e816361e94a`),
which reached a release in `v6.16`.

### The kernel upstream's own workflow pins, `v6.0`

`v6.0` computes the same value in `do_exit()` and does not hand it over:

```c
// kernel/exit.c at Linux v6.0, lines 757 and 786
	group_dead = atomic_dec_and_test(&tsk->signal->live);
	trace_sched_process_exit(tsk);
```

and its tracepoint is the plain event,
with no such argument:

```c
// include/trace/events/sched.h at Linux v6.0, lines 333 to 334
DEFINE_EVENT(sched_process_template, sched_process_exit,
	     TP_PROTO(struct task_struct *p),
```

So on `v6.0` the question has to be asked of the task itself:
`tsk->signal->live` has been decremented before the tracepoint fires,
and it is zero only for the group's last task.
This round checked the same order at `v6.6`,
`v6.12` and `v6.15` (`atomic_dec_and_test(&tsk->signal->live)` before `trace_sched_process_exit(tsk)` in each),
so the task-side question is the right one on every kernel before `v6.16`.

### What follows for the patch

A test for the leader is not enough,
and the readings of the leader shape show why:
a process whose leader ends first and whose other threads run on is alive,
and its entry must stay.

## The two mended patches

Two files,
one per upstream ref,
each a whole patch against that ref:

- [`patches/on-master-a1353848.patch`](patches/on-master-a1353848.patch) for `master` at `a1353848ba1b660320e90cefea782c3fba272c00`;
- [`patches/on-v1.8.0.patch`](patches/on-v1.8.0.patch) for `v1.8.0`,
  tagged at `b404c4c6316760fa7bc415509d3f8d747f7dc9cc`,
  and byte-identical in that file to `v1.7.2`.

The file the second one applies to is the release's own `ebpf_prog/opensnitch-procs.c`,
and it is not the file the first one applies to:
at `master` the two `execve` handlers send the event and return early on `arm`,
`i386` and `aarch64`,
while at `v1.8.0` that guard wraps the table insert and is `aarch64` only.

Each patch carries the patch as it stands and one condition more.
The patch as it stands is the two changes the record and the public reproduction already hold:
the table becomes `BPF_MAP_TYPE_LRU_HASH`,
and the key becomes the process id alone through `exec_key()`.
The condition more is in the exit handler,
before the lookup and the delete:
the event is sent and the entry is deleted only when the exiting task is its thread group's last.

```c
// the mended patch, in tracepoint__sched_sched_process_exit
    u64 pid_tgid = exec_key();
    struct data_t *proc = (struct data_t *)bpf_map_lookup_elem(&execMap, &pid_tgid);
    // ...
    if (proc == NULL) { return 0; }
    // a thread that is not its group's last ends while its program runs on, so
    // it is no exit of the program: leave the entry, and report nothing.
    if (!ends_thread_group(ctx)) { return 0; }
```

`ends_thread_group` has two forms,
and the version test picks one:

```c
// the mended patch, beside the exit handler
#if LINUX_VERSION_CODE >= KERNEL_VERSION(6, 16, 0)
struct trace_sched_process_exit {
    struct trace_ev_common ext;
    char comm[TASK_COMM_LEN];
    int pid;
    int prio;
    bool group_dead;
};

static __always_inline bool ends_thread_group(struct pt_regs *ctx)
{
    return ((struct trace_sched_process_exit *)ctx)->group_dead;
}
#else
static __always_inline bool ends_thread_group(struct pt_regs *ctx)
{
    struct task_struct *task = (struct task_struct *)bpf_get_current_task();
    struct signal_struct *signal = NULL;
    int live = 0;

    (void)ctx;
    bpf_probe_read(&signal, sizeof(signal), &task->signal);
    if (signal == NULL) { return false; }
    bpf_probe_read(&live, sizeof(live), &signal->live);
    return live == 0;
}
#endif
```

### The choice where the two forms meet, and what it costs

The tracepoint form reads the value the kernel computed and handed over,
which is one field read and needs no pointer chase.
The task form reads `current`'s `signal` pointer and then the counter,
two `bpf_probe_read` calls,
and it answers the same question because `do_exit()` decrements the counter before the tracepoint fires.

Where they meet,
at `6.16.0`,
the patch takes the tracepoint form,
because that is the first release whose tracepoint carries the value,
and because a kernel that hands a value over is the one that keeps handing it over.
The cost of the pair is:

- a version test,
  which is decided when the program is compiled and costs the loaded program nothing;
- one struct declared in the file,
  because the program is compiled against the kernel's own headers and has no `vmlinux.h` to take the event's entry from;
- two forms that a reader has to keep in step,
  and whose second form this round could not run on a machine of that kernel:
  no kernel before `6.16` was booted.

The version test itself is `LINUX_VERSION_CODE` from the kernel's own `include/linux/version.h`,
which the file includes for that purpose;
the kernel program's source uses no other version test,
and its Makefile's `KERNEL_6_19_CHECK` chooses compiler flags and not program code.
A later ref needs only the one patch for the file it changes,
because the two files differ in the handlers and not in the exit tracepoint.

The patches were checked with `git apply --check` against a copy of each ref's file before anything was built,
and each arm's source file has the SHA-256 recorded in `outputs/the-machine/arm-source-sha256.txt`.

## The four shapes

Four shapes,
each a program of this folder's own ([`sources/`](sources/)),
each run once per arm:

- `thread`:
  the thread-exit folder's `a-thread-exits` in its thread shape,
  copied here byte for byte,
  so this folder's reading is comparable with that folder's.
  A second thread ends while the process lives,
  between two connections.
- `single`:
  the same program with no second thread,
  its control:
  the only task that ends is the process itself.
- `leader`:
  [`sources/leader-exits.c`](sources/leader-exits.c),
  whose leader ends with `pthread_exit` while a second thread runs on,
  connects twice,
  and ends the process.
- `exec-thread`:
  [`sources/execs-from-a-thread.c`](sources/execs-from-a-thread.c),
  a thread that is not the leader calls `execve` on [`sources/connects-once.c`](sources/connects-once.c),
  which then connects once and ends.

The whole of one arm's run is one file per arm under [`outputs/the-run/`](outputs/the-run/),
and the readings of all six arms are one line per arm and shape in [`outputs/summary-of-the-arms.txt`](outputs/summary-of-the-arms.txt).
Every shape's own files are under [`outputs/the-shapes/<arm>/<shape>/`](outputs/the-shapes):
`measurements.txt`,
`probe.out`,
`read-back.txt`,
`table-keys.txt`,
and the daemon's log with its colour codes off.

### The thread shape: a thread that is not the leader ends

The stock program keeps the entry,
and takes it away at the process's own end:

```text
# outputs/the-shapes/master-stock/thread/measurements.txt
table before go-1: entries=3 key=(group 73257, thread 73257)
table after the thread stage: entries=3 key=(group 73257, thread 73257)
table after connect-2: entries=3 key=(group 73257, thread 73257)
table after the process ended: entries=2
```

The patch as it stands deletes the live process's entry at that thread's end,
which is the defect the thread-exit folder measured:

```text
# outputs/the-shapes/master-old-patch/thread/measurements.txt
table before go-1: entries=3 key=(group 0, thread 73427)
table after the thread stage: entries=2
table after connect-2: entries=2
table after the process ended: entries=2
```

The mended patch keeps it until the process ends:

```text
# outputs/the-shapes/master-mended/thread/measurements.txt
table before go-1: entries=3 key=(group 0, thread 73594)
table after the thread stage: entries=3 key=(group 0, thread 73594)
table after connect-2: entries=3 key=(group 0, thread 73594)
table after the process ended: entries=2
```

The daemon's log adds the second half of the reading,
which is whether an exit event reached it for a live process.
The stock and the mended arms log one exit event for the process,
after the last verdict,
which is the process's own end;
the patch as it stands logs it before the second connection's verdict,
while the process is alive ([`read-back.txt`](outputs/the-shapes/master-old-patch/thread/read-back.txt) in each shape's folder,
and the `exit events at or before that verdict` line of it).

### The leader shape: the leader ends first, the process runs on

All three programs drop the entry at the leader's own exit except the mended one,
and the stock program does so as well:

```text
# outputs/the-shapes/master-stock/leader/measurements.txt
table before go-1: entries=3 key=(group 73335, thread 73335)
table after the leader ended: entries=2
```

```text
# outputs/the-shapes/master-mended/leader/measurements.txt
table before go-1: entries=3 key=(group 0, thread 73674)
table after the leader ended: entries=3 key=(group 0, thread 73674)
table after connect-2: entries=3 key=(group 0, thread 73674)
table after the process ended: entries=2
```

So this shape says something about the stock program that the thread-exit folder did not measure:
a process whose leader ends first loses its entry under the stock file too,
and the daemon logs an exit event for a live process there.
Under the stock file the key is `(group, thread)` and the leader's own end finds `(group, group)`,
so the entry that goes is the one the leader's own `execve` stored;
under the mended patch the key is the group id and the condition keeps it.
That is why the mend's condition is "the group's last task" and not "the leader".

### The single shape: the process itself ends

Every arm takes the entry away at the process's own end,
so the mended patch is not a table that never deletes:

```text
# outputs/the-shapes/master-mended/single/measurements.txt
table before go-1: entries=3 key=(group 0, thread 73634)
table after connect-2: entries=3 key=(group 0, thread 73634)
table after the process ended: entries=2
```

### The exec-thread shape: a thread that is not the leader calls `execve`

This is the shape the record is about,
and the three programs answer it in three different ways.

Under the stock file the entry is stored under the group and the thread that called `execve`,
and the process's own end never finds it,
so it stays:

```text
# outputs/the-shapes/master-stock/exec-thread/measurements.txt
table before go-1: entries=3 key=(group 73379, thread 73379)
table after the exec from a thread: entries=3 key=(group 73379, thread 73380)
table after connect-1: entries=3 key=(group 73379, thread 73380)
table after the process ended: entries=3 key=(group 73379, thread 73380)
```

That is the leak the record mends.
The connection is judged as the program the process started as:

```text
# outputs/the-shapes/master-stock/exec-thread/probe.out
probe pid 73379 mode exec-from-a-thread
thread execs /root/threadtable/probe/bin/connects-once
target pid 73379 argv0 /root/threadtable/probe/bin/connects-once
connect-1 failed: errno 103 (Software caused connection abort)
target ending
```

and the daemon's own log says why:
it stored the program the process started as,
and it never received an exec event for the program it became.
Its two lines for the process are an exec event for the first image,
and a store read naming that image:

```text
# outputs/the-shapes/master-stock/exec-thread/daemon.plain
[2026-12-01 18:20:35]  DBG  [eBPF exec event] type: 1, ppid: 73235, pid: 73379, uid: 0, /root/threadtable/probe/bin/execs-from-a-thread -> [/root/threadtable/probe/bin/execs-from-a-thread /root/threadtable/gates/master-stock-exec-thread-4 /root/threadtable/probe/bin/connects-once 18080]
[2026-12-01 18:20:37]  DBG  [ebpf conn] not in cache, but in execEvents, pid: 73379, uid: 0 -> /root/threadtable/probe/bin/execs-from-a-thread -> [/root/threadtable/probe/bin/execs-from-a-thread /root/threadtable/gates/master-stock-exec-thread-4 /root/threadtable/probe/bin/connects-once 18080]
```

The result handler of the `execve` looks the entry up with `bpf_get_current_pid_tgid()` and finds nothing,
because the kernel made the calling thread the group's leader during the exec:
the key the insert used was `(group, that thread)`,
and the key the lookup uses is `(group, group)`.
That is the record's fault,
seen from the handler's side.

Under the patch as it stands the entry carries the group id alone,
so the insert replaces the first image's entry with the second's;
but the old leader's exit during the exec fires the exit tracepoint,
the lookup finds that entry,
and the delete takes it away before the result handler looks it up:

```text
# outputs/the-shapes/master-old-patch/exec-thread/measurements.txt
table after the exec from a thread: entries=2
table after the process ended: entries=2
```

```text
# outputs/the-shapes/master-old-patch/exec-thread/probe.out
connect-1 failed: errno 103 (Software caused connection abort)
```

So the patch as it stands mends the leak and loses the exec event:
the daemon again judges the connection as the program the process started as.
This is the path the thread-exit folder's README calls "an exec event can be lost to a sibling thread's exit",
written there as read from the source and not measured;
this shape measures it,
once,
on this machine.

Under the mended patch the entry stays,
the result handler finds it,
the exec event reaches the daemon naming the program the thread became,
and the connection is judged as that program:

```text
# outputs/the-shapes/master-mended/exec-thread/measurements.txt
table after the exec from a thread: entries=3 key=(group 0, thread 73718)
table after the process ended: entries=2
```

```text
# outputs/the-shapes/master-mended/exec-thread/probe.out
connect-1 ok
```

```text
# outputs/the-shapes/master-mended/exec-thread/daemon.plain
[2026-12-01 18:22:00]  DBG  [eBPF exec event] type: 1, ppid: 73572, pid: 73718, uid: 0, /root/threadtable/probe/bin/connects-once -> [/root/threadtable/probe/bin/connects-once /root/threadtable/gates/master-mended-exec-thread-4 18080 go-2 go-3]
[2026-12-01 18:22:01]  DBG  [ebpf conn] not in cache, but in execEvents, pid: 73718, uid: 0 -> /root/threadtable/probe/bin/connects-once -> [/root/threadtable/probe/bin/connects-once /root/threadtable/gates/master-mended-exec-thread-4 18080 go-2 go-3]
```

### What the two refs answer

The `v1.8.0` arms answer the same as the `master` arms in every shape,
with the keys the release's own file writes:
the leak under the stock file (`outputs/the-shapes/v1.8.0-stock/exec-thread/measurements.txt` ends at `entries=3 key=(group 73883, thread 73884)`),
the loss of the entry and of the exec event under the patch as it stands,
and the entry kept,
the exec event delivered and the judgment right under the mended patch.

### What these readings show, and what they do not

They show,
on this machine's kernel and processor type,
one try each:

- the mended patch keeps the entry of a live process in both shapes where the patch as it stands deletes it;
- the mended patch still takes the entry away at the process's own end;
- under the mended patch the daemon receives the exec event of a program that a thread called `execve` into,
  and judges its connection as that program;
- under the stock file and under the patch as it stands that event never reaches the daemon in this shape,
  and the connection is judged as the program the process started as.

They do not show:

- a rate.
  Each shape ran once per arm.
- any other kernel,
  processor type or OpenSnitch release.
  This is `7.0.0-28-generic` on `x86_64`,
  and the Ubuntu delta from `v7.0` was not read.
- the second form of `ends_thread_group` running.
  Every arm ran on a kernel from `6.16` on,
  so every arm compiled the tracepoint form;
  the other form was compiled by every matrix cell and never loaded.
- how the daemon would judge a connection in the exec-thread shape with the table full.
  The table held three entries throughout that shape.
- that a wrong judgment costs anything visible to a user.
  The three reject rules are this measurement's instrument:
  they turn "judged as that program" into `errno 103`,
  and nothing here says what a person's rule would have done.

## The public reproduction's own steps, with the table full

The reproduction's own `scripts/build.sh` and then `scripts/assert.sh` were run twice,
unchanged,
once with the release's own file and once with the mended file,
both at `v1.8.0`,
by [`scripts/run-on-the-rented-machine/03-the-public-reproduction.sh`](scripts/run-on-the-rented-machine/03-the-public-reproduction.sh).
The scripts themselves are copies of the folder's,
byte for byte,
under [`scripts/run-on-the-rented-machine/from-the-public-reproduction/`](scripts/run-on-the-rented-machine/from-the-public-reproduction/);
the folder's own `patches/on-v1.8.0.patch` is the patch as it stands and is not used by the mended arm.

The stock arm,
[`outputs/the-public-reproduction/public-stock/output.txt`](outputs/the-public-reproduction/public-stock/output.txt):

```text
=== the table after 1025 sleeping programs were started: 1024 entries (hash max_entries=1024); 1025 of them are running; the daemon logged an exec event for 979
=== with the table full, 10 of 10 tries judged the child as something else
the fault is here: with the table full, the daemon judged the child as the
program that forked it on 10 of 10 tries, and the reject rule on that program ended those connections
=== arm stock: build.sh 0, assert.sh 1
```

The mended arm,
[`outputs/the-public-reproduction/public-mended/output.txt`](outputs/the-public-reproduction/public-mended/output.txt):

```text
=== the table after 1100 sleeping programs were started: 848 entries (lru_hash max_entries=1024); 1100 of them are running; the daemon logged an exec event for 1048
=== with the table full, 0 of 10 tries judged the child as something else
no fault: the child was judged as itself on all 10 tries with the table full, and with it empty
=== arm mended: build.sh 0, assert.sh 0
```

Both setup steps passed,
and both arms made the ten tries the asserting step makes,
each with the table full by the script's own test:
the stock table held all 1024 places at every try it printed,
and the mended table is a least-recently-used one whose test is the daemon having logged an exec event for as many of the filling programs as the table has room for,
1048 of 1100 against 1024 places.

One try of each arm,
the first,
side by side ([`outputs/the-public-reproduction/public-stock/output.txt`](outputs/the-public-reproduction/public-stock/output.txt) and the same file of the mended arm):

```text
# stock, try full-table-1
connect failed: errno 103 (Software caused connection abort)
[eBPF exec event] type: 1, ppid: 25193, pid: 25194, uid: 0, /tmp/probe/parent -> [/tmp/probe/child 18080]
✘ /tmp/probe/parent -> 39908:127.0.0.1 => 127.0.0.1:18080, mark: 0 (10-reject-parent)
```

```text
# mended, try full-table-1
connect ok
[eBPF exec event] type: 1, ppid: 27267, pid: 27268, uid: 0, /tmp/probe/child -> [/tmp/probe/child 18080]
✔ /tmp/probe/child -> 41796:127.0.0.1 => 127.0.0.1:18080, mark: 0 (20-allow-child)
```

So on this machine the fault the patch exists for shows on all ten tries with the stock file,
and the mended patch shows it on none of ten.
A race is a race:
ten tries of one run are not independent,
and no run of ten refutes anything about another machine ([the reproduction folder's own counts](../opensnitch-forked-child-judged-as-its-parent-reproduction/README.md),
"the tries the asserting step makes").
What this round adds is two arms of the same ten tries,
run the same way,
one with the stock file and one with the mended file,
on a machine that showed the fault in all ten of the first.

## The matrix's cells

The earlier round built the stock file and the patch as it stands in every cell of upstream's build matrix ([its README](../opensnitch-forked-child-judged-as-its-parent-the-patch-built-across-upstreams-matrix-2026-12-01/README.md)).
This round builds three variants in those cells:
the stock file,
the patch as it stands,
and the mended patch.
Its scripts are under [`scripts/run-on-the-rented-machine/matrix/`](scripts/run-on-the-rented-machine/matrix/),
and every cell's command,
exit status,
warning count,
error count and object hash is one row of [`outputs/the-matrix/one-line-per-cell.tsv`](outputs/the-matrix/one-line-per-cell.tsv) with one log per cell in [`outputs/the-matrix/one-log-per-cell/`](outputs/the-matrix/one-log-per-cell/).

The preparation is the earlier round's:
kernel `v6.0`'s sources,
`make oldconfig`,
`CONFIG_DEBUG_INFO_BTF` off,
`make prepare`,
one tree per processor type with that type's cross compiler,
and upstream's own `arm-clang-asm-fix.patch` for `arm` ([`outputs/the-run/10-prepare-kernel-trees.txt`](outputs/the-run/10-prepare-kernel-trees.txt)).
The cells are the earlier round's as well:
for each of the three refs,
the host's own processor type as upstream's workflow runs it,
a second x86_64 cell with `KERNEL_VER` pinned to `6.0` (what the workflow's `ubuntu-22.04` runner answers),
and one cell per processor type the Makefile maps.

### What each cell answers

Seventy-two cells:
three refs,
three variants,
eight cells.

- `x86_64` and `x86_64-kver6.0`,
  all three refs,
  all three variants:
  exit 0,
  two warnings,
  no error.
- `armv7l`,
  `aarch64`,
  `riscv64`,
  `s390x`,
  all three refs,
  all three variants:
  exit 0,
  two warnings,
  no error.
- `loongarch64`,
  all three refs,
  all three variants:
  exit 2,
  49 warnings,
  6 errors,
  every one of them inside the kernel tree's own `arch/loongarch/include/asm/loongarch.h`,
  as the earlier round found for the two files it built.
- `i386`,
  all three refs,
  all three variants:
  exit 2,
  56 warnings,
  19 errors,
  every one of them inside that tree's own 64-bit headers,
  and the same count for all three variants;
  the tree those cells were built against was not a 32-bit tree,
  which the section on the i386 cells accounts for,
  and the same cells built against a 32-bit tree answer exit 0 with two warnings.

No cell fails for the mended file and not for the stock file,
and none builds for the mended file and not for the stock file.
The two warnings every building cell reports are the same two,
from `include/net/ip6_fib.h` and `include/net/ip.h` of that cell's kernel tree;
`grep` over every log finds no warning and no error that names `opensnitch-procs.c`.

### The i386 cells, and a tree that was not a 32-bit tree

`make ARCH=x86 defconfig` writes the 64-bit default configuration,
so the tree the first run of the i386 cells used was a 64-bit tree named for i386,
and every variant of every ref failed there on the same 19 errors inside the kernel's own 64-bit inline assembly ([`outputs/the-matrix/cells-before-the-kernel-trees-were-named.tsv`](outputs/the-matrix/cells-before-the-kernel-trees-were-named.tsv) holds that run,
and [`outputs/the-matrix/cells-before-the-command-was-fixed.tsv`](outputs/the-matrix/cells-before-the-command-was-fixed.tsv) the run before it,
whose fault was this round's own empty `ARCH=` and `CC=`).
The same cells were then built against a tree configured with `i386_defconfig`,
which is the tree a machine of that type runs:

```text
# outputs/the-matrix/i386-cells-from-a-32-bit-tree.tsv
v1.7.2	stock	i386	0	2	0	245112	f366b49836ca68d9fd58ce5b4e81af9af0f2bb6aed38551c2386615be49a34d4
v1.7.2	old-patch	i386	0	2	0	245632	29da17179b6ff84993e0a154092611bdf58641499d238061cd2c2c2c44e3acb7
v1.7.2	mended	i386	0	2	0	247032	aad8963d63335c2bde0564a5482c93768ed28d93dd91926b9c680b2c70fecc25
v1.8.0	stock	i386	0	2	0	245112	b9e4610cd77bf077cab33a12acdfa6337506a2db0b6c87b58912d3283429b610
v1.8.0	old-patch	i386	0	2	0	245632	5eccbb5236a7775517935059a6a696510b42aefda35cb8ff453d56bd06fbf637
v1.8.0	mended	i386	0	2	0	247032	2ae359593310ce1a7f16b1dbced52e749cf62d807c9a8ccbd297209192729e7f
master	stock	i386	0	2	0	243968	1fe83bb9be883f7dbf5cd6b112e8dc08f742bebfd454c42c73cbc52bbb66ba11
master	old-patch	i386	0	2	0	244320	2bef539fe8f3c65284c5be7b1723c9fb7e036733f8afd14885cc2902e8ddf794
master	mended	i386	0	2	0	245688	52399c8447f216e160d36dd14ae064800e28188df5e332c8c93cc961fd616cdb
```

which is the answer the earlier round recorded for the two files it built there.

### The form of the condition each cell compiles

Every cell of the matrix builds against a prepared kernel `6.0` tree,
so every cell compiles the task-side form of `ends_thread_group`:
the tracepoint form is for kernels from `6.16` on,
and the machine's own kernel is the only one of those this run had.
To build the tracepoint form once per processor type as well,
the mended file was built again in each cell with a version header that says `6.16.0` and nothing else ([`outputs/the-matrix/the-tracepoint-form-in-every-cell.tsv`](outputs/the-matrix/the-tracepoint-form-in-every-cell.tsv)):

- `x86_64`,
  `armv7l`,
  `aarch64`,
  `riscv64`,
  `s390x` at `v1.8.0` and at `master`:
  exit 0,
  two warnings,
  no error;
- `loongarch64` at both refs:
  exit 2,
  49 warnings,
  6 errors,
  inside the kernel tree's own header again;
- `i386` at both refs,
  against the 32-bit tree:
  exit 0,
  two warnings,
  no error.

The header that stands in for a `6.16` tree's is written by the script ([`scripts/run-on-the-rented-machine/matrix/12-both-forms-of-the-condition.sh`](scripts/run-on-the-rented-machine/matrix/12-both-forms-of-the-condition.sh)),
and it holds the kernel's own generated form of the two macros,
`6.16.0` as `397312`.

Which form each of the seventy-two cells compiled was read from the translation unit its own command produced,
with that command's flags ([`outputs/the-matrix/which-form-each-cell-compiled.tsv`](outputs/the-matrix/which-form-each-cell-compiled.tsv));
no cell's reading names `group_dead` and every cell's names both `ends_thread_group` and the task-side read.

## Where each quotation comes from

Every kernel and OpenSnitch quotation in this text is a line of a file this repository does not own,
and each names the file,
the ref and the line numbers it was copied from.
[`scripts/check-the-quotations.py`](scripts/check-the-quotations.py) fetches each file at that ref with `gh api` and compares the quoted line at the line number this text names,
and prints each file's SHA-256.
Its output for this text is [`outputs/the-run/the-quotations-checked.txt`](outputs/the-run/the-quotations-checked.txt).

The files,
with the SHA-256 of the copy each quotation was checked against:

- `kernel/exit.c` at Linux `v7.0`,
  `sha256 b76cee0df63eca5fd64bfa5ff82db64241415b37366a707ba41986fc1122cf3a`;
- `include/trace/events/sched.h` at Linux `v7.0`,
  `sha256 74696c2fe55e3bf012eb29f65489d1557d5462e59aa446cb68205896187f0e51`;
- `kernel/exit.c` and `include/trace/events/sched.h` at Linux `v6.16`;
- `include/trace/events/sched.h` at Linux `v6.15`;
- `kernel/exit.c` and `include/trace/events/sched.h` at Linux `v6.0`;
- `ebpf_prog/opensnitch-procs.c` at `a1353848`,
  `sha256 cf21d9e68df84dbbcf7058e5ce863c8ea98f4d81e1f763ec91a9455c7613916f`;
- the same file at `v1.8.0`,
  `sha256 566e1553d5d3f253f4d4c9d77bfccbf16e03f35525fc6b063bd22acf8c00c7f7`.

The kernel's commit `3e816361e94a` is named from its own subject line,
read with `gh api repos/torvalds/linux/commits/3e816361e94a`.

## What may not be kept, and what was masked

This folder holds no address,
host name or account name of the machine or of the provider,
and no home-folder path beyond the guest's own build folder.

The daemon's log holds addresses,
so every one of them is `<address>` here:
this round ran [`scripts/mask-the-outputs.py`](scripts/mask-the-outputs.py) over every text file of `outputs/`,
which replaces every dotted address other than the loopback one,
and every form of the machine's label,
which it is given as its first argument so that the label is in no file here,
and prints the count per file.
It made 36 replacements in six files,
five in one public arm's daemon log and the rest in the shapes' logs.
`<address>` and `<machine label>` are the two words this folder uses for what it took out.

The whole diff was read for what may not be kept before the last commit:
a search of every file of this folder for a dotted address,
for the machine's label in either form,
for a home-folder path,
for a key or a token,
and for a boot-id or machine-id shaped string,
found none of them,
and the loopback address and the daemon's own cached key of a loopback connection,
which the addresses there are cut from,
are the only dotted numbers left.
The branch's own scan reads the added files against the provider's listing and
answered that nothing of a refusing class stands in them.

## What was not run, and why

- No kernel before `6.16` was booted,
  so the task-side form of the condition was compiled and never run.
  The machine's image carries one kernel.
- No processor type but `x86_64` ran anything:
  the other cells are compilations with a cross compiler,
  which is what the earlier round's cells are.
- No `v1.7.2` daemon and no `v1.7.2` arms:
  its file is byte-identical to `v1.8.0`'s,
  and the two patches apply to it exactly as to `v1.8.0`.
- No second try of any shape and no second run of the public reproduction,
  so no rate is claimed anywhere in this text.
- No connection was made with the table full in any shape but the public reproduction's;
  the shapes' tables held three entries.
- Upstream's own GitHub workflow was not run,
  as in the earlier round.
- `agent-browser` was not used;
  every quotation was checked against the fetched file by the quotation checker.

## What this round chose that the task did not decide

- The four shapes' programs and their gates are this round's own,
  except `a-thread-exits`,
  which is the thread-exit folder's file copied byte for byte.
  The gates are files the run touches in order,
  which is that folder's device.
- The three reject rules are one rule per program rather than one rule with four operands:
  a rule whose operator is a list of four `process.path` tests matches only when all four hold,
  which no connection can,
  and the first attempt of the arms shipped such a rule and showed no rejection at all.
- The i386 cells are reported from a 32-bit tree rather than from the 64-bit tree the first attempt made,
  because a cell stands for a machine of that type.
- The `6.16.0` version header is a stand-in for a real `6.16` tree's;
  it makes the tracepoint form compile in every cell,
  and nothing was run from those objects.
- The mended patch keeps the patch's two changes as they stand.
  The alternative,
  a key of `(group, thread)` plus a condition on the exit,
  would not mend the record's leak,
  which is that the two halves disagree.

## What the folder holds

- [`patches/`](patches/):
  the two mended patches,
  and under `the-patch-as-it-stands/` byte copies of the record's patch and the reproduction's,
  which the two "patch as it stands" arms applied.
- [`sources/`](sources/):
  the four probe programs.
- [`scripts/`](scripts/):
  the table reader,
  the log reader,
  the summariser,
  the quotation checker,
  the masking script,
  and the four rules.
- [`scripts/run-on-the-rented-machine/`](scripts/run-on-the-rented-machine/):
  the scripts that made every reading,
  in the order they ran:
  the tracepoint format,
  the preparation,
  one arm of the shapes,
  the public reproduction,
  and under `matrix/` the kernel trees,
  the cells,
  the two forms and the 32-bit tree.
  Under `from-the-public-reproduction/` the reproduction's own scripts and sources as copies.
- [`outputs/the-shapes/`](outputs/the-shapes/):
  each arm's and shape's readings.
- [`outputs/the-public-reproduction/`](outputs/the-public-reproduction/):
  both arms' whole output,
  and each try's program output.
- [`outputs/the-matrix/`](outputs/the-matrix/):
  the cells' table,
  the 32-bit i386 cells,
  the tracepoint form's cells,
  which form each cell compiled,
  the two runs that were fixed,
  and one log per cell.
- [`outputs/the-run/`](outputs/the-run/):
  the run's own logs,
  the tracepoint's format,
  and the quotation check's output.
- [`outputs/the-machine/`](outputs/the-machine/):
  the machine,
  its toolchain,
  the six objects and the daemon's requirement check.
- [`outputs/summary-of-the-arms.txt`](outputs/summary-of-the-arms.txt):
  one line per arm and shape,
  from the files of `outputs/the-shapes/`.

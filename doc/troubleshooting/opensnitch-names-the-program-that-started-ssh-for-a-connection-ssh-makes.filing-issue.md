# [Bug Report] eBPF exec table full: the daemon names a forked child as the program that forked it

### Describe the bug:

Include the following information:
- OpenSnitch version:
  `v1.8.0`,
  `v1.7.2` and `master` at `a1353848`,
  whose daemon prints `1.9.0` at `a1353848`;
  the fault is shown on all three lines,
  on 5 of 30 tries on `v1.7.2`,
  9 of 40 on `v1.8.0` and 6 of 30 on `master`,
  and no `patched` job has shown it on any try
- OS:
  Ubuntu
- OS version:
  26.04,
  hosted runner images `ubuntu-26.04` versions 20261122.9.1 and 20261214.36.1
- Window Manager:
  none (no graphical session)
- Kernel version:
  `Linux <host name> 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux` on the hosted runner,
  and `7.0.0-28-generic #28-Ubuntu SMP PREEMPT_DYNAMIC Sun Jun 21 01:01:36 UTC 2026 x86_64` on the rented machine

`ebpf_prog/opensnitch-procs.c` declares its table of running programs (`execMap`) with key type `u64` ([the table, lines 16 to 21](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L16-L21)) and stores under it the value of `bpf_get_current_pid_tgid()` in the `execve` insert ([`tracepoint__syscalls_sys_enter_execve`, lines 136 to 138](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L136-L138)) and in the `execveat` insert ([lines 200 to 201](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L200-L201));
that call is the thread group's id in the high half and the running thread's id in the low half.
The exit tracepoint looks the entry up with the same call ([the exit tracepoint and its only delete, lines 66 to 87](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L66-L87),
line 69) and deletes it only there.
When a program calls `execve` from a thread that is not its leader,
Linux makes that thread the group leader with the group's id ([`de_thread()`, lines 950 to 1004](https://github.com/torvalds/linux/blob/v6.16/fs/exec.c#L950-L1004)),
so the entry was stored under `(group, old thread id)`,
and the exit tracepoint looks for `(group, group)` and finds nothing.
Nothing else ever deletes the key,
so every such program leaves one entry in the table for the rest of the daemon's life.

With 1024 places ([the table, lines 16 to 21](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L16-L21)) and a value of 9264 bytes each (`struct data_t` holds a 4096-byte path and twenty 256-byte arguments:
`MAX_PATH_LEN` 4096 at [line 8](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/common.h#L8),
`MAX_ARGS` 20 at [line 15](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/common.h#L15) and `MAX_ARG_SIZE` 256 at [line 16](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/common.h#L16),
in [lines 70 to 83](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/common.h#L70-L83)),
the table fills.
A full table makes `bpf_map_update_elem` fail at `sys_enter_execve`,
and the program then sends the event at once,
before Linux's `exec_mmap` has replaced the calling task's image ([`exec_mmap()`, lines 845 to 905](https://github.com/torvalds/linux/blob/v6.16/fs/exec.c#L845-L905),
and its call at [line 1156](https://github.com/torvalds/linux/blob/v6.16/fs/exec.c#L1156)),
([the insert and the refused-insert send, lines 136 to 160](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L136-L160),
and the same in `execveat`,
[lines 200 to 204](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L200-L204)).
`daemon/procmon/ebpf/events.go` turns the event into a process by reading `/proc/<pid>/exe` first ([lines 299 to 308](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/ebpf/events.go#L299-L308)),
which at that moment is still the image of the program that forked the child,
so the child is stored under its parent's path;
connections are matched through the process cache ([`findConnProcess`, lines 190 to 205](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/ebpf/find.go#L190-L205)),
and the rules are asked about that stored path ([the verdict, `daemon/main.go`, lines 541 to 554](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/main.go#L541-L554)).

The test widens the child's `execve` on purpose:
the parent gives the child a 5.8 MB environment,
and drops the child's file from the page cache first,
so that the daemon can read `/proc/<pid>/exe` before the `execve` ends.
With an ordinary `execve` and the table full,
0 of 21 tries showed the fault on a rented 2-processor machine,
with and without four spinning programs;
with a 2 MB environment 12 and 9 of 21 did.

Measured on a rented 2-processor Ubuntu 26.04 machine (kernel `7.0.0-28-generic`),
OpenSnitch at `a1353848`,
kernel programs built from the same commit:

- 100 programs that call `execve` from a `pthread`,
  each waited for,
  left 100 entries in a table that held 3 before them;
  the entries' keys are `(tgid, tid)` with the two differing by one,
  and every process is gone.
- 100 plain `fork`+`exec`+`exit` runs,
  100 `posix_spawn` runs,
  20 `python3 subprocess` runs and 100 shell runs whose `execve` fails twice first left no entry each.

With the table full,
a program that forks a child which execs a program with an allow rule and connects was judged as the forking program in 20 of 20 tries,
and the reject rule on the forking program ended the connection with `ECONNABORTED`.
With the table holding only the run's own entries,
2 of its 1024 places,
the same pair was judged rightly in 20 of 20.

Separately,
and not part of the reproduction:
a child that made 200 failing `execve` calls before the real one was judged as its parent on 1 try of 21,
with the table not full,
on one machine.
I mention it only because it ends the same way;
failed events are intended ([opensnitch#1315, comment 2828723890](https://github.com/evilsocket/opensnitch/issues/1315#issuecomment-2828723890)),
and the event of a failing call is sent ([`__handle_exit_execve`, lines 44 to 60](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L44-L60)).

x86_64 only.
Since commit [`41525b83`](https://github.com/evilsocket/opensnitch/commit/41525b8303a4ca43bb316fc60e1bff25ee3faa75) (2026-02-17) `master` sends the exec event and skips the insert on arm,
i386 and aarch64 ([the guard, lines 117 to 120](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L117-L120));
`v1.8.0` inserts on x86_64,
arm and i386 ([its guard, lines 120 to 164](https://github.com/evilsocket/opensnitch/blob/b404c4c6316760fa7bc415509d3f8d747f7dc9cc/ebpf_prog/opensnitch-procs.c#L120-L164)).
Every count here is x86_64.

### To Reproduce:

The shortest route is the public repository `Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction`.
Its workflow,
`.github/workflows/reproduce-the-fault.yml`,
starts two jobs,
`stock` and `patched`,
on a hosted `ubuntu-26.04` runner,
and the two run the same steps and differ in one argument:
`stock` builds `ebpf_prog/opensnitch-procs.c` as the line under test ships it,
and `patched` builds that file with the patch that applies to that line.
A push runs `v1.8.0`;
`v1.7.2` and `master-a1353848` are run by starting the workflow by hand and naming the line in its `line` box,
which offers those three names and nothing else.
Both jobs check out the line,
check the file's SHA-256,
install the tools,
build the daemon and the kernel programs,
write the two rules,
and start one listener and one daemon;
the step after those is the assertion,
so a red `stock` job with every step before it green is the fault,
and the `patched` job is the same run with the fix.
A job that stops in the setup step counts nothing and is not part of the fault.
The workflow's runs on all three lines are counted below,
and the hand steps below build `a1353848`,
the commit the installed daemon that showed this was built from.

The setup ([`scripts/build.sh`](https://raw.githubusercontent.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/6cacdc920e6e92b7a29708117e7ef614cc2d436f/scripts/build.sh#:~:text=try-control-with-an-empty-table)) makes one control try with the table empty;
the asserting step ([`scripts/assert.sh`](https://raw.githubusercontent.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/6cacdc920e6e92b7a29708117e7ef614cc2d436f/scripts/assert.sh#:~:text=empty-table-again)) makes ten tries with the table full and one `empty-table-again` try after the sleeping programs have ended,
eleven tries in all when the setup passes,
because the fault is a race:
on that runner the `stock` job showed it on three of seven single tries,
and then on 15 of the 70 tries of seven runs of ten,
while two of those seven runs showed none.
Runs 12 and 13 showed none;
15 of their 20 tries were made with 1022 or 1023 of the 1024 places taken.
The 15 tries that showed the fault were all made at 1024 of 1024,
55 such tries in runs 11,
13,
14,
15,
16 and 17.
A green `stock` job is therefore not a refutation;
read its ten tries and the table count each one prints.
Runs 1 to 30 have been made,
on all three lines,
with the earlier two-change patch in the `patched` job.
Runs 5,
6,
7,
11,
14,
15,
16 and 17 failed on the asserting step on `v1.8.0`,
runs 4,
8,
9,
10,
12 and 13 passed it on `v1.8.0`,
run 3 failed there with exit code 2,
its table having held 235 of its 1024 places,
and it counts nothing,
and runs 1 and 2 counted no try.
The thirteen runs of 2026-12-01 tested all three lines:
runs 18,
24 and 30 `v1.7.2`,
runs 19,
25 and 29 `master` at `a1353848`,
and runs 20 to 23 and 26 to 28 `v1.8.0`.
On `v1.7.2` their `stock` jobs judged the child as something else on 2 of ten tries in run 18,
on 3 in run 24 and on none in run 30;
on `master` on 4 in run 25 and on 2 in run 29 and on none in run 19;
and on `v1.8.0` on 5 in run 26,
on 4 in run 28 and on none in runs 20 and 27,
which is 5 of 30 tries on `v1.7.2`,
6 of 30 on `master` and 9 of 40 on `v1.8.0`,
20 of the 100 tries of the ten runs of those thirteen that reached the asserting step.
In the twentieth run's `patched` job and in the `stock` jobs of runs 21,
22 and 23,
one job stopped in the setup step with exit code 2,
on the step's own check for a rule that queues,
which read rules that were there as absent;
a stop there counts nothing and is not part of the fault.
No `patched` job among those has ever judged the child as something else:
the twelve that reached the asserting step on 2026-12-01 made 120 tries and misjudged none.
Runs 31 and 32 are the runs with the mended patches,
both on `v1.8.0`:
run 31 ([50544995474](https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/50544995474)) at commit `6cacdc920e6e92b7a29708117e7ef614cc2d436f` failed its `stock` job on the asserting step with 10 of 10 full-table tries judged as something else at 1024 entries and passed its `patched` job with 0 of 10 at 793 entries;
run 32 ([50549518546](https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/50549518546)) at commit `ea06b7894c2a3ad3f2482644507b7b8d697ce240`,
whose only change from `6cacdc9` is the README,
failed its `stock` job on the asserting step with 10 of 10 full-table tries judged as something else at 1024 entries and passed its `patched` job with 0 of 10 at 618 entries.
These counts of runs 1 to 30 were read from the runs on 2026-12-01,
and runs 31 and 32 from their logs on 2026-12-19.

The whole of this reproduction,
sources included,
is one script:
`reproduce-on-a-clean-machine.sh` in the public repository's `scripts/` folder.
It is run as root on a machine that nothing else of the probe has touched.

1. Build and install,
   from `a1353848`:

   ```sh
   cd proto && make ../daemon/ui/protocol/ui.pb.go
   cd ../daemon && go build -o opensnitchd . && install -m755 opensnitchd /usr/local/bin/
   cd ../ebpf_prog && make all "KERNEL_VER=$(uname -r)" \
     "KERNEL_DIR=/lib/modules/$(uname -r)/build" \
     "KERNEL_HEADERS=/usr/src/linux-headers-$(uname -r)/"
   install -m644 opensnitch.o opensnitch-procs.o opensnitch-dns.o /usr/lib/opensnitchd/ebpf/
   ```

Write the two rules,
`10-reject-parent` with `action` `reject` on `process.path` `/tmp/probe/parent`,
and `20-allow-child` with `action` `allow` on `/tmp/probe/child`,
into `/tmp/probe/rules`.
Write the daemon's own `default-config.json` there with `Internal.FlushConnsOnStart` false,
so that starting the daemon ends no connection that is already open.
Then run it with no UI connected,
so that its own `DefaultAction` allow decides whatever no rule matches:

   ```sh
   opensnitchd -debug -config-file /tmp/probe/config.json -rules-path /tmp/probe/rules
   ```

Build the two probe programs,
whose sources are [parent.c](https://raw.githubusercontent.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/6cacdc920e6e92b7a29708117e7ef614cc2d436f/sources/parent.c#:~:text=posix_fadvise) and [child.c](https://raw.githubusercontent.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/6cacdc920e6e92b7a29708117e7ef614cc2d436f/sources/child.c#:~:text=connect%20ok) in the public repository,
at the paths the rules name:

   ```sh
   gcc -O1 -o /tmp/probe/parent parent.c
   gcc -O1 -o /tmp/probe/child child.c
   ```

and start the listener the child connects to,
[listener.py](https://raw.githubusercontent.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/6cacdc920e6e92b7a29708117e7ef614cc2d436f/scripts/listener.py#:~:text=s.accept%28%29) in the public repository:

   ```sh
   python3 listener.py 18080
   ```

2. Fill the table,
   in `bash`:
   start `/usr/bin/sleep 3600` in batches of 25 until `bpftool --json map dump name execMap | jq length` reads 1024,
   asking after every batch:

   ```sh
   while [ "$(bpftool --json map dump name execMap | jq length)" -lt 1024 ] && [ "$SECONDS" -lt 240 ]; do
       for _ in $(seq 1 25); do /usr/bin/sleep 3600 & done
       sleep 0.25
   done
   bpftool --json map dump name execMap | jq length
   ```

which reads 1024.
On a 4-processor hosted runner,
1100 started at once left 235 of 1024:
run 3.
If four minutes end before the table is full,
the machine cannot show the fault,
and the tries count nothing.
3.
Run the program that forks,
whose child execs `/tmp/probe/child` with a 5.8 MB environment,
and which drops the child's file from the page cache before the fork:

   ```sh
   /tmp/probe/parent /tmp/probe/child 5800000 0 18080
   ```

The child connects to the loopback listener.
4.
With the widened `execve`,
on rented 2-processor machines every unpatched full-table arm reset the child's connection on 19 or 20 of 20 tries;
on the hosted runner on 15 of 70 tries over seven runs of ten,
and then on 20 of the 100 tries of the ten runs of 2026-12-01 that reached the asserting step.
The child's own line reads `connect failed: errno 103 (Software caused connection abort)`,
and the daemon's log holds `[eBPF exec event] ... /tmp/probe/parent -> [/tmp/probe/child <port>]` for the child's pid,
followed by a verdict naming the reject rule.
5.
End the 1100 programs,
which is what empties the table,
and run the same program again:

   ```sh
   pkill --full 'sleep 3600'
   sleep 4
   /tmp/probe/parent /tmp/probe/child 5800000 0 18080
   ```

The log holds the child's path and the allow rule's verdict,
and the connection is made.

### Post error logs:

The daemon's own two lines for one failing try,
from run 17 of the workflow:

```text
[eBPF exec event] type: 1, ppid: <pid>, pid: <pid>, uid: 0, /tmp/probe/parent -> [/tmp/probe/child 18080]
✘ /tmp/probe/parent -> <port>:<address> => <address>:18080, mark: 0 (10-reject-parent)
```

The verdict for the try after the sleeping programs had ended names the child and the allow rule:
`✔ /tmp/probe/child -> <port>:<address> => <address>:18080, mark: 0 (20-allow-child)`.

The form's first instruction asks for `opensnitchd -check-requirements`.
Run as root on the clean rented machine with the daemon built from `a1353848` and kernel `7.0.0-28-generic`,
its output,
with the colour codes off,
is:

```text
	Checking system requirements for kernel version 7.0.0-28-generic
------------------------------------------------------------------------------

	Checking => CONFIG_KPROBES=y
	Checking => CONFIG_KPROBES_ON_FTRACE=y
	Checking => CONFIG_HAVE_KPROBES=y
	Checking => CONFIG_HAVE_KPROBES_ON_FTRACE=y
	Checking => CONFIG_KPROBE_EVENTS=y

	* kprobes	 ✔

	Checking => CONFIG_UPROBES=y
	Checking => CONFIG_UPROBE_EVENTS=y

	* uprobes	 ✔

	Checking => CONFIG_FTRACE=y

	* ftrace	 ✔

	Checking => CONFIG_HAVE_SYSCALL_TRACEPOINTS=y
	Checking => CONFIG_FTRACE_SYSCALLS=y
	Checking => CONFIG_TRACING=[my]
	Checking => CONFIG_EVENT_TRACING=[my]

	* syscalls	 ✔

	Checking => CONFIG_NETFILTER_NETLINK_QUEUE=[my]
	Checking => CONFIG_NFT_QUEUE=[my]
	Checking => CONFIG_NETFILTER_XT_TARGET_NFQUEUE=[my]

	* nfqueue	 ✔

	Checking => CONFIG_NETFILTER_NETLINK=[my]
	Checking => CONFIG_NETFILTER_NETLINK_QUEUE=[my]
	Checking => CONFIG_NETFILTER_NETLINK_ACCT=[my]
	Checking => CONFIG_PROC_EVENTS=[my]

	* netlink	 ✔

	Checking => CONFIG_INET_DIAG=[my]
	Checking => CONFIG_INET_TCP_DIAG=[my]
	Checking => CONFIG_INET_UDP_DIAG=[my]
	Checking => CONFIG_INET_DIAG_DESTROY=[my]

	* net diagnostics	 ✔

	* tracefs mount	 ✔
```

### Expected behavior (optional):

When the table is full,
a new program should evict an entry rather than have its insert refused,
so the exec event is sent after the new image is in place.
The failed-insert branch is unchanged:
the mended change uses `BPF_MAP_TYPE_LRU_HASH` keyed by the process id alone,
which stops refusals and makes the insert and exit tracepoint agree;
it does not mend the failed-`execve` path.
An entry should leave,
and its exit event be sent,
only when its program's last thread ends,
whatever thread called `execve`.

### Screenshots:

None:
the fault is read from the daemon's own log lines above.

### Additional context:

The reproduction is [Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction](https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction),
and the patch the `patched` job applies to the release's file is [patches/on-v1.8.0.patch](https://raw.githubusercontent.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/6cacdc920e6e92b7a29708117e7ef614cc2d436f/patches/on-v1.8.0.patch#:~:text=ends_thread_group).
Runs 1 to 30 of its workflow,
on `v1.7.2`,
`v1.8.0` and `master` at `a1353848`,
used the earlier two-change patch;
runs 31 and 32,
both on `v1.8.0`,
are the runs with the mended patches:
run 31 ([50544995474](https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/50544995474)) ran commit `6cacdc920e6e92b7a29708117e7ef614cc2d436f`,
and run 32 ([50549518546](https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/50549518546)) ran commit `ea06b7894c2a3ad3f2482644507b7b8d697ce240`,
whose only change from `6cacdc9` is the README;
in both runs the `stock` job misjudged the child on 10 of 10 full-table tries at 1024 entries and failed on the asserting step,
and the `patched` job misjudged it on 0 of 10 and passed (793 entries in run 31,
618 in run 32);
what each of the earlier runs shows is under "To Reproduce".
On 2026-12-19 commit `6cacdc920e6e92b7a29708117e7ef614cc2d436f` of the public repository replaced both patch files with the mended patches and updated the README to say which patch each line carries;
the file links to the public repository in this issue are pinned to that commit,
which run 31 ran,
and the code is unchanged in `ea06b78`,
which run 32 ran.
The mended patch is the file `patches/on-v1.8.0.patch` there,
and the README says which patch each line carries.

Fork is not intercepted,
so a child before its `exec` is read from `/proc` ([opensnitch#736, comment 1241210645](https://github.com/evilsocket/opensnitch/issues/736#issuecomment-1241210645));
this report is about the exec event being received and then stored under the parent's image.
A related thread is open:
[opensnitch#1526, Incorrect process detected](https://github.com/evilsocket/opensnitch/issues/1526),
which holds reports of several different mismatches between a path and a command line,
and whether it is this fault is not shown there.

The mended change I tested keys the table with the process id alone,
so that the insert and the exit tracepoint agree,
lets the table evict rather than refuse a new program,
and sends the exit event and deletes the entry only when the exiting task is its thread group's last:

```c
struct {
    __uint(type, BPF_MAP_TYPE_LRU_HASH);
    ...
} execMap SEC(".maps");

static __always_inline u64 exec_key(void)
{
    return bpf_get_current_pid_tgid() >> 32;
}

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

with `exec_key()` used in `__handle_exit_execve`,
in `tracepoint__sched_sched_process_exit`,
in `tracepoint__syscalls_sys_enter_execve` and in `tracepoint__syscalls_sys_enter_execveat`,
and `if (!ends_thread_group(ctx)) { return 0; }` in the exit handler after the `execMap` lookup and its `NULL` check,
before the heapstore lookup,
exit event and delete.
`sched_process_exit` fires for every task that ends ([`do_exit()`, lines 917 to 941](https://github.com/torvalds/linux/blob/v6.16/kernel/exit.c#L917-L941)),
which is why the old key change could delete a live process's entry at a thread's exit;
the mended condition answers that with the tracepoint's `group_dead` from `6.16` on ([`sched_process_exit` in v6.16, lines 335 to 359](https://github.com/torvalds/linux/blob/v6.16/include/trace/events/sched.h#L335-L359),
absent in [v6.15, lines 331 to 333](https://github.com/torvalds/linux/blob/v6.15/include/trace/events/sched.h#L331-L333)) and with `signal->live` being zero before it,
which `do_exit()` decrements before the tracepoint fires ([lines 917 to 941](https://github.com/torvalds/linux/blob/v6.16/kernel/exit.c#L917-L941)).

Measured on rented machines on 2026-12-01,
one try per shape and arm,
on `master` at `a1353848` and on `v1.8.0`:

- a thread that is not the leader ending while its process lives:
  the mended patch kept the entry until the process ended;
  the earlier patch deleted it at the thread's end and logged an exit event for the live process;
- the leader ending first with `pthread_exit` while another thread runs on:
  the mended patch kept the entry until the process ended,
  where the stock file and the earlier patch dropped it at the leader's end;
- a single-threaded process ending:
  every arm removed the entry at the process's end;
- a thread that is not the leader calling `execve`:
  under the mended patch the daemon received the exec event naming the program the thread became and the connection was allowed;
  under the earlier patch the event was lost and the connection failed with `errno 103`.

The public reproduction's own steps at `v1.8.0` misjudged the child on 10 of 10 tries with the stock file and on 0 of 10 with the mended file.
The mended file built in 63 of the 72 cells of upstream's build matrix over three refs,
three variants and eight processor cells:
the nine `loongarch64` cells did not build (exit 2,
in the kernel tree's own header,
for stock and mended alike),
and the nine `i386` cells built against a 32-bit tree (exit 0,
two warnings),
not against a tree configured with the 64-bit default.
No cell failed for the mended file and not for stock,
and every building cell also compiled the tracepoint form.
Only the tracepoint form was loaded,
because every machine of the measurement ran a kernel from `6.16` on;
the task-side form was compiled and never run.
What the mended change gives up:
entries are evicted by least recent use,
so a live program's entry can be evicted;
an evicted program's exit event never arrives,
and the daemon keeps its process id until it is both 20 seconds old and no longer alive,
about 30 seconds after the program ends;
a program whose entry was evicted is attributed by reading `/proc/<pid>/exe` at its connection,
which is right only for a program that has not exec'd again;
and the condition adds a compile-time version test,
one struct declaration and two forms to keep in step.
It does not mend the failed-`execve` path.
The change is measured on x86_64 only.

AI assistance:
An AI agent (`Pi` rounds) wrote this report,
traced the source,
prototyped the patch,
prepared the public reproduction,
and ran and collected the measurements on rented machines and the public workflow's GitHub-hosted runners;
the same AI rounds read the upstream source and checked the selection links against the pinned commits in `agent-browser`.
A second AI reviewer (a Sonnet gate read) checked the draft and its links on 2026-12-19.
No human independently re-ran the measurements.
The `Aquaticat` account owner authorized filing this issue and the pull request.
On 2026-12-19 the Linux 6.0 headers were prepared in an Ubuntu 26.04 container and the patch was then built in a throwaway folder against them,
compiling the pre-6.16 form;
it was also built in a throwaway folder against kernel 7.3.9 headers,
compiling the tracepoint form.
The stock file built in the 7.3.9 configuration.
The form for kernels before 6.16 was compiled and never run.

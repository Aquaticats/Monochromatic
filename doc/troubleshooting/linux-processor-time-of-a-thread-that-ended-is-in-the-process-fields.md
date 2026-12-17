# Linux 7.3.6 counts an ended thread's processor time in the process's own `/proc` fields, so a sum over the threads a moment has falls

Note 2026-12-16T23:25:58-05:00:
`package/git-policy/cli/src/native/binary/binary_support_process_cpu_counters.rs` is now `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support_process_cpu_counters.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `c1a4756ef4`.
`package/git-policy/cli/src/native/binary/binary_support_process_cpu_counters_tests.rs` is now `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support_process_cpu_counters_tests.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `c1a4756ef4`.

## Symptom

A reader that answers "how much processor time has this process used" by adding up
`utime` plus `stime` from one `/proc/<pid>/task/<tid>/stat` per thread answers less the second time
when a thread ended between the two readings.
Two such readings subtracted then run backwards:
a debug build panics at the subtraction and a release build reads a count of about 1.8e17 ticks.

The two-line program in "Verification" prints,
at readings of two ticks and then none:

```text
thread 'main' (724907) panicked at two-readings.rs:10:21:
attempt to subtract with overflow
```

and,
with overflow checks off,
`used=184467440737095520`.

## Root cause

The kernel keeps two different processor-time answers,
and only one of them is the process's.

`/proc/<pid>/stat` reaches `proc_tgid_stat`,
which asks for the whole thread group
([`fs/proc/array.c:677-681`](https://github.com/torvalds/linux/blob/c03c1a14507dfaf8b856c2608f9ac216021fc222/fs/proc/array.c#L677-L681:~:text=proc_tgid_stat)):

```c
/* fs/proc/array.c:677-681 at v7.3 (commit c03c1a14507d) */
int proc_tgid_stat(struct seq_file *m, struct pid_namespace *ns,
			struct pid *pid, struct task_struct *task)
{
	return do_task_stat(m, ns, pid, task, 1);
}
```

`/proc/<pid>/task/<tid>/stat` reaches `proc_tid_stat`,
the same function with `whole` false
([`fs/proc/array.c:671-675`](https://github.com/torvalds/linux/blob/c03c1a14507dfaf8b856c2608f9ac216021fc222/fs/proc/array.c#L671-L675:~:text=proc_tid_stat)):

```c
/* fs/proc/array.c:671-675 at v7.3 */
int proc_tid_stat(struct seq_file *m, struct pid_namespace *ns,
			struct pid *pid, struct task_struct *task)
{
	return do_task_stat(m, ns, pid, task, 0);
}
```

`whole` decides which of two accounting functions fills the two numbers the file prints
([`fs/proc/array.c:570-574`](https://github.com/torvalds/linux/blob/c03c1a14507dfaf8b856c2608f9ac216021fc222/fs/proc/array.c#L570-L574:~:text=thread_group_cputime_adjusted),
printed at [`fs/proc/array.c:603-604`](https://github.com/torvalds/linux/blob/c03c1a14507dfaf8b856c2608f9ac216021fc222/fs/proc/array.c#L603-L604:~:text=nsec_to_clock_t%28utime%29):

```c
/* fs/proc/array.c:570-574 at v7.3 */
	if (whole) {
		thread_group_cputime_adjusted(task, &utime, &stime);
	} else {
		task_cputime_adjusted(task, &utime, &stime);
```

`thread_group_cputime` answers the process's own counters plus every live thread's
([`kernel/sched/cputime.c:348-355`](https://github.com/torvalds/linux/blob/c03c1a14507dfaf8b856c2608f9ac216021fc222/kernel/sched/cputime.c#L348-L355:~:text=times-%3Eutime%20%3D%20sig-%3Eutime)):

```c
/* kernel/sched/cputime.c:348-355 at v7.3 */
		times->utime = sig->utime;
		times->stime = sig->stime;
		times->sum_exec_runtime = sig->sum_sched_runtime;

		__for_each_thread(sig, t) {
			task_cputime(t, &utime, &stime);
			times->utime += utime;
			times->stime += stime;
```

and `sig->utime` and `sig->stime` hold every thread that already ended,
because `__exit_signal` folds the dying thread's own counters into them as it leaves
([`kernel/exit.c:197-200`](https://github.com/torvalds/linux/blob/c03c1a14507dfaf8b856c2608f9ac216021fc222/kernel/exit.c#L197-L200:~:text=sig-%3Eutime%20%2B%3D%20utime);
the same two additions stand at `:189-190` of v6.12,
where issue 6333 read them):

```c
/* kernel/exit.c:191-200 at v7.3 */
	/*
	 * Accumulate here the counters for all threads as they die. We could
	 * skip the group leader because it is the last user of signal_struct,
	 * but we want to avoid the race with thread_group_cputime() which can
	 * see the empty ->thread_head list.
	 */
	task_cputime(tsk, &utime, &stime);
	write_seqlock(&sig->stats_lock);
	sig->utime += utime;
	sig->stime += stime;
```

The fold,
the removal of the task from the group's live list,
and a reader's pass over that list all take `sig->stats_lock`,
so the time is in exactly one of the two addends at every moment:
the comment above says in so many words that the leader's own counters are folded rather than skipped
to avoid "the race with thread_group_cputime() which can see the empty ->thread_head list".

What a reader of one task's file gets is that task's own counters
(`task_cputime_adjusted`,
`kernel/sched/cputime.c:811-820`),
and once the kernel has detached the task the file answers nothing at all
([`__unhash_process`, `kernel/exit.c:211`](https://github.com/torvalds/linux/blob/c03c1a14507dfaf8b856c2608f9ac216021fc222/kernel/exit.c#L211:~:text=__unhash_process)).

The process-wide pair cannot fall while the process lives,
because the kernel adjusts it against the
scheduler's runtime for the group and promises monotonicity in the very code that adjusts it
([`kernel/sched/cputime.c:732-737`](https://github.com/torvalds/linux/blob/c03c1a14507dfaf8b856c2608f9ac216021fc222/kernel/sched/cputime.c#L732-L737:~:text=stime%20%2B%20utime%20%3D%3D%20rtime)):

```c
/* kernel/sched/cputime.c:732-737 at v7.3 */
 * This code provides the following guarantees:
 *
 *   stime + utime == rtime
 *   stime_i+1 >= stime_i, utime_i+1 >= utime_i
 *
 * Assuming that rtime_i+1 >= rtime_i.
```

The pair is remembered per process (`prev_cputime`) and an answer that would go backwards is replaced by the
previous one (`:790-801`),
and a runtime that arrived out of order answers the previous pair rather than a smaller one (`:749-758`,
`if (prev->stime + prev->utime >= rtime) goto out;`).
This host's build takes that arm:
its configuration sets `CONFIG_VIRT_CPU_ACCOUNTING_GEN=y`
and no `CONFIG_VIRT_CPU_ACCOUNTING_NATIVE`
(`/usr/lib/modules/7.3.6-3-cachyos/build/.config` lines 164 and 165),
so `thread_group_cputime_adjusted` is the one at `:823-829` that calls `cputime_adjust`.

An earlier note in this repository said `/proc/<pid>/stat` "is the main thread's alone".
That reading was wrong,
which is what drew a service's processor time into a sum over task files in the first place:
`/proc/<pid>/stat` is the whole group,
and `/proc/<pid>/task/<pid>/stat` is the one thread.

## Verification

Version under test:
`uname -r` answers `7.3.6-3-cachyos` on this workstation,
whose series is v7.3,
the tag object `091b06388b117fefdcb63336ac09956a4914b961` peeling to commit `c03c1a14507dfaf8b856c2608f9ac216021fc222`.
The source lines in section `Verification` were read at that commit,
and the same lines were read once at v6.12
(`adc218676eef`) to check that the fold is not new.
The `USER_HZ` this kernel counts in is what `getconf CLK_TCK` answers,
`100`,
so one tick is ten milliseconds.

Harness 1,
the repository's own plant
(`package/git-policy/cli/src/native/binary/binary_support_process_cpu_counters_tests.rs`),
run in a process whose threads are its own:

```sh
# package/git-policy/cli: the plant that shows the fall of the sum over the threads a listing names
mise run //package/git-policy/cli:native:test:binary:host -- process_cpu_counters
```

The helper half starts a thread that spends two clock ticks of its own and then waits.
The control holds one listing of that process while the thread waits,
reads the sum over the listing and the process-wide pair,
lets the thread end,
waits for the kernel to release the thread's own file,
and reads again.
It prints the four numbers it judged,
and one run of it answered:

```text
# the plant's own line, printed by the control
the thread that ended spent 2 ticks; the sum over the held listing 2 then 0; the process-wide number 2 then 2
```

Catalog that fails,
the sum over the held listing:

- before:
  `2` ticks,
  which is the thread that ended and nothing its leader spent
- after the thread's file is released:
  `0` ticks
- the fall is the ticks of the thread that ended,
  and the reader that answered this sum answered less the second time

Catalog that holds,
the process-wide pair:

- before:
  `2` ticks
- after:
  `2` ticks,
  because the kernel put the thread's own two ticks into the process's fields as it left
- a reading that fell was never observed on this arm:
  the control asserts `after >= before` and it passed in every run of the round,
  a run of this branch before the merge and another after it

Harness 2,
the subtraction itself,
which is where a `u64` that ran backwards panicked
(`rustc` from the toolchain this repository pins,
at readings of two ticks and then none):

```sh
# two-readings.rs: the two lines of the idle-service control before this round, readings taken from the argument
rustc --edition 2021 --out-dir . two-readings.rs && ./two-readings 2 0
rustc --edition 2021 -O -C debug-assertions=off --out-dir . two-readings.rs && ./two-readings 2 0
```

The first prints `attempt to subtract with overflow` and exits `101`;
the second prints `used=184467440737095520`,
which is the huge count the issue named.

A reader that must not fall uses the process-wide pair and one read of one file
(`package/git-policy/cli/src/native/binary/binary_support_process_cpu_counters.rs`,
`cpu_ticks`),
and the idle-service control subtracts two readings of it with `saturating_sub`,
beside a message that names both
(`binary_a_record_nothing_announced_is_found_tests.rs`,
`an_idle_service_runs_no_work`).

## Verified workarounds

Read the process's own file and nothing per thread.
It costs one `open`,
one `read` and one `parse` instead of a directory listing and one read per thread,
and it is what `/proc/<pid>/stat` already answers for the whole group.

- Tradeoff:
  the answer is one total for the group,
  so it cannot say which thread spent the time.
  A caller that needs one thread's time reads that thread's own file and accepts that the file stops answering
  when the thread is released.
- Tradeoff:
  the pair is the process's own time and no child's,
  so a wrapper that waits for Git does not see Git's processor time in it.
  `cutime` and `cstime`,
  the fourteenth and fifteenth fields,
  are the children a process has waited for,
  and they can be added where a tree's total is wanted.
- Tradeoff:
  `nsec_to_clock_t` divides by `USER_HZ`,
  so nothing under one tick is in the answer:
  two readings less than ten milliseconds apart on this host can be equal.

## What does not work

- Summing one task file per thread that the listing names.
  The listing is one moment and the reads are another,
  and the kernel keeps the ended thread's time in the group's fields,
  so the sum loses it.
  This is the defect.
- Reading a task's file again when it fails,
  or treating a failure as zero ticks.
  A released task's entry is gone for good (`release_task` detaches the pid;
  `proc_flush_pid` drops the cached entries after it),
  so no retry finds the time:
  it is in the process's own file and nowhere else.
- Verifying the join before reading the task file.
  `mm_release` clears the child tid and wakes the futex inside the thread's own exit
  (`kernel/fork.c:1617-1627` at v6.12,
  `:1490-1497` at v7.3),
  while the entry stops answering later in `release_task`,
  so a joined thread's file can still be readable;
  and two tasks never have that order at all,
  a thread-group leader whose group still has a thread,
  and a traced task.
- Capping the subtraction with `saturating_sub` alone.
  It turns a broken reader into "no time spent",
  which is the same answer a healthy one gives for an idle process,
  so a control that only capped its subtraction would pass while the reader fell.
  The cap belongs beside a message that names both readings.

## Upstream filing artifact

Nothing to add upstream.
`proc_pid_stat(5)` says of field 14,
`utime`:
"Amount of time that this process has been scheduled in user mode,
measured in clock ticks (divide by `sysconf(_SC_CLK_TCK)`)",
and `proc_pid_task(5)` calls the files under `task/<tid>/` "thread information",
one subdirectory "for each thread in the process".
The fold at thread exit is deliberate,
and the comment in `__exit_signal` names the race it avoids;
a sum over one task file per thread is a reader's mistake,
and no kernel change would make it right.
The one kernel behaviour that surprised this repository,
that a joined thread's `/proc` entry can answer a moment longer,
is documented by `CLONE_CHILD_CLEARTID` in `clone(2)`,
which is why the plant here waits for the file to go instead of assuming it has.

# Linux 7.3 prints `clocksource: Watchdog remote CPU 2 read timed out` once per boot when a CPU misses the clocksource watchdog's 50 microsecond handshake

Unapproved and non-final.
Written 2026-12-15 by the Claude Code session the owner had trace the line
("Trace it (Recommended)",
quoted in
[the decision record of the day](../decision/owner-answers-of-2026-12-15-the-backup-client-dead-issues-the-documentation-pass-the-watcher-fix-and-a-cpu-sign.md)),
from the trace a Pi run on the project's writer made:
[the research note](../research/the-clocksource-watchdog-line-for-cpu-2-traced-2026-12-15.md).
The session read the three source passages quoted here itself,
through GitHub's API and in a browser,
and took the rest from the note,
which nobody has checked.

## Symptom

The kernel's log holds one line,
at most once in a boot:

```text
# kernel ring buffer of this workstation, 6743.67 s after the boot of 2026-12-15 began (08:53:48-05:00)
clocksource: Watchdog remote CPU 2 read timed out
```

This workstation has shown it twice,
both times for CPU 2,
both times while builds and tests ran:
at 2026-11-29T06:01:25-05:00 on kernel `7.3.6-3-cachyos`,
and at 2026-12-15T08:53:48-05:00 on `7.3.8-1-cachyos`.
No error counter moved either time,
and the clocksource stayed `tsc`.
The hardware watcher records the line as a symptom of kind `stall`
(`package/hardware-error/watch/src/classify.ts`).

## Root cause

The passages are from upstream tag `v7.3.8`,
commit `5c986616994475d0e5f56f22dfddd2fadcd2c07b`.
The CachyOS patch sets were not read,
so they are unverified against the kernel this workstation runs.

Every 500 ms a timer on the boot CPU checks the TSC against a reference clocksource,
then picks the next online CPU in turn and runs a short handshake of TSC reads with it through an asynchronous function call.
With 32 CPUs,
each remote CPU is asked about every 16 seconds.
The boot CPU waits for the whole handshake no longer than this
([`clocksource.c` line 134][budget]):

```c
// kernel/time/clocksource.c:134
#define WATCHDOG_DEFAULT_TIMEOUT_NS	(50U * NSEC_PER_USEC)
```

That is 50 microseconds,
on a machine with one NUMA node.
When the remote CPU has not handed the sequence over in that time,
or an earlier call to that CPU is still in flight,
the result is a timeout,
and the kernel prints the line
([lines 587 to 590][print]):

```c
// kernel/time/clocksource.c:587-590
static void watchdog_handle_remote_timeout(struct clocksource *cs)
{
	pr_info_once("Watchdog remote CPU %u read timed out\n", watchdog_data.curr_cpu);
}
```

`pr_info_once` makes it an info-level line that is printed for the first timeout of a boot and never again,
whichever CPU a later timeout names.
Its caller then does nothing more
([lines 630 to 633][again]):

```c
// kernel/time/clocksource.c:630-633
	case WD_CPU_TIMEOUT:
		/* Remote check timed out. Try again next cycle. */
		watchdog_handle_remote_timeout(cs);
		return;
```

So the clocksource is not marked unstable and nothing is switched.
The line says one thing:
once in that boot,
a CPU answered a call from the boot CPU later than 50 microseconds.
It does not say which of the three paths set the timeout,
and it does not say why the CPU was late.

An earlier reading in this repository was wrong.
The watcher's reason for this line read "a core that stopped making progress for that long",
which a reader takes for a stopped core;
the length in question is 50 microseconds,
and the reason now says so.

### Why the kernel logs it at info level

Asked by the owner on 2026-12-15:
"Find out why it's info instead of something worse or less worse."

Not higher,
because the outcome changes nothing:
the branch returns without marking the clocksource unstable,
and the next watchdog pass tries again.
The commit that wrote the check says of the late answer that it is
["not affecting correctness"](https://github.com/gregkh/linux/commit/763aacf86f1baefb134c70813aa8c72d1675d738#:~:text=not%20affecting%20correctness).
The watchdog keeps `pr_warn` for a measured skew,
which does mark the clocksource unstable.

Not lower,
by the author's own provisional choice.
Thomas Gleixner wrote during review on 2026-02-23:
"I left the print at INFO level for now.
We can either change it to pr_info_once() or to debug as you said."
([message](https://lore-kernel.gnuweeb.org/all/87ms0zva5i.ffs@tglx/)).
A tester with 1920 threads had reported excessive logging,
and the final commit took `pr_info_once()`.
No message found says why debug was passed over;
the research note's reason,
that a debug line can be compiled out and would then leave no record at all,
is an inference.

The mails and the history are in
[the note on the log level](../research/why-the-clocksource-remote-timeout-line-is-logged-at-info-level-2026-12-15.md).

### What others report, with Curve Optimizer and PBO

Asked by the owner the same day.
No source found ties this line to Curve Optimizer or Precision Boost Overdrive.
Other Ryzen owners report the same line without naming either.
Answering one report of repeated timeouts on 2026-10-25,
Gleixner wrote
["Nothing to worry about"](https://lists.openwall.net/linux-kernel/2026/10/25/979#:~:text=Nothing%20to%20worry%20about).
An unstable per-core offset is reported to show itself otherwise:
machine-check lines,
segmentation faults,
crashes or hangs.
The watcher's records hold no machine-check line and no changed `MCE`,
`THR` or `DFR` count near either occurrence here.
The journal was incomplete at both moments,
so that absence is weaker than it looks.
The sources are in
[the note on what others report](../research/what-others-report-about-the-clocksource-watchdog-line-with-curve-optimizer-and-pbo-2026-12-15.md).

## Verification

- The kernel:
  `uname --kernel-release` answered `7.3.8-1-cachyos` on 2026-12-15.
- The three passages:
  read on 2026-12-15 from `gregkh/linux` at the commit named,
  through `gh api repos/gregkh/linux/contents/kernel/time/clocksource.c` and on the page the links open.
- This workstation:
  one NUMA node,
  so the default budget applies;
  32 CPUs online;
  CPU 2 is core 2,
  and its sibling thread is CPU 18;
  the clocksource is `tsc`.
- The two occurrences and every record around them:
  the research note,
  sections "What the machine was doing at 2026-11-29T06:01:25-05:00" and
  "What the machine was doing at 2026-12-15T08:53:48-05:00".
- The boots without the line:
  the watcher's log holds no such record for the three boots between 2026-12-03 and 2026-12-15.

No harness provokes the line.
Making a CPU answer late on purpose means loading the machine,
which this project forbids on the host.

## Verified workarounds

None is needed for the line itself:
the kernel tries the check again at its next turn.

The watcher keeps counting the line as a symptom,
with a reason that names the 50 microseconds and the info level,
so that a reader can weigh it.

`tsc=nowatchdog` on the kernel's command line would stop the line by turning the clocksource watchdog off.
It was not tried,
and it removes a check for nothing gained.

## What does not work

- Reading the line as a core that stopped.
  A stop of a minute or more would also have left an RCU stall line,
  and the kernel buffer that still held this line held none.
- Looking for the line of 2026-12-15 in the journal.
  journald stored no system entry that morning
  ([the journald record](journald-stores-no-system-journal-entry-after-an-unclean-shutdown-until-rotated.md)),
  so only the kernel's buffer held it,
  and the watcher read that buffer only at its start
  (issue 6970).
- Reading the kernel's buffer as the account:
  `dmesg` answers `Operation not permitted`,
  because `dmesg_restrict` is 1.

## Upstream filing decision

Nothing is filed and no draft is kept.
The first of the six constraints already fails:
the line is not a fault of the kernel.
It is an info-level report that works as its source reads,
and the 50 microsecond budget is the kernel's own choice.
The other five constraints were not reached,
and no tracker was searched.

## What stays open

- Why CPU 2 both times.
  Were each of the 31 remote CPUs as likely as any other to be the first to miss in a boot,
  two boots naming the same one would be a chance of 1 in 31.
  The records cannot say whether CPU 2 answers late more often than the others,
  because the kernel prints only the first miss of a boot.
- What made CPU 2 late.
  The records fit a call answered late under load,
  a stretch with interrupts off,
  firmware taking the core for a moment,
  and a write to the core's frequency ceiling:
  on 2026-12-15 the samples either side of the line read 84.1 and 84.9 degrees Celsius,
  at the temperature tool's threshold for a cut,
  and no record proves a cut was made.
  The research note's section "What reading at the next occurrence would tell them apart" lists what would separate them;
  the readings that need no root are now in place,
  since the journal stores again and the temperature tool logs what it holds and releases.

[budget]: https://github.com/gregkh/linux/blob/5c986616994475d0e5f56f22dfddd2fadcd2c07b/kernel/time/clocksource.c#L134
[print]: https://github.com/gregkh/linux/blob/5c986616994475d0e5f56f22dfddd2fadcd2c07b/kernel/time/clocksource.c#L587-L590
[again]: https://github.com/gregkh/linux/blob/5c986616994475d0e5f56f22dfddd2fadcd2c07b/kernel/time/clocksource.c#L630-L633

# Why the clocksource remote timeout line is logged at info level and once

This file is an unapproved and non-final report on why the kernel logs `clocksource: Watchdog remote CPU N read timed out` at info level,
once per boot,
and not at a level above or below it.
A Pi run on the project's writer wrote it on 2026-12-15,
and nobody has checked it.
It cites no owner acceptance.
It answers the owner's question of 2026-12-15,
"Find out why it's info instead of something worse or less worse",
from the rewrite commit's message,
the patch thread on `lore.kernel.org` (read through the public-inbox mirror `lore-kernel.gnuweeb.org` because `lore.kernel.org` answered a bot challenge),
the source at tag `v7.3.8` (commit `5c986616994475d0e5f56f22dfddd2fadcd2c07b`,
2026-12-06T00:19:17Z),
and the kernel's printk documentation at that tag.

## Answer

The line is an informational report that one remote CPU did not finish the clocksource watchdog's handshake within its budget,
and the kernel will try that CPU again on a later pass.
The rewrite's author,
Thomas Gleixner,
wrote that the latency behind such a timeout "is not affecting correctness.
It only affects the accuracy" (2026-03-17T09:01:54Z,
[commit `763aacf86f1b`](https://github.com/gregkh/linux/commit/763aacf86f1baefb134c70813aa8c72d1675d738#:~:text=not%20affecting%20correctness)),
and the code does not mark the clocksource unstable on this outcome ([`clocksource.c` lines 630 to 633](https://github.com/gregkh/linux/blob/5c986616994475d0e5f56f22dfddd2fadcd2c07b/kernel/time/clocksource.c#L630-L633)).
The author stated the level directly:
"I left the print at INFO level for now.
We can either change it to `pr_info_once()` or to debug as you said" (2026-02-23T14:53:29+01:00,
[message](https://lore-kernel.gnuweeb.org/all/87ms0zva5i.ffs@tglx/#:~:text=INFO%20level%20for%20now.%20We%20can%20either%20change%20it%20to%20pr_info_once%28%29%20or%20to)).
A tester,
Daniel J Blueman,
reported that on a 1920-thread machine most remote calls timed out at 50 microseconds,
"leading to excessive logging",
and proposed `pr_info_once()` "to avoid the spam" (2026-03-15T22:59:30+08:00,
[message](https://lore-kernel.gnuweeb.org/all/CAMVG2st0c7zoh-OYom_UwSA7WPDfRuM7f9gmt4pzU%3DAp1Bm9Rw@mail.gmail.com/#:~:text=leading%20to%20excessive%20logging)).
The final patch uses `pr_info_once` ([commit `763aacf86f1b`](https://github.com/gregkh/linux/blob/5c986616994475d0e5f56f22dfddd2fadcd2c07b/kernel/time/clocksource.c#L587-L590)).
No maintainer or reviewer gave a positive reason why INFO was kept rather than DEBUG,
or why one line was kept rather than none,
after the author offered both `pr_info_once()` and debug.
That part is inference in the section below.

## What the author and reviewers stated

### The rewrite commit

`gh api` on `torvalds/linux` and `gregkh/linux` confirms commit `763aacf86f1baefb134c70813aa8c72d1675d738`,
"clocksource:
Rewrite watchdog code completely",
author Thomas Gleixner,
authored 2026-03-17T09:01:54Z,
committed 2026-03-20T12:36:32Z ([commit page](https://github.com/gregkh/linux/commit/763aacf86f1baefb134c70813aa8c72d1675d738),
2026-03-20T12:36:32Z).

On what the remote check is for and what a slow answer means,
the message says the rewritten check compares the TSCs of other CPUs against the boot CPU in round-robin order,
and that this "can suffer from delayed reaction of the remote CPU to the SMP function call and the latency of the control variable cache line.
But this latency is not affecting correctness.
It only affects the accuracy" (2026-03-17T09:01:54Z,
[commit message](https://github.com/gregkh/linux/commit/763aacf86f1baefb134c70813aa8c72d1675d738#:~:text=delayed%20reaction%20of%20the%20remote%20CPU)).
It continues that low contention gives readout latency "in the low nanoseconds range" and detects slight skews,
while "under high contention this becomes obviously less accurate,
but still detects slow skews reliably as it solely relies on subsequent readouts being monotonically increasing.
It just can take slightly longer to detect the issue" (2026-03-17T09:01:54Z,
[commit message](https://github.com/gregkh/linux/commit/763aacf86f1baefb134c70813aa8c72d1675d738#:~:text=Under%20high%20contention)).

On false alarms,
the rewrite message does not use the words "false alarm";
it says earlier heuristics "degraded the accuracy of the watchdog to the point that it fails to detect actual TSC problems on older hardware which exposes slow inter CPU drifts due to firmware manipulating the TSC to hide SMI time" (2026-03-17T09:01:54Z,
[commit message](https://github.com/gregkh/linux/commit/763aacf86f1baefb134c70813aa8c72d1675d738#:~:text=fails%20to%20detect%20actual%20TSC%20problems)).
The older commits below name false positives explicitly,
and the reviewers in the thread call the new design less punishing.

### The patch thread and its versions

The series is `[patch 0/5] clocksource: Rewrite clocksource watchdog and related cleanups`,
posted 2026-01-24T00:17:46+01:00 (cover message `20260123230651.688818373@kernel.org`,
[cover](https://lore-kernel.gnuweeb.org/all/20260123230651.688818373@kernel.org/)).
Patch 5,
`[patch 5/5] clocksource: Rewrite watchdog code completely`,
is `20260123231521.926490888@kernel.org`,
posted 2026-01-24T00:18:01+01:00 ([message](https://lore-kernel.gnuweeb.org/all/20260123231521.926490888@kernel.org/)).
The thread contains the first version,
a working revision posted in reply on 2026-02-23,
and the updated version marked `V2: Make it more cache line friendly and tweak it further for insane big machines - Daniel`,
posted in reply on 2026-03-17 ([message `87h5qeomm5`](https://lore-kernel.gnuweeb.org/all/87h5qeomm5.ffs@tglx/)).
The final commit carries both the first patch's message ID and `87h5qeomm5.ffs@tglx` as `Link:` tags ([commit](https://github.com/gregkh/linux/commit/763aacf86f1baefb134c70813aa8c72d1675d738#:~:text=87h5qeomm5.ffs%40tglx)).

The first version printed the timeout at `pr_info`,
behind the shared five-second ratelimit,
through `watchdog_print_remote_timeout`:

```c
// 20260123231521.926490888@kernel.org, 2026-01-24T00:18:01+01:00
static void watchdog_print_remote_timeout(struct clocksource *cs)
{
	if (!__ratelimit(&ratelimit_state))
		return;
	pr_info("Watchdog remote CPU %u read timed out\n", watchdog_data.curr_cpu);
}
```

(2026-01-24T00:18:01+01:00,
[message](https://lore-kernel.gnuweeb.org/all/20260123231521.926490888@kernel.org/#:~:text=static%20void%20watchdog_print_remote_timeout)).

Daniel J Blueman reported the line from his 16-socket,
1920-thread machine on 2026-02-02T14:45:17+08:00,
with a log excerpt containing repeated lines such as `clocksource: Watchdog remote CPU 1807 read timed out` ([message](https://lore-kernel.gnuweeb.org/all/CAMVG2ssXZKmw-YTKB5%3DCvhEofKeyEfaBCDZbyzfUcm2%2BP5rQsQ@mail.gmail.com/#:~:text=Watchdog%20remote%20CPU%201807%20read%20timed%20out)).
He wrote that at 1920 threads the default timeout "triggers continuous warnings at idle",
whereas 1000 microseconds caused none under an eight-hour adverse workload,
and a 500 microsecond threshold caused a low rate of timeouts (2026-02-02T14:45:17+08:00,
[message](https://lore-kernel.gnuweeb.org/all/CAMVG2ssXZKmw-YTKB5%3DCvhEofKeyEfaBCDZbyzfUcm2%2BP5rQsQ@mail.gmail.com/#:~:text=continuous%20warnings%20at%20idle)).

On 2026-02-15T20:18:35+08:00,
Daniel wrote that on the 1920-thread setup 1000 microseconds was still needed for the earlier adverse workload,
with "some timeouts" still seen during parallel process teardowns,
and proposed to limit overhead by setting a shorter timeout,
avoiding retries,
and to "log timeouts at the debug level if at all",
because "the hardware thread may continue to be busy and will be rechecked later anyway" (2026-02-15T20:18:35+08:00,
[message](https://lore-kernel.gnuweeb.org/all/CAMVG2ssvadzUUoZw9xdYdZ4T5Sz%2BxdcQnXmU2NkR0N_yqieT%3Dw@mail.gmail.com/#:~:text=log%20timeouts%20at%20the%20debug)).

Thomas Gleixner replied on 2026-02-23T14:53:29+01:00 with a working patch and the quoted statement:
"I left the print at INFO level for now.
We can either change it to `pr_info_once()` or to debug as you said" (2026-02-23T14:53:29+01:00,
[message](https://lore-kernel.gnuweeb.org/all/87ms0zva5i.ffs@tglx/#:~:text=INFO%20level%20for%20now.%20We%20can%20either%20change%20it%20to%20pr_info_once%28%29%20or%20to)).
That working patch printed the line at `pr_info` only when a per-CPU counter of timeouts reached ten,
with the comment "Move on after ten retries" (2026-02-23T14:53:29+01:00,
[message](https://lore-kernel.gnuweeb.org/all/87ms0zva5i.ffs@tglx/#:~:text=Move%20on%20after%20ten%20retries)).

Jiri Wiesner reviewed the design on 2026-02-25T19:13:22+01:00:
"I like that the new clocksource watchdog is far less punishing.
A clocksource may be marked unstable only when the readout latency is below 50 us (and there is time skew or unsynchronized CPU sockets).
There is no need for skipping watchdog checks to mitigate the clocksource being marked unstable on account of quite possibly unrelated readout latency,
SMIs or vCPU preemption" (2026-02-25T19:13:22+01:00,
[message](https://lore-kernel.gnuweeb.org/all/aZ87wpdHJ5vajYoL@incl/#:~:text=far%20less%20punishing),
[also](https://lore-kernel.gnuweeb.org/all/aZ87wpdHJ5vajYoL@incl/#:~:text=no%20need%20for%20skipping%20watchdog%20checks)).
Thomas answered on 2026-03-08T11:05:31+01:00:
"That was the design goal of that rewrite.
Glad you like it" (2026-03-08T11:05:31+01:00,
[message](https://lore-kernel.gnuweeb.org/all/87y0k21vro.ffs@tglx/#:~:text=That%20was%20the%20design%20goal%20of%20that%20rewrite)).

On 2026-03-09T16:43:17+01:00,
Borislav Petkov wrote that testing looked good on one machine and gave `Tested-by`,
saying "let's queue it now so that it can get wider testing" (2026-03-09T16:43:17+01:00,
[message](https://lore-kernel.gnuweeb.org/all/20260309154317.GPaa7qlRzYcQY1dBU3@fat_crate.local/#:~:text=Testing%20looks%20good%20too%20on%20one%20machine)).

On 2026-03-15T22:59:30+08:00,
Daniel reported that on the 1920-thread setup most remote calls still ended up timing out at 50 microseconds,
"leading to excessive logging",
and wrote:
"`pr_info_once()` would be a good approach to avoid the spam,
however I still feel we should use a higher (250-500us?)
timeout to keep the mechanism effective" (2026-03-15T22:59:30+08:00,
[message](https://lore-kernel.gnuweeb.org/all/CAMVG2st0c7zoh-OYom_UwSA7WPDfRuM7f9gmt4pzU%3DAp1Bm9Rw@mail.gmail.com/#:~:text=pr_info_once%28%29%20would%20be%20a%20good%20approach)).
He also expected retries to keep timing out and preferred to walk CPUs in socket order,
and later signed off `Reviewed-by` and `Tested-by` after testing the NUMA timeout change,
reporting "no regressions on 16 sockets/1920 threads" during idle and a two-hour adverse workload (2026-03-18T22:10:51+08:00,
[message](https://lore-kernel.gnuweeb.org/all/CAMVG2stkXYJqrcaYpiPu0No%3DrTo8W%2BMxZZNZp6wjBE3sEphR8A@mail.gmail.com/#:~:text=presented%20no%20regressions%20on%2016%20sockets);
[sign-off 2026-03-20T10:21:49+08:00](https://lore-kernel.gnuweeb.org/all/CAMVG2suiGVveCbg%3D0w2c2FnP4QuA97%3DZa70XuKQAXotsyYfkSQ@mail.gmail.com/)).

Thomas replied on 2026-03-17T10:01:54+01:00:
"Right.
So I ditched the immediate retry and replaced the hard coded timeout with a runtime calculated one when NUMA is enabled",
and posted the updated patch with `pr_info_once` (2026-03-17T10:01:54+01:00,
[message](https://lore-kernel.gnuweeb.org/all/87h5qeomm5.ffs@tglx/#:~:text=I%20ditched%20the%20immediate%20retry);
[updated code](https://lore-kernel.gnuweeb.org/all/87h5qeomm5.ffs@tglx/#:~:text=pr_info_once%28%22Watchdog%20remote%20CPU)).
No message in the thread states why INFO was preferred to DEBUG after Thomas's "for now" message,
and no message proposes NOTICE.

### A later patch outside the `v7.3.8` tag

A later patch,
`clocksource: Use the clocksource under test for the skew check timeout`,
posted 2026-11-13T23:12:13-05:00 and marked `Suggested-by: Thomas Gleixner`,
keeps the single timeout at `pr_info_once` in a renamed `watchdog_print_remote_timeout`,
and adds a separate `WD_CPU_STALLED` result with `pr_warn("Watchdog remote CPU %u stalled\n", ...)` and an unstable marking (2026-11-13T23:12:13-05:00,
[message](https://lore-kernel.gnuweeb.org/all/20261113-clocksource-skew-timeout-v2-1-9361d9a18262@columbia.edu/#:~:text=report%20it%20as%20stalled)).
Its message says:
"when the remote CPU still hasn't answered by the next watchdog round,
report it as stalled and mark the clocksource unstable instead of retrying forever" (2026-11-13T23:12:13-05:00,
[message](https://lore-kernel.gnuweeb.org/all/20261113-clocksource-skew-timeout-v2-1-9361d9a18262@columbia.edu/#:~:text=report%20it%20as%20stalled)).
The `v7.3.8` source does not contain `WD_CPU_STALLED`,
so this report's code reading stays on `v7.3.8`.

## What the code shows: before the rewrite

At commit `1432f9d4e8aa2d7585b678bdd0b740597af00d6e`,
the parent of `763aacf86f1b`,
the per-CPU read-back check was `cs_watchdog_read`,
and the only per-CPU verification was a diagnostic run after a clocksource was already marked unstable.

### Read-back check in `cs_watchdog_read`

The check retried the reference read.
If it recovered after more than a single retry,
it printed a warning and kept the clocksource:
`pr_warn("timekeeping watchdog on CPU%d: %s retried %d times before success\n", ...)` ([parent file lines 269 to 276](https://github.com/gregkh/linux/blob/1432f9d4e8aa2d7585b678bdd0b740597af00d6e/kernel/time/clocksource.c#L269-L276)).

If the retries ran out with an excessive read-back delay,
it printed `pr_warn("timekeeping watchdog on CPU%d: wd-%s-wd excessive read-back delay of %lldns vs. limit of %ldns, wd-wd read-back delay only %lldns, attempt %d, marking %s unstable\n", ...)`,
returned `WD_READ_UNSTABLE`,
and the caller called `__clocksource_unstable(cs)`,
marking the clocksource unstable ([lines 292 to 294](https://github.com/gregkh/linux/blob/1432f9d4e8aa2d7585b678bdd0b740597af00d6e/kernel/time/clocksource.c#L292-L294);
[caller lines 451 to 455](https://github.com/gregkh/linux/blob/1432f9d4e8aa2d7585b678bdd0b740597af00d6e/kernel/time/clocksource.c#L451-L455)).

If the consecutive watchdog read delay was too large,
meaning the system was busy,
it printed two `pr_info` lines:

```c
// 1432f9d4e8aa2d7585b678bdd0b740597af00d6e, kernel/time/clocksource.c:297-299
pr_info("timekeeping watchdog on CPU%d: %s wd-wd read-back delay of %lldns\n",
	smp_processor_id(), watchdog->name, wd_seq_delay);
pr_info("wd-%s-wd read-back delay of %lldns, clock-skew test skipped!\n",
	cs->name, wd_delay);
```

([parent file lines 296 to 301](https://github.com/gregkh/linux/blob/1432f9d4e8aa2d7585b678bdd0b740597af00d6e/kernel/time/clocksource.c#L296-L301)).
It returned `WD_READ_SKIP`.
The caller reset the watchdog state,
set `extra_wait = HZ * 300`,
and suspended the watchdog for five minutes,
without marking the clocksource unstable ([caller lines 464 to 472](https://github.com/gregkh/linux/blob/1432f9d4e8aa2d7585b678bdd0b740597af00d6e/kernel/time/clocksource.c#L464-L472)).
A too-long watchdog interval also printed a `pr_warn` and skipped the check without marking unstable ([lines 504 to 512](https://github.com/gregkh/linux/blob/1432f9d4e8aa2d7585b678bdd0b740597af00d6e/kernel/time/clocksource.c#L504-L512)).

### Per-CPU synchronization check

`clocksource_verify_percpu` had no timeout of its own:
it called `smp_call_function_single(cpu, ..., 1)` synchronously ([parent file line 387](https://github.com/gregkh/linux/blob/1432f9d4e8aa2d7585b678bdd0b740597af00d6e/kernel/time/clocksource.c#L387)).
It printed:

- `pr_warn("Not enough CPUs to check clocksource '%s'.\n", ...)` and returned ([line 376](https://github.com/gregkh/linux/blob/1432f9d4e8aa2d7585b678bdd0b740597af00d6e/kernel/time/clocksource.c#L376)).
- `pr_info("Checking clocksource %s synchronization from CPU %d to CPUs %*pbl.\n", ...)` ([line 380](https://github.com/gregkh/linux/blob/1432f9d4e8aa2d7585b678bdd0b740597af00d6e/kernel/time/clocksource.c#L380)).
- `pr_warn("        CPUs %*pbl ahead of CPU %d ...\n", ...)` and `pr_warn("        CPUs %*pbl behind CPU %d ...\n", ...)` for CPUs found ahead or behind ([lines 404 to 409](https://github.com/gregkh/linux/blob/1432f9d4e8aa2d7585b678bdd0b740597af00d6e/kernel/time/clocksource.c#L404-L409)).
- `pr_info("        CPU %d check durations %lldns - %lldns ...\n", ...)` at the end ([line 410](https://github.com/gregkh/linux/blob/1432f9d4e8aa2d7585b678bdd0b740597af00d6e/kernel/time/clocksource.c#L410)).

It changed no clocksource state,
and was called only when the current clocksource was already marked `CLOCK_SOURCE_UNSTABLE` ([lines 700 to 704](https://github.com/gregkh/linux/blob/1432f9d4e8aa2d7585b678bdd0b740597af00d6e/kernel/time/clocksource.c#L700-L704)).

### Commits that set or changed these levels

- `7560c02bdffb7c52d1457fa551b9e745d4b9e754`,
  authored 2021-05-27T19:01:20Z and committed 2021-06-22T14:53:16Z,
  added the per-CPU check with `pr_warn` for all its lines,
  including the "Checking clocksource" line and the duration line ([commit](https://github.com/gregkh/linux/commit/7560c02bdffb7c52d1457fa551b9e745d4b9e754),
  [message fragment](https://github.com/gregkh/linux/commit/7560c02bdffb7c52d1457fa551b9e745d4b9e754#:~:text=Lists%20of%20desynchronized%20CPUs%20are%20printed)).
  Its message says the check tells whether occasional "Marking clocksource 'tsc' as unstable" messages might be due to desynchronization,
  and that lists of desynchronized CPUs are printed.

- `db3a34e17433de2390eb80d436970edcebd0ca3e`,
  authored 2021-05-27T19:01:19Z and committed 2021-06-22T14:53:16Z,
  added the read-back retry and both `pr_warn` lines above.
  Its message says the watchdog might mark a clock unstable "due to delays that happen to occur between the reads of the two clocks",
  that interrupts are disabled across the reads but "there are no shortage of things that can delay interrupts-disabled regions of code ranging from SMI handlers to vCPU preemption",
  and that "if more than one retry was required,
  a message is printed on the console (the occasional single retry is expected behavior,
  especially in guest OSes)" (2021-06-22T14:53:16Z,
  [commit message](https://github.com/gregkh/linux/commit/db3a34e17433de2390eb80d436970edcebd0ca3e#:~:text=interrupts%2Ddisabled%20regions%20of%20code);
  [retry message](https://github.com/gregkh/linux/commit/db3a34e17433de2390eb80d436970edcebd0ca3e#:~:text=a%20message%20is%20printed%20on%20the%20console)).
  The commit chose `pr_warn` for both the recovered retry and the unstable marking.

- `c86ff8c55b8ae68837b2fa59dc0c203907e9a15f`,
  authored 2021-11-18T19:14:36Z and committed 2021-12-01T01:22:29Z,
  added the busy skip path and its two `pr_info` lines.
  Its message says that TSC fallback to HPET happened on 10 of 23 tested systems under stressful benchmarking,
  dropping fio performance up to 70 percent and iperf3 up to 80 percent,
  and that a 100 microsecond skew margin may be too small under thermal stress;
  an extra consecutive watchdog read checks whether the system is just busy.
  The message says "A warning will be printed to the console and the clock skew check is skipped for this round",
  while the code adds those two lines with `pr_info`,
  not `pr_warn` (2021-12-01T01:22:29Z,
  [commit message](https://github.com/gregkh/linux/commit/c86ff8c55b8ae68837b2fa59dc0c203907e9a15f#:~:text=A%20warning%20will%20be%20printed);
  [code](https://github.com/gregkh/linux/commit/c86ff8c55b8ae68837b2fa59dc0c203907e9a15f#:~:text=Avoid%20accidental%20unstable%20marking)).

- `b7082cdfc464bf9231300605d03eebf943dda307`,
  authored 2022-12-20T08:25:12Z and committed 2023-01-24T23:12:48Z,
  kept those skip messages at `pr_info` and added the five-minute suspension after `WD_READ_SKIP`.
  Its message quotes the two `pr_info` log lines,
  says heavy load raises read latency and can "result in false-positive clocksource-unstable determinations",
  and concludes:
  "Given that the clocksource watchdog is a continual diagnostic check with frequency of twice a second,
  there is no need to rush it when the system is under heavy load.
  Therefore,
  when high clocksource read latencies are detected,
  suspend the watchdog timer for 5 minutes" (2023-01-24T23:12:48Z,
  [commit message](https://github.com/gregkh/linux/commit/b7082cdfc464bf9231300605d03eebf943dda307#:~:text=false%2Dpositive%20clocksource%2Dunstable%20determinations);
  [suspension](https://github.com/gregkh/linux/commit/b7082cdfc464bf9231300605d03eebf943dda307#:~:text=suspend%20the%20watchdog%20timer%20for%205%20minutes)).

- `2ed08e4bc53298db3f87b528cd804cb0cce066a9`,
  authored 2024-02-21T06:08:59Z and committed 2024-02-21T11:00:42Z,
  changed the retry count to scale with online CPUs and removed the `max_cswd_read_retries` parameter,
  with no level change.
  Its message reports that on an 8-socket server the TSC was wrongly marked unstable during boot on "about one out of 120 boot attempts",
  that read latencies rise with the number of CPUs,
  and the change therefore must "enlarge the number of retries according to the number of online CPUs" (2024-02-21T11:00:42Z,
  [commit message](https://github.com/gregkh/linux/commit/2ed08e4bc53298db3f87b528cd804cb0cce066a9#:~:text=one%20out%20of%20120%20boot%20attempts);
  [retries](https://github.com/gregkh/linux/commit/2ed08e4bc53298db3f87b528cd804cb0cce066a9#:~:text=Scale%20and%20enlarge%20the%20number%20of%20retries)).

- `c06343be0b4e03fe319910dd7a5d5b9929e1c0cb`,
  authored 2025-12-17T17:21:05Z and committed 2026-01-21T10:33:11Z,
  changed the readout delay margin with no level change.
  Its message says the mismatch between the valid readout delay and the interval margin "results in false positive watchdog results",
  and that a delay larger than the margin means the readout "was either disturbed by interconnect congestion,
  NMIs or SMIs" (2026-01-21T10:33:11Z,
  [commit message](https://github.com/gregkh/linux/commit/c06343be0b4e03fe319910dd7a5d5b9929e1c0cb#:~:text=false%20positive%20watchdog%20results);
  [causes](https://github.com/gregkh/linux/commit/c06343be0b4e03fe319910dd7a5d5b9929e1c0cb#:~:text=interconnect%20congestion%2C%20NMIs%20or%20SMIs)).

- `1f566840a82982141f94086061927a90e79440e5`,
  authored 2025-01-25T01:54:41Z and committed 2025-01-27T09:30:59Z,
  changed the "Checking clocksource synchronization" message from `pr_warn` to `pr_info`,
  giving the reason "It is an informational message and so `pr_info()` is the correct choice" (2025-01-27T09:30:59Z,
  [commit message](https://github.com/gregkh/linux/commit/1f566840a82982141f94086061927a90e79440e5#:~:text=It%20is%20an%20informational%20message)).

- `b9aa93aa5185aee76c4c7a5ba4432b4d0d15f797`,
  authored 2025-07-31T16:18:37Z and committed 2025-09-09T12:08:19Z,
  changed the "CPU %d check durations" message from `pr_warn` to `pr_info` and printed it unconditionally,
  because a typical set of messages about an unstable TSC "does not contain messages indicating CPUs being ahead of or behind" and "quantitative information is missing",
  and the durations give a worst-case skew estimate (2025-09-09T12:08:19Z,
  [commit message](https://github.com/gregkh/linux/commit/b9aa93aa5185aee76c4c7a5ba4432b4d0d15f797#:~:text=Always%20print%20the)).

Other commits in the file's older history checked and found to change no level:
`beaa1ffe551c330d8ea23de158432ecaad6c0410` (2023-01-04T04:43:45Z) and `f092eb34b33043152bfb8a4ca01db9a06728261d` (2023-01-04T04:43:45Z) only clarified the `pr_warn` read-back message,
and `644649553508b9bacf0fc7a5bdc4f9e0165576a5` (2024-01-25T08:13:16Z) added a `pr_warn` for skipping a check after a long interval ([`beaa1ffe551c`](https://github.com/gregkh/linux/commit/beaa1ffe551c330d8ea23de158432ecaad6c0410),
[`f092eb34b330`](https://github.com/gregkh/linux/commit/f092eb34b33043152bfb8a4ca01db9a06728261d),
[`644649553508`](https://github.com/gregkh/linux/commit/644649553508b9bacf0fc7a5bdc4f9e0165576a5)).
No `pr_debug` call appears in `kernel/time/clocksource.c` at either the parent commit or `v7.3.8`.
The trace also names `45bbfe64ea56` as an old logging-style commit;
it changed formatting and prefixes,
not the level of these check outcomes ([commit](https://github.com/gregkh/linux/commit/45bbfe64ea56)).

## What the code shows: outcomes at `v7.3.8`

At tag `v7.3.8`,
`watchdog_check_result` dispatches on the result of the check.

### Remote CPU read timeout

`WD_CPU_TIMEOUT` calls `watchdog_handle_remote_timeout`,
which prints `pr_info_once("Watchdog remote CPU %u read timed out\n", ...)`,
then returns without calling `__clocksource_unstable` ([lines 587 to 590](https://github.com/gregkh/linux/blob/5c986616994475d0e5f56f22dfddd2fadcd2c07b/kernel/time/clocksource.c#L587-L590);
[lines 630 to 633](https://github.com/gregkh/linux/blob/5c986616994475d0e5f56f22dfddd2fadcd2c07b/kernel/time/clocksource.c#L630-L633)).
`pr_info_once` is `printk_once(KERN_INFO ...)` ([`printk.h` lines 672 to 673](https://github.com/gregkh/linux/blob/5c986616994475d0e5f56f22dfddd2fadcd2c07b/include/linux/printk.h#L672-L673)).
The comment says "Remote check timed out.
Try again next cycle."
The timeout is set when a remote wait passes `wd->timeout_ns` ([line 313](https://github.com/gregkh/linux/blob/5c986616994475d0e5f56f22dfddd2fadcd2c07b/kernel/time/clocksource.c#L313)),
or immediately when an earlier call is still in progress or locked,
or when the asynchronous call fails ([lines 393 to 411](https://github.com/gregkh/linux/blob/5c986616994475d0e5f56f22dfddd2fadcd2c07b/kernel/time/clocksource.c#L393-L411)).
On this workstation's one NUMA node the default budget is 50 microseconds ([lines 134 and 380 to 381](https://github.com/gregkh/linux/blob/5c986616994475d0e5f56f22dfddd2fadcd2c07b/kernel/time/clocksource.c#L134)).

### Reference read timeout

`WD_FREQ_TIMEOUT` calls `watchdog_print_freq_timeout`,
which is rate-limited by a state allowing two messages per five seconds and prints at `pr_info`:
`"Watchdog %s read timed out. Readout sequence took: %lluns\n"`.
The result handler clears `CLOCK_SOURCE_WATCHDOG` and returns,
so it also does not mark the clocksource unstable ([lines 570 to 578](https://github.com/gregkh/linux/blob/5c986616994475d0e5f56f22dfddd2fadcd2c07b/kernel/time/clocksource.c#L570-L578);
[lines 612 to 616](https://github.com/gregkh/linux/blob/5c986616994475d0e5f56f22dfddd2fadcd2c07b/kernel/time/clocksource.c#L612-L616)).

### Skew outcomes

`WD_FREQ_SKEWED` prints at `pr_warn` ("Marking clocksource %s unstable due to frequency skew" plus the watchdog and clocksource intervals),
then falls through to `__clocksource_unstable(cs)` ([lines 580 to 585](https://github.com/gregkh/linux/blob/5c986616994475d0e5f56f22dfddd2fadcd2c07b/kernel/time/clocksource.c#L580-L585);
[line 639](https://github.com/gregkh/linux/blob/5c986616994475d0e5f56f22dfddd2fadcd2c07b/kernel/time/clocksource.c#L639)).
`WD_CPU_SKEWED` prints at `pr_warn` ("Marking clocksource %s unstable due to inter CPU skew" plus the two cycle timestamps),
then falls through to the same `__clocksource_unstable(cs)` ([lines 592 to 602](https://github.com/gregkh/linux/blob/5c986616994475d0e5f56f22dfddd2fadcd2c07b/kernel/time/clocksource.c#L592-L602)).
`WD_SUCCESS` calls `clocksource_tick_stable(cs)` and `clocksource_enable_highres(cs)` and returns ([lines 607 to 610](https://github.com/gregkh/linux/blob/5c986616994475d0e5f56f22dfddd2fadcd2c07b/kernel/time/clocksource.c#L607-L610)).

The difference is therefore visible in the code:
the timeout lines report and return,
while the lines at warning level are exactly the branches that mark the clocksource unstable.

## Log-level meanings in the kernel's documentation

At tag `v7.3.8`,
`Documentation/core-api/printk-basics.rst` maps the levels to macros:
`KERN_WARNING` to `pr_warn()`,
`KERN_NOTICE` to `pr_notice()`,
`KERN_INFO` to `pr_info()`,
and `KERN_DEBUG` to `pr_debug()` and `pr_devel()` ([lines 30 to 52](https://github.com/gregkh/linux/blob/5c986616994475d0e5f56f22dfddd2fadcd2c07b/Documentation/core-api/printk-basics.rst#L30-L52)).
It says the log level "specifies the importance of a message",
and the kernel decides whether to show it immediately on the console by comparing its level with `console_loglevel`;
a higher priority (lower numeric level) is printed to the console ([lines 55 to 59](https://github.com/gregkh/linux/blob/5c986616994475d0e5f56f22dfddd2fadcd2c07b/Documentation/core-api/printk-basics.rst#L55-L59)).
Its example `printk` setting is `4 4 1 7` ([lines 64 to 70](https://github.com/gregkh/linux/blob/5c986616994475d0e5f56f22dfddd2fadcd2c07b/Documentation/core-api/printk-basics.rst#L64-L70)),
and `dmesg -n 5` "sets the console_loglevel to print KERN_WARNING (4) or more severe messages to console" ([lines 81 to 82](https://github.com/gregkh/linux/blob/5c986616994475d0e5f56f22dfddd2fadcd2c07b/Documentation/core-api/printk-basics.rst#L81-L82)).
`pr_debug()` and `pr_devel()` are "compiled-out unless `DEBUG` (or also `CONFIG_DYNAMIC_DEBUG` in the case of `pr_debug()`) is defined" ([lines 102 to 104](https://github.com/gregkh/linux/blob/5c986616994475d0e5f56f22dfddd2fadcd2c07b/Documentation/core-api/printk-basics.rst#L102-L104)).
Its advice for avoiding printk lockups in hot paths includes "Use rate-limited variants ...
or one-time macros ...
to reduce message frequency" and "Assign lower log levels (e.g.,
`KERN_DEBUG`) to non-essential messages and filter console output via `console_loglevel`" ([lines 122 to 127](https://github.com/gregkh/linux/blob/5c986616994475d0e5f56f22dfddd2fadcd2c07b/Documentation/core-api/printk-basics.rst#L122-L127)).

The one-line meanings sit in `include/linux/kern_levels.h`:
`KERN_EMERG` is "system is unusable",
`KERN_ALERT` is "action must be taken immediately",
`KERN_CRIT` is "critical conditions",
`KERN_ERR` is "error conditions",
`KERN_WARNING` is "warning conditions",
`KERN_NOTICE` is "normal but significant condition",
`KERN_INFO` is "informational",
and `KERN_DEBUG` is "debug-level messages" ([lines 8 to 15](https://github.com/gregkh/linux/blob/5c986616994475d0e5f56f22dfddd2fadcd2c07b/include/linux/kern_levels.h#L8-L15)).
Beside those labels,
an informational timeout line sits below notice's "normal but significant condition" and warning's "warning conditions",
and above debug's "debug-level messages".

## What is inferred, and what nobody stated

No maintainer or reviewer stated a reason for printing this timeout at INFO rather than DEBUG,
nor a reason for keeping one line rather than printing nothing.
The record on the level is Thomas's "I left the print at INFO level for now.
We can either change it to `pr_info_once()` or to debug as you said",
Daniel's proposal to "log timeouts at the debug level if at all",
Daniel's later call for `pr_info_once()` "to avoid the spam",
and the final diff's use of `pr_info_once`.
That is enough to say the author left the level at INFO deliberately for that revision and adopted the once form for spam control;
it is not a statement of why INFO beats DEBUG.

The code and history support this reading,
marked as inference:

- INFO rather than warning or error fits the outcome:
  the commit says the latency "is not affecting correctness.
  It only affects the accuracy",
  and the timeout branch returns without marking the clocksource unstable,
  while the `pr_warn` branches in the same switch do mark it unstable.
  Jiri Wiesner called the redesign "far less punishing" and Thomas Gleixner called that "the design goal of that rewrite".
  A warning here would label as a fault a condition the author described as expected under high contention and non-fatal.

- INFO rather than NOTICE fits the documentation's labels:
  notice is a "normal but significant condition" and info is "informational";
  the timeout is normal under heavy contention and does not change the clocksource,
  so "informational" matches it while "significant" would overstate it.
  No one in the thread proposed notice.

- Once rather than repeated is stated as spam control:
  Daniel saw most remote calls time out at 50 microseconds on the 1920-thread machine,
  "leading to excessive logging",
  and proposed `pr_info_once()` "to avoid the spam";
  Thomas's intermediate working patch printed only after ten timeouts per CPU,
  and the final patch uses `pr_info_once`.
  The printk documentation also recommends one-time macros to reduce message frequency in hot paths.

- Once rather than debug or nothing is the least-stated part.
  Daniel proposed debug "if at all" and then settled on `pr_info_once()` to avoid spam;
  Thomas kept INFO in the revision after that and in the final patch.
  The code and documentation support the inference that one line at INFO still records a missed handshake in the ring buffer,
  while `pr_debug()` would be compiled out or dynamic-debug gated and could hide it;
  but no participant wrote that reason down.
  The same applies to why no line was kept at DEBUG:
  reviewer and author both mentioned debug as an alternative,
  and the final patch simply did not take it.

## What was done, checked, and left open

The run read the cited commits through `gh api` on `torvalds/linux` and `gregkh/linux`,
read the patch thread through the `lore-kernel.gnuweeb.org` public-inbox mirror after `lore.kernel.org` returned its bot challenge,
and verified every text-fragment link in this file with `agent-browser` against the page it names.
It fetched source files at tag `v7.3.8` and at the rewrite's parent,
and checked every commit named in the trace that its history names for this file.
It changed no file in the main checkout,
made no commit,
asked no service manager to act,
ran no `sudo`,
and generated no load.
The CachyOS patch sets were not read,
so the upstream `v7.3.8` source is the source read.
The reason for INFO over DEBUG is not in the record,
and this report marks its reading of that choice as inference.
The final lint check exited 0 with no finding;
the earlier failed checks are kept in `keep/lint-check-first.log` and `keep/lint-check-second.log`.

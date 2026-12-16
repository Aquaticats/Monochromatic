# The clocksource watchdog line for CPU 2, traced 2026-12-15

This file is an unapproved and non-final research note on the two kernel lines
`clocksource: Watchdog remote CPU 2 read timed out`,
one on 2026-11-29 and one on 2026-12-15.
A Pi run on the project's writer pool wrote it,
and nobody has checked it.
It cites no owner acceptance.
It records what the kernel source says the line means and what this machine's records still hold about both moments;
it changes nothing and names no single cause the records do not prove.

## What the line means in the kernel

### The source read

`uname --kernel-release` names `7.3.8-1-cachyos`.
This trace reads upstream tag `v7.3.8` of `gregkh/linux`,
peeled commit `5c986616994475d0e5f56f22dfddd2fadcd2c07b`,
fetched through `gh api` on 2026-12-15,
with line numbers from those tag files.
The running kernel had `7.3.8-1` installed on 2026-12-09T03:03:16-05:00,
and `7.3.6-3` installed on 2026-11-27T14:07:11-05:00 (`/var/log/pacman.log` lines 4008 and 3197),
so the boot of 2026-11-29 ran `7.3.6-3-cachyos`.
Upstream `v7.3.6` commit `1a0388846138eda9f6eb4258ff227a223afc2f52`
has `kernel/time/clocksource.c` and `arch/x86/kernel/tsc.c` byte-identical to `v7.3.8`.
The CachyOS patch sets were not read,
so the upstream reading is unverified against them.

### The function and where it runs

`watchdog_handle_remote_timeout` prints the line at `kernel/time/clocksource.c:587-590` of tag `v7.3.8`,
with `pr_info_once("Watchdog remote CPU %u read timed out\n", watchdog_data.curr_cpu)` at line 589.
The `clocksource: ` prefix comes from `pr_fmt` at line 9.
The caller is `watchdog_check_result` in its `WD_CPU_TIMEOUT` case at lines 630-633.

The path starts in the clocksource watchdog timer callback `clocksource_watchdog` at lines 642-679.
The timer is pinned to the boot CPU (`add_timer_on`,
line 688) and fires every `WATCHDOG_INTERVAL`,
defined as `HZ >> 1` at line 125,
which is 500 ms with `CONFIG_HZ=1000` (`/proc/config.gz`).
The callback walks `watchdog_list`,
where `tsc` sits because `clocksource_tsc` carries `CLOCK_SOURCE_MUST_VERIFY`
(`arch/x86/kernel/tsc.c:1183`).
After `watchdog_check_freq` returns true (line 662),
`watchdog_check_cpu_skew` at lines 422-438 picks the next online CPU in round-robin order
with `cpumask_next_wrap` at line 425,
skipping the boot CPU.
With 32 online CPUs (`/sys/devices/system/cpu/online` is `0-31`) one remote CPU is checked per 500 ms tick,
so CPU 2 is the chosen remote CPU about every 16 s.

`__watchdog_check_cpu_skew` at lines 389-420 sets `wd->timeout_ns = wd_get_remote_timeout(cpu)` at line 405,
queues `watchdog_check_skew_remote` (lines 358-365) on that CPU with
`smp_call_function_single_async(cpu, &wd->csd)` at line 408,
and on the boot CPU runs its half of the handshake through `watchdog_check_skew` at line 413,
with interrupts disabled.
The two halves read the TSC at alternating turns for up to `WATCHDOG_REMOTE_MAX_SEQ`,
defined as 10 at line 157
(its comment at line 156 says five reads local and remote).
On this machine there is one NUMA node (`/sys/devices/system/node/online` is `0`),
so `wd_get_remote_timeout` returns `WATCHDOG_DEFAULT_TIMEOUT_NS` at lines 380-381,
and that constant is `50U * NSEC_PER_USEC` at line 134:
50 microseconds.

### What it waits for and for how long

The boot CPU polls for the remote side to hand the sequence number over
in `watchdog_wait_seq` at `kernel/time/clocksource.c:301-319`.
It loops on `cpu_relax()` and checks `ktime_get_raw_fast_ns()` every 5000 iterations;
when the elapsed time since the start taken at line 325 reaches `wd->timeout_ns` it sets `WD_CPU_TIMEOUT` at line 313.
Line 306 carries the comment "Prevent endless loops if the other CPU does not react."
The same `start` value is passed to every wait in the loop at line 337,
so the 50 microseconds is the whole handshake budget,
not a budget per turn.

Two other paths set the same `WD_CPU_TIMEOUT` result without waiting out the 50 microseconds.
At lines 393-396 an earlier check on that CPU still marked `remote_inprogress`,
or its per-CPU `call_single_data` still locked (`wd_csd_locked`,
lines 367-370),
sets the result immediately.
At line 408 a nonzero return of `smp_call_function_single_async`,
with `WARN_ON_ONCE`,
sets it too.
All three paths reach the same `pr_info_once` line and the message does not say which path fired.

### What it does after printing

`watchdog_check_result` calls `watchdog_handle_remote_timeout` and returns at line 633
without falling through to `__clocksource_unstable` at line 639.
The comment at line 631 says "Remote check timed out.
Try again next cycle."
So the timeout does not mark the TSC unstable and does not switch the clocksource;
the kernel tries again on the next round-robin pass.
By contrast,
`WD_CPU_SKEWED` and `WD_FREQ_SKEWED` print other warnings and then mark the clocksource unstable (lines 626-639).
The print is at info level,
not a warning or an error,
and no error counter is involved.
The timer rearms at lines 675-677.

### Once per boot

Line 589 uses `pr_info_once`,
so the kernel prints this line at most once per boot;
any later timeout for any remote CPU in the same boot prints nothing.
Both boots in question show one such line,
as the watcher log in `keep/watcher-stall-records-all.jsonl` records.

### States the kernel's comments and commit messages name

What the tag's source and the file's commit history at that tag state:

- The remote CPU does not react within the timeout:
  the comment at `kernel/time/clocksource.c:306` says so,
  and the wait in `watchdog_wait_seq` at lines 301-319 is the mechanism that fires.
- A previous remote check is still in progress or its call data is still locked:
  `kernel/time/clocksource.c:393-396` returns the same timeout immediately,
  and lines 367-370 define the lock check.
- The async function call fails:
  `kernel/time/clocksource.c:408`.
- The rewrite commit `763aacf86f1b` in the file's history
  names "delayed reaction of the remote CPU to the SMP function call" and
  "the latency of the control variable cache line" as limits on accuracy,
  and "high contention" as what makes the measurement less accurate.
  The same message names older hardware whose slow inter-CPU drifts come from
  "firmware manipulating the TSC to hide SMI time" as the reason for the rewrite.
- Commit `c06343be0b4e` says a readout delay can be "disturbed by interconnect congestion,
  NMIs or SMIs".
  That commit concerns the reference clocksource readout check in `watchdog_check_freq` at lines 440-529,
  whose failure prints `Watchdog %s read timed out` at line 576,
  not this line.
- The file's older commit history names SMI handlers and vCPU preemption as things that delay
  interrupts-disabled regions (`db3a34e17433`),
  and heavy load,
  memory-intensive tests,
  thermal stress and high read latencies
  (`b7082cdfc464`,
  `c86ff8c55b8a`,
  `2ed08e4bc532`);
  those commits predate the `763aacf86f1b` rewrite.
- `arch/x86/kernel/tsc.c:47` says the TSC "can be unstable due to cpufreq or due to unsynced TSCs".
  The cpufreq notifier at lines 1012-1057 marks the TSC unstable on frequency changes,
  but `cpufreq_register_tsc_scaling` returns early when `X86_FEATURE_CONSTANT_TSC` is set (lines 1047-1053).
- The comment at `arch/x86/kernel/tsc.c:1235-1247` disables the clocksource watchdog only when the TSC is constant,
  does not stop in C-states,
  has `TSC_ADJUST`,
  and there are four packages or fewer.
  This machine's `/proc/cpuinfo` flags carry `constant_tsc` and `nonstop_tsc` but no `tsc_adjust`,
  so that disable does not apply and the watchdog stays active.
- The TSC calibration comment at `arch/x86/kernel/tsc.c:467-477` names a "massive SMI" as stealing time.
- The kernel's own watchdog test injects a 500 microsecond read delay at `kernel/time/clocksource-wdtest.c:71-72`.
- `/proc/cmdline` holds `nowatchdog`.
  That option disables the soft and hard lockup detectors
  (`Documentation/admin-guide/kernel-parameters.txt:4712-4713`,
  `kernel/watchdog.c:430-435`),
  which `/proc/sys/kernel/watchdog`,
  `nmi_watchdog` and `soft_watchdog` reading 0 confirm.
  The clocksource watchdog's own switch is `tsc=nowatchdog` (`kernel-parameters.txt:7977-7980`),
  which is not on the command line,
  and the printed line proves the clocksource watchdog ran.

What is inference,
not a statement of that source:

- A core that stopped,
  a stretch with interrupts disabled,
  firmware taking the core away through an SMI,
  a deep idle state exit and a frequency or P-state transition can each delay CPU 2 from running
  `watchdog_check_skew_remote` and advancing the sequence past the 50 microsecond budget.
  This follows from the mechanism:
  the remote half runs from an asynchronous function call on CPU 2
  (lines 358-365 and 408),
  and the boot CPU waits only 50 microseconds (lines 313 and 134).
  The `v7.3.8` comments and commit messages do not name interrupted-off stretches,
  a stopped core,
  a deep idle state or a frequency change as causes of this particular remote timeout;
  the commit that names interrupts-disabled regions and SMI handlers describes the older read-retry code,
  and the C-state and cpufreq sentences concern TSC stability and calibration.

## What this machine is

These are read-only readings taken on 2026-12-15 at 15:09,
not readings taken at either moment.
They are kept verbatim in `keep/workstation-readings-2026-12-15.txt`.

- The CPU is `AMD Ryzen 9 7950X 16-Core Processor` (`/proc/cpuinfo`),
  with 32 processors and online and possible CPU lists `0-31` (`/sys/devices/system/cpu/online` and `possible`).
  CPU 2 has `physical_package_id` 0,
  `core_id` 2 and `thread_siblings_list` `2,18`;
  CPU 18 has `core_id` 2 and the same sibling list.
  CPU 2 is physical core 2,
  and its sibling thread is CPU 18.
  All 32 CPUs are online (`/sys/devices/system/cpu/online`),
  and CPU 2's `online` file reads 1.
- The current clocksource is `tsc`;
  the available clocksources are `tsc hpet acpi_pm`
  (`/sys/devices/system/clocksource/clocksource0/current_clocksource` and `available_clocksource`).
  The reference watchdog is chosen from continuous clocksources without `CLOCK_SOURCE_MUST_VERIFY` by highest rating
  (`kernel/time/clocksource.c:731-749`);
  `hpet` has rating 250 (`arch/x86/kernel/hpet.c:852-857`) and
  `acpi_pm` has rating 200 (`drivers/clocksource/acpi_pm.c:96-101`).
  `/sys` exposes no active watchdog name,
  and `dmesg` failed with `Operation not permitted`,
  so the active reference was not read.
- The idle driver is `none` (`/sys/devices/system/cpu/cpuidle/current_driver`),
  the governor is `menu`,
  the available governors are `ladder menu teo`,
  the module parameter `cpuidle/parameters/off` is 0,
  and no `/sys/devices/system/cpu/cpu*/cpuidle` directory exists for any CPU.
  The `processor` module parameters `max_cstate`,
  `nocst` and `bm_check_disable` are root-only and could not be read:
  `cat` answered `Permission denied` for each.
- The frequency driver is `amd-pstate-epp`,
  governor `powersave`,
  available governors `performance powersave`
  (`/sys/devices/system/cpu/cpu2/cpufreq/`);
  policy 2 affects CPU 2,
  its `scaling_min_freq` is 3012481 kHz,
  `scaling_max_freq` 5883197 kHz,
  `cpuinfo_min_freq` 425292 kHz,
  `cpuinfo_max_freq` 5883197 kHz,
  `cpuinfo_transition_latency` 0,
  and `energy_performance_preference` `balance_performance`.
- There is one NUMA node with node distance 10 for node 0 (`/sys/devices/system/node/`).
  With one node `wd_get_remote_timeout` returns the 50 microsecond default.
- Kernel configuration from `/proc/config.gz`:
  `CONFIG_HZ=1000`,
  `CONFIG_CLOCKSOURCE_WATCHDOG=y`,
  `CONFIG_NUMA=y`,
  `CONFIG_PREEMPT=y`,
  `CONFIG_PREEMPT_DYNAMIC=y`,
  `CONFIG_NO_HZ_FULL=y`,
  `CONFIG_CPU_FREQ=y`,
  `CONFIG_X86_AMD_PSTATE=y`,
  `CONFIG_CPU_IDLE=y`,
  `CONFIG_ACPI_PROCESSOR_IDLE=y`,
  `CONFIG_LOCKUP_DETECTOR=y`,
  `CONFIG_SOFTLOCKUP_DETECTOR=y`,
  `CONFIG_HARDLOCKUP_DETECTOR=y`,
  `CONFIG_RCU_CPU_STALL_TIMEOUT=60`,
  `CONFIG_X86_MCE=y`,
  `CONFIG_X86_MCE_AMD=y`.
  At that reading `/sys/module/rcupdate/parameters/rcu_cpu_stall_suppress` is 0 and `rcu_cpu_stall_timeout` is 60;
  the lockup detector sysctls read 0 because of `nowatchdog`.
- At 15:09 `/proc/interrupts` reads `NMI`,
  `PMI`,
  `MCE`,
  `THR` and `DFR` as 0 on every CPU,
  `MCP` as 89 on every CPU,
  and nonzero `CAL` (function call interrupts,
  `arch/x86/kernel/irq.c:91`) and `LOC` on CPU 2.

## What the machine was doing at 2026-11-29T06:01:25-05:00

### The boot and the journal

The watcher's kernel-buffer record for that line carries `kernelStampUsec` 2550381148
(2550.381148 s) and timestamp `2026-11-29T11:01:25.381Z`,
which puts the boot start at 2026-11-29T05:18:55.000-05:00.
The machine ran `7.3.6-3-cachyos` then (`/var/log/pacman.log` line 3197 and line 4008).
`journalctl --list-boots` holds only boots from 2026-12-03T23:41:00-05:00 onward,
so it holds no journal at all for the boot of 2026-11-29,
neither system nor user.
No journal entry or unit start or end exists there to read.
The journald cap of 50M is recorded in
`doc/troubleshooting/journald-50m-cap-of-cachyos-settings-drops-early-boot-lines-within-half-an-hour.md`,
and `doc/runbook/hardware-error-watch-on-this-machine.md` records the manual readings of that boot.

### The watcher's log

In `~/.local/state/hardware-error-watch/matches.jsonl`,
the ten minutes on either side of the moment,
10:51:25Z to 11:11:25Z,
hold 58 records:
2 of kind `stall` and 56 of kind `fatal-signal`.
The two `stall` records are the same line:
one from `journal` at 11:01:25.715Z and one from `kernel-buffer` at 11:01:25.381Z with `kernelStampUsec` 2550381148.
The whole log also holds a later `kernel-buffer` record of the same line at 2026-11-29T18:04:06.280Z
message `[ 2550.381148] clocksource: Watchdog remote CPU 2 read timed out`,
which is the same boot line read again at a later watcher start.
The 56 `fatal-signal` records run from 11:04:30.650Z to 11:08:56.173Z,
all name user 100999 whose process names are `git_policy_cli-`,
`monochromatic-g` and `strace`,
and all read signal 6/ABRT.
No counter-poll line,
no lockup line,
no RCU stall line,
no machine-check line and no other kind is in the window.
The whole log starts at 10:41:48.695Z,
so the 48 `fatal-signal` records before the moment,
10:41:48.695Z to 10:45Z,
are also in that boot:
they share the same user and process names.

### What ran and what the records show

No folder under `~/temp/agent/pi-runs/` holds a summary whose times cover that moment;
the only folder dated 2026-11-29 there is
`git-policy-cli-the-commit-from-a-pid-namespace-control-runs-in-the-gates-container-1`
with directory mtime 22:31 and no summary.
The runbook records a Git wrapper container gate from 05:29:51 to 05:50:13,
a counter poll started 05:53:07 whose first reading was clean,
and hand readings of `MCE`,
`THR` and `DFR` of 0 between 05:38:51 and 05:46:08.
Git history records 62 commits between 05:40 and 06:20 on the repository,
with the nearest after the line at 06:03:22 and onward.
The `fatal-signal` records at 06:04:30 to 06:08:56 show container test processes of the Git wrapper
aborting about three minutes after the line.
Nothing in these records says what CPU 2 was doing at 06:01:25;
the machine was clearly doing active software work,
with builds,
tests and commits before and after the line,
but the records do not tie the line to a particular process,
interrupt state or temperature setting.
No sample of the temperature service survives from that boot:
the `claude-cpu-cap` sampler's folder starts on 2026-12-02,
and the journal that would hold the service's target and error lines is gone.

## What the machine was doing at 2026-12-15T08:53:48-05:00

### The boot and the journal

The watcher's record carries `kernelStampUsec` 6743671550 (6743.67155 s) and timestamp `2026-12-15T13:53:48.671Z`,
which puts the boot start at 2026-12-15T07:01:25.000-05:00;
`/proc/uptime` at 15:09 matches that.
The boot ran `7.3.8-1-cachyos`.
The system journal of boot 0 reads `-- No entries --` from 2026-12-15T07:01:58 to 09:20:55
(`journalctl --system --boot=0 --since ... --until ...`),
and its first entry is the journald rotation line at 09:20:56.
The user journal begins at 07:01:58 and stored entries through the moment.
This is the journald defect recorded in
`doc/troubleshooting/journald-stores-no-system-journal-entry-after-an-unclean-shutdown-until-rotated.md`.
Consequently no kernel line,
PID 1 line or system-unit line exists in the journal for the moment;
the kernel line survived only in the kernel ring buffer and was recorded when the watcher next
read that buffer at its start at 14:43:05,
as the runbook section "A stall the journal never held,
found at this start" records.

The user journal from 08:48:48 to 08:58:48 holds 2004 lines.
By minute it has 493 lines at 08:50,
343 at 08:51,
56 at 08:52,
325 at 08:53 and 367 at 08:54,
with 130 `Started [systemd-run]` transient units in minute 08:53 and 118 in minute 08:54.
At 08:53:48 itself the user journal has 15 lines:
11 `Started [systemd-run]`,
one finished scope `cargo-shadow-<32 hex digits>.scope`
("Consumed 154ms CPU time over 264ms wall clock time,
66.1M memory peak"),
and three continuation lines of those started commands.
The started commands around 08:53:45 to 08:53:50 are `git show <commit>:./package/.../Cargo.lock`,
`cargo metadata --locked --offline` and `git var GIT_CONFIG_SYSTEM`,
one transient scope per invocation.
The ten-minute user journal also holds the user units `pi-plugins-refresh.service`
(starting and failing at 08:50 to 08:56),
`chromapm-prune-repo.service`,
Garage bisync and notice units,
`foreground_booster` messages,
`monochromatic-git-policy-cli-service` processes starting and syncing,
and a `node .../qwen4-max-review-pool-checks-2026-12-15/run-checks.ts` start at 08:53:30.
No system unit is in that journal,
and no system journal entry exists for the moment.

### The watcher's log

In `~/.local/state/hardware-error-watch/matches.jsonl`,
the ten minutes on either side,
13:43:48Z to 14:03:48Z,
hold exactly one record:
the `stall` at 2026-12-15T13:53:48.671Z,
source `kernel-buffer`,
verdict `observed`,
screen `normal`,
with message `clocksource: Watchdog remote CPU 2 read timed out`.
There are no `fatal-signal` records in that window,
because the watcher follows the system journal and the system journal held no entries from 07:01:58 to 09:20:56.

### What ran on the machine

One Pi run folder covers the moment:
`cpu-temperature-cli-acpi-law-gate-review-fixes-1`.
Its directory birth is 2026-12-15 08:51:31.159-05:00,
its `summary.json` and `feed.jsonl` mtimes are 09:05:13,
and its summary reads `endReason` `idle`,
`turns` 65 and `totalMilliseconds` 820566.
That total is 13 min 40.566 s,
so the run spans about 08:51:32 to 09:05:13 and covers 08:53:48.
The neighboring Pi run `cpu-temperature-cli-acpi-passive-cooling-law-1` was born at 08:06:03
and ended at 08:23:15,
and the stop-reminder runs were born at 08:56,
before and after the moment.
The user journal for the moment shows the transient scopes and commands listed in the journal section,
including the many `git show` and `cargo metadata` commands the gate-review work was issuing.
The `claude-cpu-cap` ten-second samples covering the moment are tabulated in the next section.

### The CPU temperature tool's records for that morning

The installed service at 08:53:48 was the step-law binary,
kept as `/usr/local/bin/setMaxCpuTemp.step-law-kept-2026-12-15` with mtime 2026-11-18 22:07:09
(deleted at 2026-12-15T15:25-05:00 when its replacement passed its trial;
its source is commit `6485204970`).
The current `/usr/local/bin/setMaxCpuTemp` was installed later,
at 12:23:13.
The research page `doc/research/linux-cpu-temperature-target.md` records:
the configuration change of 2026-12-15T08:01:29-05:00 set `CPU_TEMPERATURE_SENSORS=k10temp:Tctl`
and added `--margin 1` (lines 446-464);
the target moved from 90 °C to 85 °C at 2026-12-15T08:32:53-05:00 (lines 528-540);
the ACPI-law trial build was installed at 09:07:33 (lines 564-575);
and the corrected build was installed at 12:23:13 (line 694).
The saved drop-in of 08:01:29 confirms `--margin 1`,
and `/etc/set-max-cpu-temp.conf` has mtime 08:01 with `CPU_TEMPERATURE_SENSORS=k10temp:Tctl`.

The step-law code at commit `6485204970` defines `adjust_ceiling` in `package/cpu-temperature/cli/src/feedback.rs`:
a sample at or above the target subtracts 20 percentage points,
a sample at or above `target - margin` subtracts 10,
a sample at or below `target - margin * 2` adds 5,
and anything else holds.
With target 85 °C and margin 1 °C,
the cut condition is a sample at or above 84 °C.
`limit_all` in `package/cpu-temperature/cli/src/policy.rs` scans every `policy<N>` directory under
`/sys/devices/system/cpu/cpufreq` and writes that policy's `scaling_max_freq`.
On this machine each policy names one logical CPU (`policy2` has `affected_cpus` 2),
so a cut lowers every online policy,
including `policy2` for CPU 2 and `policy18` for CPU 18.
The step-law binary logs only errors and recovery:
its strings hold `CPU temperature control: ` and `CPU temperature control recovered`,
and no holds-or-releases message.
The lines `CPU temperature control holds the CPUFreq ceilings` and
`CPU temperature control released the CPUFreq ceilings` occur only in the later build;
the first journal lines from `set-max-cpu-temp.service` retained for boot 0 begin at 09:22:45,
from the 09:07 trial build.

No record proves whether the service cut frequencies at 08:53:48,
or which ceilings it held then:
the step-law binary logged no cut;
the system journal held no entry from 07:01:58 to 09:20:56;
the `/run/set-max-cpu-temp` directory is root-only and answered `Permission denied`;
and the 100 ms captures kept by that session end at 08:45:05.
The 1800 s capture at 100 ms started at 08:15:05 and its last `t_ms` is 1800001 with file mtime 08:45:05,
8 min 43 s before the line;
its script sampled `ceil_khz` from `policy0/scaling_max_freq` only,
not every policy.
What survives nearest the moment is the `claude-cpu-cap` ten-second samples in
the `claude-cpu-cap` sampler's file for 2026-12-15:

- 2026-12-15T13:53:35.419Z:
  `Tctl` 81.3 °C,
  `average_mhz` 4581,
  `load1` 7.49
- 2026-12-15T13:53:45.459Z:
  `Tctl` 84.1 °C,
  `average_mhz` 4409,
  `load1` 8.40
- 2026-12-15T13:53:55.504Z:
  `Tctl` 84.9 °C,
  `average_mhz` 4698,
  `load1` 14.95
- 2026-12-15T13:54:05.543Z:
  `Tctl` 82.8 °C,
  `average_mhz` 5122,
  `load1` 24.73

The line at 13:53:48.671Z falls between the 13:53:45.459Z and 13:53:55.504Z rows,
both of which read at or above the 84 °C cut condition for target 85 °C and margin 1 °C.
Had the service sampled either reading,
it would have lowered every policy's ceiling,
including `policy2` for CPU 2 and `policy18` for CPU 18.
The records cannot confirm that it did,
and the nearest 100 ms capture ended before the moment.
The research page also records,
for the 100 ms capture from 08:15:05 to 08:45:05 at target 85 °C,
that the ceiling was lowered in 23.0% of samples in nine episodes,
the longest 57.1 s,
and that the ten-second samples from 08:32:53 to 09:07:33 held 48 samples under load
with `Tctl` median 76.5 °C and maximum 85.0 °C.

## What the two moments share and what they do not

Shared:

- Both lines are the same CPU number,
  CPU 2,
  which is physical core 2 with CPU 18 as its sibling.
- Both are the only `stall` kind records in the watcher's whole log,
  and each boot has one line
  because `pr_info_once` prints once per boot.
- Both occurred while the machine was doing active software work:
  on 2026-11-29 with container test processes of the Git wrapper aborting from 06:04:30 to 06:08:56
  and 62 commits in the 40 minutes around;
  on 2026-12-15 with one Pi gate-review run over 08:51:31 to 09:05:13,
  130 transient `systemd-run` starts in minute 08:53,
  and `load1` climbing from 8.40 to 14.95 in the samples nearest the line.
- Neither moment has an `MCE`,
  `THR` or `DFR` counter change:
  the runbook records 0 on 2026-11-29 and 2026-12-15,
  and the watcher log holds no counter-poll line for either window,
  while `MCE`,
  `THR` and `DFR` also read 0 at 15:09 on 2026-12-15.
- The timeout branch leaves the TSC as the current clocksource;
  `/sys/devices/system/clocksource/clocksource0/current_clocksource` reads `tsc`
  and the records show no TSC-unstable line.
- Neither journal preserves the moment as a system-journal entry:
  the 2026-11-29 boot's journal is gone,
  and the 2026-12-15 boot's system journal has no entry from 07:01:58 to 09:20:56.

Not shared:

- The kernel was `7.3.6-3-cachyos` on 2026-11-29 and `7.3.8-1-cachyos` on 2026-12-15;
  upstream `kernel/time/clocksource.c` and `arch/x86/kernel/tsc.c` are identical between those tags.
- The uptime at the line differs:
  2550.381148 s on 2026-11-29 and 6743.67155 s on 2026-12-15.
- The 2026-11-29 line was recorded from the live journal and from the kernel buffer;
  the 2026-12-15 line was recorded only from the kernel buffer at the watcher start at 14:43:05.
- The 2026-12-15 morning has a temperature service target of 85 °C with margin 1 °C and
  `Tctl` readings 84.1 and 84.9 °C nearest the line;
  the 2026-11-29 boot has no surviving target,
  ceiling,
  capture or sample,
  because the samples begin 2026-12-02 and the journal is gone.
- The 2026-12-15 user journal holds the transient units and commands of the active Pi run near the moment;
  the 2026-11-29 boot has no user journal left.

## Causes the records rule out, fit, or cannot tell apart

The causes named or inferred in the kernel source section,
and what each would have left:

### Ruled out

- A deep idle state entered through the kernel's cpuidle framework:
  the idle driver reads `none`,
  `cpuidle` `off` reads 0,
  and no per-CPU `cpuidle` state directory exists.
  The kernel is not requesting C-states through cpuidle on this machine at the reading.
  The root-only `processor` parameters `max_cstate` and `nocst` were unreadable,
  so the reason the driver is `none` and the default idle path's exact state are not read.
- A frequency change as a cause of TSC instability and skew:
  `/proc/cpuinfo` has `constant_tsc` and `nonstop_tsc`,
  so `cpufreq_register_tsc_scaling` returns early
  (`arch/x86/kernel/tsc.c:1047-1053`) and the cpufreq notifier is not registered;
  a TSC skew would also take the `WD_CPU_SKEWED` branch and mark the TSC unstable
  (`kernel/time/clocksource.c:635-639`),
  and the clocksource is still `tsc`.
  A P-state transition delaying CPU 2's interrupt response is not named by the source and
  the surviving records hold no per-policy ceiling at either moment,
  so a frequency mechanism is not supported by the records.
- A long core stop long enough to trip the RCU stall detector:
  `rcu_cpu_stall_suppress` reads 0 and `rcu_cpu_stall_timeout` reads 60,
  and the watcher log holds no RCU stall record for either window;
  the kernel buffer read at the 2026-12-15 watcher start still held the 08:53:48 line,
  so it would also have held a later RCU stall line.
  The lockup detectors are disabled by `nowatchdog`,
  so their absence says nothing about a hard lockup,
  and a stop shorter than the 60 s RCU threshold would leave no RCU line.
  Only a stop of long duration is ruled out.

### Fit, and cannot be told apart

- A brief delay on CPU 2 before it runs `watchdog_check_skew_remote` and hands the sequence over
  within the 50 microsecond budget:
  delayed reaction to the SMP function call and cache-line latency under high contention are named
  in commit `763aacf86f1b`;
  both moments have the machine actively building,
  testing and creating processes and commits.
  This fits both moments,
  but the records cannot measure the delay or show CPU 2's state.
- An interrupt-off stretch in kernel code on CPU 2,
  an SMI or firmware taking the core for longer
  than the budget,
  a brief core stop,
  or a scheduling or interrupt-wakeup delay:
  each can hold the asynchronous function call on CPU 2 past 50 microseconds and leave no trace
  other than this once-per-boot info line.
  `MCE`,
  `THR` and `DFR` stay 0 because an SMI need not increment them;
  the hard lockup detector is off and the RCU threshold is 60 s,
  so short or medium interruptions leave no second line.
  These cannot be told apart with the surviving records.
- The immediate-timeout paths in `kernel/time/clocksource.c:393-396` and `:408`:
  an earlier call still in flight or a per-CPU call lock still held produces the same line without waiting the budget,
  and the message does not say which branch fired.
  The records hold no per-CPU call state,
  so this cannot be separated from the 50 microsecond wait expiring.

### What reading at the next occurrence would tell them apart

- A probe or trace on the three sites that set `WD_CPU_TIMEOUT`:
  `kernel/time/clocksource.c:313` in `watchdog_wait_seq`,
  `:395` for `remote_inprogress` or `wd_csd_locked`,
  and `:409` for the async call failure.
  Which site fired separates an expired 50 microsecond wait from an earlier call still in flight.
- Timestamps of `watchdog_check_skew_remote` entry on CPU 2 against the send time at line 408,
  with ftrace or kprobes,
  would give the actual reaction delay and whether CPU 2 failed to enter the callback or entered it slowly.
- On CPU 2,
  ftrace events for `irq:irq_disable` and `irq:irq_enable`,
  `irq_vectors:ipi_entry` and `irq_vectors:ipi_exit`,
  `sched:sched_switch`,
  and `power:cpu_frequency`,
  plus perf counters for `cycles`,
  `instructions` and stalled cycles on CPU 2,
  would show whether the delay fell inside a kernel interrupts-off section,
  an idle or halted window,
  or a P-state transition;
  a gap with no software event while CPU 2's cycles stop against the invariant TSC would point at SMM or an SMI.
- Reading `/proc/interrupts` rows `NMI`,
  `CAL`,
  `LOC`,
  `MCE`,
  `THR` and `DFR` before and after,
  and reading every policy's `scaling_max_freq` through an hour around the next line
  together with the `set-max-cpu-temp` service's own logged holds and releases,
  would show whether a ceiling cut on `policy2` or `policy18` landed in the same instant.
- Keeping the system journal storing beforehand,
  now that the rotation at 09:20:56 repaired it,
  would put the next line in the journal instead of only the kernel buffer,
  and a read of that buffer at the watcher's next start would keep it.

No single cause is named:
the records fit a delay in CPU 2's answer to the watchdog,
and they cannot separate the delay mechanisms or the three branches that print the line.

## What could not be read and why

- The journal of the boot of 2026-11-29 is gone:
  `journalctl --list-boots` begins at 2026-12-03T23:41:00-05:00,
  and the 50M journald cap is recorded in
  `doc/troubleshooting/journald-50m-cap-of-cachyos-settings-drops-early-boot-lines-within-half-an-hour.md`.
- The system journal of boot 0 from 07:01:58 to 09:20:55 is empty:
  `journalctl --system --boot=0 --since ... --until ...` printed `-- No entries --`,
  as recorded in
  `doc/troubleshooting/journald-stores-no-system-journal-entry-after-an-unclean-shutdown-until-rotated.md`.
  `journalctl --system --boot=0 --dmesg` begins at 09:20:56.
- The kernel buffer itself is root-only here:
  `dmesg` answered `read kernel buffer failed: Operation not permitted`,
  and this run ran no `sudo`;
  the earlier kernel lines come from the watcher's log and the runbook.
- `/run/set-max-cpu-temp` is root-only:
  `ls /run/set-max-cpu-temp` answered `Permission denied`.
- The `processor` module parameters `max_cstate`,
  `nocst` and `bm_check_disable` are mode 0400 and `cat` answered `Permission denied` for each;
  the reason the idle driver reads `none` is therefore unread.
- The 100 ms temperature captures end at 08:45:05,
  8 min 43 s before the 2026-12-15 line,
  and the step-law binary logged no ceiling change;
  so whether the service cut at 08:53:48,
  and which ceilings it held,
  is not recorded.
- No Pi run summary covers 2026-11-29T06:01:25-05:00.
- The CachyOS patch sets of either kernel release were not read;
  the source reading is upstream `v7.3.8` and the byte-for-byte comparison with `v7.3.6`.

## Files kept beside this report

The report's measurements and quotes are in these files under `keep/`,
relative to the scratch folder `clocksource-watchdog-line-for-cpu-2-traced-scratch`:

- `keep/workstation-readings-2026-12-15.txt`
- `keep/journal-readings-2026-12-15.txt`
- `keep/user-journal-2026-12-15T08:48:48-to-08:58:48.txt`
- `keep/watcher-matches-within-ten-minutes-of-2026-11-29T06:01:25-05:00.jsonl`
- `keep/watcher-matches-within-ten-minutes-of-2026-12-15T08:53:48-05:00.jsonl`
- `keep/watcher-stall-records-all.jsonl`
- `keep/watcher-and-work-summary-2026-12-15.txt`
- `keep/temperature-service-records-2026-12-15.txt`
- `keep/pi-runs-summaries-around-moments.txt`
- `keep/kernel-source-readings-2026-12-15.txt`
- `keep/clocksource-v7.3.8-excerpts-part1-with-line-numbers.txt`
- `keep/clocksource-v7.3.8-excerpts-part2-with-line-numbers.txt`
- `keep/tsc-v7.3.8-excerpts-with-line-numbers.txt`
- `keep/kernel-source-commit-messages-excerpts.txt`
- `keep/first-lint-check-with-175-errors.log`
- `keep/third-lint-check-with-one-error.log`

## Work done and left open

This run read only;
it changed no file in the main checkout,
ran no Git command that changes anything,
made no commit,
asked no system service manager to act,
ran no `sudo`,
wrote nothing under `/sys` or `/proc`,
and generated no synthetic load.
It started no long-running process or unit;
nothing it started is left.
The open items are the unread root-only parameters and `/run` state,
the lost 2026-11-29 journal and the temperature ceiling records of 2026-12-15,
the unread CachyOS patches,
and the next-occurrence reading described in its own section.
It was checked with `mise exec -- monochromatic-lint --config monochromatic-lint.config.jsonc`:
the first check reported 175 semantic-line-break errors,
its output kept in `keep/first-lint-check-with-175-errors.log`,
a later check reported one error,
kept in `keep/third-lint-check-with-one-error.log`,
and the final check exited 0 with no finding.
It cites no owner acceptance;
what the owner asked for on 2026-12-15 is recorded in the brief.

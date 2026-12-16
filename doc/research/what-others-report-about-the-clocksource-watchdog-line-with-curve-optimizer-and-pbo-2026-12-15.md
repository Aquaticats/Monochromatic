# What others report about the clocksource watchdog line with Curve Optimizer and PBO, 2026-12-15

This file is an unapproved and non-final research report on what others report,
and what kernel maintainers and AMD say,
about the kernel line `clocksource: Watchdog remote CPU N read timed out` on AMD Ryzen machines,
especially with Curve Optimizer and Precision Boost Overdrive.
A Pi run on the project's writer wrote it,
and nobody has checked it.
It cites no owner acceptance.
It reads the web and the repository only,
and it changes nothing.

## The three answers first

### Does anything tie this line to Curve Optimizer or PBO

No source found ties the exact line `clocksource: Watchdog remote CPU N read timed out` to Curve Optimizer or Precision Boost Overdrive.
Kernel maintainers describe the line as a missed 50 microsecond inter-CPU handshake.
The commit that added the wording names "delayed reaction of the remote CPU to the SMP function call" and "the latency of the control variable cache line",
and says that under high contention the check is less accurate.
Thomas Gleixner wrote of the line:
"Nothing to worry about.
The message is mostly informal."
Reports of the exact line on AMD Ryzen machines name Ryzen 9 3950X,
Ryzen 9 7940HS,
Ryzen 7 7735HS,
Ryzen 5 2400G and other CPUs,
and none of them mentions Curve Optimizer or PBO.
The closest indirect tie is a different symptom:
an EndeavourOS thread on a Ryzen 9 9950X3D2 needed a positive Curve Optimizer offset of +10 on core 2 to stop core-2 soft lockups and freezes.
That is a soft lockup in a journal,
not this clocksource line,
and the change raised voltage on core 2 rather than lowering it.
So the direct tie is absent,
and the indirect plausibility that a weak core 2 could answer late is weak,
while a busy machine is a named cause in the kernel commit itself.

### What an unstable one-core offset would leave, and what the records hold

An unstable per-core offset is reported to leave corrected or uncorrected machine-check errors (`mce: [Hardware Error]` on Linux,
WHEA Event 18 or 19 on Windows),
segmentation faults or application crashes,
or a hang or reboot,
typically at idle or light single-core boost and often on the same core.
The two repository pages hold none of that near either moment.
Both moments have no machine-check line,
no change in the `MCE`,
`THR` or `DFR` counters,
and no TSC-unstable line,
and the clocksource stayed `tsc`.
On 2026-11-29 the watcher holds 56 `fatal-signal` records from Git wrapper container test processes,
all signal 6 (ABRT),
between 11:04:30Z and 11:08:56Z,
about three minutes after the line.
The pages do not tie them to core 2 or to a voltage offset.
On 2026-12-15 the watcher holds only the single `stall` record,
because the system journal stored no entry that morning.
Both moments also lack a complete system journal,
so the absence is not proof that nothing happened,
but the expected signature of an unstable core is not in these records.

### What reading or test would tell an unstable core 2 from a busy machine

The direct test is a single-core load pinned to physical core 2,
logical CPUs 2 and 18,
while checking for machine-check lines,
WHEA events,
segfaults,
crashes,
and whether the clocksource line appears while only that core is loaded.
On Windows that is CoreCycler with Prime95 SSE small FFTs,
y-cruncher,
Linpack or AIDA64,
cycling through cores.
On Linux the owner could pin a single-threaded Prime95 or y-cruncher to CPU 2,
or use a per-core tool such as `zensmu test`,
and watch `journalctl -k` for `mce` and `Hardware Error`.
The cost is time and a firmware change:
sources give one to two hours per core as a minimum and overnight or a day or more for confidence,
and a full 16-core CoreCycler pass multiplies that by the core count.
The machine would also need a reboot into BIOS to compare with Curve Optimizer and PBO at defaults,
or with core 2's offset moved a step toward zero.
Because the line prints once per boot,
its absence after one boot is weak evidence.
A cheaper reading for the next occurrence is the kernel trace the repository page already describes:
ftrace or kprobes on the three `WD_CPU_TIMEOUT` sites and on CPU 2,
plus interrupt and frequency traces on CPU 2.
That costs root and waiting for a rare event,
and it separates a kernel delay from a busy machine better than a log line.
The choice is the owner's.

## Sources by kind

Upstream kernel commits are marked as maintainer statements because their committers are subsystem maintainers.
Forum posts that show logs or completed tests are marked as measured reports;
guides and posts without logs are marked as anecdotes.

### Kernel source, commits and mailing lists

- **Thomas Gleixner,
  `clocksource: Rewrite watchdog code completely`** (2026-03-17,
  committed 2026-03-20),
  maintainer or vendor statement.
  [commit 763aacf86f1b][c763] and [lore patch 5/5][l763].
  It says:
  "This still can suffer from delayed reaction of the remote CPU to the SMP function call and the latency of the control variable cache line.
  But this latency is not affecting correctness."
  The same message says:
  "Under high contention this becomes obviously less accurate,
  but still detects slow skews reliably",
  and names "firmware manipulating the TSC to hide SMI time" as the old problem.

- **Thomas Gleixner,
  reply in the rewrite thread** (2026-02-02),
  maintainer or vendor statement.
  [rewrite thread][gthread].
  On remote CPU idle states:
  "Right.
  Idle is definitely an issue when the remote CPU is in a deep C-state."
  He also raises the cost to the boot CPU:
  "My concern is that the control CPU might spin there for a millisecond with interrupts disabled,
  which is not really desired especially not on RT systems."

- **Thomas Gleixner,
  reply in the rewrite thread** (2026-02-23),
  maintainer or vendor statement.
  [rewrite thread][gthread].
  On the log level of this line:
  "Something like the below should work even with 50us.
  I left the print at INFO level for now.
  We can either change it to pr_info_once() or to debug as you said."

- **Thomas Gleixner,
  reply to `Watchdog remote CPU read timed out`** (2026-10-25),
  maintainer or vendor statement.
  [Openwall archive][tglxreply].
  Answering a report of repeated timeouts:
  "Nothing to worry about.
  The message is mostly informal."

- **Jiri Wiesner,
  `clocksource: Skip watchdog check for large watchdog intervals`** (2024-01-25),
  maintainer or vendor statement.
  [commit 644649553508][c644].
  The older line appears on an 8-NUMA-node machine:
  "clocksource:
  timekeeping watchdog on CPU373:
  Marking clocksource 'tsc' as unstable because the skew is too large:".
  The commit names the cause it fixed:
  "Since the watchdog is executed in softirq context the expiration of the watchdog timer can get severely delayed on account of a ksoftirqd thread not getting to run in a timely manner."

- **Feng Tang,
  `clocksource: Scale the watchdog read retries automatically`** (2024-02-21),
  maintainer or vendor statement.
  [commit 2ed08e4bc532][c2ed].
  It quotes the older read-back-delay line on an 8-socket server under stress:
  "wd-tsc-wd excessive read-back delay of 153560ns vs. limit of 125000ns",
  and says:
  "for platform with a large number of CPUs,
  there are sporadic big or huge read latencies while reading the watchog/clocksource during boot or when system is under stress work load".

- **Mani Tofigh,
  `clocksource: Use the clocksource under test for the skew check timeout`** (2026-11-13,
  committed 2026-11-30),
  maintainer or vendor statement.
  [commit a4c1fbf82cef][ca4c] and [patch thread][pa4c].
  It separates a timeout from a stalled remote CPU:
  "Also,
  when the remote CPU still hasn't answered by the next watchdog round,
  report it as stalled and mark the clocksource unstable instead of retrying forever."
  Its reproducer is a boot with `clocksource=jiffies` and two vCPUs on one host core,
  not a Curve Optimizer test.

- **AMD,
  `Intermittent System Stutter Experienced with fTPM Enabled on Windows 10 and 11`** (article PA-410,
  undated,
  read 2026-12-15),
  maintainer or vendor statement.
  [AMD PA-410][pa410].
  "AMD has determined that select AMD Ryzen system configurations may intermittently perform extended fTPM-related memory transactions in SPI flash memory ('SPIROM') located on the motherboard,
  which can lead to temporary pauses in system interactivity or responsiveness until the transaction is concluded."
  The workaround is a BIOS update or a discrete TPM.

- **AMD,
  `Troubleshooting Tips for Resolving System Stability Issues`** (article TS-TIPS,
  undated,
  read 2026-12-15),
  maintainer or vendor statement.
  [AMD TS-TIPS][tstips].
  It lists "Unstable overclocking and overheating" among causes of "random reboots,
  crashes and hangs,
  TDRs,
  BSODs,
  and WHEA hardware error events",
  and advises:
  "verify the Power Supply Idle Control option in the BIOS is set to Typical".

- **AMD,
  `FAQ - Curve Optimizer Feature in Ryzen Master`** (undated PDF,
  read 2026-12-15),
  maintainer or vendor statement.
  [AMD Curve Optimizer FAQ][cofaq].
  On automatic derived values:
  "Ryzen Master derived values are completely based on the stress test and the duration for which it is run during the derivation process.
  So applying the values as is may result in system stability issues and users are advised to further adjust the derived values using Difference Offset Value,
  after verifying stability with their own workloads."
  The documented stress test duration in the FAQ is 600 seconds.

- **AMD,
  `Ryzen Master Release Notes (2.14.3.5040)`** (2026-03-13),
  maintainer or vendor statement.
  [AMD release notes][rmrn].
  On the built-in stress test:
  "stress test (activated through the features 'Apply & Test' or 'Curve Optimizer Automatic') might not fully stress the CPU or might require additional time to apply maximum stress.
  In such situations,
  consider increasing the stress test duration from the settings page".

- **Mario Limonciello (AMD),
  `tpm: disable hwrng for fTPM on some AMD designs`** (2023-03-12),
  maintainer or vendor statement.
  [commit f1324bbc4011][cf132].
  It records AMD's advisory:
  "AMD has issued an advisory indicating that having fTPM enabled in BIOS can cause 'stuttering' in the OS.",
  and says:
  "However,
  all uses of /dev/hwrng result in unacceptable stuttering."

### Measured reports

- **Michal Pecio,
  `Watchdog remote CPU read timed out`** (2026-08-30),
  measured report.
  [Openwall archive][pecio].
  He shows debug prints and reports:
  "With a few debug prints,
  I found that watchdog_wait_seq() fails every few seconds,
  usually on CPU 0 but sporadically on others too."
  He also measured the timeout:
  "Increasing WATCHDOG_DEFAULT_TIMEOUT_NS to 100us makes it go away,
  at least for a few minutes (I will try longer uptime later)."

- **Daniel J.
  Blueman,
  rewrite thread measurements** (2026-02-02 and 2026-03-15),
  measured report.
  [rewrite thread][gthread].
  On a 1920-thread 16-socket BullSequana system:
  "At 1920 threads,
  the default timeout threshold of 20us triggers continuous warnings at idle,
  however 1000us causes none under an 8 hour adverse workload [1];
  no HPET fallback was seen."
  He also reports a 500us threshold causes a low rate of timeouts and lists examples such as `clocksource: Watchdog remote CPU 1807 read timed out`.

- **Dr. David Alan Gilbert,
  `[REGRESSION] Random 'clocksource: Watchdog remote CPU ?? read timed out'`** (2026-08-03),
  measured report.
  [Openwall archive][gilbert].
  On an AMD Ryzen 9 3950X with Fedora kernel `7.1.5-201.fc44.x86_64`:
  "I've noticed in my logs on every boot since 7.1.x a:
  [ 6.749566] clocksource:
  Watchdog remote CPU 11 read timed out with the CPU being different each time."
  He adds:
  "There's no apparent bad side effects or anything,
  but it seemed worth reporting and I noticed It's only one each boot as far as I can tell."
  The shown boots name CPUs 11,
  26,
  24 and 31.

- **NvD Ss,
  `Re: [PATCH] x86/tsc: Require a deviating refined calibration to be reproduced`** (2026-10-04),
  measured report.
  [Openwall archive][nvd].
  On an AMD Ryzen 5 2400G with CachyOS kernels `6.18.52-1-cachyos-lts` and `7.2.8-2-cachyos`:
  "There was one:
  clocksource:
  Watchdog remote CPU 6 read timed out message during this cold boot,
  but TSC was not subsequently marked unstable."
  His warm boots show the older line marking TSC unstable and falling back to HPET,
  while the cold boot keeps `tsc`.

- **Gentoo bug 982669** (2026-09-16),
  measured report.
  [Gentoo bug 982669][gentoo].
  On an AMD Ryzen 9 7940HS,
  the log begins:
  `[ 8.075668] clocksource: Watchdog remote CPU 14 read timed out` followed by `sched: CPU 3 need_resched set for > 101008402 ns (101 ticks) without schedule`.
  The reporter guesses:
  "I guess,
  it can be amd znver4 related.",
  and says:
  "experienced system random freezes while that thing was present in dmesg."

- **Fedora Discussion,
  `Repeated kernel panics, CPU watchdog timeouts, and power-profile freezes on Ryzen 7 7735HS`** (2026-11-21),
  measured report.
  [Fedora Discussion][fedora].
  On a Lenovo Ryzen 7 7735HS laptop:
  "Multiple Fedora boots have contained messages similar to:
  clocksource:
  Watchdog remote CPU 2 read timed out clocksource:
  Watchdog remote CPU 3 read timed out clocksource:
  Watchdog remote CPU 4 read timed out".
  "The affected CPU number varies."
  The thread also reports Windows `CLOCK_WATCHDOG_TIMEOUT` 0x101,
  early Linux panics on CPU 6,
  no MCE errors from `rasdaemon`,
  and asks about `acpi_idle` C3,
  AMD P-State EPP,
  CPPC and Lenovo firmware.

- **Launchpad bug 2166715,
  `Clocksource watchdog intermittently demotes TSC to HPET on Ryzen 7 5700G`** (2026-09-06),
  measured report.
  [Launchpad 2166715][lp].
  It shows the older line at about 2.1 seconds into boot:
  `clocksource: timekeeping watchdog on CPU3: Marking clocksource 'tsc' as unstable because the skew is too large:`
  and `clocksource: Clocksource 'tsc' skewed -3483116 ns (-3 ms) over watchdog`.
  The reporter notes the same kernel and configuration boot to `tsc` other times.

- **Arch Linux Forums,
  `AMD 7735U: Marking clocksource 'tsc' as unstable`** (2025-04-01),
  measured report.
  [Arch forum][arch].
  On a Lenovo Yoga 7 14ARP8 with Ryzen 7 7735U:
  `clocksource: timekeeping watchdog on CPU0: Marking clocksource 'tsc' as unstable because the skew is too large:`
  and "The CPU number is also not always the same,
  but can be anything from 0-15."
  The reporter adds:
  "I haven't noticed any problem with the system otherwise".

- **Framework Community,
  Laptop 13 Ryzen 7040 BIOS 3.07 thread** (2025-03-11),
  measured report.
  [Framework Community][framework].
  After a BIOS update on Manjaro kernel `6.12.17-1`:
  `clocksource: timekeeping watchdog on CPU11: Marking clocksource 'tsc' as unstable because the skew is too large:`
  with a skew of 527728 ns over 506125638 ns,
  followed by the TSC-unstable line and a switch to `hpet`.

- **XCP-ng forum,
  `Large 'steal time' inside VMs but host CPU is not overloaded`** (2024-09-29),
  measured report.
  [XCP-ng forum][xcp].
  On an AMD Ryzen 9 7950X3D host:
  `clocksource: timekeeping watchdog on CPU1: Marking clocksource 'tsc' as unstable because the skew is too large:`
  and "Magically,
  the solution was to reboot the host!"

- **EndeavourOS forum,
  `Arch Linux, Ryzen, and random system freezes`** (2026-11-18),
  measured report.
  [EndeavourOS forum][endeavour].
  On a Ryzen 9 9950X3D2,
  the journal shows:
  `watchdog: BUG: soft lockup - CPU#2 stuck for 26s!`
  and the poster later says:
  "It seems like even+10 Curve Optimizer on core 2 isn't enough."
  The settings that helped were:
  "Global C-State Control,
  from Auto to Disable" and "Curve Optimizer and switch it from Auto to either Per Core or All Cores and set a positive magnitude of +10 to core 2/all cores".
  This is a core-2 soft lockup fixed by a positive offset,
  not this clocksource line.

- **CachyOS Forum,
  `Spontaneous hard reboots exclusively during light usage, idling, and boot-ups`** (2026-08-12),
  measured report.
  [CachyOS forum MCE][cachyos].
  On a Lenovo Ryzen 7 7435HS laptop:
  "corrected machine-check exceptions (MCEs) on a single physical CPU core" with `kernel: mce: [Hardware Error]: Machine check events logged` and `CPU:2 ... MC0_STATUS ... 0x9c20400001010135`.
  The summary says the problem "is not resolved by disabling PBO/Curve Optimizer or capping max CPU frequency".
  Disabling CPUs 2 and 3 stopped the crashes for the rest of that day.

- **steveseguin,
  `Freeze evidence: soft lockup on an idle boot`** (2026-09-19),
  measured report.
  [b70 notes][b70].
  On a Zen 3 Threadripper PRO 5955WX the journal shows:
  `clocksource: Long readout interval, skipping watchdog check: cs_nsec: 6035009078 wd_nsec: 6035005845` and a soft lockup on CPU 9.
  The author calls the six-second gap a whole-platform stall:
  "That is the signature of a System Management Interrupt or a firmware/power-management stop,
  not of a kernel bug on one core."
  He recommends Power Supply Idle Control set to Typical Current Idle.

- **Jiri Wiesner,
  `[PATCH] clocksource: Use same threshold for read-back delay and time skew`** (2026-01-16),
  measured report.
  [Jiri Wiesner patch][jiri].
  On an SMI or NMI between readouts:
  "When an SMI or NMI is received between the first watchdog read and the clocksource read and servicing this interrupt takes more time than the threshold for evaluating time skew but also less time than read-back delay threshold,
  the readouts will pass the read-back delay threshold but the clocksource watchdog will mark the clocksource unstable on account of time skew.
  This decision is incorrect."
  The patch quotes a production-machine log with `timekeeping watchdog on CPU556: Marking clocksource 'tsc' as unstable because the skew is too large`.

- **sp00n,
  CoreCycler README** (read 2026-12-15),
  measured report.
  [CoreCycler][corecycler].
  It describes the test:
  "This script will run your selected stress test (Prime95,
  y-cruncher,
  Aida64) with only one (or two) worker threads and sets the affinity of the stress test process alternating to each physical core,
  cycling through all of them."
  On one 5900X:
  "I was able to run a Prime95 all-core stress test for 24 hours with an additional Boost Override of +75 MHz and a Curve Optimizer setting of -30 on all cores.
  However,
  when using this script,
  and with +0 MHz Boost Override,
  I needed to go down to -9 on one core to have it run stable".
  On duration:
  "Basically as long as you can.
  If you aim for a '12h prime-stable setup',
  you'd need to run every single core for 12 hours,
  which for a processor with 12 cores like the 5900X would sum up to a total of 144 hours of stress testing."

- **Proxmox VE 9.2 and Ryzen sudden reboots** (2026-07-18),
  measured report.
  [Proxmox blog][proxmox].
  The host log says:
  `x86/amd: Previous system reset reason [0x08000800]: an uncorrected error caused a data fabric sync flood event`.
  The author says stability returned after disabling "Global C-state Control" in BIOS,
  with the caveat that this is a technical estimate from logs and a BIOS change,
  not an official kernel finding.

- **Microsoft Q&A,
  `How to Fix PC Keep Restart Randomly`** (2025-12-26),
  measured report.
  [Microsoft Q&A][msqa].
  It shows a WHEA Event 18 record:
  "A fatal hardware error has occurred.
  Reported by component:
  Processor Core Error Source:
  Machine Check Exception Error Type:
  Cache Hierarchy Error Processor APIC ID:
  15" on an AMD Ryzen 7 5800X,
  and the reply lists "BIOS configuration issues (XMP / PBO / Curve Optimizer enabled)" among common causes and recommends resetting BIOS defaults and disabling PBO and Curve Optimizer.

- **CachyOS Forum,
  `The "clockevents: Prevent timer interrupt starvation" patch causes lockups`** (2026-04-14),
  measured report.
  [CachyOS forum clockevents][cachylock].
  On a Ryzen 7700X:
  "Sorry,
  but this patch as of 7.0 introduced severe periodic lockups on my Ryzen 7700X machine.
  I see such messages in the log:
  clocksource:
  Long readout interval,
  skipping watchdog check:
  cs_nsec:
  2897344852 wd_nsec:
  2897356996".
  The thread also notes several CachyOS users reported the same regression,
  and a fix from Frederic Weisbecker and Thomas Gleixner was tested.

### Anecdotes and guides

- **XDA,
  `Two years of BIOS tweaking taught me that the best settings are never the first ones you'd try`** (2026-09-07),
  anecdote.
  [XDA][xda].
  On Curve Optimizer:
  "An undervolt that survives a long all-core render will often fall over at idle or under light single-threaded load,
  because that's where the chip boosts highest at the lowest current.
  A single stress run tells you almost nothing in this instance,
  and it's what CoreCycler exists for,
  walking each core individually through sustained load so you find the weak one."
  On idle crashing:
  "Switching it to Typical Current Idle keeps draw higher and the rail more stable",
  and Global C-state Control fixes some USB dropouts.

- **nohuto,
  `pbo2-uv` guide** (2025-10-20,
  README updated 2025-12-11),
  anecdote.
  [pbo2-uv][pbo2uv].
  Its testing advice:
  "Let it pass one iteration You'll probably see errors on specific cores now Reboot into UEFI,
  set the curve optimizer to Per Core Set the cores,
  which have trow a error to -25" and:
  "If corecycler can run for ~5H (or less/more - at least 1-2H) without any crashes,
  you should be done with the curve optimizer".
  It also names Prime95 small FFTs,
  y-cruncher,
  OCCT and LinPack.

- **MEFMobile,
  `AMD Curve Optimizer: A Practical Guide to Safer Ryzen Tuning`** (2026-09-23),
  anecdote.
  [MEFMobile][mef].
  It names CoreCycler,
  OCCT,
  Prime95,
  y-cruncher and Cinebench,
  and gives durations:
  "A short run catches obvious problems;
  one to several hours may reveal more;
  overnight or longer mixed testing and several days of normal use provide further evidence.
  No single duration guarantees stability."
  It also notes AMD's automatic stress test duration can be set from 10 to 600 seconds and that derived values depend on duration.

- **Vectree,
  `Diagnosing WHEA-Logger Event 18 and 19 machine check errors and APIC ID to core mapping on AMD Ryzen`** (2026-11-30),
  anecdote.
  [Vectree WHEA][vectree].
  It reads WHEA Event 18 as an uncorrectable machine check,
  Event 19 as corrected,
  and says:
  "Crashes at idle or light load (browsing,
  video playback) are a classic sign of too much negative Curve Optimizer."
  It describes CoreCycler as running Prime95,
  y-cruncher,
  Linpack or AIDA64 on one core at a time so that core reaches its highest single-thread boost.

- **brauliobo,
  `zensmu` README** (2026-11-25,
  read 2026-12-15),
  anecdote.
  [zensmu][zensmu].
  It offers a Linux per-core Curve Optimizer test path:
  "per-core CO stability tester (`zensmu test`),
  CSV/JSONL/Phoronix Test Suite recording (`zensmu record`),
  and unprivileged Prometheus exporter".
  Example commands include `sudo zensmu test --duration 30s --workload mixed --rollback-on-fail` and `sudo zensmu sweep --steps 0,-10,-15,-20,-25,-30 --markdown`.
  It uses the third-party `ryzen_smu` DKMS module and root for writes.

- **Gentoo Wiki,
  `Ryzen`** (read 2026-12-15),
  anecdote.
  [Gentoo Wiki Ryzen][gentoowiki].
  Under `Random reboots with mce events`,
  it says:
  "Likely due to errata 1109 a Ryzen system may encounter random,
  spontaneous reboots with MCE hardware errors being logged on startup."
  Its suggested workarounds include `idle=nomwait`,
  modifying "Power Supply Idle Control" in the BIOS,
  and disabling C-states.

## How people test a per-core Curve Optimizer offset

Only the named tests and what their sources say they load and how long they run are recorded here.
None was run for this report.

- **CoreCycler**:
  a PowerShell script that runs Prime95,
  y-cruncher,
  AIDA64 or Linpack with one or two worker threads and moves process affinity through each physical core in turn.
  The default is Prime95 without AVX and AVX2 on huge FFTs,
  and the author recommends SSE for the highest single-core boost,
  and also testing AVX,
  AVX2 and AVX-512 loads because each hits different points on the curve.
  Durations:
  from one to two hours per core as a minimum in guides,
  about 5 hours in the pbo2-uv guide,
  and 12 hours per core (144 hours for a 12-core CPU) for a 12-hour Prime-stable target in the CoreCycler README.
  A full 16-core pass at 12 hours per core would be 192 hours.

- **Prime95**:
  small FFTs or huge FFTs;
  SSE small FFTs are light enough to let one core reach its highest boost and expose low-load offset failures,
  while all-core AVX workloads push power and heat.
  Guides use small FFTs for 30 to 60 minutes,
  1 to 2 hours,
  or short runs for thermal behavior,
  and CoreCycler uses it per core.

- **y-cruncher**:
  vector and memory-heavy stress;
  CoreCycler can run it per core,
  guides ask for all tests or specific tests such as 2.5b and P4P or Kagari,
  and it is also used for memory and fabric testing.

- **OCCT**:
  CPU tests with variable load profiles,
  core cycling,
  or large data set;
  guides give 15 to 30 minutes for CPU variable load and 30 to 60 minutes for the large data set,
  with longer 4-hour runs in some industrial advice.

- **Cinebench R23 or R24**:
  quick single-core and multi-core benchmark loops,
  often 10 minutes;
  every source says it is not sufficient alone because it can complete on an unstable core.

- **Linpack,
  AIDA64,
  TestMem5,
  MemTest86,
  Prime95 large FFTs**:
  named for per-core or memory and thermal stress;
  TestMem5 and MemTest86 test memory rather than the core offset.

- **Ryzen Master built-in stress test**:
  Automatic Curve Optimizer and Apply and Test use a stress test with a duration from 10 to 600 seconds;
  AMD says it might not fully stress the CPU and that derived values still need validation with the user's workloads.

- **`zensmu test` and `zensmu sweep`**:
  Linux tools using the `ryzen_smu` kernel module;
  the README shows a 30-second mixed-workload test,
  a sweep with steps from 0 to -30,
  and an optional external `stress-ng` command for all-core stress.

## Queries that found nothing

No search returned a report that ties the exact line `clocksource: Watchdog remote CPU N read timed out` to Curve Optimizer or Precision Boost Overdrive,
nor a report that makes this line the first or only sign of an unstable per-core offset.

Queries run (verbatim):

- `"Watchdog remote CPU" "read timed out" clocksource Ryzen`
- `"Watchdog remote CPU" "read timed out" Curve Optimizer`
- `"Watchdog remote CPU" "Curve Optimizer"`
- `"Watchdog remote CPU" "PBO" OR "undervolt" OR "offset"`
- `"Watchdog remote CPU" "Curve Optimizer" OR "PBO" OR "Precision Boost Overdrive"`
- `"Watchdog remote CPU" "Curve Optimizer" OR "PBO" reddit OR forum Ryzen`
- `"clocksource: Watchdog remote CPU" "Curve Optimizer" Ryzen linux`
- `"clocksource: Watchdog remote CPU" "undervolt" OR "offset" OR "EXPO" OR "C-State"`
- `"clocksource: timekeeping watchdog on CPU" Ryzen 7000 7950X`
- `"clocksource: timekeeping watchdog on CPU" "Curve Optimizer" OR "undervolt" OR "PBO"`
- `"clocksource: timekeeping watchdog on CPU" "Curve Optimizer" Ryzen`
- `"Marking clocksource 'tsc' as unstable because the skew is too large" Ryzen`
- `"Watchdog remote CPU" "read timed out" 7950X OR 7700X OR 7800X3D OR 9950X`
- `site:lore.kernel.org "Watchdog remote CPU" "read timed out"`
- `site:discuss.cachyos.org "Watchdog remote CPU"`
- `site:bbs.archlinux.org "Watchdog remote CPU"`
- `site:bugzilla.kernel.org "Watchdog remote CPU"`
- `"Global C-State Control" OR "Power Supply Idle Control" Ryzen 7000 linux instability crash`
- `AMD fTPM stutter Ryzen 7000 linux kernel clocksource watchdog or freeze`

Notes on what the empty results mean:

- The CachyOS,
  Arch BBS and kernel Bugzilla site searches returned unrelated watchdog threads or no exact-line report,
  not a report of this line with Curve Optimizer or PBO.
- The lore search found the rewrite thread and later timeout threads,
  not a Curve Optimizer or PBO report.
- Searches for the older lines found Launchpad 2166715,
  Arch forum and Framework reports,
  and the kernel commits that explain false alarms from large intervals,
  SMI or NMI,
  and heavy load,
  but no Curve Optimizer or PBO tie.
- Searches for Curve Optimizer instability found MCE,
  WHEA,
  segfault and soft-lockup reports,
  including one core-2 soft lockup fixed by a positive Curve Optimizer offset,
  but none reported this clocksource line.

## Limits and what was not checked

- The CachyOS patch sets for the running kernels were not read;
  the kernel statements here come from upstream commits and those threads.
- No forum thread or mailing-list post was found that tested this line with Curve Optimizer or PBO turned on and off on the same machine.
- The two repository pages do not say which firmware settings the owner changed on 2026-11-29,
  so this report does not assume Curve Optimizer or PBO is on.
- Reddit and hardware forums were searched through web search results;
  threads not indexed by the search providers were not read.
- No test,
  trace,
  firmware change or stability tool was run for this report.
- The lint check was run with `mise exec -- monochromatic-lint --config monochromatic-lint.config.jsonc`;
  the final run exited 0 with no finding;
  earlier failed runs are kept as `keep/lint-check-1.log`,
  `keep/lint-check-2.log`,
  `keep/lint-check-3.log` and `keep/lint-check-4.log`.

[c763]: https://github.com/torvalds/linux/commit/763aacf86f1baefb134c70813aa8c72d1675d738#:~:text=delayed%20reaction%20of%20the%20remote%20CPU
[l763]: https://lore.kernel.org/all/20260123231521.926490888@kernel.org/#:~:text=delayed%20reaction%20of%20the%20remote%20CPU
[gthread]: https://lore-kernel.gnuweeb.org/linux-parisc/87y0k21vro.ffs@tglx/t/#u#:~:text=Idle%20is%20definitely%20an%20issue
[tglxreply]: https://lists.openwall.net/linux-kernel/2026/10/25/979#:~:text=Nothing%20to%20worry%20about
[c644]: https://github.com/torvalds/linux/commit/644649553508b9bacf0fc7a5bdc4f9e0165576a5#:~:text=ksoftirqd%20thread
[c2ed]: https://github.com/torvalds/linux/commit/2ed08e4bc53298db3f87b528cd804cb0cce066a9#:~:text=excessive%20read-back%20delay
[ca4c]: https://patchew.org/linux/179605153445.1190409.2220841781907714895.tip-bot2@tip-bot2/#:~:text=report%20it%20as%20stalled
[pa4c]: https://patchew.org/linux/20261113-clocksource-skew-timeout-v2-1-9361d9a18262@columbia.edu/#:~:text=report%20it%20as%20stalled
[pa410]: https://www.amd.com/en/resources/support-articles/faqs/pa-410.html#:~:text=extended%20fTPM-related%20memory%20transactions
[tstips]: https://www.amd.com/en/resources/support-articles/faqs/TS-TIPS.html#:~:text=Unstable%20overclocking%20and%20overheating
[cofaq]: https://www.amd.com/system/files/documents/faq-curve-optimizer.pdf#:~:text=Ryzen%20Master%20derived%20values%20are%20completely%20based%20on%20the%20stress%20test
[rmrn]: https://www.amd.com/en/resources/support-articles/release-notes/RN-RYZEN-MASTER-2-14-3-5040.html#:~:text=might%20not%20fully%20stress%20the%20CPU
[cf132]: https://github.com/torvalds/linux/commit/f1324bbc4011ed8aef3f4552210fc429bcd616da#:~:text=having%20fTPM%20enabled%20in%20BIOS%20can%20cause
[pecio]: https://lists.openwall.net/linux-kernel/2026/08/30/365#:~:text=watchdog_wait_seq%28%29%20fails%20every%20few%20seconds
[gilbert]: https://lists.openwall.net/linux-kernel/2026/08/03/2129#:~:text=Watchdog%20remote%20CPU%2011%20read%20timed%20out
[nvd]: https://lists.openwall.net/linux-kernel/2026/10/03/1113#:~:text=Watchdog%20remote%20CPU%206%20read%20timed%20out
[gentoo]: https://bugs.gentoo.org/982669#:~:text=Watchdog%20remote%20CPU%2014%20read%20timed%20out
[fedora]: https://discussion.fedoraproject.org/t/repeated-kernel-panics-cpu-watchdog-timeouts-and-power-profile-freezes-on-ryzen-7-7735hs-also-occurring-on-windows-11/209002#:~:text=Watchdog%20remote%20CPU%202%20read%20timed%20out
[lp]: https://bugs.launchpad.net/ubuntu/+source/linux/+bug/2166715#:~:text=timekeeping%20watchdog%20on%20CPU3
[arch]: https://bbs.archlinux.org/viewtopic.php?pid=2234763#:~:text=timekeeping%20watchdog%20on%20CPU0
[framework]: https://community.frame.work/t/framework-laptop-13-ryzen-7040-bios-3-07-release-held/65582/117#:~:text=timekeeping%20watchdog%20on%20CPU11
[xcp]: https://xcp-ng.org/forum/topic/9692/large-steal-time-inside-vms-but-host-cpu-is-not-overloaded/22#:~:text=timekeeping%20watchdog%20on%20CPU1
[endeavour]: https://forum.endeavouros.com/t/arch-linux-ryzen-and-random-system-freezes-faulty-hardware-or-textbook-issue/82634/30#:~:text=Curve%20Optimizer%20on%20core%202
[cachyos]: https://discuss.cachyos.org/t/spontaneous-hard-reboots-exclusively-during-light-usage-idling-and-boot-ups-but-never-heavy-usage/34187#:~:text=corrected%20machine-check%20exceptions
[b70]: https://raw.githubusercontent.com/steveseguin/b70-optimization-lab/refs/heads/main/experiments/ltx25-b70/notes/2026-09-19-freeze-evidence-soft-lockup.md#:~:text=System%20Management%20Interrupt
[jiri]: https://mail.openwall.com/linux-kernel/2026/01/16/2068#:~:text=When%20an%20SMI%20or%20NMI%20is%20received
[corecycler]: https://github.com/sp00n/corecycler#:~:text=This%20script%20will%20run%20your%20selected%20stress%20test
[proxmox]: https://blog.saitogo.me/blog/d157a072-8ec2-4a2b-90b0-0f769bba6443#:~:text=data%20fabric%20sync%20flood
[msqa]: https://learn.microsoft.com/en-us/answers/questions/5675161/how-to-fix-pc-keep-restart-randomly#:~:text=Cache%20Hierarchy%20Error
[cachylock]: https://patchew.org/linux/20260407083219.478203185@kernel.org/20260407083247.562657657@kernel.org/#:~:text=severe%20periodic%20lockups%20on%20my%20Ryzen%207700X
[xda]: https://www.xda-developers.com/the-bios-tweaks-that-work-are-never-the-obvious-ones-and-i-found-them-by-accident-after-two-years/#:~:text=An%20undervolt%20that%20survives%20a%20long%20all-core%20render
[pbo2uv]: https://github.com/nohuto/pbo2-uv#:~:text=If%20corecycler%20can%20run%20for
[mef]: https://mefmobile.org/amd-curve-optimizer-a-practical-guide-to-safer-ryzen-tuning/#:~:text=overnight%20or%20longer%20mixed%20testing
[vectree]: https://vectree.io/c/diagnosing-whea-logger-event-18-and-19-machine-check-errors-and-apic-id-to-core-mapping-on-amd-ryzen#:~:text=Crashes%20at%20idle%20or%20light%20load
[zensmu]: https://github.com/brauliobo/zensmu#:~:text=per-core%20CO%20stability%20tester
[gentoowiki]: https://wiki.gentoo.org/wiki/Ryzen#:~:text=Random%20reboots%20with%20mce%20events

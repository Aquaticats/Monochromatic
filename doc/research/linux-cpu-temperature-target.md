# A reboot-free Linux CPU temperature target

Unapproved feasibility research recorded 2026-11-18T21:12:44-05:00.
The research and coordinating sessions checked upstream sources and read-only host state on `7.3.5-1-cachyos`.

## Command behavior

A privileged Linux service can read a CPU temperature through hwmon and update each CPUFreq policy's
`scaling_max_freq` while the machine is running.
The CPUFreq write handler updates a live frequency QoS request.
Any host with a suitable sensor and a driver exposing CPUFreq limits can use these interfaces.
[Linux hwmon][hwmon-temps] · [Linux CPUFreq][cpufreq-limit] · [CPUFreq write handler][cpufreq-write]

- `setMaxCpuTemp 80` would set or change the target in the running service.
  The controller can start lowering the
  frequency ceiling before the reading reaches 80 °C and relax it gradually as the CPU cools.
- `setMaxCpuTemp 95` would request a 95 °C target.
  AMD specifies 95 °C as this 7950X's maximum operating temperature.
  The service could still reduce frequency as the reading approaches that target.
  [AMD Ryzen 9 7950X specifications][amd-7950x]
- `setMaxCpuTemp off` would release the service's restrictions live.
  The service needs clear ownership of the frequency settings it changes.
  The CPUFreq read handler reports the effective policy maximum and the write handler updates one request,
  so restoring a snapshot can inadvertently make another restriction persist.
  [CPUFreq read handler][cpufreq-read] · [CPUFreq write handler][cpufreq-write]

Sampling delay,
thermal inertia and the available frequency range can lead to brief overshoot.
The controller should report when the CPU remains above target at its lowest allowed ceiling.
Workload tests would establish the observed overshoot,
frequency response and release behavior on this machine.
[Linux thermal power allocator][thermal-overshoot]

## Workstation evidence

- The read-only probe of the 7950X found `k10temp` exposing `Tctl`,
  `Tccd1` and `Tccd2`.
  A portable implementation can select CPU sensor inputs by hardware and channel identity.
  The previous experiment targeted the highest value from the temperature control and chiplet inputs.
  [Linux k10temp][k10temp] · [Linux hwmon][hwmon-temps]
- All 32 CPUFreq policies expose a root-owned `0644` `scaling_max_freq` and currently report
  `scaling_min_freq` of `3012481` kHz.
  The `amd-pstate-epp` driver is in active mode and passes performance limits to the hardware through CPPC.
  Applying the limit across all policies covers the host.
  Each policy's `related_cpus` lists one logical CPU on this host.
  All 32 logical CPUs are represented,
  with two threads per physical core according to `lscpu`.
  [Linux AMD P-State][amd-active] · [AMD driver source][amd-epp-update]
- The probe found 33 cooling devices and zero thermal zones.
  Powercap exposes energy counters and zero `constraint_*_power_limit_uw` files.
  The available Linux interfaces for the proposed loop are hwmon and CPUFreq.
  [Linux thermal sysfs][kernel-thermal] · [Linux powercap][powercap]
- An earlier experiment with a CPU quota peaked at 84.0 °C against an 80 °C goal.
  After switching to `power-saver` with the quota controller still running,
  the peak was 66.0 °C across 5,078 samples.
  The workload varied during the experiment.
  The existing Claude watcher uses `cpu.max` to cap one workload cgroup.
  [Experiment record][earlier-experiment] · [Claude watcher][claude-watcher] · [Linux cgroup CPU limits][cpu-max]

Live sysfs writes,
sustained CPUFreq-based temperature regulation,
and removal of the service's frequency limits remain untested.
The code references are from upstream Linux `v7.3`.
Verification of the installed driver was read-only.

## Estimated Rust and Clap size

This estimate counts nonblank,
hand-written lines including comments.
It assumes one Rust binary,
a privileged systemd service,
a configured hwmon sensor,
and a root-owned target file that the CLI replaces atomically.
The service is the sole userspace writer of the CPUFreq ceiling it manages.

- 60 to 90 Rust lines for Clap,
  target parsing,
  and the live target file.
- 100 to 150 Rust lines to locate and read sensors and discover and update CPUFreq policies.
- 50 to 70 Rust lines for temperature feedback,
  ceilings,
  and hysteresis.
- 120 to 160 Rust lines for the daemon,
  release and restart handling,
  partial write failures,
  and diagnostics.

The estimate is 330 to 470 production Rust lines,
160 to 240 test lines,
and 50 to 80 lines of packaging
and systemd configuration.
That gives 540 to 790 owned lines before documentation.
The test budget covers threshold behavior,
fixture sysfs reads and writes,
release,
and failed writes.

Nearby code provides scale.
The file-enforcer argument excerpt at lines 43 to 104 has 58 nonblank lines,
the bash-limit Linux resource controls have 114,
and the scope registry that updates live cgroup limits has 188.
[Clap arguments][clap-arguments] · [Linux resource controls][linux-limits] · [Live limit registry][limit-registry]

## Implemented controller

At `717c0cdae0` on 2026-11-18T21:51:57-05:00 the Rust and Clap package includes the live target command,
sensor selection,
CPUFreq feedback,
and an installable systemd unit.
The implementation has 449 nonblank,
noncomment lines of production Rust and 931 with comments.
The test source has 211 nonblank lines.

Clippy,
the release build,
and all five nextest cases passed.
The staged command accepted `80`,
`95`,
and `off`,
preserved the request file on invalid input,
and ran empty-journal cleanup.
`systemd-analyze verify` checked the staged unit.
Workstation actuation and thermal tuning remain open.
[Package and installation instructions][implementation]

## Workstation activation 2026-11-18T22:07:48-05:00

The user's `sudo setMaxCpuTemp 80` returned `sudo: setMaxCpuTemp: command not found`.
The build artifact was still in the checkout and sudo's search path includes `/usr/local/bin`.
This session installed the release binary at `/usr/local/bin/setMaxCpuTemp`,
configured `k10temp`'s `Tctl`,
`Tccd1`,
and `Tccd2`,
and enabled and started `set-max-cpu-temp.service`.

The command succeeded by name through sudo and the running service's target file held `80`.
All 32 CPUFreq policies started at their hardware maxima.
The first check after activation found all 32 below those maxima.
Sustained thermal behavior at the target remains open.

The manual path `/usr/local/bin/setMaxCpuTemp` is temporary.
The installation and the systemd unit will move to
an `mpm`-managed path after the system-toolchain preference lands in `mpm-shadow`.
[Installation migration][mpm-install] · [System-toolchain preference][mpm-preference]

## Measured accuracy of the step controller 2026-12-15T07:48:00-05:00

The owner reported on 2026-12-15 that `setMaxCpuTemp` "seems to be really inaccurate".
A Claude Code session (Fable 5.2) measured the installed service on the 7950X workstation:
kernel `7.3.8-1-cachyos`,
`amd-pstate-epp` in active mode,
boost on,
an MSI MAG B850 TOMAHAWK MAX WIFI board.
No other model vendor and no person has checked these measurements.
Every figure comes from real work on the host;
no load was generated for it.

### Owner constraint on interfaces

The owner said during this measurement:
"We are not gonna use unofficial undocumented interfaces."
This session reads that as keeping the controller to interfaces the kernel or the hardware vendor documents
(hwmon,
CPUFreq,
powercap,
the thermal sysfs),
and as excluding tools that send undocumented firmware commands,
writes to model-specific registers,
and out-of-tree kernel modules.
The board sensor driver `nct6687` on this host is an out-of-tree DKMS module
(`modinfo nct6687` reports a path under `updates/dkms`),
so no option reads it.

### Method

The service logs neither its target nor its samples,
so past targets were recovered from the journal records sudo keeps of each `setMaxCpuTemp` call:

- 2026-12-09T05:49:55-05:00 `off`,
  followed by two reboots
- 2026-12-10T18:47:06-05:00 `85`
- 2026-12-11T11:24:55-05:00 `off`
- 2026-12-11T12:17:57-05:00 `85`
- 2026-12-15T06:46:46-05:00 `90`
- 2026-12-15T07:00:05-05:00 `off`,
  followed by a reboot
- 2026-12-15T07:26:08-05:00 `90`

Long-run behaviour comes from the ten-second samples that `claude-cpu-watch` already writes to
`~/.local/share/claude-cpu-cap/samples/`,
split by those targets.
"Under load" means samples whose one-minute load average was at least 16,
half the thread count.
[Claude watcher][claude-watcher]

Short-run behaviour comes from two captures at 100 ms with the target at 90 °C:
180 s from 2026-12-15T07:28:57-05:00
and 300 s from 2026-12-15T07:34:45-05:00.
Each sample read `Tctl`,
`Tccd1`,
`Tccd2`,
every policy's `scaling_max_freq` and `scaling_cur_freq`,
and per-CPU busy time from `/proc/stat`.
A "busy CPU" spent at least half of the 100 ms outside idle.
The capture files were scratch;
the figures in this section are the record.

### Findings

#### Tctl settles about six degrees under the target

With the target at 85 °C
(38,401 samples,
6,530 of them under load),
`Tctl` under load had a mean of 79.2 °C,
a median of 79.3,
a 95th percentile of 81.6
and a maximum of 85.3.
It was under 82 °C in 96.7% of those samples,
between 79 and 82 in 53.4%,
and at or over 85 in 0.02%.

The control arm is the 53 minutes on 2026-12-11 when the target was `off` during the same sustained work
(317 samples):
`Tctl` had a median of 88.3 °C and a maximum of 94.9.
The service therefore does lower the temperature,
and lowers it about six degrees further than asked.

The average clock under load was 5,078 MHz in the three hours before that window and 5,029 MHz in the three after,
against 5,282 MHz inside it.
The one-minute load medians were 35.6,
39.0
and 45.4,
so the work was similar but not identical.

#### Chiplet readings exceed the target while Tctl does not

In the same 85 °C samples under load,
the highest of the three selected readings had a 95th percentile of 85.3 °C,
a 99th of 88.5
and a maximum of 93.5,
and was at or over the target in 6.0% of them.
At 90 °C the two captures peaked at 92.5 and 97.75 °C on `Tccd1`,
while `Tctl` peaked at 89.4 and 88.0.

The service barely moves those peaks.
With the target `off` the highest reading peaked at 95.4 and 95.3 °C in the two control windows,
against 93.5 °C at a target of 85:
about two degrees,
while the median of `Tctl` under load moved nine against the 53-minute window
and four against the window of 35 hours.

`Tccd1` changed by as much as 31.9 °C between consecutive 100 ms samples.
`Tctl` changed by at most 3.25 °C in 100 ms and 10.5 °C in 500 ms.
The service samples every 500 ms,
so a chiplet reading it compares is one instant of a signal that moves faster than its period.
In the second capture,
`Tctl` was under the 87 °C cut threshold at the nearest sample for seven of the nine cuts.
The capture and the service sample at different instants,
so that count is approximate.

#### The ceiling moves in a sawtooth

Under sustained work the ceiling repeated one cut followed by two restores about every two seconds.
From 58 s to 66 s of the second capture it kept repeating one cut from 80 to 70 percent of the range
and two restores back to 80 by way of 75.
In frequency that is 5.31 GHz down to 5.02 and back by way of 5.17,
while `Tctl` stayed between 82.8 and 85.8 °C against the 90 °C target.
In the first capture a similar stretch of 15 s moved between 60 and 80 percent with `Tctl` at a mean of 84.0 °C.

#### The first cuts change nothing

A released policy has a ceiling of 5.88 GHz.
In 1,661 samples at that ceiling with a busy CPU,
the busy CPUs' mean frequency was under 5.60 GHz every time,
with a median of 5.50.
The first cut of ten points lands on 5.60 GHz,
so it constrains nothing,
and a cut only takes effect once the ceiling passes under the frequency the cores already run at.

#### The kernel honours the ceiling in active mode

In all 3,003 samples of the second capture no policy reported a frequency more than 1% over its ceiling.
At each lowered ceiling the busy CPUs ran at it:
5.27 GHz under a 5.31 GHz ceiling,
5.00 under 5.02,
4.70 under 4.73.
This closes the open item on live kernel write verification for this host.

#### No recorded run lost a target to a reboot

The target file lives under `/run`,
which a boot empties,
and a missing file reads as `off`.
In both reboots these records cover,
the last call before the reboot was already `off`:
at 2026-12-09T05:49:55-05:00 and at 2026-12-15T07:00:05-05:00.
The 35 hours 42 minutes without a target after the boot of 2026-12-09T07:04:36-05:00 were therefore the owner's setting,
and keeping the target across reboots would not have changed them.
That window serves as a second control arm:
`Tctl` under load had a median of 83.5 °C,
and `Tctl` reached 92.5 °C overall.

#### Loop cost and the power counter

systemd reported 3 min 27 s of CPU time for the service over 5 d 23 h 56 min at the 500 ms period,
0.04% of one thread.
`/sys/class/powercap/intel-rapl:0/energy_uj` (zone name `package-0`) is readable by root only;
two reads half a second apart gave 96 W.
[Linux powercap][powercap]

### Causes in the code

- `adjust_ceiling` in `package/cpu-temperature/cli/src/feedback.rs` cuts from `target - margin`,
  restores only at or under `target - margin * 2`,
  and holds between the two.
  With the default margin of three degrees the only resting place is three to six degrees under the target,
  which is where the samples sit.
  That function was replaced on 2026-12-15 by `Law::next_ceiling` in the same file,
  commit `42d462c22b`,
  which moves a ceiling in kilohertz by the ACPI passive cooling law.
- `read_highest` in `package/cpu-temperature/cli/src/sensor.rs` takes the highest selected reading,
  and the installed configuration selects `Tctl` together with both chiplet readings.
- The steps are fixed fractions of the range from `scaling_min_freq` to `cpuinfo_max_freq`:
  5 points to restore and 10 or 20 to cut.
  On this host those are 0.14 GHz,
  0.29 GHz
  and 0.57 GHz,
  so the ceiling cannot rest at the frequency that holds the target.
- `Watcher::step` in `package/cpu-temperature/cli/src/service.rs` releases at the full range,
  so the first cut after a release starts from the hardware maximum instead of from the running frequency.
- `read_target` in `package/cpu-temperature/cli/src/target.rs` reads a missing file as `off`.
- `run` in `package/cpu-temperature/cli/src/service.rs` logs errors and recovery only.

That the hold band sets the resting place is read from the code and matches the samples.
It has not been tested by changing the margin on the running service.

## Prior art for holding a CPU temperature target

Recorded 2026-12-15T07:48:00-05:00 by the same session,
from the sources linked in each item.

### The ACPI passive cooling equation

The ACPI specification gives the operating system one equation for passive cooling:
`ΔP[%] = _TC1 * (Tn - Tn-1) + _TC2 * (Tn - Tt)`,
evaluated every `_TSP`,
where `Tn` is the current temperature and `Tt` the target.
The performance level is the previous level less that change,
clamped to the allowed range.
The first term reacts to the rate of change and the second to the distance from the target,
so the level stops moving only when the temperature rests on the target.
The specification's site answered this session's browser with a bot challenge,
so the linked sentence was confirmed in the page text a fetch returned and not in a browser.
[ACPI passive cooling][acpi-passive]

### The cputemp daemon

`cputemp` is a userspace daemon with the same sensor and actuator as this service:
it reads one hwmon `temp1_input`,
which for `k10temp` is `Tctl`,
and writes `scaling_max_freq` on every CPU.
Its law is the ACPI equation in hertz:
`nextFreq = curFreq + C1 * (targetTemp - curTemp) - C2 * (curTemp - prevTemp)`,
with both constants at 20 MHz per degree per second and a default period of one second.
Its README says AMD hosts may need `amd_pstate=passive` for the ceiling to be honoured;
the measurement on this host found the ceiling honoured in active mode.
[cputemp control law][cputemp-law]

### The kernel step-wise governor

`step_wise` moves a cooling device one state per polling interval,
up while the zone is over its trip and heating,
down while it cools.
The installed controller is of this family,
with unequal steps and a hold band.
[Linux step-wise governor][step-wise]

### The kernel power allocator governor

`power_allocator` is a PID controller "with temperature as the control input and power as the controlled output".
It adds an estimate of the power sustainable at the target,
uses a separate proportional gain over and under the target,
and accumulates the integral only while the error is under a cutoff.
It needs a thermal zone whose cooling devices report power.
This host has no thermal zone,
so the governor is a design to learn from here,
not a component to switch on.
[Linux thermal power allocator][thermal-overshoot] · [Linux thermal sysfs][kernel-thermal]

### thermald

`thermald` takes every thermal zone as a sensor and acts on cooling devices.
Its configuration manual carries an example for AMD Ryzen:
a custom sensor at the hwmon path of `Tctl`,
a passive trip point,
the `cpufreq` cooling device with a sampling period of one second,
and a start with `--ignore-cpuid-check`.
No session has run it on this host.
Its developer guide says the loop "runs every few seconds" by design,
with one-second polling near a trip.
Its default controller doubles the step on consecutive activations and releases linearly;
a PID is optional.
It measures package power from the RAPL energy counters each pass,
and can start a cut from the measured state instead of from the last limit.
Its README lists Intel drivers as what it prefers.
[thermald control loop][thermald-loop] · [thermald PID control][thermald-pid] · [thermald configuration manual][thermald-conf]

### The ACPI processor cooling devices

This host exposes one `Processor` cooling device per logical CPU,
each with four states.
The kernel defines a state as a cut of 20% of the frequency,
which is coarser than the ceiling the service already writes.
[ACPI processor passive cooling][processor-thermal]

### Control theory applied to thermal management

Skadron and coauthors compared PID variants with a response of fixed magnitude in simulation.
With PID the trigger threshold could sit within 0.2 degrees of the maximum temperature without a thermal emergency,
and the performance loss fell by 65% against the fixed response.
[Skadron, Abdelzaher and Stan, HPCA 2002][skadron-2002]

### Limits held by the processor itself

On Intel processors the kernel exposes the firmware throttle temperature as a cooling device,
`intel_tcc_cooling`.
This session did not search for an AMD counterpart in the kernel.
A search excerpt of a 3DNews review of the 7950X names a firmware setting,
`Platform Thermal Throttle Limit`,
that lowers the temperature the processor regulates itself to.
The review page returned no article text to this session's fetches,
and this board's firmware menu was not inspected,
because that needs a reboot.
Changing such a setting needs a reboot each time,
which the live target was built to avoid.
[Intel TCC cooling driver][intel-tcc]

## Proposed control law

The options,
their ranking
and the decisions waiting for the owner are in the planning record.
[Control law proposal][control-law-plan]

## Workstation configuration change 2026-12-15T08:01:29-05:00

The owner chose to have this session reconfigure the running service with no code change.
[Owner answers of 2026-12-15][owner-answers]

- `/etc/set-max-cpu-temp.conf` now holds `CPU_TEMPERATURE_SENSORS=k10temp:Tctl`,
  where it held all three `k10temp` readings.
- The drop-in `/etc/systemd/system/set-max-cpu-temp.service.d/tctl-alone-margin-one-degree.conf`
  replaces the watch command with one that adds `--margin 1`.
- The unit was restarted.
  The target of 90 °C stayed,
  because the unit preserves its runtime directory.

To undo it,
remove the drop-in,
restore the earlier line,
run `systemctl daemon-reload`
and restart the unit.

By `adjust_ceiling` the service now cuts from one degree under the target and restores from two under,
so `Tctl` is predicted to rest one to two degrees under the target.
That law was replaced on 2026-12-15 by `Law::next_ceiling` in the same file,
commit `42d462c22b`;
the configuration this section records is unchanged.

### First capture after the change

A capture of 600 s at 100 ms from 2026-12-15T08:01:48-05:00 held one episode of regulation.
The service cut when `Tctl` read 89.25 °C,
`Tctl` peaked at 89.4 °C,
and the ceiling was back at the hardware maximum three seconds later.
While the ceiling was lowered `Tctl` had a mean of 88.1 °C over 30 samples,
against 83.7 °C over 446 samples in the two captures before the change.
The ceiling was lowered in 0.5% of the samples,
against 12.0% and 7.7% before,
during work that was not the same.
`Tctl` never read 90 °C or more.
The highest chiplet reading was 92.5 °C.

This matches the prediction and supports the cause given under "Causes in the code",
on one episode.
With one degree of slack `Tctl` can reach the number:
in the captures it rose as much as 10.5 °C in 500 ms.
In the first 13 minutes after the change the watcher recorded one sample at 90.0 °C among 81 and none over it.
The capture at 100 ms held no reading at 90 °C or more among 6,002.
The comparison of the ten-second samples under load is still owed:
in the first eleven minutes after the change the watcher recorded no sample under load.

### Second capture after the change

A capture of 1,800 s at 100 ms from 2026-12-15T08:15:05-05:00 spans the move of the target from 90 to 85 °C,
and the five seconds either side of that move are left out.

At 90 °C,
over 1,063 s,
`Tctl` never read 90 °C or more and peaked at 89.75 °C.
The ceiling was lowered in 2.8% of the samples,
in four episodes,
the longest 14.9 s.
While it was lowered `Tctl` had a mean of 87.8 °C.

At 85 °C,
over 727 s that held bursts with all 32 CPUs busy,
`Tctl` read over 85 °C in 60 of 7,273 samples,
0.8%,
and peaked at 86.0 °C.
The ceiling was lowered in 23.0% of the samples,
in nine episodes,
the longest 57.1 s,
and went as low as half the range.
While it was lowered `Tctl` had a mean of 82.2 °C and a median of 82.75 °C.
The highest chiplet reading was 96.6 °C.

So with `Tctl` alone and a margin of one degree,
`Tctl` rests two to three degrees under the number while the service regulates,
and passed the number by at most one degree.
Before the change it rested about six under.
The watcher's ten-second samples in the same 44 minutes held none under load at 90 °C and 29 under load at 85 °C.
In those 29 `Tctl` had a median of 76.5 °C and a maximum of 85.0 °C.
That is five minutes of load,
so the comparison by one-minute load stays open until more samples arrive.

### The target moves to 85 °C

At 2026-12-15T08:32:53-05:00 the session set the target to 85 °C on the owner's instruction:
"Set max temp to 85 now and keep it there."
The owner's reason was noise while resting.
No session changes the target again until the owner says so.
The session first held back any trial of the new control law while the owner rested,
because a trial with gains that are too weak lets `Tctl` pass the target.
The owner lifted that hold at once:
"No,
it's fine to install/trial the new control law.
I trust review quality and your judgement."
A capture of 1,800 s that began at 2026-12-15T08:15:05-05:00 spans both targets and is split at that moment.

## Second pass on the proposal 2026-12-15T08:12:34-05:00

A Claude Sonnet subagent read the first commits of the proposal and this record against the code and the raw samples.
It is the same vendor as the author,
so it is a second pass and not an independent review.
It recomputed the figures of "Measured accuracy of the step controller" from the capture files and the watcher's samples,
and they matched apart from the corrections this record now carries:
the sawtooth range,
the wording on where a cut starts,
and the four to nine degrees by which the service lowers `Tctl`.
Its findings on the reboot,
on `thermald`
and on the meaning of the number had been corrected before it reported.
Its remaining points are predictions the build has to test:
that the law settles with no sawtooth,
how often it writes a ceiling,
and which attribute tells the running frequency.
The kernel documents `cpuinfo_avg_freq` as hardware feedback,
and `scaling_cur_freq` as possibly the last requested state.
It also noted that chiplet readings rise with `Tctl`,
so instants over 95 °C on a chiplet reading become more frequent as `Tctl` rests closer to the number.

## Trial of the ACPI law on the workstation 2026-12-15T09:07:33-05:00

The branch with the law was merged into `main` and the merged tree built.
The owner had allowed the session to install and tune it,
and to do so while resting.
[Owner answers of 2026-12-15][owner-answers]

### What is installed

- `/usr/local/bin/setMaxCpuTemp` is the new build.
  The step-law binary was kept at `/usr/local/bin/setMaxCpuTemp.step-law-kept-2026-12-15` until 2026-12-15T15:25-05:00.
- The drop-in `tctl-alone-acpi-law-trial-gains.conf` replaced `tctl-alone-margin-one-degree.conf` until that time.
  It runs the watch command with `--margin 1 --error-gain 60000 --rate-gain 60000`.
- The target stayed at 85 °C.

The gains are three times the provisional defaults.
They come from one rough reading of the recorded sawtooth,
where a cut of 0.29 GHz moved `Tctl` about 2 °C within a second.
A regression on the same captures gave inconsistent values,
because they were recorded with the step law reacting to the temperature.

To undo it during the trial,
install the kept binary over `/usr/local/bin/setMaxCpuTemp`,
put the earlier drop-in back in place of the trial one,
run `systemctl daemon-reload`
and restart the unit.
A guard does exactly that by itself when `Tctl` stays at 88 °C or more for one second,
or when the unit stops being active.

### The baseline the law has to beat

With the step law,
`Tctl` alone
and a margin of one degree,
at a target of 85 °C,
the watcher's ten-second samples from 08:32:53 to 09:07:33 held 48 under load.
In those `Tctl` had a mean of 75.6 °C,
a median of 76.5 °C
and a maximum of 85.0 °C,
it was within two degrees under the target in 14.6% of them,
and the average clock was 4,751 MHz.
In the capture at 100 ms `Tctl` passed 85 °C in 0.8% of samples and peaked at 86.0 °C.

### First ten minutes

The machine was nearly idle:
the one-minute load never passed 3.4,
and `Tctl` peaked at 80.6 °C.
The law lowered the ceiling once,
for 2.5 s,
to 5.42 GHz at the lowest,
while `Tctl` rose through 78.5 to 80.6 °C:
the rate term acting ahead of the aim,
from the frequency the busy cores ran at.
The guard did not act.
This shows the mechanics and says nothing yet about how the law holds the aim,
because no real work came near it.

### Three hours of real work

The guarded capture ran from 2026-12-15T09:18:15-05:00 to 12:18:15 at 100 ms.
The load was the session's own work:
builds,
test runs and document checks.
No load was made for it,
and the guard did not act.

`Tctl` read over 85 °C in 103 of 108,048 samples,
0.10%,
in 20 excursions.
Each began when many CPUs started work at once and `Tctl` rose 1.3 to 4.3 °C within half a second;
the longest lasted 1.1 s and the highest reading was 86.4 °C.

The steadiness is the difference to the step law.
Over the stretches in which a law held the ceiling for ten seconds or more,
the first three seconds left out:

- the step law had six,
  the longest 57 s,
  and `Tctl` had a standard deviation of 1.0 to 2.6 °C in them,
- the ACPI law had 85,
  the longest 217 s,
  and the fourteen longest had 0.2 to 1.3 °C,
  resting at 82.7 to 83.6 °C.

Under load,
by the watcher's ten-second samples with a one-minute load of 16 or more:

- the step law,
  48 samples:
  `Tctl` median 76.5 °C,
  maximum 85.0 °C,
  14.6% within two degrees under the target,
  4,751 MHz,
- the ACPI law,
  89 samples:
  median 82.8 °C,
  maximum 83.8 °C,
  28.1% within two degrees under the target,
  5,176 MHz.

What that does not show:

- The loads were not alike.
  The mean one-minute load was 51.5 in the first set and 17.4 in the second,
  so the 425 MHz between them cannot be credited to the law.
- With 24 or more CPUs busy the law is no better at sudden starts:
  4.15% of those samples read over 85 °C,
  against 3.73% with the step law.
- The CPU fan turned faster,
  1,184 against 914 revolutions per minute on average,
  as it must when `Tctl` rests closer to the target.

### One low reading held every core near 3 GHz

The capture also showed a flaw.
Five times the ceiling fell to between 3.05 and 4.08 GHz in one pass,
three of them with `Tctl` at 69 to 74 °C,
and it took 2.4 to 16.2 s until the ceiling was released.
The cut started from the frequency a busy core ran at,
and a core that has just woken reports a low one for a single pass;
the reading 100 to 200 ms earlier was 5.4 to 5.5 GHz each time.
A cut now starts from a running frequency only when two passes in a row report one,
and from the higher of the two.
The price is one pass,
0.2 s,
at a sudden start.

The trial gains of 60 MHz per degree are the defaults since then.

The corrected build was installed at 2026-12-15T12:23:13-05:00 with the target still at 85 °C.
A second guarded capture of three hours started right after,
as the user unit `set-max-cpu-temp-two-pass-cut-trial-guard`.
It puts the first ACPI build back when `Tctl` stays at 88 °C or more for one second.
What it has to show is that no cut falls near 3 GHz any more
and that the pass given up at a sudden start does not raise the peaks.

### The corrected build over a second three hours

The capture ended at 2026-12-15T15:23 by itself,
and the guard did not act.
The work of those hours was much lighter:
16 or more CPUs were busy for 23 s,
against 489 s in the first capture,
and the law held a ceiling in 3.0% of the samples,
against 25.7%.

The deep cuts did not come back:

- The lowest ceiling was 5.17 GHz,
  against 3.05 GHz in the first capture.
- No single pass took the ceiling under 4.8 GHz,
  against five in the first capture,
  and 9 passes lowered it by more than 0.5 GHz,
  against 116.
- The ceiling was under 5.4 GHz while `Tctl` was under 80 °C for 4.2 s,
  against 55.7 s.

Less load alone would explain a part of that.
Two cuts did meet the state that caused the flaw,
a running frequency of 3.9 and of 3.3 GHz read within 100 ms of the cut.
They left the ceiling at 5.46 and 5.85 GHz.
With the two controls in the suite,
which failed on the first build,
that is the evidence for the correction.

`Tctl` read over 85 °C in 7 of 108,083 samples,
in 2 excursions,
the longer 0.5 s,
with a highest reading of 86.0 °C.
Seven stretches held a ceiling for ten seconds or more,
at a mean of 82.4 to 83.1 °C with a standard deviation of 0.3 to 1.3 °C.

While it held a ceiling the law changed it 5.3 times a second,
and 5.1 times in the first capture.
The service used 52.5 s of CPU time in 3 h 1 min,
0.48% of one CPU,
and the first build 62.5 s in 3 h 15 min,
0.53%.

Whether the pass given up raises the peaks is not shown.
The capture holds 6 sudden starts,
in which the busy CPUs went from under 8 to 16 or more within 0.3 s,
and one of them passed 85 °C;
the first capture holds 70,
and 10 of them did.
Six are too few to compare.

### What runs since the trial

Since 2026-12-15T15:24:56-05:00 the unit runs the corrected build with no drop-in,
so the period,
the headroom and both gains are the program's own defaults.
The sensor stays `k10temp:Tctl` in `/etc/set-max-cpu-temp.conf`,
and the target stays 85 °C.
The step-law binary is gone from `/usr/local/bin`;
its source is the package at commit `6485204970`.

### The system journal stored nothing until it was rotated

Until 2026-12-15T09:20:56-05:00 the journal of this boot held no entry from PID 1,
from the kernel
or from any system unit,
this one included.
At boot `systemd-journald` had found `system.journal` "corrupted or uncleanly shut down",
said it was "renaming and replacing" it,
and then went on holding the old file without storing anything in it.
`journalctl --rotate` made it store again.
The lines of those two hours nineteen minutes are lost,
so the new build's first "target is" line was never stored.
The logged target changes and transitions are shown by the suite,
and by the journal from the next transition on.
What is known of the journald behaviour,
and what is not,
is in [its troubleshooting record](../troubleshooting/journald-stores-no-system-journal-entry-after-an-unclean-shutdown-until-rotated.md).

[amd-7950x]: https://www.amd.com/en/products/processors/desktops/ryzen/7000-series/amd-ryzen-9-7950x.html
[hwmon-temps]: https://docs.kernel.org/hwmon/sysfs-interface.html#temperatures
[k10temp]: https://docs.kernel.org/hwmon/k10temp.html#:~:text=Tctl%20is%20the%20processor%20temperature%20control%20value
[cpufreq-limit]: https://docs.kernel.org/admin-guide/pm/cpufreq.html#:~:text=Maximum%20frequency%20the%20CPUs
[cpufreq-write]: https://github.com/torvalds/linux/blob/v7.3/drivers/cpufreq/cpufreq.c#L734-L750
[cpufreq-read]: https://github.com/torvalds/linux/blob/v7.3/drivers/cpufreq/cpufreq.c#L690-L701
[amd-epp-update]: https://github.com/torvalds/linux/blob/v7.3/drivers/cpufreq/amd-pstate.c#L1995-L2040
[amd-active]: https://docs.kernel.org/admin-guide/pm/amd-pstate.html#active-mode
[kernel-thermal]: https://docs.kernel.org/driver-api/thermal/sysfs-api.html#sysfs-attributes-structure
[powercap]: https://docs.kernel.org/power/powercap/powercap.html#power-zone-attributes
[thermal-overshoot]: https://docs.kernel.org/driver-api/thermal/power_allocator.html#pid-controller
[earlier-experiment]: ../handover/claude-cpu-cap-and-thermal-watch.md
[claude-watcher]: ../../package/claude-cpu-cap/daemon/README.md
[cpu-max]: https://docs.kernel.org/admin-guide/cgroup-v2.html#cpu-interface-files
[clap-arguments]: ../../package/file-enforcer/cli/src/args.rs
[linux-limits]: ../../package/codex-plugin/bash-limit/src/limits.rs
[limit-registry]: ../../package/wg/cli-quicker-exempt/src/scope_registry.rs
[implementation]: ../../package/cpu-temperature/cli/README.md
[mpm-install]: https://github.com/Aquaticats/Monochromatic/issues/6317
[mpm-preference]: https://github.com/Aquaticats/Monochromatic/issues/6316
[acpi-passive]: https://uefi.org/specs/ACPI/6.5/11_Thermal_Management.html#:~:text=The%20following%20equation%20should%20be%20used%20by%20OSPM
[cputemp-law]: https://github.com/shibatch/cputemp/blob/0d26790bbae7b4025c1e7fa628684d7a33d89a7f/cputemp.cpp#L276-L289
[step-wise]: https://github.com/torvalds/linux/blob/v7.3/drivers/thermal/gov_step_wise.c#L20-L30
[thermald-loop]: https://github.com/intel/thermal_daemon/blob/710b9a2c4b08f332325d128c0ef7853a70738191/DEVELOPER.md#5-the-control-loop
[thermald-pid]: https://github.com/intel/thermal_daemon/blob/710b9a2c4b08f332325d128c0ef7853a70738191/DEVELOPER.md#64-pid-control
[skadron-2002]: https://www.cs.virginia.edu/~skadron/Papers/thermal_ct_hpca02.abstract.html#:~:text=This%20cuts%20the%20performance%20loss%20of%20DTM%20by%2065%25
[intel-tcc]: https://github.com/torvalds/linux/blob/v7.3/drivers/thermal/intel/intel_tcc_cooling.c#L3-L4
[control-law-plan]: ../planning/cpu-temperature-service-control-law-that-settles-on-its-target.md
[owner-answers]: ../decision/owner-answers-of-2026-12-15-on-the-cpu-temperature-target-and-its-control-law.md
[thermald-conf]: https://github.com/intel/thermal_daemon/blob/710b9a2c4b08f332325d128c0ef7853a70738191/man/thermal-conf.xml.5
[processor-thermal]: https://github.com/torvalds/linux/blob/v7.3/drivers/acpi/processor_thermal.c#L32-L40

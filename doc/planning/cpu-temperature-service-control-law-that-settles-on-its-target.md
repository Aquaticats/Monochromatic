# A control law for the CPU temperature service that settles on its target

Unapproved proposal recorded 2026-12-15T07:48:00-05:00 and revised 2026-12-15T07:58:00-05:00 by a Claude Code session (Fable 5.2).
A Claude Sonnet subagent's second pass reported at 2026-12-15T08:12:34-05:00,
and its findings are folded in here and in the research record;
no other model vendor and no person has reviewed it.
The owner answered its three decisions at 2026-12-15T08:00:18-05:00,
choosing the first option of each;
the answers are quoted in the decision record.
A Claude Code session built the chosen law at 2026-12-15T08:16:08-05:00;
its behaviour is recorded under "Steps left".
A second-pass review of the design supplied the kernel's hardware average as the cut's starting point
and the guard that keeps a reading at the floor from starting a cut;
its suggestion to dead-band the ceiling writes waits on a measurement.
The owner's interface constraint of the same day is:
"We are not gonna use unofficial undocumented interfaces."
[Owner answers of 2026-12-15][answers] The measurements and the prior art are in the sections
"Measured accuracy of the step controller" and "Prior art for holding a CPU temperature target" of the research record.
[CPU temperature research record][research]

## What the measurements say

With the target at 85 °C and the machine under load,
`Tctl` sat at a median of 79.3 °C and was within one degree of the target in 0.1% of samples.
Chiplet readings passed the target in 6.0% of those samples and reached 93.5 °C,
against 95.4 °C with the service off,
so the service lowers `Tctl` by four to nine degrees and the chiplet peaks by about two.
The ceiling moves in a sawtooth and its first cuts constrain nothing.
The kernel does honour the ceiling,
so the actuator is sound and the law that drives it is what needs to change.

## Decisions for the owner

Each decision keeps the options as they were put,
with the owner's answer under its ranking.

### What the number in the command means

The owner's report does not say which error was seen:
`Tctl` resting far under the number,
or a chiplet reading passing it.
Each meaning is described by what a temperature monitor shows after `setMaxCpuTemp 85` under sustained load.

#### Tctl stays at or just under the number

The service aims `Tctl` a little under 85,
by the size of its own swing,
so the monitor shows `Tctl` resting between about 83 and 85 and rarely over 85.
The size of that swing has to be measured.
Chiplet readings still pass 85 for instants.
It keeps the word "Max" true for the reading the kernel documents as the control value.
It gives up the last degree or two of clock.
[Linux k10temp][k10temp]

#### Tctl rests on the number

The service aims `Tctl` at 85 itself,
as the processor does with its own limit of 95,
so the monitor shows `Tctl` about as often over 85 as under it,
by the size of the same swing.
Chiplet readings pass 85 for instants.
It gives the most clock.
It gives up "Max" as a bound on any reading.

#### No selected reading passes the number

This is the installed meaning,
with both chiplet readings selected beside `Tctl`.
No loop the service can run delivers it:
`Tccd1` moved up to 31.9 °C in 100 ms,
the highest reading reached 93.5 °C at a target of 85,
and reacting to those instants is part of what holds `Tctl` under the target.
A lower number is the only way to lower the chiplet peaks.

#### Ranking

Tctl at or just under the number > Tctl resting on the number > no reading passing the number.
The first ranks over the second because it keeps the command's word true at the cost of a degree or two;
both are the same law with one headroom value apart,
so moving between them later is a configuration change.
The second ranks over the third because the third cannot be delivered.

#### Owner's answer

"Tctl at or just under 85 (Recommended)".

### Whether to change the running service's configuration now

#### Tctl alone with a margin of one degree

Two settings change and no code:
`CPU_TEMPERATURE_SENSORS=k10temp:Tctl` in `/etc/set-max-cpu-temp.conf`,
and `--margin 1` on the unit's watch command through a drop-in,
followed by a restart of the unit.
By `adjust_ceiling` the service then cuts from one degree under the target and restores from two under,
so `Tctl` is predicted to rest one to two degrees under the number,
with the sawtooth still present.
It doubles as the control for the cause this record gives:
if `Tctl` does not move up,
the hold band is not what sets the resting place.
It is undone by removing the drop-in and restoring the one configuration line.
It gives up the reaction to chiplet readings.

#### Leave the running service as it is

The service keeps resting `Tctl` three to six degrees under the number until a new law is built.

#### Ranking

Change the configuration now > leave it.
The change removes most of the measured error today and tests the stated cause;
leaving it keeps both the error and the untested cause.

#### Owner's answer

"Claude applies it now (Recommended)".
Applied at 2026-12-15T08:01:29-05:00.

### Which law moves the ceiling

#### The ACPI passive cooling law, cutting from the running frequency

Each period the service adds to the ceiling,
kept in kilohertz,
a term proportional to the aimed temperature less the reading,
and subtracts a term proportional to the reading less the previous reading,
then clamps it between the floor and the hardware maximum.
This is the equation the ACPI specification gives for passive cooling
and the law the `cputemp` daemon runs on the same sensor and actuator.
When a cut is due and the ceiling is over the fastest frequency a busy CPU reports,
the cut starts from that frequency,
as `thermald` can start a cut from the measured state.
The period drops from 500 ms to a value between 100 and 250 ms.
The service also logs each target change and each change between regulating and released.

With `setMaxCpuTemp 85` under sustained load the ceiling keeps rising while `Tctl` is under the aimed temperature
and is predicted to settle at the frequency that holds it,
with no sawtooth;
no run has shown that yet.
It keeps nothing new on disk;
in memory it keeps the previous reading and the ceiling.
The `--margin` option changes meaning,
from a threshold to the headroom under the number.
The two gains and the period have to be found from recorded responses to real work.

#### The same law with an inner loop on measured package power

The temperature law outputs a package power budget in watts instead of a ceiling.
Each period the service reads the package energy counter from powercap,
converts it to watts,
and moves the ceiling to bring the measured power onto the budget.
The kernel power allocator and `thermald` also budget power,
though they enforce it through power models and RAPL limits,
not through a loop on measured power.
Power is expected to follow the ceiling sooner than temperature does,
which no measurement here has shown,
so this would react to arriving work before `Tctl` has moved.
It needs the powercap package counter,
which this host has for root;
a host without it runs the plain law.
It gives up simplicity:
two loops,
each with gains,
that can oscillate against each other.
What it buys,
less overshoot of `Tctl` when work arrives,
is not yet measured as a problem:
`Tctl` passed 85 °C in 0.02% of samples under load,
though with six degrees of slack that the plain law removes.

#### The installed steps with Tctl alone and a margin of one degree

Nothing is built,
and the configuration of the previous decision becomes the packaged default.
The ceiling keeps stepping by 0.14 GHz to 0.57 GHz around the frequency that would hold the target,
and each episode still starts from the hardware maximum.

#### thermald with its documented k10temp configuration

`thermald` replaces the service,
configured as its manual's AMD Ryzen example:
a custom sensor at the hwmon path of `Tctl`,
a passive trip point at the target,
and the `cpufreq` cooling device.
Its loop samples in whole seconds,
while `Tctl` moved up to 10.5 °C in half a second.
The target becomes a value in an XML file,
keyed to a hwmon path whose number can change between boots,
so `setMaxCpuTemp` would rewrite that file and ask `thermald` to reload.
Nothing about it has been measured on this host.
[thermald configuration manual][thermald-conf]

#### Ranking

The ACPI law > the ACPI law with a power loop > the installed steps with a margin of one > thermald.
The ACPI law ranks over the power loop because it removes every error measured so far,
while the power loop adds a second set of gains to tune against an error nobody has measured;
the power loop wraps the ACPI law,
so it stays reachable after the plain law has been measured.
The power loop ranks over the installed steps because fixed steps keep the sawtooth and the idle first cuts.
The installed steps rank over `thermald` because they already sample twice as often as its fastest period
and change target with one command.

#### Owner's answer

"ACPI passive-cooling law (Recommended)".

## Not offered

- The kernel thermal governors:
  this host has no thermal zone to bind them to,
  and creating one needs a kernel driver.
- The ACPI `Processor` cooling devices:
  four states of 20% each,
  coarser than the ceiling the service already writes.
- A firmware thermal limit as the only control:
  each change needs a reboot.
  It could sit over the service as a fixed backstop if the owner sets one in the firmware menu.
- Tools that send undocumented firmware commands and writes to model-specific registers:
  excluded by the owner's constraint.
- Keeping the target across reboots:
  no recorded run lost a target to a reboot,
  because the last call before each recorded reboot was `off`.

## How a change is checked

The check repeats the measurement in the research record on real work,
with no generated load:
the ten-second samples of `claude-cpu-watch` split by target,
and a capture at 100 ms.
The result is the distribution of `Tctl` under load against the target,
with a window at `off` during similar work as the control,
and the average clock beside it.

## Steps left

- Measure the running service after the configuration change.
- Find the gains,
  the period
  and the headroom from recorded responses to real work,
  then repeat the measurement.
- Measure the write rate the new law produces and what it costs.

The ACPI passive cooling law is built.
Commit `42d462c22b` replaces the percentage steps in `package/cpu-temperature/cli` with a ceiling in kilohertz,
an aim in millidegrees,
a period and two gains settable on the service command,
and a journal line for each target change and each change between holding and releasing the ceilings.
The defaults were provisional until 2026-12-15,
at the 20 MHz per degree the `cputemp` daemon uses at its one-second period;
three hours of real work that day set both gains to 60 MHz per degree
and kept the period of 200 ms and the headroom of one degree
(`doc/research/linux-cpu-temperature-target.md`,
"Three hours of real work").
Since then a cut also needs two passes in a row that report a running frequency,
and starts from the higher one.
A cut starts from the highest frequency reported by a policy whose CPUs spent at least half of the interval between passes outside idle,
read from `/proc/stat` over each policy's `affected_cpus`,
preferring the kernel's hardware average `cpuinfo_avg_freq` over the last requested P-state;
a policy resting at its own floor never starts a cut,
and neither does an idle policy,
whose hardware average is the sample of a recent brief burst.
A gate review corrected the first build to take that base only from busy policies,
to keep the previous reading across a release,
to keep the ceiling held before a sensor gap,
to keep a repeated write-failure message stable,
to refuse `--poll-ms` outside 100 to 250 ms,
to scale the error term by the measured elapsed time,
and to surface survey failures from the release branch.

The two measurements this plan left open were taken on 2026-12-15
(`doc/research/linux-cpu-temperature-target.md`,
"Three hours of real work" and "The corrected build over a second three hours").

The first is the write rate:
while the law holds a ceiling it changes it 5.1 to 5.3 times a second,
which is every pass,
against 1.6 times with the step law.
The service used 0.53% of one CPU over the first build's 3 h 15 min,
with a ceiling held in about a quarter of the samples,
and 0.48% over the corrected build's 3 h 1 min,
with one held in 3%.
Reading the sensors and counters makes up nearly all of it,
so the writes get no dead band.

The second is where `Tctl` rests against the aim of 84 °C:
82.4 to 83.6 °C over the longest stretches of both captures.
It set both gains to 60 MHz per degree and left the headroom at one degree.

Whether the pass a cut now waits for a second reading raises the peaks at sudden starts is not shown,
because the second capture held too few of them.

[research]: ../research/linux-cpu-temperature-target.md
[answers]: ../decision/owner-answers-of-2026-12-15-on-the-cpu-temperature-target-and-its-control-law.md
[k10temp]: https://docs.kernel.org/hwmon/k10temp.html#:~:text=Tctl%20is%20the%20processor%20temperature%20control%20value
[thermald-conf]: https://github.com/intel/thermal_daemon/blob/710b9a2c4b08f332325d128c0ef7853a70738191/man/thermal-conf.xml.5

# A control law for the CPU temperature service that settles on its target

Unapproved proposal recorded 2026-12-15T07:48:00-05:00 by a Claude Code session (Fable 5.2).
No other model vendor and no person has reviewed it.
It cites no owner acceptance.
The one owner statement it relies on is the interface constraint of 2026-12-15:
"We are not gonna use unofficial undocumented interfaces."
The measurements and the prior art are in the sections
"Measured accuracy of the step controller" and "Prior art for holding a CPU temperature target" of the research record.
[CPU temperature research record][research]

## What the measurements say

With the target at 85 °C and the machine under load,
`Tctl` sat at a median of 79.3 °C and was within one degree of the target in 0.1% of samples,
while chiplet readings passed the target in 6.0% of them and reached 93.5 °C.
The ceiling moves in a sawtooth,
its first cuts constrain nothing,
and a reboot leaves the service with no target until one is set again.
The kernel does honour the ceiling,
so the actuator is sound and the law that drives it is what needs to change.

## Decisions for the owner

### Which reading the target applies to

#### Tctl alone

The service compares only `k10temp`'s `Tctl` with the target.
This is a configuration change:
`CPU_TEMPERATURE_SENSORS=k10temp:Tctl` in `/etc/set-max-cpu-temp.conf`.
With `setMaxCpuTemp 85` the service holds `Tctl` at 85 °C
and does not react when a chiplet reading passes 85 for an instant.
The kernel documents `Tctl` as the value the platform uses to control cooling,
and it moved at most 3.25 °C in 100 ms,
slow enough for a userspace loop to follow.
It gives up any reaction to chiplet readings.
[Linux k10temp][k10temp]

#### The highest of Tctl and the chiplet readings

This is the installed configuration.
With `setMaxCpuTemp 85` any single sample in which a chiplet reads 85 °C or more triggers a cut,
so `Tctl` ends under the target by an amount that follows the spikes.
It does not bound the spikes either:
`Tccd1` moved up to 31.9 °C in 100 ms,
faster than any period the service can run at.

#### Ranking

Tctl alone > the highest reading,
because a loop can hold only a reading it can follow,
and the chiplet readings change faster than the loop samples.

### Which law moves the ceiling

#### The ACPI passive cooling law, cutting from the running frequency

Each period the service adds to the ceiling,
kept in kilohertz,
a term proportional to `target - temperature`
and subtracts a term proportional to `temperature - previous temperature`,
then clamps it between the floor and the hardware maximum.
This is the equation the ACPI specification gives for passive cooling
and the law the `cputemp` daemon runs on the same sensor and actuator.
When a cut is due and the ceiling is over the fastest frequency a busy CPU reports,
the cut starts from that frequency,
as `thermald` can start a cut from the measured state.
The period drops from 500 ms to a value between 100 and 250 ms.
The service also logs each target change and each change between regulating and released.

With `setMaxCpuTemp 85` under sustained load the ceiling keeps rising while `Tctl` is under 85
and settles where `Tctl` rests on 85,
instead of holding wherever `Tctl` falls between 79 and 82.
It keeps nothing new on disk;
in memory it keeps the previous temperature and the ceiling.
It gives up the `--margin` option,
whose thresholds no longer exist.
The two gains and the period have to be found from recorded responses to real work.

#### The same law with an inner loop on measured package power

The temperature law outputs a package power budget in watts instead of a ceiling.
Each period the service reads the package energy counter from powercap,
converts it to watts,
and moves the ceiling to bring the measured power onto the budget.
This is the split the kernel power allocator and `thermald` use.
Power follows the ceiling within one period,
while temperature lags,
so this reacts to arriving work before `Tctl` has moved.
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

#### The installed steps with thresholds moved onto the target

The service keeps its fixed steps but cuts at the target,
restores one degree under it,
and uses the smallest step in both directions.
With `setMaxCpuTemp 85` the average moves up to about 85 °C,
and the ceiling keeps stepping by 0.14 GHz either side of the frequency that would hold it,
starting each episode from the hardware maximum.
It gives up nothing and is the smallest change.

#### Ranking

The ACPI law > the ACPI law with a power loop > moved thresholds.
The ACPI law ranks over the power loop because it removes every error measured so far,
while the power loop adds a second set of gains to tune against an error nobody has measured;
the power loop wraps the ACPI law,
so it stays reachable after the plain law has been measured.
The power loop ranks over moved thresholds because fixed steps keep the sawtooth and the cuts that constrain nothing.

### Whether the target outlives a reboot

#### Keep the last target across reboots

The target file moves from `/run/set-max-cpu-temp` to a state directory under `/var/lib`,
and the release records stay under `/run`.
`setMaxCpuTemp 85` then holds after any number of reboots until the next `setMaxCpuTemp` call,
and `off` persists the same way.
It keeps one small file for good.
It gives up the reboot as a way back to an unrestricted machine.

#### A default target in the configuration file

`/etc/set-max-cpu-temp.conf` gains a default the service applies at start.
A live `setMaxCpuTemp` call still lasts only until the next boot.
It keeps one configuration line for good.
It gives up remembering the last live value,
and leaves two places that say what the target is.

#### A reboot clears the target

This is the installed behaviour,
stated in the package README.
After the boot of 2026-12-09 the machine ran 35 hours 42 minutes with no target.

#### Ranking

Keep the last target > a default in the configuration file > a reboot clears it.
Keeping the last target removes the measured gap with one place to look;
the configuration default removes it with two;
the installed behaviour keeps it.

## Not offered

- The kernel thermal governors:
  this host has no thermal zone to bind them to,
  and creating one needs a kernel driver.
- `thermald`:
  it discovers sensors from thermal zones,
  and its loop is slower than the installed one by design.
- A firmware thermal limit as the only control:
  each change needs a reboot.
  It could sit over the service as a fixed backstop if the owner sets one in the firmware menu.
- Tools that send undocumented firmware commands and writes to model-specific registers:
  excluded by the owner's constraint.

## How a change is checked

The check repeats the measurement in the research record on real work,
with no generated load:
the ten-second samples of `claude-cpu-watch` split by target,
and a capture at 100 ms.
The result is the distribution of `Tctl` under load against the target,
with a window at `off` during similar work as the control,
and the average clock beside it.

## Steps left

- The owner picks an option in each decision.
- Nothing is built until then.

[research]: ../research/linux-cpu-temperature-target.md
[k10temp]: https://docs.kernel.org/hwmon/k10temp.html#:~:text=Tctl%20is%20the%20processor%20temperature%20control%20value

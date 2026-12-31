# Set a live CPU temperature target

`setMaxCpuTemp` changes the target of a Linux system service that adjusts CPUFreq ceilings.

```bash
# Terminal on a host with the service installed and running.
sudo setMaxCpuTemp 80
sudo setMaxCpuTemp 95
sudo setMaxCpuTemp off
```

## What it does

The recordings use invented files in place of `/run/set-max-cpu-temp`,
`/sys/class/hwmon`,
`/sys/devices/system/cpu/cpufreq` and `/proc/stat`;
before the first prompt,
the scenario's shell start-up mounts the sample files its recording reads.
Every target,
temperature reading and frequency limit in them is invented.
The commands run without `sudo` because the sample runtime folder is writable.

Read the target,
set it to 80 °C,
and turn control off:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/cpu-temperature/cli/asset/readme/set-target-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/set-target-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/set-target-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/set-target-in-zsh-still-light.svg">
<img src="asset/readme/set-target-in-zsh-animated-light.svg" width="824" alt="Terminal recording: setMaxCpuTemp shows the target starts off, sets it to 80 °C, and turns it off again.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/cpu-temperature/cli/asset/readme/set-target-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/set-target-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/set-target-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/set-target-in-bash-still-light.svg">
<img src="asset/readme/set-target-in-bash-animated-light.svg" width="824" alt="Terminal recording in bash: setMaxCpuTemp shows the target starts off, sets it to 80 °C, and turns it off again.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/cpu-temperature/cli/asset/readme/set-target-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/set-target-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/set-target-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/set-target-in-fish-still-light.svg">
<img src="asset/readme/set-target-in-fish-animated-light.svg" width="824" alt="Terminal recording in fish: setMaxCpuTemp shows the target starts off, sets it to 80 °C, and turns it off again.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/cpu-temperature/cli/asset/readme/set-target-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/set-target-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/set-target-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/set-target-in-pwsh-still-light.svg">
<img src="asset/readme/set-target-in-pwsh-animated-light.svg" width="824" alt="Terminal recording in PowerShell: setMaxCpuTemp shows the target starts off, sets it to 80 °C, and turns it off again.">
</picture>
</a>

</details>

Watch the service follow the target on the sample sensor and CPUFreq files,
then release the ceilings.
The sample sensor reads 86 °C (`86000`),
which is over the target of 80 °C,
so the service lowers the highest frequency the processor may use.
The entry `policy0` under `limited` marks the processor policy that carries its limit,
and `release` raises that limit to the hardware maximum again:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/cpu-temperature/cli/asset/readme/watch-sample-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/watch-sample-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/watch-sample-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/watch-sample-in-zsh-still-light.svg">
<img src="asset/readme/watch-sample-in-zsh-animated-light.svg" width="924" alt="Terminal recording: setMaxCpuTemp watch reads sample sensor and CPUFreq files, reports holding the ceilings for an 80 °C target, and release restores the hardware maximum.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/cpu-temperature/cli/asset/readme/watch-sample-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/watch-sample-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/watch-sample-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/watch-sample-in-bash-still-light.svg">
<img src="asset/readme/watch-sample-in-bash-animated-light.svg" width="924" alt="Terminal recording in bash: setMaxCpuTemp watch reads sample sensor and CPUFreq files, reports holding the ceilings for an 80 °C target, and release restores the hardware maximum.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/cpu-temperature/cli/asset/readme/watch-sample-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/watch-sample-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/watch-sample-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/watch-sample-in-fish-still-light.svg">
<img src="asset/readme/watch-sample-in-fish-animated-light.svg" width="924" alt="Terminal recording in fish: setMaxCpuTemp watch reads sample sensor and CPUFreq files, reports holding the ceilings for an 80 °C target, and release restores the hardware maximum.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/cpu-temperature/cli/asset/readme/watch-sample-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/watch-sample-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/watch-sample-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/watch-sample-in-pwsh-still-light.svg">
<img src="asset/readme/watch-sample-in-pwsh-animated-light.svg" width="924" alt="Terminal recording in PowerShell: setMaxCpuTemp watch reads sample sensor and CPUFreq files, reports holding the ceilings for an 80 °C target, and release restores the hardware maximum.">
</picture>
</a>

</details>

Each picture opens the recording in a player where you can pause,
seek and copy the text.

Temperatures are whole degrees Celsius.
A numeric target enables feedback.
The service aims just under the number,
by `--margin` degrees of headroom.
`off` releases the service's CPUFreq ceilings.
The running service reads each change on its next pass.
Temperature can briefly exceed the target.
At the available frequency floors,
the service reports readings
that stay too hot in its systemd journal.

## Build and install

Build from the repository root.

```bash
# Monochromatic/
pants --no-pantsd export-codegen //package/cpu-temperature/cli:build
```

Select CPU sensor inputs by hwmon driver name and temperature label or input filename.
Separate multiple selectors with commas.
The service uses the highest selected reading.
For the Ryzen workstation,
the configuration since 2026-12-15 is `Tctl` alone:

```bash
# /etc/set-max-cpu-temp.conf
CPU_TEMPERATURE_SENSORS=k10temp:Tctl
```

Chiplet readings such as `k10temp:Tccd1` change faster than the service samples,
so selecting them makes the service cut on single instants.
The workstation runs the default period,
headroom and gains.

The kernel must expose the selected sensors under `/sys/class/hwmon` and CPUFreq policies under
`/sys/devices/system/cpu/cpufreq`.
Give the service sole ownership of userspace writes to the policies' `scaling_max_freq`.
Releasing a policy writes its hardware maximum so independent kernel limits can still apply.

Install the binary and the unit after creating the sensor configuration.
The installed command name is `setMaxCpuTemp` and the Cargo binary name is `set-max-cpu-temp`.

The manual installation at `/usr/local/bin/setMaxCpuTemp` is temporary.
After `chromapm` can prefer system toolchains,
move the executable to the path managed by `chromapm` and update the systemd watcher and release commands.
[Move setMaxCpuTemp to a chromapm installation](https://github.com/Aquaticats/Monochromatic/issues/6317)

```bash
# Monochromatic/
sudo install --mode=755 package/cpu-temperature/cli/target/release/set-max-cpu-temp /usr/local/bin/setMaxCpuTemp
sudo install --mode=644 package/cpu-temperature/cli/systemd/set-max-cpu-temp.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now set-max-cpu-temp.service
```

## Sampling and release

Every 200 ms by default,
inside the 100 to 250 ms period the accepted law names,
the service reads the highest selected temperature and moves a frequency ceiling,
in kilohertz,
by the ACPI passive cooling law:
a gain on the distance from the aim,
less a gain on the change since the previous reading.
The aim is `--margin` whole degrees under the target,
one degree by default,
so `setMaxCpuTemp 85` aims `Tctl` at 84 °C.
The error term scales by the time that really passed between two passes,
read from a monotonic clock,
rather than by the configured period alone.

The service reads `/proc/stat` on every pass and calls a CPU busy when at least
half of the interval between passes was outside idle.
When a cut is due and the ceiling is over the frequency a busy core runs at,
the cut starts from the highest frequency a policy with a busy CPU reported on this pass and the one before,
and a reading at a policy's own floor never starts a cut.
Both passes have to report one:
a core that has just woken can report about 3 GHz for a single pass,
and a cut that started there held every core at 3.05 GHz
while the reading stood ten degrees under the aim.
The `cpuinfo_avg_freq` attribute covers at most a few milliseconds of activity,
while one pass spans the whole period;
it is read as the documented hardware average,
not as a summary of the interval.
The accepted law removes the sawtooth:
in three hours of real work the temperature mostly stayed within a degree of where it rested
while the law held the ceiling.
The previous reading is kept across a release,
so the rate term still applies
while the policies run at their hardware maximum.

The period and the two gains are options,
and changing them needs no rebuild:
change the service command and restart the unit.
`--poll-ms` sets the period and accepts 100 to 250 ms;
a value outside that interval is refused,
following the owner's decision of 2026-12-15.
`--error-gain` sets the kilohertz per degree Celsius per second on the distance from the aim,
and `--rate-gain` the kilohertz per degree Celsius on the change since the previous reading.
The default gains,
60 MHz per degree,
and the default headroom of one degree were measured on a Ryzen 9 7950X over three hours of real work,
at a target of 85 °C:
see "Trial of the ACPI law on the workstation" in `doc/research/linux-cpu-temperature-target.md`.
A machine whose cooler answers much faster or slower may need others.

A released policy's `scaling_max_freq` holds its own hardware maximum,
so the kernel's own limits apply and the next cut starts again from the frequency busy cores run at.
The service releases the policies when the law asks for the hardware maximum,
when the target is `off`,
and when the unit stops,
using the release records.
A selected temperature that fails to read holds every available frequency floor
and retries sensor discovery on later passes;
when readings return,
the law resumes from the ceiling it held before the failure and starts with no previous reading.
The service logs each target change and each change between holding and releasing the ceilings,
beside its read and write diagnostics,
which are available with `journalctl --unit=set-max-cpu-temp.service`.

A root-only directory under `/run` holds the target and a release record for each affected policy.
Stopping the service runs cleanup using those records.
A failed release leaves its record for retry.
Starting the service again uses the last target saved on that boot.

## Verification

The nextest suite exercises the law's direction,
its clamp at each end of the range,
the rate term,
where a cut starts when busy cores,
idle cores and missing `affected_cpus` lists differ,
the reading kept across a release and cleared on a sensor gap or `off`,
zero and nonzero headroom,
target changes,
sensor loss and recovery from the ceiling held before the failure,
policy discovery and its error paths,
release and a failed release,
stable repeated write errors,
invalid target tokens,
zero gains,
saturation and periods other than the default,
the period bound and elapsed-time scaling,
and each logged transition against disposable sysfs,
hwmon and `/proc/stat` fixtures.
It also starts the built program:
for a stored temperature and `off`,
for `0` and a missing value,
and for a missing runtime folder.
No test starts `watch` or `release`.
Workstation measurements of 2026-12-15 found that the kernel honours the ceilings.
They also found that the step law this package replaced settled `Tctl` about six degrees under the target under sustained load,
and that chiplet readings passed the target for instants.
The ACPI law has not been measured on real work yet.
[Measurements](../../../doc/research/linux-cpu-temperature-target.md) ·
[The control law's plan](../../../doc/planning/cpu-temperature-service-control-law-that-settles-on-its-target.md)

```bash
# Monochromatic/
pants --no-pantsd export-codegen //package/cpu-temperature/cli:test
```

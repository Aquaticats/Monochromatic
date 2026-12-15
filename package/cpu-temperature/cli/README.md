# Set a live CPU temperature target

`setMaxCpuTemp` changes the target of a Linux system service that adjusts CPUFreq ceilings.

```bash
# Terminal on a host with the service installed and running.
sudo setMaxCpuTemp 80
sudo setMaxCpuTemp 95
sudo setMaxCpuTemp off
```

Temperatures are whole degrees Celsius.
A numeric target enables feedback.
The service aims just under the number, by `--margin` degrees of headroom.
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
mise run //package/cpu-temperature/cli:build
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
The workstation also passes `--margin 1` through a systemd drop-in.

The kernel must expose the selected sensors under `/sys/class/hwmon` and CPUFreq policies under
`/sys/devices/system/cpu/cpufreq`.
Give the service sole ownership of userspace writes to the policies'
`scaling_max_freq`.
Releasing a policy writes its hardware maximum so independent kernel limits can still apply.

Install the binary and the unit after creating the sensor configuration.
The installed command name is
`setMaxCpuTemp` and the Cargo binary name is `set-max-cpu-temp`.

The manual installation at `/usr/local/bin/setMaxCpuTemp` is temporary.
After `chromapm` can prefer system
toolchains,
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

Every 200 ms the service reads the highest selected temperature and moves a
frequency ceiling, in kilohertz, by the ACPI passive cooling law: a gain on the
distance from the aim, less a gain on the change since the previous reading.
The aim is `--margin` whole degrees under the target, one degree by default, so
`setMaxCpuTemp 85` aims `Tctl` at 84 °C.
A cut starts from the frequency the cores run at whenever the ceiling is over it,
so the first cut constrains at once,
and a reading at a policy's own floor never starts a cut.
The ceiling settles on the frequency that holds the aim instead of stepping
around the target and back.

The period and the two gains are options, and changing them needs no rebuild:
change the service command and restart the unit.
`--poll-ms` sets the period,
`--error-gain` the kilohertz per degree Celsius per second on the distance from
the aim,
and `--rate-gain` the kilohertz per degree Celsius on the change since the
previous reading.
The default gains, 20 MHz per degree, are the ones the `cputemp` daemon runs on
the same sensor and actuator at its one-second period.
They are provisional: the owner left the gains, the period and the size of the
headroom to measurement on real work.

A released policy's `scaling_max_freq` holds its own hardware maximum,
so the kernel's own limits apply and the next cut starts again from the frequency
the cores run at.
The service releases the policies when the law asks for the hardware maximum,
when the target is `off`,
and when the unit stops, using the release records.
A selected temperature that fails to read holds every available frequency floor
and retries sensor discovery on later passes.
The service logs each target change and each change between holding and releasing
the ceilings, beside its read and write diagnostics,
which are available with `journalctl --unit=set-max-cpu-temp.service`.

A root-only directory under `/run` holds the target and a release record for each affected policy.
Stopping the service runs cleanup using those records.
A failed release leaves its record for retry.
Starting the service again uses the last target saved on that boot.

## Verification

The nextest suite exercises the law's direction,
its clamp at each end of the range,
the rate term,
where a cut starts,
zero and nonzero headroom,
target changes,
sensor loss and recovery,
policy discovery,
release,
and each logged transition against disposable sysfs fixtures.
Workstation measurements of 2026-12-15 found that the kernel honours the ceilings.
They also found that the step law this package replaced settled `Tctl` about six degrees under the target under sustained load,
and that chiplet readings passed the target for instants.
The ACPI law has not been measured on real work yet.
[Measurements](../../../doc/research/linux-cpu-temperature-target.md) ·
[The control law's plan](../../../doc/planning/cpu-temperature-service-control-law-that-settles-on-its-target.md)

```bash
# Monochromatic/
mise run //package/cpu-temperature/cli:test
```

# Owner answers of 2026-12-15 on the CPU temperature target and its control law

Recorded 2026-12-15T08:05:00-05:00 by the Claude Code session (Fable 5.2) that asked.
The owner answered three questions through the question tool at 2026-12-15T08:00:18-05:00.
The options,
their mechanisms
and the evidence are in the planning record.
[Control law proposal][plan]

## Interfaces

During the measurement that led to the questions the owner wrote:
"We are not gonna use unofficial undocumented interfaces."

## What the number in the command means

The question asked what a temperature monitor should show after `sudo setMaxCpuTemp 85` under sustained load.
The owner chose the option labelled "Tctl at or just under 85 (Recommended)",
whose text was:

```text
The service aims Tctl slightly under the number, by the size of its own swing (to be measured). Monitor: Tctl resting at about 83 to 85, rarely over. Chiplet spikes still pass 85 for instants. Gives up the last degree or two of clock. Ranks first: the number stays a true maximum for the reading the kernel documents as the CPU control value.
```

The options not chosen are in the planning record.

## Whether to change the running service's configuration now

The question described the change as comparing `Tctl` alone and passing `--margin 1` through a systemd drop-in.
The owner chose the option labelled "Claude applies it now (Recommended)",
whose text was:

```text
I make both changes with sudo and restart the unit (the 90 °C target you set survives the restart), then report Tctl under load from the 10-second samples the watcher already keeps. Gives up the reaction to chiplet spikes. Ranks first: same effect as doing it yourself, with the before and after measured in one place.
```

The session applied it at 2026-12-15T08:01:29-05:00.
What changed,
how to undo it
and what was measured are in the research record,
under "Workstation configuration change".
[CPU temperature research record][research]

## Which law moves the ceiling

The owner chose the option labelled "ACPI passive-cooling law (Recommended)",
whose text was:

```text
Every 100 to 250 ms: ceiling in kHz += gain × (aim − Tctl) − gain × (Tctl − previous Tctl), and a cut starts from the frequency busy cores actually run at. The same equation as the ACPI specification and the cputemp daemon. Settles on the aim with no sawtooth. Stores nothing on disk. `--margin` becomes the headroom under the number. The two gains must be tuned from recorded real work.
```

This acceptance covers what that text states.
The period,
the two gains
and the size of the headroom are left to measurement on real work.

## Installing and tuning the new law on the workstation

Asked at 2026-12-15T08:15:50-05:00,
before the branch existed,
whether the session may install the new binary and tune it once the branch has passed its checks and been merged.
The owner chose the option labelled "Install and tune when ready (Recommended)",
whose text was:

```text
I keep a copy of the current binary, install the new one, restart the unit (your target survives), record responses to real work with no generated load, set the gains, and report the same before-and-after figures. If it does not beat the configuration-only numbers I put the old binary back and say so. The CPU still protects itself at 95 °C throughout.
```

[plan]: ../planning/cpu-temperature-service-control-law-that-settles-on-its-target.md
[research]: ../research/linux-cpu-temperature-target.md

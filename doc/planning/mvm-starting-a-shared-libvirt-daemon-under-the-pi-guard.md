# Starting the shared libvirt daemon from Pi

## Cold start policy at 2026-12-21T14:20:19-05:00

Codex checked [issue 7156][cold].
The [cleanup correction][cleanup] keeps the shared service out of a run's teardown.
The remaining decision concerns the first client after the user service has gone idle.
The [decision][decision] records the response.

The [Pi guard][guard] expects a task cap,
memory cap,
processor share and runtime for a unit the run owns.
The [mvm launcher][launcher] starts `virtqemud` in a shared unit with a memory ceiling,
`OOMPolicy=continue` and `ExitType=cgroup`.
Every guest shares the [agreed budget][cap].
The daemon can exit when idle.
Giving it the first client's deadline would cut off guests launched by other clients.

Codex counted 196 requests in 19 retained `system-manager-refusals.jsonl` files.
All named the shared service,
the daemon and those same properties.
These are requests and may include retries.
The host's `virtqemud` resolves to the root-owned `/usr/bin/virtqemud`.
No active unit was stopped for this check.

### Allow the standard shared service start

Use the exact arguments produced by `mvm` for the system daemon
and the memory cap derived from this machine.
Check the unit name,
daemon,
properties and arguments together.
Other commands retain all per-run requirements.
The first ordinary `mvm` client can bring up the service.
The standard service has no per-run deadline.
The guard needs a check that follows changes to `mvm`'s launch arguments.

### Keep the existing requirements for every start

Pi can use a running daemon.
When it is absent the first client must be outside the guarded run.
Even a preliminary start cannot guarantee that the daemon will remain up until a later task needs it.
This avoids a special case and makes a cold start unreliable for unattended work.

### Recommendation

Codex ranks the standard shared service start first because it can recover after the daemon's idle exit.
Keep the existing per-run rules for every other command.
Verify with the actual argument producer,
a changed unit,
a different program,
an extra argument and a changed cap.
Check ordinary use on an idle service without interrupting a guest.

[cold]: https://github.com/Aquaticats/Monochromatic/issues/7156
[cleanup]: ../../package/pi-shared/subagent-driver/doc/how-ending-a-run-stopped-another-clients-libvirt-guest.md
[guard]: ../../package/pi-shared/subagent-driver/src/required-properties-of-a-unit-the-guard-starts.ts
[launcher]: ../../package/mvm/cli/src/session-daemon-command.ts
[cap]: ../decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md#the-units-cap
[decision]: ../decision/ownership-of-mvm-git-pi-chromapm-and-the-shadows.md#starting-the-shared-daemon-at-2026-12-21t142238-0500

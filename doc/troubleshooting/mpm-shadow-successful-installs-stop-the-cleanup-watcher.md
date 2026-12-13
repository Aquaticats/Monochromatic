# Repeated installs with `mpm-shadow 0.2.7-alpha.45` stop the cleanup watcher

## Symptom

The checkout keeps installing tools.
Later installs leave `an-install-finished` in the repository store and no cleanup pass starts.
At 2026-12-10T16:36:01-05:00,
after five completed passes,
the user journal recorded the following lines.

```text
# journalctl --user -u mpm-shadow-prune-repo.service -u mpm-shadow-prune-repo.path
mpm-shadow-prune-repo.service: Start request repeated too quickly.
mpm-shadow-prune-repo.service: Failed with result 'start-limit-hit'.
mpm-shadow-prune-repo.path: Failed with result 'unit-start-limit-hit'.
```

Check the journal before deciding why it stopped.
An unstartable command can reach the same limit with its first marker still present.

## Root cause

The generated oneshot is triggered once per pending marker.
In `package/mpm-shadow/cli/src/toolchain/the_units_that_start_the_pass.rs`,
lines 258 to 259 and 423 to 426 at `365237095f` contain the relevant settings.

```rust
// package/mpm-shadow/cli/src/toolchain/the_units_that_start_the_pass.rs
         [Path]\n\
         PathExists={marker}\n\n\
```

```rust
// package/mpm-shadow/cli/src/toolchain/the_units_that_start_the_pass.rs
         [Service]\n\
         Type=oneshot\n\
         {working_directory}\
         ExecStart={command_line}\n",
```

A real pass consumes the marker before it examines old tools.
The removal in `package/mpm-shadow/cli/src/toolchain/the_marker_an_install_leaves.rs:173` is

```rust
// package/mpm-shadow/cli/src/toolchain/the_marker_an_install_leaves.rs
let removed = fs::remove_file(&path);
```

The next install can now request a new start.
Systemd counts successful starts too.
On this user manager `StartLimitBurst=5` and `StartLimitIntervalUSec=10s`.
The path's own trigger limit was 200 in two seconds.
The sixth service request hit the service limit and stopped the path.
There is no automatic rearm when that window ends.

## Verification at 2026-12-13T05:38:01+00:00

Codex used a rootless CachyOS container with no network,
a disposable Git checkout,
an empty plan and a private systemd 262.2 user manager.
The installed `0.2.7-alpha.45` binary ran as a regular file in the exposure folder.
An unlisted symlink there would be removed by the next empty install,
which separately reproduced a missing executable and status 203.

For six successive frozen installs,
the manager recorded five distinct successful service starts.
All five left the path waiting and the marker absent.
The last request left the previous start timestamp unchanged,
the marker present and both units failed.
The fixture completed the sequence within the reported start interval.

The checks in `cfdac5d188` failed for both stores before the fix.
All 27 tests of the marker and service installation passed with `365237095f`.
The writer's new line at `package/mpm-shadow/cli/src/toolchain/the_units_that_start_the_pass.rs:364` is

```rust
// package/mpm-shadow/cli/src/toolchain/the_units_that_start_the_pass.rs
service.push_str("ExecStartPost=systemctl --user reset-failed %n\n");
```

The manager expanded `%n` to the running store's full service name.
Eleven frozen installs per store within the configured interval produced eleven distinct successful passes per store.
Both paths returned to waiting.
With an empty directory in place of each marker,
each pass exited 1,
the extra action had no start time and PID zero,
and the original limits stopped both watchers.
Removing the empty directories and resetting and starting the path units restored both stores.
These checks are pending owner review.

## Verified workarounds

Check for a failed pass or missing executable first and repair that cause.
For the observed checkout,
Codex ran the dry pass twice and confirmed it listed only the marker before starting a real cleanup.

```sh
# Run from the checkout whose cleanup service failed.
mpm-shadow prune --toolchain --dry-run
systemctl --user reset-failed mpm-shadow-prune-repo.service mpm-shadow-prune-repo.path
systemctl --user start mpm-shadow-prune-repo.path
systemctl --user show mpm-shadow-prune-repo.service mpm-shadow-prune-repo.path --property=ActiveState,SubState,Result
```

A pending marker requests a real pass immediately,
which can remove unused tools.
On the workstation at 2026-12-13T05:25:56+00:00 the pass exited zero,
removed the marker and returned the path to `active` and `waiting`.
This one-time recovery leaves an old unit vulnerable to another burst.

## What does not work

A later successful install left a new marker on disk while the path was failed.
Waiting for the configured interval to expire did not restart it.
Disabling the limit would also remove the stop for an unreadable marker.
The fix preserves that stop and adds a user manager call only after a successful pass.

## Upstream filing artifact

The change belongs to this repository's generated unit.
No upstream report was filed.

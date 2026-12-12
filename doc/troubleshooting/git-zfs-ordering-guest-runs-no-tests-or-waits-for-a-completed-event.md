# The Git ZFS ordering guest selects no tests or waits for a completed delivery

Codex reproduced these driver failures and checked the corrected selectors,
counters and receipt evidence at 2026-12-12T19:10:54+00:00.
This record is unapproved.
It describes a test driver,
separate from a lost delivery to the installed Git handler.

## Symptom

A command with `--exact` finished successfully with zero tests.
The case script could print `the delivery did not arrive` after the event completed.
The Rust judge could report `Some("answered")` where it required `Some("replaced")`.
A log containing every delivery could still lack every case marker.

## Cause

At `db071835cf`,
`package/git-policy/cli/e2e/lost-event-triggers-guest.ts:200` entered the cases without preparing a binary.
The imported build function was never called.
A bare test function name in each command missed the module prefix in the test list.
The judge at `package/git-policy/cli/e2e/lost-event-arms/zed-arms.ts:322` used this selector.

```sh
# Selector from the old judge command
"$built" --exact zfs_lost_event_triggers_guest --nocapture
```

The same file at lines 241 and 242 sampled the count after publishing a request.

```sh
# Order of the old stale-receipt case
zfs set "$NUDGE=$(nonce)" zfsr9/clones/one
wait_for_deliveries $(( $(deliveries) + 1 ))
```

A delivery already finished when the count was read became part of the baseline.
With no matching lines,
`grep --count` printed zero and the fallback printed a second zero.
The replay also assumed the entire run started at zero.
The stale case wrote the generic answer from the receipt waiter.
The judge requires replacement at `binary_zfs_lost_event_triggers_guest_tests.rs:392`.
The detached step returned the markers,
but the driver discarded that output and read a second file holding only the delivery trace.

## Verification and recovery

Use the [guest commands][commands] with a trusted archive.
The `check` step must find both names before a guest is requested.

```text
# Lines from the verified native test executable
zfs_lost_event_triggers_guest::zfs_lost_event_triggers_guest: test
zfs_lost_event_triggers_guest::zfs_lost_event_zedlet_arm: test
```

- The cached executable listed 1,587 tests.
  Each old selector passed zero and filtered out 1,587.
  Each complete name selected one.
- The immediate-delivery control completed the event inside the property write or daemon start.
  The stale,
  fresh,
  unmount and replay waits each requested the second completed event when two existed.
  An incomplete delivery counted as zero.
- An isolated kernel with OpenZFS tools `2.4.4-1` and module `2.4.5-1` ran the commands from `855d9a55ae`.
  The judge saw eight deliveries and six passes.
  Supplying `answered` in place of the stale replacement evidence failed that judge.
  Restoring `replaced` after checking both nonces restored the passing result.
- At `6b0fdb20b0` the host checks and stages a prebuilt test executable.
  At `974f132266` the guest selects the ZED directory for the installed daemon.
  The Ubuntu recipe's [measured directory][zed-prefix] differs from the distribution's.
  The archive check refused an absent file,
  an empty archive,
  duplicate targets,
  a symlink,
  parent traversal and an executable without the tests.

- On Ubuntu 24.04 the [driver check][release-checks] confirmed the transfer,
  the installed binary digest,
  the handler directory and one passing judge against OpenZFS `2.4.4-1`.
  The original preparation also started a redundant `cargo install cargo-nextest`.
  The prebuilt path now requests `prepare-zfs`.
  The ordinary build path still requests the toolchain.

## What does not establish success

An exit status alone cannot distinguish an exact test match from an empty selection.
A delivery trace alone cannot prove a receipt matched the fresh nonce.
Read the case log and the judge output for the same run.
A worktree removal through the [released wrapper][release-checks] checks the real sweep separately.
The driver defects are local to this repository.

[commands]: ../../package/git-policy/cli/e2e/README.md#the-lost-event-triggers-guest-cases
[zed-prefix]: ../../package/git-policy/cli/doc/zfs-mount-receipt-deadline-measurement-2026-11-21.md
[release-checks]: ../../package/git-policy/cli/doc/wrapper-and-shadow-integration-after-the-encrypted-sweep-2026-12-11.md

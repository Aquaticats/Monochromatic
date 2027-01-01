# Current concurrent-commit reference

## Verified after fixing the observations at 2026-12-21T23:23:38-05:00

The owner chose seeds `0`,
`1` and the largest unsigned 32-bit value for [issue 6360][port].
Codex ran the TypeScript catalog from `18ac538f812` on the same executable and Git version
as the [original reports](../before-repair/README.md).
The full `catalog.json` matched the original byte for byte.
Pi supplied and tested the scenario changes described in [the suite instructions][suite].
Codex corrected the editor launch,
branch identity,
live claim observation and failed attempt reporting.
This record cites no owner acceptance of the implementation.

Each file has 37 passes and two skips.
The skips exercise Git versions before 2.40.
Git 2.56.1 supports replay.
Check the status of each named scenario,
the workload prefix and every invariant.
Retain attempt labels and exit information for comparison.
Termination order is an observation of one run.
Only exits the scenario explicitly accepts may vary.
The checker still detected the planted index,
content,
leftover,
remote and worktree violations.
A Rust reader must reject omissions even when a status count agrees.

The editor interruption cases reach the marker before the client is killed.
The scratch cleanup check advances the timestamps of abandoned test directories through the production grace period.
It then requires the service sweep to collect them.
This tests the age rule without waiting for those directories to age in real time.
The temporary files of an interrupted record write are separate from submitted work records.
The trace preserves concurrent commits and runs index updates one at a time.
The overlapping hunk check holds both prepared changes until the first is ready to land.
A protected commit must still exist under its kept reference or be accounted for by the branch and pruning record.

The [repair issue][repair] tracks the observations.
These files are the TypeScript reference,
with no claim yet about full Rust parity.

[port]: https://github.com/Aquaticats/Monochromatic/issues/6360
[repair]: https://github.com/Aquaticats/Monochromatic/issues/7161
[suite]: ../../../../cli/e2e/README.md

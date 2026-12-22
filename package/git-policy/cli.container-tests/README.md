# Git wrapper release checks, test images and gate evidence

Uses the same process supervisor as the Git wrapper to run verification commands.
This private workspace is part of the [Git wrapper port](../../../doc/planning/git-wrapper-rust-port-current-work.md).
It adds no executable to the wrapper's release archive.

Use `pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:lint` to check all Cargo targets.
Use `pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:test` for nextest.
The existing commands remain active until the comparisons are complete.

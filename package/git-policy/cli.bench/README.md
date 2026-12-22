# Git wrapper latency measurements

Compares adjacent wrapper and native Git calls.
The program name and service words come from the linked wrapper.
This private workspace is part of the [Git wrapper port](../../../doc/planning/git-wrapper-rust-port-current-work.md).
It adds no executable to the wrapper's release archive.

Use `pants --no-pantsd export-codegen //package/git-policy/cli.bench:lint` to check all Cargo targets.
Use `pants --no-pantsd export-codegen //package/git-policy/cli.bench:test` for nextest.
The existing commands remain active until the comparisons are complete.

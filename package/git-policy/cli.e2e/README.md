# Git wrapper end-to-end tests

Replays a fixed concurrent schedule and verifies child effects against the wrapper's command definitions.
This private workspace is part of the [Git wrapper port](../../../doc/planning/git-wrapper-rust-port-current-work.md).
It adds no executable to the wrapper's release archive.

Use `pants --no-pantsd export-codegen //package/git-policy/cli.e2e:lint` to check all Cargo targets.
Use `pants --no-pantsd export-codegen //package/git-policy/cli.e2e:test` for nextest.
The existing commands remain active until the comparisons are complete.

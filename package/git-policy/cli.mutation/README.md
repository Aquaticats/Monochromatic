# Git wrapper mutation controls

Checks the shape and ownership of the mutation inputs.
Campaigns remain on hold under issue 6359.
This private workspace is part of the [Git wrapper port](../../../doc/planning/git-wrapper-rust-port-current-work.md).
It adds no executable to the wrapper's release archive.

Use `pants --no-pantsd export-codegen //package/git-policy/cli.mutation:lint` to check all Cargo targets.
Use `pants --no-pantsd export-codegen //package/git-policy/cli.mutation:test` for nextest.
The existing commands remain active until the comparisons are complete.

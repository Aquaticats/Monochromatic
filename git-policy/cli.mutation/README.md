# Git wrapper mutation controls

Checks the shape and ownership of the mutation inputs.
Campaigns remain on hold under issue 6359.
This private workspace is part of the [Git wrapper port](../../../doc/planning/git-wrapper-rust-port-current-work.md).
It adds no executable to the wrapper's release archive.

Use `pants --no-pantsd export-codegen //package/git-policy/cli.mutation:lint` to check all Cargo targets.
Use `pants --no-pantsd export-codegen //package/git-policy/cli.mutation:test` for nextest.

`pants --no-pantsd export-codegen //package/git-policy/cli.mutation:format.rust` lays the Rust out as the root `rustfmt.toml` says,
with the `rustfmt` of the toolchain `chromapm.lock.json` names,
and `pants --no-pantsd export-codegen //package/git-policy/cli.mutation:format.rust.check` is the check,
which changes nothing.
The check is part of `test`,
which `//package/git-policy/cli:test.unit` runs for a push that touches this package.
Words after `--` do not reach these two tasks.

The existing commands remain active until the comparisons are complete.

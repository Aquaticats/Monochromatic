# Git wrapper release checks, test images and gate evidence

Uses the same process supervisor as the Git wrapper to run verification commands.
This private workspace is part of the [Git wrapper port](../../../doc/planning/git-wrapper-rust-port-current-work.md).
It adds no executable to the wrapper's release archive.

Both gates write a `GATE-GIT=` line naming the Git inside the test image;
the gate's [README](../cli/README.md#the-gate-on-a-rented-machine) describes it.

Use `pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:lint` to check all Cargo targets.
Use `pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:test` for nextest.

`pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:format.rust` lays the Rust out as the root `rustfmt.toml` says,
with the `rustfmt` of the toolchain `chromapm.lock.json` names,
and `pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:format.rust.check` is the check,
which changes nothing.
The check is part of `test`,
which `//package/git-policy/cli:test.unit` runs for a push that touches this package.
Words after `--` do not reach these two tasks.
The existing commands remain active until the comparisons are complete.

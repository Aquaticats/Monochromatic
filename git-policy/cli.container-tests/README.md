# Git wrapper release checks, test images and gate evidence

Uses the same process supervisor as the Git wrapper to run verification commands.
This private workspace is part of the [Git wrapper port](../../../doc/planning/git-wrapper-rust-port-current-work.md).
It adds no executable to the wrapper's release archive.

The preparation of a rented machine installs no environment launcher.
Each check runs `pants` directly with the repository's `node_modules/.bin` first on its search path,
where the package commands stand;
no other variable is added there.

When a rented gate's build of its base image or test image fails,
the gate log gives the stage,
the status and the lines around the first error,
and the whole output is copied into the call's log folder
as a file ending `rented-gate-base-image-build.log` or `rented-gate-test-image-build.log`.
A build stopped at its time bound hands back no output,
so only the stop is reported.
The local gate's builds print straight into the gate log.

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

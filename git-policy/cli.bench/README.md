# Git wrapper latency measurements

Compares adjacent wrapper and native Git calls.
The program name and service words come from the linked wrapper.
This private workspace is part of the [Git wrapper port](../../../doc/planning/git-wrapper-rust-port-current-work.md).
It adds no executable to the wrapper's release archive.

Use `pants --no-pantsd export-codegen //package/git-policy/cli.bench:lint` to check all Cargo targets.
Use `pants --no-pantsd export-codegen //package/git-policy/cli.bench:test` for nextest.
Use `pants --no-pantsd export-codegen //package/git-policy/cli:native.perf` to build and measure the release.
For a particular executable,
use `pants --no-pantsd run //package/git-policy/cli.bench:measure`
followed by `-- --binary <absolute-path-to-wrapper>` and any [measurement options](src/measure_git_options.rs).

A run with a prepared repository (`--shape`) copies it only by reflink,
so the measurements' scratch folder and that repository must be on one file system that has reflinks,
such as btrfs or XFS.
The tests run on any file system;
two of them copy into `/dev/shm`,
which has no reflinks,
to show the refusal.

The recorded timing tests parse JSON using `serde_json` with `float_roundtrip` enabled in the test build.
They compare all samples,
computed reports and verdicts exactly.
The elapsed times of new runs depend on the machine.

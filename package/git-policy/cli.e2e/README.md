# Git wrapper end-to-end tests

Replays a fixed concurrent schedule and verifies child effects against the wrapper's command definitions.
This private workspace is part of the [Git wrapper port](../../../doc/planning/git-wrapper-rust-port-current-work.md).
It adds no executable to the wrapper's release archive.

Use `pants --no-pantsd export-codegen //package/git-policy/cli.e2e:lint` to check all Cargo targets.
Use `pants --no-pantsd export-codegen //package/git-policy/cli.e2e:test` for nextest.
Use `pants --no-pantsd run //package/git-policy/cli:test.e2e.concurrent.native -- --seed 1`
to run the [offline catalog](../cli/e2e/README.md).
The container includes the compiled consumer and the programs called by Git.

`pants --no-pantsd export-codegen //package/git-policy/cli.e2e:format.rust` lays the Rust out as the root `rustfmt.toml` says,
with the `rustfmt` of the toolchain `chromapm.lock.json` names,
and `pants --no-pantsd export-codegen //package/git-policy/cli.e2e:format.rust.check` is the check,
which changes nothing.
The check is part of `test`,
which `//package/git-policy/cli:test.unit` runs for a push that touches this package.
Words after `--` do not reach these two tasks.

## Regenerate the trace

`pants --no-pantsd run //package/git-policy/cli:e2e.concurrent.trace`
and `pants --no-pantsd run //package/git-policy/cli.e2e:mine` run the same Rust miner.
They read the current checkout and write [the trace](../cli/e2e/commit-shape-trace.json).
Pass `--repository`,
`--revision`,
`--limit` or `--output` after the Pants separator `--`.
Check the output path before regenerating the committed sample.
Only shapes and anonymous path identifiers enter the trace.

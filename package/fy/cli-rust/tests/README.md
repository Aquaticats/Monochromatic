# rust-cli-fy integration tests

These tests build and start the real `rust-cli-fy` command against disposable crates.

## Timeout cleanup

`run_tool_with_timeout_group` starts the command in its own process group,
so a timed-out call can kill the tool and its generated program together.
The timeout control asserts the generated program was running before the kill,
then finds survivors by process group id under the fixture's own `target` folder.
A runner whose `ps -ww -eo pid=,pgid=,args=` cannot list processes skips this control
and prints its reason.

When nextest or an interrupt kills the test process itself,
the test process cannot run that cleanup,
so a tool and its hung generated program can survive in their detached process group.
A killed process cannot run drop handlers or signal handlers,
and changing the runner to keep the child in the test's group would make group cleanup kill the test process too.
Stop a survivor by killing its process group id from `ps -ww -eo pid=,pgid=,args=`,
for example with `kill -s KILL -- -PGID`.

## Fixture target folders

Every fixture command clears an inherited `CARGO_TARGET_DIR` before the tool starts,
so each fixture's generated entry and binary stay under that fixture crate's own `target` folder.
A fixture crate that Cargo reads directly carries its own `[workspace]` table,
so a test build directory inside this package's workspace still leaves each fixture standalone.
The workflow runs `cargo fetch` on `runner-registry-prefetch/Cargo.toml` before the suite,
so the offline fixture lockfiles can resolve the Tokio and itoa packages they name.

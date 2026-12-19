# rust-cli-fy integration tests

These tests build and start the real `rust-cli-fy` command against disposable crates.

## Timeout cleanup

`run_tool_with_timeout_group` starts the command in its own process group,
so a timed-out call can kill the tool and its generated program together.
The timeout control asserts the generated program was running before the kill,
then finds survivors by process group id,
whatever `CARGO_TARGET_DIR` says.

When nextest or an interrupt kills the test process itself,
the test process cannot run that cleanup,
so a tool and its hung generated program can survive in their detached process group.
A killed process cannot run drop handlers or signal handlers,
and changing the runner to keep the child in the test's group would make group cleanup kill the test process too.
Stop a survivor by killing its process group id from `ps -o pid=,pgid=,args=`,
for example with `kill -s KILL -- -PGID`.

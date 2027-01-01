# The tokio move, and what remains

The service's requests and its after-commit work are queues the runtime owns,
the after-commit work runs as a task of that runtime,
and the landing's thread enters the runtime once for each queue wait.
The landing's own Git steps are still called synchronously from that thread,
and the guards against blocked work sit in `src/native/source_guard/blocking_code_off_the_runtime_*`.

## What this rests on

- `src/native/service/service_server.rs:163-168` makes the request queue
  and the queue of the after-commit work `tokio::sync::mpsc` channels.
- `src/native/service/service_server.rs:156` defines `serve_in_a_landing`,
  the service's landing loop.
- `src/native/service/service_queue_received_on_the_runtime.rs:1-13` says why that loop is a thread
  whose Git steps are synchronous,
  and `:92-107` gives it the awaited wait through `run_on_runtime`.
- `src/native/service/service_server_after_commit_work_start.rs:50` starts the after-commit work
  as a task of the process's runtime.
- `src/native/service/service_server_work_loop_awaiting.rs`,
  `src/native/service/service_server_work_loop_awaiting_storage_steps.rs`
  and the four `src/native/landing/service_*_awaiting_tests.rs` files:
  the awaited faces and their controls.
- `src/native/source_guard/blocking_code_off_the_runtime_tests.rs`,
  `..._rules_tests.rs` and `..._fixture_tests.rs` are the scan,
  the rules with their exceptions,
  and the controls on fixture trees.

## What remains

The rest of step T12 and the commit path are issue 6364's,
and the plan they belong to is `doc/planning/git-policy-cli-full-tokio.md`.
Whether the guards pass in the wrapper's gate was not checked,
and no gate was run.

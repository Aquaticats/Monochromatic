# The 27 `diagnostic_log` paths and the 2 `service_error!` ones are closed, and every library file says its line through `tracing`

Written by the round
`refactor/git-policy-cli-a-lifted-library-logs-through-tracing-and-the-program-installs-the-output-layer-keeping-todays-line-and-masking`
on 2026-12-08.
**Unapproved and non-final:
the owner declares completion.**

## What it closes

Round 5 of the crate split (`doc/planning/cli-git-source-layout-target-tree.md`,
section "Round 5's rest:
what the split's command counts,
and what closes each part") counts 27 `crate::` paths
that name `crate::foundation::diagnostic_log` and 2 that name the program's `service_error!` macro.
The owner answered how a library writes its lines
(the same page,
the answer of 2026-11-07T11:05:21-05:00,
section "The owner's words and the rules that bind this"):

> "libraries emit through the `tracing` crate;
> the program installs the output,
> keeps today's line format and the URL credential masking in that output layer."

This round took that answer into the code.
`source_guard::no_lifted_library_file_names_the_programs_diagnostic_door_tests` reads where every release file goes
from the placement data,
the rows under `layout-placement/decided/` and `layout-placement/the-libraries-the-split-lifts.json`,
and holds that count at 0.
Its own line,
printed by a run that passes and by one under a plant:

    lifted libraries: 140 release files placed, 76 placed nowhere, 1 code lines naming the program's diagnostic door or its error-line macro

(the 1 is the plant;
the real tree reads 0).

## Where the output layer is

`src/foundation/diagnostic_log.rs`,
the file whose placement row is `text-time-and-log-line-formats` /
`lines_printed_for_the_person` / `debug_and_warning_lines_on_standard_error`.
It holds `TheOutputLayer`,
a `tracing::Subscriber` written over `tracing` alone,
which

- reads an event's level and its `tag` and `message` fields,
  and drops an event that states no tag;
- answers the two switches when the event arrives (`MONOCHROMATIC_VERBOSE` exactly `true` for a debug line,
  `MONOCHROMATIC_WARN` exactly `false` for a warning),
  never in `enabled`,
  whose answer the tracer caches;
- builds the line with `the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::diagnostic_line`,
  which masks a URL's userinfo before it turns control characters into spaces,
  so the shape is `[level] [ISO time] [monochromatic-git-policy-cli] [tag] message`;
- hands it to `diagnostic_lines_off_the_calling_thread::write_line`,
  so the bounded queue,
  its drop count,
  the ceiling on the caller's wait and the fallback for a process at its process limit all stay,
  and the record `take_lines_written` reads is still written on the calling thread.

`debug` and `warn` are the program's calls into that layer,
so the 340 lines of the crate outside test files need no change;
`install_the_output_layer` is the one new published name,
called first thing in `src/main.rs` after `state_the_words`,
and by `debug` and `warn` as well,
because a control of this crate runs the door in a test binary
whose start is no `main`.

`tracing` 0.1.44 comes from `rust-catalog.toml` with no new catalog entry,
and each of the crate's and the fuzz sidecar's lockfiles gained that one dependency line.
No `tracing-subscriber`:
the line is built by this program's own builder and written by its own queue,
so the registry,
the `Layer` trait and their four extra crates would buy nothing.

## Where the twenty files are

- `parallel-work-within-a-budget`:
  `foundation/work_awaited_within_a_ceiling.rs`.
- `starting-and-watching-programs`:
  `process/signal_relay_child_published_to_the_handler.rs`,
  `process/step_output_read_whole_through_pipes.rs`,
  `push/child_watch.rs`,
  `push/child_watch_clock_marks_and_stopping.rs`,
  `push/child_watch_one_shot_run.rs`,
  `push/child_watch_signalling_only_the_child_that_was_started.rs`,
  `push/child_watch_task_loop_and_notice.rs`,
  `push/start_retry.rs`,
  `lock/proc_fd_holder_scan.rs`.
- `fix-packages-after-copying-a-folder`:
  `repair/package_repair.rs`,
  `repair/package_repair_cargo.rs`,
  `repair/package_repair_cargo_concurrent.rs`,
  `repair/package_repair_cargo_lock.rs`,
  `repair/package_repair_cargo_one_workspace.rs`,
  `repair/package_repair_pnpm.rs`,
  `repair/package_repair_toolchain_copy_removal.rs`,
  `repair/package_repair_toolchain_install.rs`,
  `repair/package_repair_toolchain_launcher_records.rs`,
  `repair/package_repair_toolchain_object_identity.rs`.

Each line keeps its level,
its tag's value,
its words and its moment;
the tag is the event's `tag` field,
which is the tagged logger of `AGENTS.md` rule `LG1`.

## What a person sees differently

One thing:
the two `service_error!` uses in `repair/package_repair_toolchain_copy_removal.rs` are `tracing::error!` events now.
`service_timing_log_entry::log_entry` has two arms,
at `src/service/service_timing_log_entry.rs:160` and `:174`.
In a wrapper run the old call took the second,
and printed `monochromatic-git-policy-cli-service: <words> at_ms=<epoch milliseconds>` through the service log's own
queue.
In the resident service it took the first arm,
a journal entry with the `err` priority and `CLI_GIT_AT_MS`,
and the service does reach these two lines:
`landing/service_work_drain_waves_of_one_kind.rs:49` calls `relink_awaiting`,
which reaches `repair_toolchain_awaiting`
and then the toolchain removal that says them.

**Both routes are kept.**
The library file may name no file of the program,
so each of the two lines states the route it wants and the output layer answers it:
an event that carries `route = "service-log"` is handed to `service_timing_log_entry::log_entry`
with the priority of its level,
which is the call `service_error!` made.
A service run therefore still writes a journal entry of priority `err` carrying `CLI_GIT_AT_MS`,
and a wrapper run still writes the service log's
`monochromatic-git-policy-cli-service: <words> at_ms=<epoch milliseconds>` line.
The word is the contract between the two files,
and the two controls in `repair/package_repair_toolchain_copy_removal_tests.rs` fail by name when either side of it
moves.

**A process that installs no layer says no library line.**
The layer is installed by the program's start,
and by its own `debug` and `warn`;
a process that installs none prints nothing for that line,
where the program's own door printed it before this round:
a library test's child that says only a library line is one such process,
and a fuzz target is another.
The door's `debug` and `warn` install the layer themselves,
so every line of the program and every line its tests say through the door still prints.

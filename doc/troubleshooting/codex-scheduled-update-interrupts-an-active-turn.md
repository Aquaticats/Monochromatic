# A scheduled update to Codex 0.178.0 interrupted an active turn

## Symptom

Codex resumed a conversation from saved history while a build and a test run were in progress.
The updater requested a restart on its own.
Both commands survived the interruption.
Check each job separately before repeating it.

The owner accepted this behavior and chose to keep the updater as configured.
"What we do:
nothing,
this behavior is acceptable."

## Verification on Linux at 2026-12-17T00:21:12Z

Codex checked the updater log against the running processes and the package manifest.
The managed package selection changed from `0.177.4` to `0.178.0`.
This command reads the retained events without triggering another update.

```sh
# Read the managed updater log from the account that ran Codex.
jq --raw-output '
  select(.event or .stage == "readiness") |
  [(.timestampMs / 1000 | floor | todateiso8601),
   .event // .stage,
   .details.trigger // .outcome // "",
   .details.release // .details.shutdownGraceSeconds // ""] |
  @tsv
' "$HOME/.codex/app-server-daemon/daemon-updater.stderr.log"
```

- At `2026-12-17T00:19:46Z` the updater logged `package_selected` with trigger `scheduled`.
  At `00:19:54Z` it logged `restart_requested` with `shutdownGraceSeconds` set to `60`,
  then `shutdown_requested`.
- At `00:20:54Z` it logged `shutdown_forced` for the same server process.
  The replacement spawned at `00:21:03Z` and passed `readiness` at `00:21:12Z`.
  The conversation resumed.
- At `00:26:48Z` another scheduled check selected the same version.
  The replacement process stayed up and the log showed no second restart request during the check.

## Root cause

In `rust-v0.178.0`,
[`codex-rs/app-server-daemon/src/update_loop.rs:445`][trigger] distinguishes scheduled and manual checks.

```rust
// codex-rs/app-server-daemon/src/update_loop.rs:449
"trigger": if trigger == UpdateTrigger::Scheduled { "scheduled" } else { "manual" },
```

The [restart path in `codex-rs/app-server-daemon/src/lib.rs:639`][restart] gives the server time to exit,
then starts the replacement and checks readiness.

```rust
// codex-rs/app-server-daemon/src/lib.rs:649
backend
    .stop_with_grace(settings.shutdown_grace_seconds)
    .await,
```

On this host the server was still active when the interval expired.
[`codex-rs/app-server-daemon/src/backend/pid.rs:246`][forced] records the forced stop.

```rust
// codex-rs/app-server-daemon/src/backend/pid.rs:246
if !forced && started_at.elapsed() >= force_after {
    crate::diagnostics::event("shutdown_forced", serde_json::json!({ "pid": pid }));
    #[cfg(unix)]
    self.force_terminate_process(pid)?;
```

The [continuation in `codex-rs/app-server/src/request_processors/daemon_continuation.rs:95`][resume]
marks the resumed turn.

```rust
// codex-rs/app-server/src/request_processors/daemon_continuation.rs:97
turn_trigger: Some("daemon_recovery".to_string()),
```

## Verified recovery and limits

Codex checked process start times and the separate command logs,
then collected the original build result and the named passing tests.
See [background commands](codex-background-commands.md) for the normal result collection path.
A process that survives the restart can still fail.
The updater log alone cannot establish command success.

## What does not work

The server's own standard error did not identify the restart trigger.
The updater's `package_selected` event alone also fails to distinguish a check from a restart.
Look for `restart_requested` and the shutdown and readiness outcomes in the same sequence.

## Upstream filing decision

Codex checked `.out-of-scope/codex-harness.md` and searched upstream issues and pull requests for `shutdown_forced`.
[The Linux report in issue 40969][linux] already covers a forced stop followed by a resumed conversation.
[A report in issue 56474][ready] also distinguishes interrupted work from replacement failure.
There is nothing to add to either report.
No filing or configuration change was made.

- The updater followed the [documented grace period][grace].
  The incident establishes an interruption without establishing a new defect.
- Upstream controls the restart policy.
- The documented policy covers active turns during a managed update.
- [The contribution policy][policy] welcomes issue reports and excludes external code submissions.
- The existing reports establish interest in preserving work.
  No commitment to a different policy is inferred.
- No patch was needed to explain the event or recover these jobs.

Codex investigated and checked the recovery.
No further recovery step remains for these jobs.

[trigger]: https://github.com/openai/codex/blob/1009efd55b938f3e7c7e04d2ca19e4e54b2d389d/codex-rs/app-server-daemon/src/update_loop.rs#L445-L471
[restart]: https://github.com/openai/codex/blob/1009efd55b938f3e7c7e04d2ca19e4e54b2d389d/codex-rs/app-server-daemon/src/lib.rs#L639-L662
[forced]: https://github.com/openai/codex/blob/1009efd55b938f3e7c7e04d2ca19e4e54b2d389d/codex-rs/app-server-daemon/src/backend/pid.rs#L246-L253
[resume]: https://github.com/openai/codex/blob/1009efd55b938f3e7c7e04d2ca19e4e54b2d389d/codex-rs/app-server/src/request_processors/daemon_continuation.rs#L89-L98
[grace]: https://github.com/openai/codex/blob/1009efd55b938f3e7c7e04d2ca19e4e54b2d389d/codex-rs/app-server-daemon/README.md?plain=1#L79-L83
[policy]: https://github.com/openai/codex/blob/1009efd55b938f3e7c7e04d2ca19e4e54b2d389d/docs/contributing.md?plain=1#L1-L5
[linux]: https://github.com/openai/codex/issues/40969#issuecomment-6819618959
[ready]: https://github.com/openai/codex/issues/56474#issuecomment-6810726047

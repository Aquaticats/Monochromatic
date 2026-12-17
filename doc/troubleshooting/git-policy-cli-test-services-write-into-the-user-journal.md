# The test fixtures' services wrote into this machine's user journal

Note 2026-12-16T23:25:58-05:00:
`package/git-policy/cli/src/native/binary/binary_support_fixture_service_start.rs` is now `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support_fixture_service_start.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `c1a4756ef4`.
`package/git-policy/cli/src/native/service/journald_native_the_sink.rs` is now `package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/sending_log_entries_to_the_system_journal/journald_native_the_sink.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `da6e32300c`.

Applies to `monochromatic-git-policy-cli` 0.6.1-alpha.57 and every release before it,
whose test fixtures started a service without saying where its standard error went.
Found on 2026-11-14 and mended on 2026-12-02 in `package/git-policy/cli/src/native/binary/binary_support_fixture_service_start.rs`.

## Symptom

A run of the package's test suite leaves lines in the user journal of the machine that ran it,
under the service's identifier,
among the lines of that machine's own services:

```text
monochromatic-git-policy-cli-service: started release="0.6.1-alpha.30" protocol=1 pid=... instance=... at_ms=...
```

The lines name releases and worktrees that never existed on the machine:
on 2026-11-14 twelve of them came from debug builds in two agents' worktrees,
in units that were those agents' transient scopes.
`journalctl --user --identifier=monochromatic-git-policy-cli-service` shows them beside the machine's own,
and nothing in a control's output says it wrote them.

## Root cause

The service decides where each of its lines goes from its own standard error,
in `Sink::choose` (`package/git-policy/cli/src/native/service/journald_native_the_sink.rs`):

```text
let stream: bool = match stderr {
    Some((device, inode)) => stream_matches(variable, device, inode),
    None => false,
};
let native: Option<UnixDatagram> = if stream { Self::open() } else { None };
```

`variable` is `$JOURNAL_STREAM`,
which `systemd.exec(5)` sets to the device and inode of the stream a unit's standard error is connected to,
and the address a datagram goes to is the machine's own socket (`Target::journal()`,
`journald_native_socket_target.rs`):

```text
pub const JOURNAL_SOCKET: &str = "/run/systemd/journal/socket";
```

So three facts together put a test's words into the machine's journal:

1.
a run of the suite under a unit of the user manager has the journal as its standard error,
and `$JOURNAL_STREAM` names that stream;
2.
`std::process::Command` inherits every stream a start does not set;
3.
thirteen control files set `.stderr(Stdio::inherit())` on a service they started,
and the support every other fixture service went through set no stream at all.

A disposable `HOME`,
`TMPDIR` and `XDG_RUNTIME_DIR` move none of the three:
the socket is a fixed path of the machine,
and the stream is the one the process running the tests was given (`AGENTS.md`,
the rule that a fixture's own `HOME` and `XDG_RUNTIME_DIR` do not keep a program off this machine's session bus,
holds here for the same reason).

The second road needs no trigger at all:
`client_journal::target()` answers the machine's socket in any build that is not a test build:

```text
pub(crate) fn target() -> Option<Target> {
    return match crate::test_only_switches::text(TEST_SOCKET_VARIABLE) {
        Some(text) => Some(Target::parse(text.as_str())),
        None if cfg!(test) => None,
        None => Some(Target::journal()),
    };
}
```

and the crate's fixtures start the *built executable* (`SERVICE_PROGRAM`,
`env!("CARGO_BIN_EXE_monochromatic-git-policy-cli")`),
where `cfg!(test)` is false.
So a service a fixture started took that road for an entry it recorded itself (`record_entry_as`,
which `merge::merge_second_pass_report::journal_merged` calls) whatever its standard error was.

An earlier reading of the guard the branch for issue 6385 first wrote was wrong:
it looked for the literal `Stdio::inherit` only,
and a start that set no stream at all passed it while inheriting by Rust's default.
The rule is what a start gives its child,
not the token one start spells.

## Verification

The state is read by three controls,
all in the tree that mends it:

- `the_fixture_service_support_takes_both_roads_to_the_machines_journal_away` (`src/native/binary/binary_support_fixture_service_start_tests.rs`)
reads what the support states about `$JOURNAL_STREAM` and about `CLI_GIT_TEST_ONLY_JOURNAL_SOCKET`,
and fails where either is left as the run has it.
Before the mend it failed on the first,
because nothing was removed.
- `a_service_hands_its_words_to_the_journal_only_when_the_roads_are_open` (same file) opens the road on purpose:
it starts a service with `$JOURNAL_STREAM` naming the stream it gives the service and the socket switch naming a
datagram socket the control bound,
and reads the service's `started` line arriving there.
Its second arm starts the same service through the support and reads the same line in the fixture's own log with
nothing arriving at the socket,
so an empty answer is a refusal and not a service that said nothing.
- `no_test_source_hands_a_child_the_streams_of_the_run` (`src/native/source_guard/no_test_service_is_handed_the_runs_streams_tests.rs`)
refuses the token in any test-only source but four sites listed with their reasons,
and the same guard reads the support's own file for the two facts that close both roads.

What a person can check on a machine that ran the suite:
`journalctl --user --since '<the run's start>' --identifier=monochromatic-git-policy-cli-service` answers nothing
for a run made after the mend.

## Verified workarounds

The mend is the workaround and it is in the tree:

- `service_command()` (`binary_support_fixture_service_start.rs`) takes `$JOURNAL_STREAM` away from the child,
gives it `CLI_GIT_TEST_ONLY_JOURNAL_SOCKET` at an abstract name nothing listens at (`journal_nobody_listens_at`),
and sets its standard error to `the_stream_a_fixture_service_writes_to()`,
which is the null device.
A control that reads what its service said gives it a file or the fixture's kept pipe instead (`kept_stderr_pipe`,
`binary_support_fixture_service_log.rs`).
- The fixture launcher that starts a service behind another program (`binary_support_fixture_services_of_the_worktrees.rs`)
hands the same socket name,
because it clears the environment (`env_clear`) and would otherwise hand the child no address at all.
- The controls that build their own service command from `service_command()` no longer override its standard error
with the run's,
and the six that start a service after `env_clear()` name the socket switch themselves.

Tradeoffs,
named:

- A service a control starts now writes its plain lines to the null device unless the control gives it a stream
of its own,
so a control that read the service's standard error through `Stdio::inherit` and expected it on the run's output
must give the service a file or the kept pipe.
The thirteen sites this changed read the service's words in its sentinel files or its log,
not on the run's output,
so none lost an assertion.
- The two guards are textual:
a start that sets no stream at all passes the token scan,
and only the support's own control and the reviewer's eye hold that half.

## What does not work

- Giving a fixture a `HOME`,
`TMPDIR` or `XDG_RUNTIME_DIR` of its own:
the journal's socket is a fixed path and the stream is inherited,
so none of the three moves either (measured 2026-11-14;
the crate's own `home` /`runtime` fixtures carry both and the lines still arrived).
- A guard that looks for `Stdio::inherit` alone:
a start that sets no stream is the same leak,
and the branch's first guard passed it.
- Refusing the service's own entries in `client_journal` alone:
that closes the datagram road and leaves the stream road open,
which is the one the 2026-11-14 lines took.

## Upstream filing decision

Nothing to file:
the defect is this repository's own test support and the journal is this machine's,
so no constraint of the upstream-filing check applies.

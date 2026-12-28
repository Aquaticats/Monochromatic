# uutils coreutils 0.10.0 `timeout` refuses a non-UTF-8 argument and ends with 124 after `--signal=KILL`

## Symptom

On Ubuntu 26.04,
`/usr/bin/timeout` is uutils coreutils 0.10.0.
Two behaviours differ from GNU `timeout` there:

- `timeout … <program> <argument that is not UTF-8>` prints
  `error: invalid UTF-8 was detected in one or more arguments`
  and exits with status 125 before it starts `<program>`.
  GNU `timeout` passes the bytes to `<program>`.
- `timeout --signal=KILL 1 sleep 3` exits with status 124.
  GNU `timeout` sends `SIGKILL` to its process group and is killed by it,
  so its caller sees a death by `SIGKILL` (137 in a shell,
  signal 9 in a wait status).

The tests of `package/git-policy/cli` that started Git through `/usr/bin/timeout`
turned red on `ubuntu-latest` (Ubuntu 26.04) in
[run 52255886533](https://github.com/Aquaticats/Monochromatic/actions/runs/52255886533).
That commit is `f29cfa106b541a3d9c76b6a0826e3142ca13af34`,
not the commit that added `d348c9ebf03`.

See also the sibling uutils pages:
[a copy of a uutils program under another name][copy],
[`env --default-signal` leaving a blocked signal blocked][env-blocked],
and [`env` reading the script that named it][env-script].

## Root cause

### A non-UTF-8 command or argument is parsed as Rust `String`

In uutils 0.10.0 (tag `0.10.0`,
commit `28b6856d7b215bf844b4223589cb54ade84f5223`),
the command and its arguments are `Vec<String>` ([timeout.rs lines 41 to 47][ten-config]):

```rust
// src/uu/timeout/src/timeout.rs, uutils coreutils 0.10.0
    command: Vec<String>,
```

and are read through clap's `String` parser ([timeout.rs lines 84 to 88][ten-many]):

```rust
// src/uu/timeout/src/timeout.rs, uutils coreutils 0.10.0
        let command = options
            .get_many::<String>(options::COMMAND)
            .unwrap()
            .map(String::from)
            .collect::<Vec<_>>();
```

The `COMMAND` argument declares no `OsString` value parser
([timeout.rs lines 164 to 170][ten-app]),
so clap rejects any argument that is not UTF-8
while parsing the whole argument vector.
`uumain` hands the clap error to `handle_clap_result_with_exit_code(..., 125)`
([timeout.rs lines 102 to 105][ten-main]),
so the process exits 125 before any child is spawned.
The child's marker file is never written.

### `--signal=KILL` returns `CommandTimedOut` instead of dying by the signal

For a timeout that fires,
0.10.0 sends the chosen signal to the child
and then,
when `--preserve-status` is absent,
returns `CommandTimedOut`
([timeout.rs lines 306 to 340][ten-timed]):

```rust
// src/uu/timeout/src/timeout.rs, uutils coreutils 0.10.0
        Ok(TimeoutRet::TimedOut) => {
            report_if_verbose(signal, &cmd[0], verbose);
            platform::send_signal(process, signal, foreground, None, &spawn_state);
            // ...
            let status = process.wait()?;
            if preserve_status {
                // ...
                Err(exit_code.into())
            } else {
                Err(ExitStatus::CommandTimedOut.into())
            }
        }
```

`CommandTimedOut` maps to status 124 ([status.rs lines 38 to 46][ten-status]):

```rust
// src/uu/timeout/src/status.rs, uutils coreutils 0.10.0
            ExitStatus::CommandTimedOut => 124,
```

The code that kills `timeout` itself with the signal its child died of
exists in `platform::preserve_signal_info` ([platform/unix.rs lines 126 to 144][ten-preserve]),
but the timed-out branch returns 124 without calling it when `preserve_status` is false.
Default `TERM` also returns 124 here,
and so does GNU `timeout`;
the difference appears with `--signal=KILL`.

GNU `timeout` documents this case:
with `KILL`,
"the monitor is killed and so exits with 128+9 rather than 124" ([GNU timeout.c lines 28 to 30][gnu-caveat]).
Its `cleanup` sends the signal to the monitored child and then to process group 0
([GNU timeout.c lines 226 to 232][gnu-cleanup]):

```c
// src/timeout.c, GNU coreutils v9.7 (commit 8e075ff8ee11692c5504d8e82a48ed47a7f07ba9)
      send_sig (monitored_pid, sig);
      if (!foreground)
        {
          send_sig (0, sig);
```

Because `timeout` leads that process group,
the `SIGKILL` kills `timeout` itself,
so a wait status reports signal 9 rather than an exit code.

### Newer uutils versions

Tag `0.11.0` (commit `bf65901e1ed82963436844c2cf8e796ba9158c65`) and tag `0.12.0`
(commit `dc1efd89948a9ca4c78c3a4b9a6ac891019a8c69`) still read `Command` as `String`
and still return `CommandTimedOut` for a timed-out command.

Tag `0.13.0` (commit `07b76df463390fd56856725201ae52df5df0a063`) differs in both places:

- it reads command arguments as `OsString` with `clap::value_parser!(OsString)`;
- it returns `ExitStatus::SignalSent(signal)` (128 + 9,
  an exit code of 137) when the timeout signal is `KILL` and `--preserve-status` is absent.

On `main` of 2026-12-28 (`acd6fb1fcdf22362e25db63596929d1df1578231`)
those changes are at [timeout.rs lines 90 to 94][main-many] and [timeout.rs lines 345 to 385][main-kill].
The `KILL` branch still returns an exit status 137 rather than killing itself,
so a wait status still sees exit 137 where GNU sees signal 9.

## Verification

Under test in a container of `ubuntu:26.04` on a rented Beam machine named `uutils-timeout`
(destroyed after the run,
2026-12-28):

- Ubuntu `PRETTY_NAME="Ubuntu 26.04.1 LTS"`;
- package `rust-coreutils 0.10.0-1ubuntu2~26.04.1`,
  `coreutils-from-uutils 0.0.0~ubuntu25`,
  `gnu-coreutils 9.7-3ubuntu2.1`;
- `/usr/bin/timeout -> ../lib/cargo/bin/coreutils/timeout`,
  `timeout (uutils coreutils) 0.10.0`;
- GNU `timeout` stands at `/usr/bin/gnutimeout`,
  from package `gnu-coreutils`,
  and prints `timeout (GNU coreutils) 9.7`.

Harness,
run inside the container:

```sh
# /usr/bin/timeout and /usr/bin/gnutimeout in ubuntu:26.04
arg=$(printf '\377')
for t in /usr/bin/timeout /usr/bin/gnutimeout; do
  rm -f /tmp/started
  "$t" 5 sh -c 'echo started > /tmp/started; printf "%s" "$1" | od -An -tx1' sh "$arg" \
    > /tmp/out 2> /tmp/err
  echo "status=$? out=[$(cat /tmp/out)] err=[$(cat /tmp/err)] started=[$(cat /tmp/started 2>/dev/null || echo no)]"
done
for t in /usr/bin/timeout /usr/bin/gnutimeout; do
  "$t" --signal=KILL 1 sleep 3
  echo "status=$?"
done
```

Output:

```text
# uutils timeout, non-UTF-8 argument
status=125 out=[] err=[error: invalid UTF-8 was detected in one or more arguments

For more information, try '--help'.] started=[no]
# GNU gnutimeout, non-UTF-8 argument
status=0 out=[ ff] err=[] started=[started]
# uutils timeout, --signal=KILL
status=124
# GNU gnutimeout, --signal=KILL
status=137
```

The shell status 137 does not by itself distinguish an exit code from a signal death,
so Perl's `system` was run in the same container to read the raw wait status:

```text
# perl -e '... system(...) ...' in ubuntu:26.04
gnu raw=9 sig=9 exit=0
uu raw=31744 sig=0 exit=124
```

Clean patterns:

- GNU `timeout` passed `ff` through to the program and exited 0;
- both `timeout` programs returned 124 for `timeout 1 sleep 3` (default `TERM`).

Failing patterns:

- Non-UTF-8 argument,
  uutils 0.10.0:
  status 125,
  clap error,
  child not started.
- `--signal=KILL`,
  uutils 0.10.0:
  status 124,
  wait status is an exit code,
  not `SIGKILL`.

Outside the container,
on CachyOS on 2026-12-28,
`/usr/bin/uu-timeout` is `timeout (uutils coreutils) 0.13.0`
and `/usr/bin/timeout` is GNU coreutils 9.12.
Python `subprocess.run` returned:

```text
# /usr/bin/timeout (GNU 9.12), --signal=KILL
returncode -9
# /usr/bin/uu-timeout (uutils 0.13.0), --signal=KILL
returncode 137
# uutils 0.13.0, non-UTF-8 argument
returncode 0 stdout b' ff\n'
```

## Verified workarounds

### Bound the command in the harness, without an outside `timeout`

The git-policy binary tests do this since commit `d348c9ebf0367dee5065e5eda50ecfef9e333ea1` on
`feat/git-policy-cli-one-workflow-tests-and-publishes-the-wrapper`.
Each bounded command carries its bound in
`MONOCHROMATIC_TEST_COMMAND_BOUND_SECONDS` (`binary_support_program_names_and_time_bound.rs:47`),
`put_bound` sets that variable (`binary_support.rs:118-126`),
and the harness's own wait ends the process group with `SIGKILL` at the bound
(`binary_support_observation_bound.rs:149-249`,
signal at lines 454-468).
No outside program is started,
so neither uutils quirk is reached.

Tradeoffs:

- the harness owns the deadline,
  process group,
  reap and pipe draining;
- the bound is no longer visible in the command line for unrelated tools to read;
- behaviour is the same on GNU and uutils coreutils,
  but each harness must carry its own wait.

### Use the GNU `timeout` from `gnu-coreutils` on Ubuntu 26.04

In the container,
`/usr/bin/gnutimeout --signal=KILL 1 sleep 3` died by signal 9
and `/usr/bin/gnutimeout 5 sh -c ...` passed the non-UTF-8 argument as `ff`.

Tradeoffs:

- needs package `gnu-coreutils` installed;
- the name and path are Ubuntu 26.04 packaging details,
  not portable to every system;
- calls a second `timeout` implementation instead of fixing the one on `PATH`.

### Keep the default `TERM` where force-kill is not required

Both implementations returned 124 for `timeout 1 sleep 3` with default `TERM`.

Tradeoffs:

- a command can catch or ignore `TERM`,
  so the bound is not a hard kill;
- status 124 remains an exit code on both implementations.

## What does not work

- Reading status 124 or 137 to tell whether the bound fired:
  on uutils 0.10.0 `--signal=KILL` gives 124,
  the same status as default `TERM` and as a command's own exit 124.
  On GNU the death is `SIGKILL`;
  a command's own exit 137 or own `SIGKILL` looks the same from the outside.
  The repository's `fixture_git_bounded_query.rs:9-10` records that the status alone cannot tell them apart.
- Passing a non-UTF-8 command path or argument through uutils `timeout` 0.10.0 to 0.12.0:
  clap rejects it before the command is started.
- Expecting uutils `timeout` 0.10.0 `--signal=KILL` to kill itself:
  it exits 124;
  even 0.13.0 exits 137 rather than dying by signal 9.
- Using `--signal=KILL` and checking only the shell's `$?` on 0.13.0 or later:
  `$?` is 137 either way,
  but `subprocess.run` or `waitpid` sees exit 137 instead of signal 9.

## Places in this repository

Search commands,
run in the current checkout (`docs/troubleshooting-the-timeout-of-the-rust-coreutils`,
2026-12-28):

```sh
rg -n 'Command::new\("(/usr/bin/)?timeout"\)|Command::new\(TIMEOUT|TIMEOUT_PROGRAM' package/ .github/
rg -n 'TIMED_OUT_EXIT_CODE|TERMINATED_BY_TIMEOUT|STATUS_OF_A_COMMAND_TIMEOUT_STOPPED|Some\(124\)|Some\(137\)' package/ .github/
```

Places other than the 18 files changed by `d348c9ebf03` that start `timeout`
with an absolute path or with a command path or argument supplied by the caller,
fixture,
guest or machine:

- `package/cargo-shadow/cli/tests/private_cargo_namespace.rs:493`:
  `Command::new("timeout")` runs `unshare` with the test binary path and test name.
- `package/music-player/desktop-app/src/output_pipewire_private_server.rs:148`:
  `Command::new("timeout")` runs caller-supplied `program` and `arguments`.
- `package/pnpm-shadow/cli/tests/shim/launcher.rs:42,85`:
  `Command::new(TIMEOUT_PROGRAM)` with `/usr/bin/timeout` runs the shadow link and caller arguments.
- `package/pnpm-shadow/cli/tests/shim/world.rs:592,645`:
  `Command::new(TIMEOUT_PROGRAM)` with `/usr/bin/timeout` runs the shadow path and caller arguments.
- `package/podman-shadow/cli/src/remembered_checkout_on_its_real_mount_tests.rs:146`:
  `Command::new("/usr/bin/timeout")` runs `unshare` with the test binary path and test name.
- `package/music-player/desktop-e2e/src/imitated-storage/storage-failure.ts:86`:
  a guest shell line builds `timeout 900 ${program} ${name}` from caller values.
- `package/git-policy/cli.container-tests/src/guest_script_script_text.rs:123,175`:
  guest and detached-step command lines push `timeout` in front of a quoted external script.
- `package/git-policy/cli.container-tests/src/guest_options_command_line.rs:221,604`:
  option-driven guest and step lines push `timeout` in front of an external script.
- `package/git-policy/cli.container-tests/src/remote_prepare_gate_program_lines.rs:47`:
  `timeout 60 {} --help` runs an installed path derived from the machine's build.
- `package/git-policy/cli.container-tests/src/remote_prepare_gate_check_lines.rs:144`:
  `env ... timeout ... {command}` bounds check commands from the gate's task list.
- `package/git-policy/cli.container-tests/src/remote_prepare_gate_call_script.rs:174`:
  `timeout {seconds} "$rented_early_git_directory"/` runs Git at a path from the machine.
- `package/repository-move/cli/src/guided-prepare-stages.data.ts:171,303`
  and `package/repository-move/cli/src/guided-cutover-stages.data.ts:190,311,419,420,529,654`:
  command lines put `timeout --kill-after=...` before paths and node tools from that run.

Places that read or compare status 124 or 137:

- `package/pnpm-shadow/cli/tests/shim/launcher.rs:45`:
  `TIMED_OUT_EXIT_CODE: i32 = 124`;
  compared at `package/pnpm-shadow/cli/tests/shim/launcher_tests.rs:45,50`.
- `package/pnpm-shadow/cli/tests/shim.rs:125`:
  asserts the status is not `Some(124)`.
- `package/repository-move/cli/src/constants.ts:148`:
  `TERMINATED_BY_TIMEOUT = 124`;
  read at `package/repository-move/cli/src/command-runner.ts:195`.
- `package/git-policy/cli.container-tests/src/remote_verdict_verdict.rs:49,128`:
  treats status word `"124"` as a check stopped at its deadline.
- `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_carries_edits_kill_tests.rs:175`
  and `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_merge_isolation_tests.rs:2165`:
  accept `signal() == Some(9) || code() == Some(137)`.
- `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support_observation_tests.rs:839-840`
  and `package/git-policy/cli/src/the_real_git_and_the_stand_ins_a_control_starts/fixture_git_commands_tests.rs:286-287`:
  test cases expect a command's own exit 124 and exit 137 to stay its own status.

In the current checkout those git-policy tests also still start `/usr/bin/timeout` at `binary_support.rs:122`,
`binary_commit_when_the_service_stops_tests.rs:327`,
`binary_dead_index_lock_while_the_service_lands_tests.rs:117`,
`binary_support_native_git_command.rs:93`,
`binary_support_fixture_ends_started_services_tests.rs:245`,
and `binary_support_observation_tests.rs:189`;
`d348c9ebf03` removes all of those starts on the feature branch.
No `.github/` file matched the searches.

## Upstream filing decision

Nothing to file.
`.out-of-scope/` was checked on 2026-12-28:
no entry covers uutils or `timeout`.
Nothing was posted;
whether to file at all is the poster's decision,
and filing puts the poster's account in front of strangers.

Searches on 2026-12-28 in `uutils/coreutils`,
issues and pull requests,
open and closed:

- `timeout invalid utf-8`,
  `invalid UTF-8`,
  `timeout utf8 argument`:
  issue [#14977][issue-14977] reports the non-UTF-8 refusal and links merged
  pull request [#15047][pr-15047] (commit `968853a9094c5c1150d33288befc1e0b816dfc8b`,
  in 0.13.0);
  merged pull request #15304 covers `nice` and `nohup`.
- `timeout --signal=KILL`,
  `timeout KILL 137`,
  `timeout 128+9`,
  `timeout returns 124 --signal=KILL`:
  merged pull request [#15075][pr-15075] (commit `a185142fdae28635cd3c19c42d0524e18081f728`,
  in 0.13.0) changes the `KILL` result from 124 to exit 137.
- open pull requests touching `timeout` (#17617, #17923, #17766, #17929, #15189, #15484, #16049,
  #17228, #15175, #15862, #13603) name other timeout defects, not these two.

The six constraints:

1.  Upstream's fault:
    yes;
    0.10.0 read command arguments as `String` and returned 124 for `KILL`,
    both against GNU behaviour.
2.  Can upstream fix it:
    yes;
    commits `968853a` and `a185142` are merged,
    and 0.13.0 carries both.
3.  Supported use:
    yes;
    GNU compatibility is the stated goal,
    and #14977 is a concrete report.
4.  Contributions welcome:
    yes;
    `CONTRIBUTING.md` allows AI-assisted contributions with disclosure and the same standards,
    and no ban on issue filings was found.
5.  Likely to fix:
    done on `main` and in 0.13.0;
    the 0.10.0 package remains affected.
6.  Prototype:
    none needed for the two reported behaviours;
    both are fixed upstream.
    The remaining wait-status difference in 0.13.0 (exit 137 rather than signal 9)
    is not the reported 124 failure and was not prototyped.

The existing report and pull request already carry the reproduction,
cause and fix for the 125 refusal and for the 124 to 137 change,
so there is nothing additive to comment.
No draft is kept.

[copy]: a-uutils-program-copied-under-another-name-does-not-run.md
[env-blocked]: uutils-env-default-signal-leaves-a-blocked-signal-blocked.md
[env-script]: uutils-env-reads-the-first-bytes-of-the-script-that-named-it.md
[ten-config]: https://github.com/uutils/coreutils/blob/28b6856d7b215bf844b4223589cb54ade84f5223/src/uu/timeout/src/timeout.rs#L41-L47
[ten-many]: https://github.com/uutils/coreutils/blob/28b6856d7b215bf844b4223589cb54ade84f5223/src/uu/timeout/src/timeout.rs#L84-L88
[ten-app]: https://github.com/uutils/coreutils/blob/28b6856d7b215bf844b4223589cb54ade84f5223/src/uu/timeout/src/timeout.rs#L164-L170
[ten-main]: https://github.com/uutils/coreutils/blob/28b6856d7b215bf844b4223589cb54ade84f5223/src/uu/timeout/src/timeout.rs#L102-L105
[ten-timed]: https://github.com/uutils/coreutils/blob/28b6856d7b215bf844b4223589cb54ade84f5223/src/uu/timeout/src/timeout.rs#L306-L340
[ten-status]: https://github.com/uutils/coreutils/blob/28b6856d7b215bf844b4223589cb54ade84f5223/src/uu/timeout/src/status.rs#L38-L46
[ten-preserve]: https://github.com/uutils/coreutils/blob/28b6856d7b215bf844b4223589cb54ade84f5223/src/uu/timeout/src/platform/unix.rs#L126-L144
[gnu-caveat]: https://github.com/coreutils/coreutils/blob/8e075ff8ee11692c5504d8e82a48ed47a7f07ba9/src/timeout.c#L28-L30
[gnu-cleanup]: https://github.com/coreutils/coreutils/blob/8e075ff8ee11692c5504d8e82a48ed47a7f07ba9/src/timeout.c#L226-L232
[main-many]: https://github.com/uutils/coreutils/blob/acd6fb1fcdf22362e25db63596929d1df1578231/src/uu/timeout/src/timeout.rs#L90-L94
[main-kill]: https://github.com/uutils/coreutils/blob/acd6fb1fcdf22362e25db63596929d1df1578231/src/uu/timeout/src/timeout.rs#L345-L385
[issue-14977]: https://github.com/uutils/coreutils/issues/14977
[pr-15047]: https://github.com/uutils/coreutils/pull/15047
[pr-15075]: https://github.com/uutils/coreutils/pull/15075

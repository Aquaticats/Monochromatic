# procps-ng 4.0.4 kill turns a negative process group without `--` into `-1`

## Symptom

On Ubuntu 24.04,
whose `/usr/bin/kill` is `procps-ng 4.0.4`,
running `kill -KILL -16698` sends `SIGKILL` to every process the caller may signal,
apart from PID 1 and the caller,
instead of to process group `16698`.
The command still exits 1.

A process-group cleanup in the cargo-shadow test suite used that form.
On a rented Beam machine it killed `goproc`,
`beam-guest`,
`systemd-journald`,
`dbus`,
`systemd-logind` and `beam-terminal`,
so the Beam runtime exited with code 1 and restarted the machine.
The caller saw these lines before losing the machine:

```text
! Unable to cancel process 809: <_InactiveRpcError of RPC that terminated with:
        status = StatusCode.DEADLINE_EXCEEDED
        details = "Deadline Exceeded"
        debug_error_string = "DEADLINE_EXCEEDED:Deadline Exceeded"
>
✗ sandbox process manager address unavailable
```

The machine's `beam vm get --json` then reported
`"crash_reason": "runtime exited unexpectedly with code 1"`,
and its journal recorded the services ending with `status=9/KILL`.

The trigger is any negative process-group operand whose first digit starts an option:

```sh
# /usr/bin/kill on Ubuntu 24.04 with procps-ng 4.0.4
/usr/bin/kill -KILL -16698
```

Adding `--` before the negative operand avoids the failure:

```sh
# Working form on the same machine
/usr/bin/kill -KILL -- -16698
```

## Root cause

The inspected source is `procps-ng` tag `v4.0.4`,
commit `4ddcef2fd843170c8e2d59a83042978f41037a2b`.
The manual documents negative PID values as process groups in
[`man/kill.1:29-31`][kill-man].

`getopt_long` in [`src/kill.c:96-97`][kill-getopt] reads `-16698` as an option cluster,
not as a PID operand.
The option error branch at [`src/kill.c:134-145`][kill-case-question]
treats the first digit as the whole negative PID:

```c
/* procps-ng v4.0.4 src/kill.c:134-145 */
        case '?':
            if (!isdigit(optopt)) {
                xwarnx(_("invalid argument %c"), optopt);
                print_usage(stderr);
            } else {
                /* Special case for signal digit negative
                 * PIDs */
        pid = (long)('0' - optopt);
        if (!execute_kill((pid_t) pid, signo, use_sigqueue, sigval))
            exitvalue = EXIT_FAILURE;
                exit(exitvalue);
            }
```

For `-16698`,
`optopt` is `'1'`,
so `'0' - optopt` is `-1`.
`execute_kill` at [`src/kill.c:55-61`][kill-execute] then calls
`kill(-1, signo)`.
The same branch exits 1 when that call succeeds,
because `!execute_kill(...)` is true for a zero return,
so a broadcast that worked still reports failure.

With `--`,
`getopt_long` stops at [`src/kill.c:97`][kill-getopt],
the operand loop at [`src/kill.c:157-160`][kill-operand] parses `-16698` with `strtol_or_err`,
and `execute_kill` calls `kill(-16698, signo)`.

## Verification

The machine under test was the Beam guest
with `/usr/bin/kill` from `procps-ng 4.0.4` (`/usr/bin/kill --version`).
The source clone was `procps-ng` tag `v4.0.4`,
commit `4ddcef2fd843170c8e2d59a83042978f41037a2b`.

A safe harness records the arguments of `kill(3)` while sending signal 0:

```c
// /home/user/temp/agent/kill-argv.c: log the pid and signal kill(3) receives, then call it.
#define _GNU_SOURCE
#include <dlfcn.h>
#include <signal.h>
#include <stdio.h>

int kill(pid_t pid, int sig) {
    static int (*real_kill)(pid_t, int);
    if (real_kill == 0) {
        real_kill = dlsym(RTLD_NEXT, "kill");
    }
    fprintf(stderr, "kill(%d, %d)\n", (int) pid, sig);
    return real_kill(pid, sig);
}
```

The harness was run on the Beam guest:

```sh
# /usr/bin/kill under the logging harness, signal 0 only
cc -shared -fPIC -o /root/kill-argv.so /root/kill-argv.c -ldl
LD_PRELOAD=/root/kill-argv.so /usr/bin/kill -0 -16698
LD_PRELOAD=/root/kill-argv.so /usr/bin/kill -0 -- -16698
```

The clean catalog is the form with `--`:

- `LD_PRELOAD=/root/kill-argv.so /usr/bin/kill -0 -- -16698`
  printed `kill(-16698, 0)` and then
  `/usr/bin/kill: (-16698): No such process` on stderr,
  with exit status 1.
- `kill -KILL -- -<group>` in the cargo-shadow tests sends `SIGKILL` to that process group
  and not to `-1`.

The failing catalog is the form without `--`:

- `LD_PRELOAD=/root/kill-argv.so /usr/bin/kill -0 -16698`
  printed `kill(-1, 0)` and exited 1.
- A full cargo-shadow nextest run under a `kill(3)` logging preload recorded:

```text
KILL pid=-1 sig=9 path=- by=16711(kill) cmd=kill -KILL -16698  ppid=16692(cargo_shadow-fd) ...
```

The Beam guest journal from that run recorded
`dbus.service`,
`systemd-logind.service`,
`beam-terminal.service`,
`beam-guest.service` and `systemd-journald.service`
all exiting with `code=killed, status=9/KILL`.

## Verified workarounds

Add `--` before every negative process-group operand passed to `/usr/bin/kill`.
This repository uses it in
[`tests/shim.rs`](../../package/cargo-shadow/cli/tests/shim.rs)
and
[`tests/private_cargo_namespace.rs`](../../package/cargo-shadow/cli/tests/private_cargo_namespace.rs).

```rust
// package/cargo-shadow/cli/tests/shim.rs: pass -- before a negative process group.
Command::new("kill")
    .args(["-KILL", "--"])
    .arg(format!("-{group}"))
    .status();
```

The tradeoff is that the wrapper now relies on the utility's end-of-options marker,
which procps-ng and GNU coreutils support.
A `kill` that did not accept `--` would need the signal sent directly.
The process-group semantics do not change:
the command still signals only group `16698`.

The direct alternative is `rustix::process::kill_process_group`
or libc `kill(-group, SIGKILL)` without starting `/usr/bin/kill`.
It avoids the parser entirely and removes one process start.
Its tradeoff is an import or dependency change in each caller,
and the code no longer exercises the same external utility path the tests used.

## What does not work

- `kill -KILL -<group>` without `--` is the failing form.
  On `procps-ng 4.0.4`,
  any digit-leading negative PID reaches the `'?'` branch and becomes `-1`.
- Treating the exit status as proof nothing was signalled is wrong.
  The broadcast form exits 1 after the signals were sent.
- `kill -KILL -<group>` through the shell builtin is not a portable fix here:
  the Rust tests use `Command::new("kill")`,
  which runs `/usr/bin/kill`,
  and the shell grammar differs between shells.

## Upstream filing decision

Nothing was filed or posted.
The `.out-of-scope/` directory was checked and has no `procps-ng` entry.
Duplicate searches on 2026-12-20 with
`gh search issues --repo procps-ng/procps 'negative PID kill'`
and
`gh search issues --repo procps-ng/procps 'kill -1'`
returned no matching issue.

The six constraints are:

1.  Upstream fault:
    yes.
    `man/kill.1` documents negative PID process groups,
    while `src/kill.c` collapses any digit-leading negative PID to one digit and signals `-1`.
2.  Upstream fixability:
    yes.
    The option branch can stop treating a multi-character digit option as a PID
    or route negative operands through the ordinary operand parser.
3.  Supported use case:
    yes.
    `man/kill.1:29-31` documents negative PID values for process groups.
4.  Welcome for our contribution:
    no policy against it found.
    The clone has no `CONTRIBUTING` file;
    `README.md`,
    `INSTALL.md`,
    `COPYING` and `COPYING.LIB` were checked.
5.  Likely to fix it:
    unknown.
    No matching issue was found by those two searches.
6.  Minimal prototype:
    not run.
    This session's task authorized local tests and forbids GitHub posting,
    so no upstream patch or filing was attempted.

The draft is not fileable as-is because constraint 6 is unmet.
Posting would expose the poster's account to a public tracker;
filing is the poster's decision.

<!-- upstream issue draft, do not file as-is -->
~~~~markdown
# kill treats a negative process group without -- as -1 and signals every process

## What happens

On procps-ng 4.0.4, `/usr/bin/kill -KILL -16698` calls `kill(-1, 9)` and sends SIGKILL to every
process the caller may signal, apart from PID 1, then exits 1.
`/usr/bin/kill -KILL -- -16698` calls `kill(-16698, 9)` as documented.

## Source

`src/kill.c:134-145` at tag `v4.0.4` (commit `4ddcef2fd843170c8e2d59a83042978f41037a2b`):
the `'?'` branch handles any `isdigit(optopt)` by setting `pid = '0' - optopt`, so a negative
process group such as `-16698` becomes `-1`.
`man/kill.1:29-31` documents negative PID values as process groups.

## Reproduction

```sh
# Signal 0 avoids terminating processes; the logging shim prints kill(3) arguments.
LD_PRELOAD=./kill-argv.so /usr/bin/kill -0 -16698
LD_PRELOAD=./kill-argv.so /usr/bin/kill -0 -- -16698
```

Expected with the fix: both calls pass `-16698` to `kill(3)`.

## Suggested fix

In `src/kill.c`, do not turn a digit option into `pid = '0' - optopt`.
Route negative operands through the ordinary operand parser
or reject multi-digit negative options before calling `execute_kill`.
~~~~

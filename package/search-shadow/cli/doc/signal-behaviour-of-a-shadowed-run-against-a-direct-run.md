# The signal behaviour of a shadowed run, against the direct run

Unapproved and non-final:
the owner declares completion (`AGENTS.md` rule `SGO`).

Recorded on branch
`fix/search-shadow-cli-a-shadowed-search-keeps-the-signal-dispositions-of-a-direct-run-and-dies-of-the-signal-that-ended-it`,
made from `main` at `44ceb5511f`,
on 2026-12-01,
and merged with `origin/main` at `245e8d789e` before its checks were run again.
It answers findings M2,
M3 and M4 of the second-pass read.
That read is `doc/second-pass-read-of-0.2.3-alpha.4-of-2026-12-01.md`,
and it ran nothing and said so.
Every measurement below is a run of this branch's release build,
compared arm by arm against the same program run directly.

The controls are process-level tests in `tests/the_signals_a_shadowed_run_keeps.rs`;
each runs both arms and compares them,
and each was red against the build before the mends and green after them.
The command that ran them is:

```sh
# in package/search-shadow/cli
mise exec -- cargo nextest run --release --test the_signals_a_shadowed_run_keeps --no-fail-fast
```

## M2: the pipe signal a start that replaces the process hands the tool

Rust's start-up code sets `SIGPIPE` to ignore for every Rust program,
and the standard library's own start resets it before the program it runs:
the comment there reads "reset SIGPIPE to SIG_DFL for backward compatibility",
at line 361 and again at line 750 of `library/std/src/sys/process/unix/unix.rs`
in the installed toolchain's `rust-src`,
and the call beside it is `libc::signal(libc::SIGPIPE, libc::SIG_DFL)`.
`Command::exec` also did that;
the `execve` in `src/exec_directly.rs` did not,
and an ignored disposition survives `execve`.

Measured before the mend,
with a stand-in real tool that prints the `SigIgn` line of its own `/proc/self/status`:

- a direct start:
  `SigIgn: 0000000000000000`;
- the capped start (a child through `Command`):
  `0000000000000000`,
  because the standard library resets it there too;
- a start that replaces the process,
  reached the way `egrep PATTERN FILE | head -1` reaches it
  (the family script that ends in `exec grep`):
  `0000000000001000`,
  the `SIGPIPE` bit;
- the same behind a pseudo-terminal:
  `0000000000001000`.

What a person met:
the direct arm ended `signal: 13 (SIGPIPE)` with an empty standard error,
and the shadowed arm printed `yes: standard output: Broken pipe` and exited with status 1
(the stand-in real `grep` there is coreutils `yes`,
so that error line is `yes`'s own).

The mend is `reset_the_pipe_signal` in `src/exec_directly.rs`:
it sets `SIGPIPE` to `SIG_DFL` immediately before the `execve`,
with the same call the standard library makes,
and reports the system's error if the call is refused.

After it,
every arm reads `SigIgn: 0000000000000000`,
and both arms of the broken-pipe shape end with status 141:
the shell's number for a death by `SIGPIPE`,
with an empty standard error.

The same shape on this machine's own tools,
`egrep PATTERN FILE | head -1` over 400,000 matching lines,
with standard error captured and `pipefail` on so the arm's status is the tool's and not `head`'s:

- `/usr/bin/egrep` run directly:
  status 141,
  and its standard error holds only its own obsolescence warning;
- `/usr/bin/egrep` with `SIGPIPE` ignored,
  which is the disposition the start without the reset handed it:
  status 2,
  and `grep: write error: Broken pipe` after the warning;
- the shadow's `egrep` link after the mend:
  status 141,
  and only the warning.

The middle arm is the read's sentence reproduced.
It is also what the shadowed arm printed before the mend,
when its real tool was `yes` standing in for GNU `grep`:
`yes: standard output: Broken pipe` and status 1.

## M3: a signal the caller had already ignored

`listen_for_stop_signals` installed its recording handler for the four signals it carries
(`SIGINT`,
`SIGTERM`,
`SIGHUP`,
`SIGQUIT`).
It read no disposition before replacing one,
so a signal the caller had set to ignore became a handler,
and a handler is reset to the default action by the tool's own start.

Measured before the mend,
both arms started with `SIGHUP` ignored and both sent one `SIGHUP` to the whole group
(what a closing terminal does),
the stand-in printing its `SigIgn` line first:

- a direct start:
  `SigIgn: 0000000000000001`,
  and the tool survived and exited 0;
- through the cap:
  `SigIgn: 0000000000000000`,
  and the run ended with status 129,
  because the tool died of the hangup.

The mend is `the_caller_had_it_ignored`:
it reads the inherited disposition with `sigaction(signal, null, &previous)`,
and the loop leaves that signal alone when the answer is `SIG_IGN`,
so the tool inherits "ignore" exactly as it does from the caller.

After it,
both arms read `SigIgn: 0000000000000001` and both exit 0.

## M4: how a parent sees the end of a stopped search

The cap makes the search a child of the shadow,
and the shadow ended with the status `128 + signal` as an ordinary exit.

Measured before the mend,
three rounds of each arm:

- one `SIGINT` to the search's own process number:
  the direct arm was `killed by signal 2`,
  and the shadowed arm exited with the status 130;
  a shell prints 130 for both,
  and a parent that reads `WIFSIGNALED` tells them apart.
- one `SIGINT` to the whole foreground group around a bash script that runs the search
  and then writes a marker of its own:
  the direct arm's script stopped,
  and the shadowed arm's script wrote its marker and went on.

The bash half is a measurement,
not the read's account.
The read said a shell stops a script at a child a `SIGINT` ended.
This bash does that only when the shell itself received the `SIGINT` too
(one `SIGINT` to the child alone leaves the direct arm's script running as well,
measured three rounds).
The group shape is the Ctrl-C shape,
and there the difference the read described is real.

The mend is `end_by_the_signal` in `src/output_cap/ending_by_the_callers_signal.rs`:
it puts the signal's default action back and raises it on the shadow,
so the run dies of it.
The `Complete` ending calls it in two cases:
a tool the kernel says a signal ended,
and a signal the handler recorded that no carry took because the tool had already ended.

What stays a status:
a run the cap itself stopped keeps `124`,
because there the shadow ended the tool and no signal of the caller's ended the run.
A run whose reader left (`rg PATTERN | head`) keeps the tool's own status too:
that corner is the reader's own close and not a stop a caller sent,
so this round left it as the crate already reported it.
A parent that reads `WIFSIGNALED` therefore still sees a status there,
where a direct run's tool dies of `SIGPIPE` itself.
Changing that is a second change of the same kind,
and neither M2 nor M3 nor M4 asks for it.

After the mend,
all three rounds of both shapes read `killed by signal 2` on both arms,
and neither arm's script wrote its marker.

## M4b: the last resort, when the shadow itself has the signal blocked

`end_by_the_signal` raises the signal on the shadow,
and a signal blocked in the raising process is only pended:
the raise would return and the run would end with `_exit(128 + signal)`,
which is the very status this mend removes.
The line between `signal(..., SIG_DFL)` and the raise clears that one signal from the shadow's mask.

The caller that makes this reachable blocks `SIGINT` before the search starts
(`sigprocmask` in a launcher),
and the tool unblocks it and then dies of the signal.
Measured with such a tool behind such a caller:
one `SIGINT` to the tool's own number,
and three runs of this branch's build.

- with the unmask in place:
  the direct arm `killed by signal 2`,
  the shadowed arm `killed by signal 2`;
- with the unmask taken out and everything else the same:
  the direct arm `killed by signal 2`,
  the shadowed arm exited with the status 130.

So the unmask is what that control holds,
and the tool prints `SigBlk: 0000000000000000` while the shadow prints `SigBlk: 0000000000000002`,
which is the mask each one inherited.

A related shape this round did not change:
a caller that deliberately ignores `SIGPIPE` itself,
with `trap '' PIPE` in a shell,
gets the standard library's reset on the capped path and on the replacing path,
so the tool dies of the pipe signal where a direct run would have printed a broken-pipe error.
That is the standard library's own reset,
which `Command::exec` made before this branch too,
and undoing it means telling apart a shell's `SIG_IGN` from Rust's start-up `SIG_IGN`,
which nothing in this process can do.

## What a listener should not read into this

- Nothing here is a release:
  the crate's version is unchanged,
  and the behaviour it changes is the behaviour a caller of a search sees,
  so a release note has to carry it.
- The measurement host is one Linux kernel and one bash;
  the case compares the kernel's `/proc/self/status` and `sigaction` values,
  not a tool's own reading of them.
- The stand-in real tools are written for these cases
  (`yes`,
  a shell script that waits,
  a shell script that writes a marker);
  what they prove is what an `execve` handed them and how a parent reaped them,
  not what any real tool does with a signal it handles itself.

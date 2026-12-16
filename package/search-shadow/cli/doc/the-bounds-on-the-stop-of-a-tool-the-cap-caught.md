# The bounds on the stop of a tool the cap caught, and the measurements they cite

Written by the round that mended H1 of
[the second pass of 0.2.3-alpha.4](second-pass-read-of-0.2.3-alpha.4-of-2026-12-01.md),
on 2026-12-01.
**Unapproved and non-final**:
the owner declares completion.
What is open is named in the last two sections.

The repository's rule is that a shipped limit cites a workload measurement or an owner decision beside its value.
This document holds the measurement the cap's stop now cites,
the kernel documentation that says why a wait after a kill needs a bound at all,
the line a person reads when the bound runs out,
and the answer for every other wait on a child this crate makes.

## What the cap does to a tool it caught

Passing 8,388,608 bytes of the tool's standard output,
the shadow closes the reading end of the pipe,
writes one line to standard error,
gives the tool `STOP_GRACE` (five seconds) to end by itself,
sends `SIGKILL` to it,
and then reports the cap with status 124.
The grace rests on a measurement of this checkout:
45 of 45 closes ended their tool in under 2.30 ms,
the slowest in 2.30 ms (2026-11-30T18:57:27-05:00).

A kill is a request and not a fact.
`signal(7)` from the Linux man-pages 6.20 on this machine
(`/usr/share/man/man7/signal.7.gz`,
`.TH signal 7 2026-02-08 "Linux man-pages 6.20"`),
says,
under "Execution of signal handlers":

```text
Whenever there is a transition from kernel-mode to user-mode execution
(e.g., on return from a system call or scheduling of a thread onto the CPU),
the kernel checks whether there is a pending unblocked signal
for which the process has established a signal handler.
```

and of the two signals that cannot be handled:

```text
The signals
SIGKILL
and
SIGSTOP
cannot be caught, blocked, or ignored.
```

Not being catchable is not the same as being acted on.
A program inside a call the kernel does not let a signal interrupt makes no transition to user mode,
so its pending `SIGKILL` waits with it,
and `wait(2)` takes no timeout.

So the wait after the kill needs a bound of its own.
Before this round the code sent the kill and then called `child.wait()`,
which is `wait(2)` with no timeout,
so a tool the kernel was holding left a shadow that printed nothing further and that only `SIGKILL` of the shadow could end:
the run's own handlers take `SIGINT`,
`SIGTERM`,
`SIGHUP` and `SIGQUIT`
(`src/output_cap/carrying_a_stop_signal.rs`),
so `kill`,
`timeout` without `--kill-after`,
Ctrl-C and a closed terminal were all recorded and not acted on.
That is finding H1 of the second pass named at the top of this file.

## The measurement

The figures below come from the harness committed beside this document,
`the-measurement-harness-of-the-stop-of-a-tool-the-cap-caught.rs`,
which is one Rust file with no dependency outside the standard library.
It starts a program the way `run_capped` starts the tool
(nothing on standard input,
standard output on a pipe it holds and never reads,
standard error on another),
pauses so the program is settled behind its own `exec`,
reads the state the kernel reports for it in field 3 of `/proc/<pid>/stat`
(`R` running,
`S` a wait a signal ends,
`D` a wait it does not,
`Z` already ended),
sends `SIGKILL` to its process number,
and times two shapes:

- `the-end`:
  the blocking `child.wait()` this crate ran before this round,
  which is the shape that had no bound.
- `the-bounded-ask`:
  the loop the crate runs now,
  asking `Child::try_wait` every `STOP_POLL` (10 ms) and giving up at `STOP_KILL_BOUND`.

A round whose program had already ended is counted apart and is not a stop.

### The workload

Four arms,
the three real tools this crate shadows and one stand-in as the control that a program which dies on the signal at once is reported gone at once.
`rg` and `grep` were measured over a tree of 12,000 files of twenty short lines each;
`find` over the checkout this round ran in,
because a path walk of that tree ends in a few milliseconds and would not be a program still at work when the stop arrives.
The same three commands timed once each,
without any kill,
on 2026-12-01T06:41:53-05:00,
took a median of 69 ms (`rg`),
76 ms (`grep`) and 6 ms (`find`) over the tree and the checkout.

```sh
# the tree the two searchers were measured on
mkdir --parents "${HOME}/temp/agent/search-shadow-stop-measurement/tree"
yes 'the needle sits here, in a line of an ordinary small file' | head -n 240000 \
  | split -l 20 -d -a 5 - "${HOME}/temp/agent/search-shadow-stop-measurement/tree/file-"
```

### The run

150 rounds,
four arms,
both shapes in every round,
arms started in a rotating order so no arm always carried the same share of the other sessions' load,
with a 10 ms pause between one arm and the next.
Taken 2026-12-01T06:31:21-05:00 to 2026-12-01T06:31:45-05:00,
in a scope of its own:

```sh
systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
  --property=RuntimeMaxSec=20min --property=MemoryMax=2G --property=CPUQuota=150% \
  --property=TasksMax=256 --property=IOWeight=1 -- \
  bash -c 'cd -- <the folder holding the built harness> && ./the_stops stop 150 10 \
    -- the-real-rg /usr/bin/rg -n --no-heading needle <tree> \
    -- the-real-grep /usr/bin/grep -rn needle <tree> \
    -- the-real-find /usr/bin/find <this checkout> -type f \
    -- the-stand-in /usr/bin/sleep 30'
```

The machine was the one this round ran on,
with other sessions loading it,
which is the state this repository's rules say to measure in rather than to wait out (`NQH`).
No load was added:
each round starts one program at a time and pauses between them.

### The figures

1,200 stops in all:
600 in each shape,
150 per arm.
No round found its program already ended,
and no round found one in an uninterruptible wait.

`the-end`,
the blocking wait:

- `rg`:
  150 stops,
  0.2148 ms at the median,
  0.4228 ms at the slowest.
- `grep`:
  150 stops,
  0.3316 ms at the median,
  0.6445 ms at the slowest.
- `find`:
  150 stops,
  0.1695 ms at the median,
  0.6602 ms at the slowest.
- the stand-in `sleep 30`:
  150 stops,
  0.1201 ms at the median,
  1.2606 ms at the slowest.

`the-bounded-ask`,
the loop this round ships:

- `rg`:
  150 stops,
  10.0747 ms at the median,
  10.1091 ms at the slowest.
- `grep`:
  150 stops,
  10.0734 ms at the median,
  10.1299 ms at the slowest.
- `find`:
  150 stops,
  10.0711 ms at the median,
  10.1748 ms at the slowest.
- the stand-in `sleep 30`:
  150 stops,
  10.0711 ms at the median,
  10.4167 ms at the slowest.

Every `the-bounded-ask` figure is the 10 ms pause plus the fraction of a millisecond the stop itself takes,
because the loop asks,
finds the program still there,
and sees it gone on the next ask.
The bound was spent in none of the 600 rounds.

The command's own output,
kept with this round's report as `measurement-the-stop-of-rg-grep-find-2026-12-01.log`:

```text
the-real-rg the-end: 150 stops, 0 rounds were not a stop, 0 were in an uninterruptible wait, 0 spent the bound
  median 0.2148 ms, p90 0.2782 ms, p99 0.3393 ms, longest 0.4228 ms
the-real-rg the-bounded-ask: 150 stops, 0 rounds were not a stop, 0 were in an uninterruptible wait, 0 spent the bound
  median 10.0747 ms, p90 10.0870 ms, p99 10.0966 ms, longest 10.1091 ms
the-real-grep the-end: 150 stops, 0 rounds were not a stop, 0 were in an uninterruptible wait, 0 spent the bound
  median 0.3316 ms, p90 0.4096 ms, p99 0.5550 ms, longest 0.6445 ms
the-real-grep the-bounded-ask: 150 stops, 0 rounds were not a stop, 0 were in an uninterruptible wait, 0 spent the bound
  median 10.0734 ms, p90 10.0835 ms, p99 10.0961 ms, longest 10.1299 ms
the-real-find the-end: 150 stops, 0 rounds were not a stop, 0 were in an uninterruptible wait, 0 spent the bound
  median 0.1695 ms, p90 0.2273 ms, p99 0.5211 ms, longest 0.6602 ms
the-real-find the-bounded-ask: 150 stops, 0 rounds were not a stop, 0 were in an uninterruptible wait, 0 spent the bound
  median 10.0711 ms, p90 10.0824 ms, p99 10.1014 ms, longest 10.1748 ms
the-stand-in the-end: 150 stops, 0 rounds were not a stop, 0 were in an uninterruptible wait, 0 spent the bound
  median 0.1201 ms, p90 0.1835 ms, p99 0.3324 ms, longest 1.2606 ms
the-stand-in the-bounded-ask: 150 stops, 0 rounds were not a stop, 0 were in an uninterruptible wait, 0 spent the bound
  median 10.0711 ms, p90 10.0810 ms, p99 10.0986 ms, longest 10.4167 ms
```

### What this measurement does not say

- It says nothing about a tool the kernel holds inside a call that never returns.
  No such program was produced here,
  for the reasons the last section gives,
  and the figure of a stop the kernel answers is not a figure of one it does not.
- It is one machine's,
  on 2026-12-01,
  loaded by other sessions.
  A machine slower than this one answers stops more slowly,
  and the bound's margin is what that is for.
- `find` was measured over a different tree from the two searchers,
  because it walks the small tree in a few milliseconds.
  The reaping of a killed process is not a property of what it was walking,
  and the three arms' figures are within 0.5 ms of one another.

## The bound

`STOP_KILL_BOUND` in `src/output_cap/stopping_the_tool.rs`,
300 ms.

Where the figure comes from:

- The slowest of the 1,200 stops measured above is 1.2606 ms,
  and the slowest stop of the crate's own three tools is 0.6602 ms.
  300 ms is 238 times the first and 454 times the second.
- The longest the shipped loop took to report any stop it saw is 10.4167 ms,
  which is the 10 ms pause plus the stop.
  300 ms is 29 times that.
- The slowest stop of any program measured on this machine is 26.1044 ms,
  which the sibling `mpm-shadow` took on 2026-12-01 for the Node program its own deadline stops
  (`package/mpm-shadow/cli/doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`).
  300 ms is 11.5 times that,
  and the figure is the same one that crate ships,
  so a reader comparing the two crates reads one number.
- The margin is for a machine slower than this one and for a stop the kernel holds longer than any measured here,
  not for an ordinary stop,
  which is a fraction of a millisecond.

What it gives up:
a stop the kernel would have answered after 300 ms is reported as unanswered,
and the line says so in words rather than hiding it,
because a bound that reported nothing would be the silence this mends.

What no bound can do:
end a tool the kernel is holding in a call that never returns.
The bound is the point at which the shadow stops asking and says the tool may still be running.

The ways not taken:

- 100 ms,
  which the sibling crate shipped before its own round of 2026-12-01:
  it is 151 times the slowest stop of this crate's tools and 3.8 times the sibling's slowest.
  It reports sooner and it leaves less room for a machine slower than this one,
  and the difference costs a run nothing when the stop is answered,
  because the wait ends as soon as the system answers.
- 1 s:
  it is four times roomier and costs a person whose tool the kernel is holding a fifth of a second more of nothing happening,
  after the five seconds the grace has already spent.
- 2 s,
  which is the figure `mpm-shadow` holds for a wait longer than ordinary
  (`A_WAIT_LONGER_THAN_ORDINARY` in its runner;
  this crate holds no such figure and waits for a slow program in silence,
  as the second-pass read of `0.2.3-alpha.9` found on 2026-12-08):
  that figure is about a program that is expected to answer,
  and a killed program is not.

## The line and the status

When the bound runs out the shadow writes one line to standard error,
after the cap's own line,
and ends:

```text
search-shadow: `<the tool>` was still there 300 ms after the `SIGKILL` the shadow sent it, so the real tool at <the program's path>, process <its process number>, may still be running: the kernel has not released it, and this shadow ends without it. Nothing is reading its output any more, so a tool that is still writing ends at its next write, and one the kernel is holding ends when the call it is inside returns. Look at it with `ps --pid <the number>`, and end it with `kill -9 <the number>` if it should not be there.
```

The line this round read from the built program,
with the bound planted at zero so that every capped search reported the state
(2026-12-01T06:40:37-05:00,
the built `search-shadow` started with a stand-in `rg` that prints past the cap and then sleeps,
standard output to a file):

```text
search-shadow: stopped `rg needle <the tree>` after 8388608 bytes of output (the shadow's output cap, named `limit=output-cap`, exit status 124). Everything the real tool printed past that cap was dropped, so the output above is only its beginning, and its last line may be cut. To read less, narrow the request: a narrower path, and whatever that tool's own `--help` offers: `-g/--glob GLOB` searches fewer files, `-m/--max-count NUM` limits the matching lines per file searched, `-M/--max-columns NUM` shortens long lines, and `-l/--files-with-matches` prints one path per matching file. To read all of it, run the real tool itself, whose path is <the stand-in>; count the whole answer first, as `<the stand-in> ... | wc --bytes`, and send it to a file only if there is room for that many bytes, because the run this cap answers filled a 16 GiB disk. An output a terminal shows is never capped.
search-shadow: `rg` was still there 0 ms after the `SIGKILL` the shadow sent it, so the real tool at <the stand-in>, process 2555589, may still be running: the kernel has not released it, and this shadow ends without it. Nothing is reading its output any more, so a tool that is still writing ends at its next write, and one the kernel is holding ends when the call it is inside returns. Look at it with `ps --pid 2555589`, and end it with `kill -9 2555589` if it should not be there.
```

With the shipped 300 ms in place the same probe printed the cap's line alone,
one line on standard error,
8,388,608 bytes on standard output,
and status 124.

The status:

- A capped run still ends 124,
  the code `timeout(1)` gives a command it stopped,
  whether the tool went or not:
  the answer was cut either way.
- A run whose reader left (`rg PATTERN | head`) or whose delivery failed keeps its own rule:
  the tool's own status when the tool ended by itself,
  and `OUTPUT_FAILED_EXIT_CODE` (1) otherwise.
  A tool that did not go has no status to keep,
  so that path ends 1 as well,
  and the line is printed there too.
  The README's paragraph about a reader that left says the run "adds no line";
  it now adds one in exactly this case,
  because a tool left running is the one thing that must not pass in silence,
  and the README says so.

The figure in the line is the constant,
not a literal:
`did_not_go_line` prints `STOP_KILL_BOUND.as_millis()`.
The control that holds the sentence and the wait together:

- `the_line_about_a_tool_that_did_not_go_names_it_its_process_and_the_shipped_bound`.

## Every other wait on a child in this crate

`rg` for the wait calls over `package/search-shadow/cli/src`,
with the path given:

- `src/output_cap/stopping_the_tool.rs`,
  the wait after the kill:
  **bounded** now,
  at `STOP_KILL_BOUND`,
  by asking `Child::try_wait` instead of blocking in `wait`.
- `src/output_cap/stopping_the_tool.rs`,
  the grace before the kill:
  **bounded**,
  at `STOP_GRACE` (five seconds),
  by `try_wait` and the same pause.
- `src/output_cap.rs`,
  `ending_code`,
  `Forwarding::Complete`:
  **not bounded**,
  and it is the tool's own length by design:
  the copy has reached the end of the tool's pipe,
  which happens when the tool ends or when a child of the tool inherited the pipe,
  and the run then waits for the tool to end.
  A tool that closes its standard output and keeps running would keep a run waiting,
  which is finding L7 of the same second pass and is not this round's task;
  the cap's own stop and the signals a caller sends are the two ways a person ends such a run.
- `src/output_cap.rs`,
  `run_capped`'s pipe-missing path:
  **bounded**,
  because it calls the same `stop`.
- `src/announce.rs`,
  `run_announced`:
  `command.status()` waits for a lone `--version` or `--help` pass-through with **no bound**,
  which is the tool's own length and is the same shape `mpm-shadow` decided in the owner's answer of 2026-11-30
  ("Every other program this command starts keeps no deadline").
  It is not the cap's path:
  no pipe is copied there and nothing is killed.
- `src/output_cap/carrying_a_stop_signal.rs`:
  `child.try_wait()` only,
  which waits for nothing.

Worth noting beside them,
the same query over the crate's tests finds unbounded waits that a suite pays for rather than a person:
`tests/the_output_cap.rs` waits for the shadow with `child.wait()` in three cases,
one of them after a `SIGKILL` of the shadow,
and `tests/never_start_another_shadow.rs` bounds its own loop at `LOOP_BOUND`
and then waits for the killed shadow without a bound.
A hang there is a hung suite and not a hung search,
which is finding L2 of the same second pass.

## What was not reproduced, and why

The state this document's first section describes,
a tool the kernel holds in a call that never returns,
was not produced here,
and no control on this task's machine produced it:

- Both filesystems this round may write to are ZFS
  (`findmnt` names `zpcachyos/ROOT/cos/home` for `~`),
  and a scope's or a container's block-layer throttle does not reach a pool's own writes.
- The machine's block-device-backed filesystem is `/var/mnt/encrypted`,
  which is outside the folders a run may write to.
- A FUSE request no server has answered is a wait `SIGKILL` ends,
  and the one FUSE wait that is not takes a server stalling writeback while a second thread writes the same page,
  which this round did not build.
- The synthetic load that would stall a disk is banned (`AGENTS.md` rule `NLG`).

The repository already records the same limit:
`doc/troubleshooting/sigkill-does-not-end-a-process-in-uninterruptible-sleep.md`
says no control on this host can produce a process in that state on purpose.

So the state is stated through the clock the stop is given instead,
as the sibling crate's round did:
`stop_within` takes its clock as a parameter.
The control that states the state:

- `a_tool_the_bound_does_not_report_gone_is_answered_as_still_there_with_its_process_number`,
  hands `stop_within` a clock that moves itself forward by the bound on every reading,
with a real `sleep 300` behind the child handle,
so the bound is spent without any real time passing and the answer is the state with the process number.
The control ends and collects the stand-in itself.

The red was taken twice on 2026-12-01,
by planting one change back at a time and running that control alone:

- with the bound taken out of the asking loop (the guard that returns `None` at the bound removed),
  the same control failed,
  and the run's own words were:
  `a tool the clock says was never reported gone is still there`,
  in a test run of one case whose summary was `1 test run: 0 passed, 1 failed`,
  its log written at 06:39:09-05:00.
- with the shape this round replaced put back (the kill,
  then `child.wait()`,
  answering "killed"),
  the same control failed with the same sentence,
  its summary `1 test run: 0 passed, 1 failed`,
  and its log written at 06:39:36-05:00.

With the shipped code restored the control passes,
and the module's three cases pass with it.

What the red does not show:
the hang itself.
On a real held tool the shipped-before code would block in `wait(2)` for as long as the hold lasted,
and this machine cannot produce one.

## Taking the figures again

The harness is `the-measurement-harness-of-the-stop-of-a-tool-the-cap-caught.rs`,
one Rust file with no dependency outside the standard library:

```sh
mkdir --parents "${HOME}/temp/agent/search-shadow-stop-measurement/tree"
yes 'the needle sits here, in a line of an ordinary small file' | head -n 240000 \
  | split -l 20 -d -a 5 - "${HOME}/temp/agent/search-shadow-stop-measurement/tree/file-"
mkdir --parents "${HOME}/temp/agent/search-shadow-stop-measurement/bin"
rustc -O -o "${HOME}/temp/agent/search-shadow-stop-measurement/bin/the_stops" \
  package/search-shadow/cli/doc/the-measurement-harness-of-the-stop-of-a-tool-the-cap-caught.rs
```

Run it in a capped scope,
and expect the figures to move with the machine:

```sh
systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
  --property=RuntimeMaxSec=20min --property=MemoryMax=2G --property=CPUQuota=150% \
  --property=TasksMax=256 --property=IOWeight=1 -- \
  "${HOME}/temp/agent/search-shadow-stop-measurement/bin/the_stops" stop 150 10 \
    -- the-real-rg /usr/bin/rg -n --no-heading needle "${HOME}/temp/agent/search-shadow-stop-measurement/tree" \
    -- the-real-grep /usr/bin/grep -rn needle "${HOME}/temp/agent/search-shadow-stop-measurement/tree" \
    -- the-real-find /usr/bin/find <a folder big enough that a walk of it takes longer than the pause> -type f \
    -- the-stand-in /usr/bin/sleep 30
```

The controls are in `src/output_cap/stopping_the_tool_tests.rs` and
`src/output_cap/what_a_stopped_or_failed_run_prints_tests.rs`,
and the package's own `mise run //package/search-shadow/cli:test` runs them with the rest of the suite.

## What is open

- The bound's measurement is of stops this machine answers.
  A controlled run against a tool the kernel holds in a call that never returns would be the control the bound deserves,
  and it needs a block-backed filesystem a run may write to or a FUSE writeback stall built for the purpose.
- 300 ms is 454 times the slowest stop of this crate's tools and 11.5 times the slowest stop of any program measured on this machine.
  Nothing measured here says how far past 300 ms a machine loaded far harder than this one could push an ordinary stop;
  a later round that sees one reported as unanswered should take the figure again.
- The descendants of a stopped tool are not signalled:
  `stop` kills the tool's own process number,
  and `carry_to_the_tool` signals only a child it has not reaped.
  A descendant that inherited the closed pipe meets `EPIPE` at its next write,
  and one that never writes goes on.
  That is finding L7 of [the second pass of 0.2.3-alpha.4](second-pass-read-of-0.2.3-alpha.4-of-2026-12-01.md),
  a separate design about starting the tool in a process group of its own,
  which would change how a terminal's interrupt reaches it and the measured claim in the README's `SIGKILL` paragraph.

## What the project took, and what that leaves open

Recorded at 2026-12-01T08:06:11-05:00,
open to the owner's veto,
in
[the owner's answers of 2026-11-29](../../../../doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md),
section "The shadow tools' design choices of 2026-12-01:
what the session takes,
with the owner's veto open".
The three points this document had left open are those three:

- The line the reader that left prints,
  where it printed none,
  stays.
  It appears only when a killed tool is still there 300 ms later,
  which is the state this document exists for:
  a tool left running with nobody reading its output.
- A capped run ends 124,
  whether the tool the cap killed went or not,
  because the answer was cut either way;
  a script that wants to know the difference reads the line.
  The two paths that keep the tool's own status keep it,
  and a tool that did not go has none to keep,
  so those end 1.
- The shadow's process group is not signalled.
  The tool is in the caller's group,
  so a signal to the group would reach the caller's own processes,
  and a second signal to a tool the kernel holds changes nothing for it.

So what is open here is the bound's own measurement,
the figure's behaviour under a load heavier than any measured here,
and the descendants of a stopped tool.
What was taken is in the decision record,
and the owner may veto any of it there.

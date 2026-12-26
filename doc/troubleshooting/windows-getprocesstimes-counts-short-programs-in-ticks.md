# Windows `GetProcessTimes` reports short programs only in 15.625 ms ticks

## Symptom

A Windows speed test of `wfwc --help` against an empty Rust program read the processor time of each ended child with `GetProcessTimes`.
Both programs are short,
and Windows reported their kernel and user times as 0 or 15.62 ms:

```text
# GitHub run 51865047270, cargo nextest output (cut off at the right)
MEASUREMENT 1 | SPEED wfwc | --help against an empty Rust program | processor time | SaysNothing | ratio NaN, at most 1000 allowed | control against itself NaN, at most 1000 allowed | Fastest turn 0.00 ms against 0.00 ms | ms of the subject, arm 0: 15.62 0.00 0.00 0.00 0.00 15.62 ...
```

The fastest turn of both sides was 0.00 ms,
so the ratio was `NaN`,
the verdict was `SaysNothing`,
and no ratio or spread could be read (GitHub run `51865047270`,
2026-12-25).

## Root cause

`GetProcessTimes` fills `FILETIME` records for kernel and user time in units of 100 ns,
but Windows updates those process counters in scheduler ticks,
which on the Windows runner are 15.625 ms (1/64 s).
A program that starts,
prints help or does nothing,
and exits spends less than one tick,
so its recorded time is 0 or one tick.
The count is coarse on both sides and cannot tell a 30 ms start from a 9 ms one.

`QueryProcessCycleTime` reports CPU clock cycles instead,
including both user and kernel cycles.
The Microsoft documentation for `GetProcessTimes` points to it for CPU clock cycles:

- [GetProcessTimes function (processthreadsapi.h)](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getprocesstimes#:~:text=To%20retrieve%20the%20number%20of%20CPU%20clock%20cycles%20used%20by%20the%20threads%20of%20the%20process%2C%20use%20the%20QueryProcessCycleTime%20function.)
- [QueryProcessCycleTime function (realtimeapiset.h)](https://learn.microsoft.com/en-us/windows/win32/api/realtimeapiset/nf-realtimeapiset-queryprocesscycletime#:~:text=The%20number%20of%20CPU%20clock%20cycles%20used%20by%20the%20threads%20of%20the%20process.%20This%20value%20includes%20cycles%20spent%20in%20both%20user%20mode%20and%20kernel%20mode.)

## Verification

The Windows runner was GitHub's `windows-latest`,
with the `windows` crate `0.101.0`.
The test is `package/windows-firewall/command-app/tests/how_fast_the_wfwc_command_answers.rs`.

The working measurement starts the built `wfwc --help` and the built empty Rust program in turns through `compare_two_programs` from `package/speed-comparison-in-turns/core-rust`.
Run `51867103602` printed five measurements in one run:

```text
# GitHub run 51867103602, cargo nextest output (cut off at the right)
MEASUREMENT 1 | ... ratio 3.320 ... control against itself 1.002 ... Fastest turn 31.18 ms against 9.39 ms
MEASUREMENT 2 | ... ratio 3.478 ... control against itself 1.091 ... Fastest turn 31.06 ms against 8.93 ms
MEASUREMENT 3 | ... ratio 3.592 ... control against itself 1.013 ... Fastest turn 32.38 ms against 9.01 ms
MEASUREMENT 4 | ... ratio 3.361 ... control against itself 1.020 ... Fastest turn 30.40 ms against 9.05 ms
MEASUREMENT 5 | ... ratio 3.369 ... control against itself 1.018 ... Fastest turn 30.48 ms against 9.05 ms
```

The failing measurement used `GetProcessTimes` on the same runner in run `51865047270`.
Both programs read only 0 or 15.62 ms,
and every measurement came out `SaysNothing` with ratio `NaN`.

## Verified workarounds

Use `QueryProcessCycleTime` on the child's still-open handle after `child.wait()`,
as the test in `package/windows-firewall/command-app/tests/how_fast_the_wfwc_command_answers.rs` does.
The value includes user and kernel mode cycles and is fine enough to tell both programs apart.
Tradeoff:
the value is cycles rather than a wall-clock duration,
so the test passes one cycle as one nanosecond to `Duration` and compares only ratios and spreads.

## What does not work

- Reading `GetProcessTimes` after `child.wait()` and comparing its values.
  Short programs round to 0 or one 15.625 ms tick,
  which gives zero on both sides and `NaN` ratios.
- Reading the clock instead.
  A busy shared runner can delay either program without changing the processor work it did,
  which is measured here.

## Upstream filing decision

Nothing to add upstream.
`GetProcessTimes` reports tick-based process times as Windows defines the call,
and its documentation already names `QueryProcessCycleTime` for CPU clock cycles.
The limitation is not a bug in a tool we can file against.
No upstream search or filing was made.

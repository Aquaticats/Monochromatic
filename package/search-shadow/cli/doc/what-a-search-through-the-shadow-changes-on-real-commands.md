# What a search through the shadow changes on real commands

Unapproved and non-final:
the owner declares completion (`AGENTS.md` rule `SGO`).
Written by Claude on 2026-12-31T04:46:44-05:00.
The brief requested the investigation;
no owner acceptance was given for this report.

## Binary and scope

The measured shadow was `package/search-shadow/cli/target/release/search-shadow`
(`search-shadow 0.2.3-alpha.19`),
built 2026-12-28T04:41:08-05:00 after the last change under `package/search-shadow/cli/src` (commit `157300f9aed`,
2026-12-28T03:33:43-05:00).
No source file and no test changed in this round.
No Rust was compiled or tested on this computer.

## How the 150 commands were chosen

The brief named `/home/user/temp/agent/resume-codex-session-01a295da-2026-12-22/match-old-tests-with-rust-tests-run-folders/*/feed.jsonl`.
Those 114 feeds hold `kind == "tool_start"`,
`tool == "bash"`,
and `args` as a JSON string holding `{"command": ...}`;
no line has `.type == "tool_execution_start"`.
A leading `cd <checkout> &&` was removed and its path became a cwd relative to this worktree.
The remainder was split by a quote-aware shell word reader.
Shell operators outside quotes,
write or program-starting options,
paths outside the checkout and duplicate invocations were left out.
Unquoted glob words were expanded by the runner as the shell would;
the process start used no shell.
That yielded 341 candidates:
322 `rg`,
17 `grep`,
1 `find`,
1 `tokei`.
The selection took all 19 non-`rg` candidates and 131 `rg` candidates round-robin across the
52 tool and option signatures,
giving 150 commands.
The feeds held no single read-only call of `fd`,
`tree`,
`du`,
`cloc`,
`egrep` or `fgrep` that passed those filters.

## Measurement

Each command ran in the worktree,
one after another,
with a 60 second deadline,
standard input at `/dev/null`,
and captured standard output and standard error:
first the real binary by its absolute path with `argv[0]` the tool name the shell would pass,
then the shadow through a symlink named for the tool,
then the real binary again.
An exploratory pass invoked the real binary with its absolute path as `argv[0]` and passed an empty
pipe as manual-case standard input;
its differences were argv[0] prefixes (`/usr/bin/grep:` versus
`grep:`) and the README's own promised refusal of a piped standard input beside a named `rg` path.
The corrected pass used the tool name as `argv[0]` and `/dev/null` when no standard input was tested.

Results for the 150 commands:

- Standard output:
  144 commands matched byte for byte.
- Six `rg` commands (indices 5,
  6,
  11,
  45,
  57, 63) differed only in the order of their output lines;
  sorted lines were identical.
  The real binary produced one order in the main pass and the other in a later pass;
  a 7-round rerun of all six and a 20-round probe of two of them gave both arms the same order.
- Standard error:
  149 commands matched byte for byte.
  Index 78,
  `tokei --version`,
  added the promised line `search-shadow 0.2.3-alpha.19, shadowing tokei at /home/user/.cargo/bin/tokei`.
- Exit status:
  all 150 matched.
- No command timed out or was skipped.

Timing,
wall clock around each process:
median real run 7.30 ms,
median shadow run 8.48 ms,
median per-command added time 0.78 ms,
and largest per-command added time 15.2 ms (index 115,
`rg -l scratch-parent package .github`,
real median 636.5 ms,
shadow 651.7 ms).
The runs shared this computer;
run-to-run spread was not measured.

## Hand-made cases

- No match:
  `rg` and `grep` both exited 1 with identical output.
- Missing path:
  `rg` and `grep` both exited 2 with identical stderr;
  `find` and `du` both exited 1 with identical stderr.
- Pattern with a newline:
  `rg -U`,
  `rg` without `-U`,
  and `grep` matched output,
  stderr and status.
- File name with a byte that is not valid UTF-8:
  the worktree and scratch ZFS answered `EILSEQ`
  for creating one,
  so it was created on a tmpfs mounted inside a private mount namespace
  (`unshare --user --map-root-user --mount --propagation private`) at a scratch subfolder.
  `rg`,
  `grep`,
  `find` and `fd` matched output,
  stderr and status on the file,
  on its directory,
  with `--files`,
  and with `-rn`.
- Input from standard input:
  `rg` with no path,
  `rg PATTERN -`,
  and `grep` with no path matched.
  `rg PATTERN FILE` with piped standard input was refused with status 2 as the README promises.
- Color forced on:
  `rg --color=always` and `grep --color=always` matched byte for byte,
  including the escape sequences.
- Lone version flag:
  `rg --version`,
  `grep --version` and `tokei --version` kept stdout and status
  and added the promised shadow line on stderr.
- Standard output closed by the reader after one line:
  `rg` exited 1 on both arms with the same first line and empty stderr.
  `grep` and `egrep` are the finding under "Finding:
  a closed reader leaves a status".

## Finding: a closed reader leaves a status

Command shape:
`grep -n needle big.txt` (and `egrep -n needle big.txt`) with a parent that closes
the pipe after reading the first line,
as `| head -1` does.

```text
# shortened parent observations, 5 rounds of each arm
direct: wait status -13 (killed by SIGPIPE), stdout first line "1:needle line 0", stderr empty
shadow: wait status 141, stdout first line "1:needle line 0", stderr empty
```

A bash pipeline with `set -o pipefail` printed `status=141` on both arms,
so a shell sees the same number;
a parent that reads `WIFSIGNALED` sees a signal for the direct run and an exit status for the shadow.

Place in the code:
`package/search-shadow/cli/src/output_cap.rs` lines 606 to 613,
specifically line 608:
`HowTheToolEnded::ByItself(status) => shell_exit_code(status),`.
The `Forwarding::Complete` arm at lines 546 to 557 calls `end_by_the_signal` when `status.signal()` is present;
the `BrokenPipe` arm does not.

The README says at line 757 that a reader that stops listening keeps the tool's own status,
and at lines 1509 to 1513 that a parent reading `WIFSIGNALED` sees what it sees without the shadow for a
signal the caller sent.
Line 115 says `egrep PATTERN FILE | head -1` ends the real tool quietly with `SIGPIPE`.
`doc/signal-behaviour-of-a-shadowed-run-against-a-direct-run.md` lines 159 to 168 already records
this corner as left a status:
a parent reading `WIFSIGNALED` sees a status where a direct run's tool dies of `SIGPIPE` itself.

Whether a real agent met it:
a quote-aware scan of the 114 feeds found 134 commands that start `grep` and pipe into `head`,
3,136 that start `rg` and pipe into `head`,
and 31 that start `find`
and pipe into `head`.
The 150 selected commands left pipes out,
and a shell sees 141 on both arms,
so the feeds show the command shape but no shell-visible failure;
a non-shell parent reading `WIFSIGNALED` would see it.

Smallest repair:
in the `BrokenPipe` arm at `output_cap.rs:606` to `613`,
make the `HowTheToolEnded::ByItself(status)` case call `end_by_the_signal(signal)` when
`status.signal()` answers a signal,
before `shell_exit_code(status)`;
`end_by_the_signal` is already imported at `src/output_cap.rs:130` and the trait `ExitStatusExt` at line 78.
A process test for `WIFSIGNALED` on `grep` with a closed reader should be red before that change.

## What was the same

Every one of the 150 real commands printed the same lines,
the same stderr (apart from the promised `tokei --version` line) and the same exit status.
The hand-made cases for no match,
missing path,
newline pattern,
non-UTF-8 file name,
standard input,
forced color and lone version flags matched on both arms.

## What was not checked

- The refused wide-walk paths,
  the 8 MiB output cap,
  link-following rewrites,
  the `du` total read from the file system,
  and the help-flag text:
  none was exercised by the 150 commands or by the hand-made cases.
- `fd`,
  `tree`,
  `du`,
  `cloc`,
  `egrep`,
  `fgrep`,
  `ugrep`,
  `ag` and `ack` as single read-only feed commands:
  the feeds held none of those after the brief's filters.
- How many of the 134 `grep | head` feed commands actually had `grep` still writing when `head` closed:
  the feed does not record that,
  and those pipelines were excluded from the 150.
- Run-to-run timing spread,
  and any Rust compile,
  test,
  type check,
  Clippy,
  rustfmt or package lint:
  no source or test changed,
  and Rust is compiled only on a rented machine.

# The second-pass read of `search-shadow` `0.2.3-alpha.4`

Unapproved and non-final:
the owner declares completion.
This is the reader's own text,
committed on 2026-12-01 as the reader wrote it,
with its own line breaks;
what was done about each finding is recorded by the rounds that mend them.

Second pass (same vendor),
not an independent review

## Second-pass read of `monochromatic-search-shadow` 0.2.3-alpha.4, read on 2026-12-01

Unapproved and non-final.
A Claude Sonnet reader wrote this for the session that released the version.
It changes nothing in the repository and files nothing.
Every finding says whether it was read (from source,
a document or a fetched primary source) or reasoned (an inference
from source that no run confirmed).
Nothing was built,
tested or started:
the brief forbids it,
so no claim below is a measurement of this release.

## What was read

- Tags:
  older `monochromatic-search-shadow-v0.2.3-alpha.3` (`e36f056c84`),
  newer `monochromatic-search-shadow-v0.2.3-alpha.4` (`dd126307a7`,
  2026-12-01T09:29:35Z).
  Both exist locally.
  The range holds about one hundred commits touching the crate.
- The crate has no `SPEC.md` at either tag (`git ls-tree` of `package/search-shadow` lists none).
  So the README is the crate's only statement of what it does.
- Root `AGENTS.md`,
  whole.
- The crate `README.md` at the newer tag,
  whole.
- At the newer tag,
  whole:
  `src/lib.rs`,
  `main.rs`,
  `shim.rs`,
  `constants.rs`,
  `launch.rs`,
  `exec_directly.rs`,
  `child_exit.rs`,
  `real_binary.rs`,
  `refused_start.rs`,
  `named_interpreter.rs`,
  `readable_path.rs`,
  `policy.rs`,
  `policy_find.rs`,
  `policy_grep.rs`,
  `walk_part.rs`,
  `rg_config.rs`,
  `walk_target.rs` (first 120 lines),
  `stdin_kind.rs`,
  `output_cap.rs` and all of `output_cap/` except the test files `passing_the_output_on_tests.rs` and
  `what_a_stopped_or_failed_run_prints_tests.rs`,
  `shadow_identity.rs` and the parts `vetted_program.rs`,
  `arrival_marker.rs`,
  `arrival_stops.rs`,
  `start_name_directory.rs`,
  `cli.rs` (from line 100),
  `announce.rs` (lines 120 to 462),
  `Cargo.toml`,
  `mise.toml`,
  the head of `Containerfile`.
- As diffs only:
  `rg_flags.rs`,
  `announce.rs`,
  `priority.rs`,
  `link.rs`.
- Tests read whole or in the parts named in the findings:
  `tests/the_output_cap.rs`,
  `tests/a_shadowed_start_names_the_process_and_runs_the_checked_file.rs`,
  `src/output_cap/stopping_the_tool_tests.rs`,
  `carrying_a_stop_signal_tests.rs`,
  `src/rg_config_tests.rs` (lines 150 to 240),
  `src/policy_tests.rs` (lines 780 to 933),
  `src/shadow_identity_tests.rs` (lines 425 to 620),
  `tests/shim.rs` (lines 405 to 435 and 2090 to 2211),
  `src/policy_find_tests.rs` (lines 48 to 95),
  `src/refused_start_tests.rs` (lines 270 to 310).
- Documents at the newer tag:
  `doc/second-pass-read-of-0.2.3-alpha.3-of-2026-11-30.md` (whole),
  `doc/the-six-issues-of-0.2.3-alpha.3-run-against-the-built-tool.md` (whole),
  `doc/what-each-shadowed-tools-own-help-offers-to-print-less.md` (whole),
  `doc/start-names/README.md`,
  `doc/both-streams-forwarded-what-a-merged-file-orders-and-what-it-costs/README.md` (lines 1 to 520).
- Primary sources fetched (rule `EXT`):
  Rust `library/std` `sys/pal/unix/mod.rs` and `sys/process/unix/unix.rs`
  (SIGPIPE start-up and `do_exec`),
  GNU grep `src/grep.c` (`dev_null_output`,
  "input file is also the output"),
  the ncdu 2.9 manual (`-o -`,
  `-O -`),
  Cracauer's "Proper handling of SIGINT/SIGQUIT" (wait and cooperative exit).
- Byte identity of the four `shadow_identity` copies:
  the sorted list of git blob ids of `src/shadow_identity/*`,
  `src/shadow_identity.rs`,
  `src/shadow_identity_tests.rs` and `tests/shadow_identity_copies.rs` hashes identically
  for `cargo-shadow`,
  `mpm-shadow`,
  `pnpm-shadow` and `search-shadow` at the release commit.

## Count of findings by rank

- High:
  1 (H1).
- Medium:
  8 (M1 to M8).
- Low:
  15 (L1 to L15).

## High

### H1: the cap's stop waits without bound after its kill, and meanwhile ignores the four stop signals

Read,
and reasoned for the kernel half.

Where:
`src/output_cap/stopping_the_tool.rs:191` (`let _ = child.kill();`) and `:199` (`let _ = child.wait();`);
`src/output_cap/carrying_a_stop_signal.rs:129-170` (handlers for `SIGINT`,
`SIGTERM`,
`SIGHUP`,
`SIGQUIT`,
installed for the
life of the run,
no `SA_RESTART`,
old disposition dropped).

What the code does:
after the grace (five seconds) the stop sends `SIGKILL` to the tool and then waits for it with no bound.
`SIGKILL` does not end a task that is in non-killable uninterruptible sleep,
and for such a tool `wait()` stays blocked.
Rust's `Child::wait` is `cvt_r(|| waitpid(pid, ..., 0))`,
which retries on `EINTR` (read in the fetched
`sys/process/unix/unix.rs`;
the pidfd route above it was not read),
and the four signals a caller would use are recorded by the
handler and not acted on,
so `kill`,
`timeout` without `--kill-after`,
Ctrl-C and a closed terminal cannot end the shadow.
Only `SIGKILL` of the shadow does.
The module's own words are "the shadow must not wait for that forever (the project's rule:
nothing may wait forever)"
and "the grace is that promise's bound",
and the promise has no bound after the kill.

How narrow the state is,
stated so the rank can be judged:
the file's example,
"a hung network file system"
(`stopping_the_tool.rs:12-14`),
is a weak one,
because the kernel's NFS code has been made killable operation by operation
(a 2024 commit,
`38a125b315` "fs/nfs/io:
make nfs_start_io_*() killable",
says it "aims to complete the coverage of NFS
operations being killable"),
so `SIGKILL` usually ends such a tool.
The states that do keep a task past `SIGKILL` are waits inside a block-device or file-system driver on failing hardware (this
host's README names a DRAM-less NVMe and a ZFS root,
and the owner's rules call a slow or dying disk normal here).
That half is reasoned from kernel behaviour and was not reproduced or re-read in kernel source.
Why High and not Medium:
the brief's definition is "a run that cannot end by itself",
and this one cannot,
by the shadow's own
design (handlers that swallow the signals) and not only by the tool's.
The sibling crate's same-day read ranked the same pattern Medium (M-2);
a reader who holds the narrow trigger against the
sibling's rank may want Medium here.

The same stop is called for a reader that left (`output_cap.rs:403-406`) and for a failed delivery (`output_cap.rs:427-447`),
so the hang also follows `rg PATTERN | head` when the tool is in that state.

What a person sees:
a capped search whose tool is held in the kernel leaves a shadow that never returns,
prints no further
line,
and ignores `kill`.

Precedent in this release window:
the same pattern in `mpm-shadow` was finding M-2 of that crate's second pass and was mended
in `c5628f5c87` (a bounded ask after the stop,
a program still there at the bound reported as such).
The search-shadow cap was written the same day and has the unbounded form.

How a round shows it red:
give `stop_within` a seam for the wait (a closure or a trait),
hand it a child handle whose wait never
answers,
and assert the stop returns within a stated bound with a status that says the tool is still there.
No stand-in made of `sh` can reproduce the state,
which is why the file's test uses `trap "" TERM` and its comment calls that
"the shape of a tool the kernel will not interrupt" (`stopping_the_tool_tests.rs:116-118`):
it is not,
`SIGKILL` ends it.

## Medium

### M1: a ripgrep configuration file the shadow cannot read lifts the `-r` refusal, the pipe refusal and the wide-walk refusal

Read.

Where:
`src/policy.rs:779` (`words_ripgrep_reads(arguments, configuration)?` returns `None` for
`RipgrepConfig::Unknown`) comes before the `-r` refusal at `:795`,
the pipe refusal at `:807` and the wide-walk decision at
`:821-839`.
`src/rg_config.rs:202-223` answers `Unknown` for a path that does not exist,
a directory,
a file that cannot be opened,
a file that is not valid UTF-8,
and any non-regular file.
Introduced by `198ae03689` (the old code at the previous tag refused `-r` first,
`policy.rs:475` of alpha.3).

What a person sees:
with `RIPGREP_CONFIG_PATH=/some/missing/file` (a dotfile that exports the variable before the file
exists is the ordinary way to meet this),
at a git repository root `rg --hidden needle` is not refused and walks everything,
`rg -rl needle` prints the text `l` in place of every match with no refusal,
and a pipe beside a named path is dropped
silently.
The README says `-r` is refused "anywhere ... There is no escape hatch" (`README.md:61-68`) and the pipe refusal has "no
escape hatch" (`README.md:90`).
It says of the configuration file "so the real ripgrep decides,
as it does for a flag word the shadow cannot place"
(`README.md:145-146`),
but for an unknown flag word the `-r` refusal still applies (`policy_tests.rs:418` holds that) and for
an unknown configuration file it does not.

The decline is also unnecessary for the common causes.
`README.md:150-151` itself says "A file ripgrep itself cannot read makes ripgrep warn and search without it,
so nothing it holds
can widen that run",
and the end-to-end test's comment says the same (`tests/shim.rs:2190-2191`).
The cases that need a decline are a pipe or device (reading them would lose bytes) and a regular file that changes between the
two reads.

The test that should hold it cannot fail:
`tests/shim.rs:2192-2209` points the variable at a directory and runs `rg needle`
with no widening flag,
so it exits 0 whether the unknown case declines or reads no words.
The unit test `policy_tests.rs:916-933` does hold the wide-walk half (`--hidden needle` with `Unknown` gives `None`).
Nothing holds the `-r` or pipe half.

How a round shows it red:
`RIPGREP_CONFIG_PATH` naming a missing file,
`rg -rl x` at a repository root,
expect status 2;
and `rg --hidden x` at a root,
expect status 2.

### M2: a start that replaces the process hands the tool `SIGPIPE` ignored, which `Command::exec` used to reset

Read for the code and for Rust's source;
the effect is reasoned.

Where:
`src/exec_directly.rs:199-205` calls `libc::execve` itself;
`src/launch.rs:139` is the only caller.
The previous release used `command.exec()` (`src/launch.rs:133` of alpha.3).
Rust's start-up code sets `SIGPIPE` to `SIG_IGN` for every Rust binary (`library/std/src/sys/pal/unix/mod.rs`,
`reset_sigpipe`
with `sigpipe::DEFAULT`),
and `Command`'s `do_exec` puts it back to `SIG_DFL` before `execvp` (`sys/process/unix/unix.rs`,
"reset SIGPIPE to SIG_DFL for backward compatibility").
`execve` called directly does neither,
and an ignored signal stays ignored across `execve`.
No file of the crate mentions `SIGPIPE` apart from a test comment (`rg --ignore-case sigpipe` over `src` and `tests`).

What a person sees:
every run that takes the replacing path runs the real tool,
and everything it starts,
with `SIGPIPE` ignored.
That path is a terminal on standard output,
and also every shadow reached through a script of the family.
The second is the visible one:
a capped `egrep PATTERN FILE | head -1` runs the system `egrep` script,
which ends in
`exec grep`,
which reaches this shadow with the marker,
which `execve`s the real `grep` with `SIGPIPE` ignored
(`shim.rs:397-404`).
When `head` leaves,
the outer shadow closes its pipe,
and the inner `grep` meets `EPIPE` instead of dying quietly:
GNU grep then prints `grep: write error: Broken pipe` and ends with status 2.
The same applies to `fgrep`,
and to anything a terminal-run `find -exec` or `rg --pre` starts that writes to a pipe.

How a round shows it red:
a stand-in real tool that prints the `SigIgn` line of `/proc/self/status`,
run through the built
shadow with a pseudo-terminal on standard output and run directly;
the shadowed run shows bit 12 (`0x1000`) set and the
direct one does not.
Or `egrep x big-file | head -1` with standard error captured,
expecting no "Broken pipe".

### M3: the capped start replaces an inherited ignored signal with a recording handler, so `nohup` and background jobs lose their protection

Read for the code;
the effect is reasoned.

Where:
`src/output_cap/carrying_a_stop_signal.rs:139-169`:
`sigaction(signal, &action, null_mut())` for each of
`SIGINT`,
`SIGTERM`,
`SIGHUP`,
`SIGQUIT` with no read of the old disposition ("The old disposition is never restored").
The tool is then started by `Command::spawn`,
and a signal that has a handler is reset to default at `execve`,
while an ignored one would have stayed ignored.

What a person sees:
`nohup rg PATTERN tree > out.txt &` always takes the capped path (`nohup` never leaves a terminal on
standard output),
and `nohup` has set `SIGHUP` to ignored.
The shadow overrides that,
the closing terminal's `SIGHUP` is recorded and carried to a tool that has the default action,
and the search dies with status 129 where it used to survive.
The same holds for `SIGINT` and `SIGQUIT` on a command a non-interactive shell started with `&`,
which the shell has set to
ignored so that Ctrl-C does not reach it.
The README says "a signal a caller sends to the search ... [is] kept" (`README.md:25-26`),
which is true of a sent signal and
not of a standing disposition.

Why Medium and not High:
the loss is a search that dies when its terminal closes,
which a person sees (status 129,
a short output file) and can rerun;
it is not silent and needs a hangup to happen.
A reader who counts a long `nohup` search lost as "lost work" may promote it.

How a round shows it red:
start the shadow with `SIGHUP` ignored (`nohup`,
or a `pre_exec` that sets `SIG_IGN`),
with a file
on standard output and a stand-in that sleeps,
send `SIGHUP` to the group,
and expect the stand-in to survive as it does when
run directly.

### M4: the shadow reports a stop as an exit code, which a shell script reads as "the program handled the signal"

Read for the code,
reasoned for the shell;
the convention is from Cracauer's page (fetched).

Where:
`src/output_cap.rs:358-374` (`128 + signal` returned as an ordinary exit) and the test that pins it,
`tests/the_output_cap.rs:723-726` (`status.signal().is_none()`,
"the shadow reports the stop as a code").

What a person sees:
bash waits for a child and ends a script only when the child "exited with signal status"
(`WIFSIGNALED`);
"If the child did a normal exit (even if it received SIGINT,
but catches it),
the script will continue",
and the page adds that one cannot fake it "by doing exit(...) using any numerical status".
Before the cap a Ctrl-C reached `rg` and ended it by signal,
so `rg pattern > out; process out` stopped at the Ctrl-C.
Through the shadow the script runs `process out` on the half-written file.
Node's `child_process` and Python's `subprocess` likewise see a code (143, 130) where they saw a signal.
The README line "which is the code a shell printed for the same stop before the cap" (`README.md:577-578`) is true of the
number and not of what a script's parent can tell.

How a round shows it red:
a bash script `rg X . > out; echo AFTER` with the shadow as `rg`,
a stand-in that sleeps,
and a `SIGINT` to the foreground group;
expect no `AFTER`.
Mend (a design choice for the owner):
after the tool ends,
reset the signal to default and `kill` the shadow's own process
with it,
as the page prescribes.

### M5: a caller that sends both streams to one file gets lines neither stream wrote, and the README does not say so

Read (the crate's own measurement) and reasoned for the rest.

Where:
`doc/both-streams-forwarded-what-a-merged-file-orders-and-what-it-costs/README.md`,
the section "The shipped shape
already differs,
and differs differently" (line 248 of that file,
to its "The positive control" at line 310):
with the cap's
one pipe on standard output,
`grep -rn` differed from the direct run in 10 of 10 rounds on both trees,
with between 67 and 99 lines per run on the wide
tree "lines neither stream wrote";
`find -type f` the same with 44 to 90.
The captured example is `/usr/bin/find: ./d12/one.txt`,
an error message's first half glued to a path.
The crate README says nothing about merged output;
its only line on standard error is "reaches the caller unchanged"
(`README.md:606-608`).

What a person sees:
`rg ... > all.txt 2>&1`,
`grep -rn ... > all.txt 2>&1` (the idiom a harness uses to capture both)
silently gives a file in which an error message is split by a result line,
with no word from the shadow.
The figures 67 to 99 and 44 to 90 are the throwaway forwarder's `--stdout-only` arm,
which the document says has the shape of the
shipped cap;
the built shadow was replayed once over a small tree and gave 2 of 14 merged lines that neither stream wrote and
2 more that lost the `rg: ` prefix (`doc/.../README.md`,
"The same thing through the built shadow").
My statement of the cause (GNU tools write an error message in several `write` calls,
and the shadow's copy of standard output
now runs concurrently with them) is an inference from the captured lines,
not something the document states or I read in
the tools' source.
The document reports the measurement;
it was written for the owner's question on bounding standard error and not as a
warning to callers.

Why Medium and not High:
the corruption needs both streams in one file and an error message at the moment of a result,
and the
data lost is order and line integrity,
not results;
but it is silent,
which is the brief's High test,
so a reader may promote
it.

How a round shows it red:
the document's own driver over a tree with unreadable directories,
comparing the merged file of
a direct run with the shadow's,
expecting the same bytes (it will fail today).
Mend:
say it in the README's "What the cap is not" list,
or forward standard error through the same copy.

### M6: the cap kills a tool that is doing work other than printing, and cuts `ncdu` exports, and the stop line tells them the wrong thing

What was decided and what was built,
noted 2026-12-01T09:50:28-05:00.
The `ncdu` half of this finding is the owner's to answer,
and the owner answered it at 2026-12-01T08:32:17-05:00 with "Do not cap ncdu (Recommended)",
whose text read "when the name is `ncdu`,
the shadow takes the start it already takes for a terminal",
and recorded in `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Three answers of 2026-12-01T08:32:17-05:00:
`ncdu` and the output cap,
an acting `find` at the cap,
and a handed-on removal that finished".
A round built it on branch `feat/search-shadow-cli-ncdu-is-never-capped-so-an-export-arrives-whole`:
the code with its controls in `7eb89fc35d`,
and the words in the commit that carries this note.
The exemption is a named question in `src/output_cap/what_the_cap_applies_to.rs`,
`cap_never_applies_to`,
which `cap_applies` asks beside the terminal question,
so the shim's choice between replacing itself and copying the tool's output is one answer that reads the name the
shadow was started under and no argument at all.
The `ncdu` row of `src/output_cap/ways_to_read_less.rs` is gone,
because the stopped line that would have printed it can no longer be reached;
the table's tests hold that a row exists exactly for the names a capped run can stop.
The `ncdu --help` section,
the README's passage on the cap and the `ncdu` section of `doc/what-each-shadowed-tool-offers-to-print-less-and-what-a-capped-run-showed.md` say the same:
the run is never capped,
a cut export would not be a valid one,
and the number of entries scanned bounds an export instead of the byte bound.
The sentence this finding read as "it prints no answer for the cap to catch" is replaced by measured numbers:
in the crate's test image,
`ncdu -o -` over a fixture of 300,000 entries wrote 9,489,018 bytes through the shadow and 9,489,018 bytes directly,
both runs ended 0,
and the export parsed as JSON,
where before the answer a real `ncdu` export over a fixture of 310,501 entries was cut at 8,388,608 bytes and ended 124
(measured 2026-12-01T08:33:30-05:00,
quoted in the `ncdu` section of `doc/what-each-shadowed-tool-offers-to-print-less-and-what-a-capped-run-showed.md`).
What this note does not cover:
the acting half of M6 (a `find` that deletes while it prints) is another round's,
and the stop line's own words about a tool that acts were mended before this round.

Read;
the ncdu half rests on its manual.

Where:
`src/output_cap.rs:389-393` (`stop(child)` after the line),
`src/output_cap/ways_to_read_less.rs:139-143` (the `ncdu` row),
`doc/what-each-shadowed-tools-own-help-offers-to-print-less.md:243-273`.

What a person sees:

- `find ... -delete -print`,
  `find -exec ...`,
  `fd -x` and `bfs -exec` act while they print.
  When the printed paths pass 8 MiB the shadow ends the tool after five seconds and returns 124.
  The deletions or commands stop partway,
  and neither the README nor the stop line says so:
  they speak only of output
  ("Everything the real tool printed past that cap was dropped").
  Children the tool had started are not signalled either,
  because `child.kill()` goes to the tool's process number only
  (`stopping_the_tool.rs:191`,
  `carrying_a_stop_signal.rs:262`).
- `ncdu -o -`,
  `ncdu -O -` and `ssh host ncdu -co- / | ncdu -f-` (the manual's own example) write the export to standard
  output,
  and the manual says the export is "a few tens of megabytes when dealing with millions of files".
  The cap cuts it at 8 MiB:
  the receiver gets a truncated,
  invalid export,
  and the line on the sender's standard error says
  the tool offers "nothing,
  because `ncdu` is a full-screen browser".
  The document's sentence "it prints no answer for the cap to catch" holds only for the default mode it measured.
- Standard output kept "exactly the first 8,388,608 bytes ... byte for byte" (`README.md:566`) means the last line can be a
  fragment,
  which `README.md:603-605` names.
  What it does not name is a consumer that acts on lines:
  `rg -l PATTERN | xargs rm` or `find ... | xargs rm` given a cut path
  that is a prefix of a real path.
  The status 124 is lost in a pipeline (no `pipefail`),
  and the stop line goes to a terminal or log nobody reads.

How a round shows it red:
a stand-in `find` that prints past the cap while it also `touch`es a file after the cap's byte,
and `ncdu -o -` over a tree whose export passes the cap.

Why Medium and not High:
the shadow does print a line and return 124,
so the cut is not silent to a caller who reads standard
error or the status;
the unbounded cases are the pipelines that drop both.
The `find -delete` half is "lost work" in the brief's terms for a caller who does not read the line,
and a reader may promote it.

### M7: a pipe on the tool's standard output removes two guards GNU `grep` keeps for a file or `/dev/null`

Read from GNU grep's source (fetched) and the crate's code;
the run is reasoned.

Where:
the cap puts the tool on a pipe whenever the caller's standard output is not a terminal,
including a file and
`/dev/null` (`output_cap/what_the_cap_applies_to.rs:2-6` says so).
GNU grep (`src/grep.c`) decides on `fstat(STDOUT_FILENO)`:
a regular file that is also an input is skipped with "input file is also the output" (the source comment says the loop "would
terminate only upon filling the output file system or reaching a quota"),
and `/dev/null` sets `dev_null_output`,
which turns on `done_on_match` for every file.

What a person sees:

- `grep -r PATTERN . > results.txt` inside the searched tree:
  the direct run skips `results.txt` and finishes.
  Through the shadow `grep` sees a pipe,
  reads `results.txt` as the shadow writes it,
  and can feed its own output back until the
  cap fires with 124 and a file of 8 MiB of repeats.
  This is the failure class the cap was built against,
  made reachable by the cap.
- `grep -r PATTERN dir > /dev/null; echo $?`:
  direct,
  each file stops at its first match and the status is 0.
  Through the shadow every file is read to its end,
  the shadow copies the matches into `/dev/null`,
  and a match set past 8 MiB
  ends 124 (a failure to a script that tests the status) for a search that matched.
  It also reads more of the disk,
  which is what the shadow exists to reduce.

How a round shows it red:
a tree where `grep -r x . > out` and the same through the shadow are compared;
`grep -r x big > /dev/null; echo $?` against a file with more than 8 MiB of matches.
Not verified for `rg` and the other tools (ripgrep's source was not read for either check).

### M8: the release's control for the process-name fix reads the shadow's own name, and no test holds the replacing start's name

Read.

Where:
`tests/a_shadowed_start_names_the_process_and_runs_the_checked_file.rs:186-209`.
`start_named` gives the shadow a piped standard output (`:161`),
which is the capped path,
so the process the test names by
`child.id()` stays the shadow for the whole run.
`/proc/<shadow pid>/comm` is the last segment of the path the test started it by,
`rg`,
and its first argument is `arg0("rg")`,
so both assertions hold from the first poll whatever the tool's own name is
(`wait_until_the_real_tool_runs` never sees "the instant of replacement" it is written for).

What it leaves unheld:
the start that replaces the process (`launch.rs:134`,
`vetted.exec_target()`,
every run with a terminal
on standard output,
the shape M1 of the earlier read described).
The unit test `shadow_identity_tests.rs:447-501` covers `Vetted::command()` (the child start);
nothing covers `exec_target()`.
Changing `exec_target()` back to `/proc/self/fd/<n>` leaves every test green.
The container check reads `comm` but only checks that the word `comm: ` was printed
(`mise.toml`,
`check('name: ...', ...includes('comm: '))`).

How the control lost its teeth:
the test was written in `8fc28fa670` (2026-11-30T19:17:54-05:00) on a branch that does not
contain the cap (`7dd8b96dd1`,
19:11:08 on another branch;
`git merge-base --is-ancestor` says no),
where a piped standard
output still meant a replaced process,
so it was red-capable when written.
The merge of the two branches (`3983d67b1d`) made every piped start a capped start,
and the test was not moved to a terminal.

How a round shows it red:
run the shadow with a pseudo-terminal on standard output (`tests/the_output_cap.rs:304-339` already
does this with `script`) and read the pid of the replaced process;
or change `exec_target()` and run the suite.

## Low

### L1: the two tests in `carrying_a_stop_signal_tests.rs` assert nothing that can fail

Read.
`a_signal_is_taken_exactly_once` (`:33-42`) only asserts `take_carried_signal() == None` on a fresh slot,
so it holds with
`take_carried_signal` returning `None` always,
and its name claims a signal recorded once is taken once.
`a_child_that_has_already_ended_is_not_signalled` (`:47-79`) calls `carry_to_the_tool` with no signal recorded,
so the
function returns on its first line,
and the test has no assertion;
the `try_wait` guard it names can be deleted and it passes.
Red form:
install the handler,
`libc::raise` one of the four signals,
assert the first take answers it and the second answers
`None`;
for the second test,
do the same and assert that nothing reaches a child that was reaped first.

### L2: the end-to-end signal test passes with the carrying call removed, slowly, and waits without bound

Read.
`tests/the_output_cap.rs:686-742`:
the stand-in ends with `exec sleep 30`.
With `carry_to_the_tool` taken out of the loop (`output_cap.rs:298`),
the recorded signal stays,
the shadow waits thirty
seconds for the tool to end by itself,
`Complete` then returns `128 + signal` from `take_carried_signal`,
and `sleep` is gone,
so both assertions hold (thirty seconds per signal).
`child.wait()` at `:717` has no deadline,
so a real hang is a hung suite.
Red form:
give the shadow a deadline of a few seconds in the test and assert the tool is gone before it.

### L3: skips that pass without checking

Read.
`tests/the_output_cap.rs:304-312` returns when `script` is absent,
so the terminal exception is then unheld;
`src/policy_find_tests.rs:70-82` prints "skipping" and returns when `bfs` is absent,
and the host has none
(`README.md:198-201`,
`doc/what-each-shadowed-tools-own-help-offers-to-print-less.md:29-36`),
so the three `find` and `bfs`
leading-flag lists are held against nothing on the host;
`tests/the_output_cap.rs:435` maps a status with no code to 0 on both sides of a comparison.
`4eef5c6517` made the `rg` manual tests and the three root tests fail instead of pass for the same reason,
so the rule is
already the crate's;
the first two above (new in this range:
`help_or_skip` and the `script` return are absent from the
alpha.3 tree) are the new ones that miss it.
(`shadow_identity_tests.rs:616-618` returns for root as well,
but that test is in the alpha.3 tree,
so it is not this release's.)
Red form:
make each skip a failure with a sentence naming the install,
as `4eef5c6517` did,
and run the suite on a host
without `script` and without `bfs`.

### L4: words that no longer match the code

Read.

- `README.md:454-460` quotes the arrival line as one sentence ending "... handed the marker on."
  under
  `0.2.3-alpha.3`;
  the line this release prints (`arrival_stops.rs:398`) goes on with "This shadow is the program at ...",
  the programs of that name on `PATH`,
  "Put the real `grep` before the shadows on PATH ..." and "Exit status 2 means this stop",
  which is the change `README.md:428-432` describes.
- `src/announce.rs:300` tells a `--help` reader the wide-walk refusal applies "with no search path and no piped input";
  the code declines for any readable input (pipe,
  file,
  socket;
  `policy.rs:831`,
  `stdin_kind.rs`) and not for `--files`.
- `Cargo.toml:53-54` says "One of the crate's two `unsafe` calls";
  `README.md:50-57` names five places.
- `src/shadow_identity/start_name_directory.rs:91-96` says the sweep's cost "is bounded and measured (see `README.md`)";
  the README has no word on the sweep,
  and `doc/start-names/start-cost-arms.txt` measures a start with a small folder.
- `src/shadow_identity/arrival_marker.rs:104,130` cite `doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`,
  which exists only in `package/mpm-shadow/cli/doc/` (three of the four copies cite a file their own package lacks).
- `README.md:584-587` says a failed delivery ends "with the tool's own failure code,
  or `1` when the tool reported success".
  When the tool is still writing,
  the shadow's own close of the pipe ends it with `SIGPIPE`,
  so `stop` returns that status
  and the run ends 141 (`output_cap.rs:439-446`).
  The test (`the_output_cap.rs:461-486`) uses a stand-in that has already exited,
  which is the one case where the sentence holds.
- `README.md:580-583` says a reader that left leaves "the tool's own status";
  when the tool is quiet and is killed at the
  grace the run ends 1 (`output_cap.rs:403-406`).
- `src/output_cap/stopping_the_tool.rs` and `src/shadow_identity/start_name_directory.rs:208-215`:
  the second says the folder
  is removed "right after the child was created";
  in `run_capped` the `Vetted` lives to the end of the run
  (`output_cap.rs:170`),
  so the folder lives as long as the search,
  and the sweep (`start_name_directory.rs:477-518`) will
  remove it after a minute while the search runs.
  Harmless,
  since only the start used the path,
  but the comment and the "thousands of times longer than any live folder"
  figure are wrong for a capped run.

Red form for this group:
none applies to the wording;
a check that greps each quoted line of the README against the built
tool's output (the earlier round wrote one for L3) would fail on the first,
and a test on `help_section("rg", ..)` against
`policy.rs:831` on the second.

### L5: what a stop line remedy says against the help text the crate quotes

Read,
from `ways_to_read_less.rs` and `doc/what-each-shadowed-tools-own-help-offers-to-print-less.md`.

- `rg -M/--max-columns NUM` "shortens long lines" (`ways_to_read_less.rs:53`);
  the document's own note on the help says ripgrep
  "replaces a line longer than that with a message" (document line 53-55).
  The match is dropped,
  not shortened (shortening is `--max-columns-preview`),
  and the line does not say matches are lost.
- `ugrep` and `ug`,
  "`-m1` stops reading the input at the first match" (`:79`,
  `:85`):
  the document measured it per file
  (document lines 114-117),
  and the rows for `ag` and `ack` say "each file" while these do not.
- `tokei -C/--compact` "prints one line per language" (`:149`);
  the quoted help is "Do not print statistics about embedded
  languages" (document line 288).
- `cloc --quiet` "drops the progress lines" (`:156`);
  the quoted help also drops errors ("including errors").
- `bfs -limit N` "quits after N paths are printed" (`:123`);
  the quoted help is "after this action is evaluated N times".
- `find -name PATTERN` has no line of the quoted help behind it (document lines 150-163 quote the option block,
  the heading of
  the tests block and the actions,
  not `-name`).
- `grep -m` "in each file" rests on the measurement,
  not on a help line (document lines 73-82),
  which the row does not say.
- The line prints the typed arguments with `to_string_lossy` and no escaping (`what_a_stopped_or_failed_run_prints.rs:70-83`),
  where the arrival line escapes a path "so one message cannot become two" (`arrival_stops.rs:406-428`);
  an argument holding a newline or an escape sequence reaches a terminal as it is.

Red form:
a test that holds each `WAYS_TO_READ_LESS` row against the help quotation of the document it cites (the table's
comments name the help lines,
so the pairing is already written down),
and a stop-line test with an argument holding `\n` and
`\x1b[31m`.

### L6: signal handling races and a duplicate

Reasoned.
(a) A signal that arrives before the first `read` blocks (after `listen_for_stop_signals`,
during `vet` or `spawn`) is recorded
and no read is interrupted by it,
so against a quiet tool it is not carried until the tool writes or ends.
(b) `write_all` (and `BufWriter::flush_buf`) retry on `EINTR`,
so a signal that arrives while the shadow is blocked writing to a
stalled reader is not carried until the write returns.
(c) On a terminal Ctrl-C the tool receives `SIGINT` from the kernel (same foreground group) and again from `carry_to_the_tool`
unless it has already been reaped;
a tool with a "press again to force quit" handler is quit by the second.
(d) `SIGUSR1`,
`SIGALRM` and other signals keep their default action on the shadow alone,
and leave the tool until its next
write (the README names only `SIGKILL`).
Red form:
(a) raise a carried signal from a `pre_exec` of a stand-in before it reads and assert the tool is signalled within a
second;
(b) a reader that never reads,
then `SIGTERM` to the shadow,
expecting the shadow gone;
(c) a tool that counts its
`SIGINT`s and prints the count;
(d) `SIGUSR1` to the shadow with a quiet tool,
expecting the tool gone with it.

### L7: the shadow waits for the end of the pipe, not for the tool

Reasoned.
`pass_everything` runs until end of file on the tool's pipe (`passing_the_output_on.rs:369`).
A tool that has ended while a descendant it started still holds the pipe's write end (`find -exec sh -c 'daemon &' \;`,
a
`rg --pre` helper that backgrounds itself) leaves the shadow,
and the caller waiting on it,
blocked until that descendant
ends,
where a direct run would have returned with the tool.
Before the cap a file or `/dev/null` on standard output could not do this.
Red form:
a stand-in that backgrounds `sleep 30` with its inherited standard output and exits;
assert the run ends with the
stand-in,
not thirty seconds later (and decide whether the answer is to end at the tool's exit and drop what remains).

### L8: output separated by NUL is held back in the shadow

Reasoned.
Rust's `Stdout` is a `LineWriter` with a 1 KiB buffer.
A chunk of under 1 KiB with no newline (`find -print0`,
`rg --null -l`,
`fd -0`) stays in the shadow until 1 KiB gathers,
the tool ends or the next newline comes,
so a consumer waiting on the first results of a slow walk waits for the walk.
No result is lost.
Red form:
a stand-in that writes `a\0`,
sleeps three seconds,
and exits;
a reader that timestamps the first byte;
expect it within a few milliseconds,
not at three seconds.

### L9: limits and waits, by the rule on shipped limits

Read.
Each line says whether a measurement or decision is cited beside the value.

- `MAX_OUTPUT_BYTES = 8 MiB` (`constants.rs:85`):
  measurement of this checkout cited,
  owner veto stated open
  (`README.md:647-649`).
  The same measurement shows one of nine ordinary searches on this checkout (`rg -n 'TODO|FIXME' .`,
  53,269,836 bytes) passing
  the cap;
  the README calls it "a listing rather than something to read",
  which is a judgement the owner has not been asked.
- `STOP_GRACE = 5 s`,
  `STOP_POLL = 10 ms` (`stopping_the_tool.rs:67,81`):
  measurement cited (45 of 45 closes under 2.30 ms) and the
  Git wrapper's grace named.
  The wait after the kill has no bound (H1).
- `READ_CHUNK = 64 KiB` (`passing_the_output_on.rs:43`):
  cites the pipe's default size,
  a kernel figure typed as a number;
  it is a copy size,
  not a limit anyone else owns,
  so no breach.
- `ENTRY_LIMIT = 1024`,
  `INTERPRETER_PATH_LIMIT = 4096`,
  `FIRST_LINE_LIMIT = 512`,
  `HEADER_READ`,
  `PROGRAM_HEADER_READ`
  (`named_interpreter.rs:84-127`):
  bounds on reading a hostile file;
  the last three restate the kernel's own limits
  (`PATH_MAX`,
  the interpreter line) typed as numbers,
  and `ENTRY_LIMIT` says "a real program has a handful".
  No measurement beside any of them.
- `START_FOLDER_ATTEMPTS = 100`,
  `ABANDONED_AFTER = 60 s`,
  `ABANDONED_REMOVED_PER_START = 4`
  (`start_name_directory.rs:80,89,96`):
  "24 microseconds" for a folder's life is stated in a comment with no reading kept in the
  crate;
  the other two cite nothing but reasoning,
  and the sweep reads the whole root folder and stats each `start-` entry
  until it has removed four (`:477-518`),
  so with thousands of folders left by replacing starts inside one minute each start
  does work proportional to them.
  The cost was measured only with a small folder (`doc/start-names/start-cost-arms.txt`).
- `MAX_ARRIVAL_HOPS = 8`,
  `MAX_LAUNCHER_HOPS = 8`:
  "four times the two starts" one run measured;
  stated as a pick.
- Waits with no bound:
  `child.wait()` after the kill (H1);
  `read` of the tool's pipe (the tool's own length,
  by design);
  `write_all` to the caller (the caller's reader,
  by design);
  test waits `child.wait()` in `the_output_cap.rs:717,802,836`.

Red form:
for the sweep,
make a folder of ten thousand young `start-` entries and time one start against a start with an empty
folder (the ratio,
not the time,
per the repository's timing rule);
for the typed kernel limits,
a test that reads
`PATH_MAX` from `libc` and compares;
for the missing citations,
none applies beyond adding the reading.

### L10: the `link` command with `PATH` unset

Read.
`src/cli.rs:247-257` prints that `PATH` is not set,
"skipped,
no real tool looked for:
...",
and returns 0.
The README does not say `link` ends 0 here (its exit-code list is about the shadow mode),
and the install step that runs
`search-shadow link` would report success with no link made.
Red form:
`env --ignore-environment search-shadow link DIR; echo $?`,
expecting a non-zero status (or the README saying 0).

### L11: the policy is not symmetric between `rg` and the other two walkers

Read,
unchanged by this release but part of the list asked for.
`rg --hidden PATTERN /` or `rg --hidden PATTERN ~` is not refused (a named path counts as bounded,
`policy.rs:837`,
`policy.rs:31-32`),
while `grep -r PATTERN /` and `find / ...` are (`policy_grep.rs:222-237`,
`policy_find.rs:375-391`).
The README says so for `rg` ("no search path",
`README.md:91-97`),
so nothing is false;
the asymmetry is the owner's.
Red form:
none applies;
it is a question for the owner (whether `rg --hidden PATTERN /` should be refused as `grep -r PATTERN /`
is).

### L12: the round's own record of its earlier finding L4 was reversed by a later commit

Read.
`4a05dc88f1` added `a_marker_left_for_another_process_adds_nothing_to_the_count`;
`be76d85275` then made the count continue
whoever the marker was written for,
and the test was rewritten as `a_marker_left_for_another_process_passes_and_its_count_goes_on`
(`tests/never_start_another_shadow/the_arrival_marker.rs:246-282`).
`doc/second-pass-read-of-0.2.3-alpha.3-of-2026-11-30.md` still has the first account under L4 and nothing says it was reversed.
Red form:
none applies;
the record needs one sentence under L4 saying the control was replaced and why.

### L13: the README's version example and help text

Read.
`README.md:786` prints the example `search-shadow 0.2.0`;
the code prints `CARGO_PKG_VERSION` (`announce.rs:266`).
Illustration only.
Red form:
none applies.

### L14: a disappearing start folder would be blamed on the tool's install

Reasoned,
not reproduced.
`execve` of `<root>/start-<pid>-<n>/<tool>` answers `ENOENT` if that folder is removed between its making and the start.
`refused_start.rs:329-359` then stats the program's own path,
finds it,
calls `requirement_advice`,
and (nothing named in its
first bytes) says "its own file says nothing this shadow can use ... Install or upgrade `<tool>` again".
It never names the start folder.
No path in the code removes the folder that fast;
a cleaner of the runtime or temporary folder is the only cause.
Red form:
a `RootChoice` that names a folder,
a `pre_exec` or a second thread that removes it after `vet`,
and the line
asserted not to say "Install or upgrade".

### L15: the README's account of a 0.2.2 copy beside a lone `--version` predates the fix that ends such a ring

Reasoned from the code and the commit times;
not rerun.
`README.md:387-396` (and the matching paragraph of `doc/the-six-issues-of-0.2.3-alpha.3-run-against-the-built-tool.md`,
"6782")
says that with a 0.2.2 program on `PATH` a lone `rg --version` reads worse,
"because the older copy writes no marker,
so the
count of starts never reaches the shadow it starts,
and each of the two starts the other as a child until the system refuses
another process" (the six-issues paragraph says the same of "the `0.2.2` release").
The sentence was written in `8254930130` (2026-11-30T19:15:43-05:00);
the commit that makes the count survive a hand-off
through a program in between is `be76d85275` (21:22:10,
`launch.rs:175-193`,
`arrival_marker.rs:599-605`,
`shim.rs:228-234`).
The 0.2.2 tag's announce start is `Command::new(real).args(arguments).status()` with no environment change
(`monochromatic-search-shadow-v0.2.2:src/announce.rs`,
line 350),
so the marker the newer shadow wrote reaches the next newer
shadow through the 0.2.2 program,
the count continues,
and the ring ends at the eighth start with status 2 and the "through
another process" line.
If so the paragraph describes a failure that no longer happens,
and the "Resource temporarily unavailable" status 126 it quotes
cannot be reproduced on this release;
if not,
the ring is still open and this is a High.
Red form:
put the released 0.2.2 program under the name `rg` behind this release's link,
run `rg --version`,
and expect status 2
within a second and not 126.

## Cases the policy distinguishes at the newer tag

All read.
Line numbers are at the newer tag.

- Arrival,
  before any policy:
  a marker meant for this process stops by name,
  by missing name,
  or by the hop cap
  (`shim.rs:210-225`,
  `arrival_stops.rs:190-213`);
  a marker handed on at the cap stops (`shim.rs:228-234`,
  `arrival_stops.rs:262-304`).
- `rg` (`policy.rs:754-861`):
  - a configuration file the shadow cannot read:
    nothing is decided (`:779`),
    M1;
  - `-r` anywhere,
    with the file's words and the command line's:
    refused,
    status 2,
    no escape (`:795-800`);
  - a pipe on standard input with a named path or a path list from a flag,
    no `-` named,
    no `--files`,
    no informational flag,
    no unknown flag:
    refused,
    status 2,
    no escape (`:807-818`);
  - `SEARCH_SHADOW_ALLOW_WIDE=1`:
    lifts only the walk refusal (`:821-823`);
  - not at a directory holding `.git`:
    runs (`:825-827`,
    `refusal_for` `:920`);
  - readable input and not `--files`:
    runs (`:831-833`);
  - informational,
    not widened,
    a named path,
    a path list,
    an unknown flag:
    runs (`:837-839`);
  - else (widened,
    no path,
    at a repository root):
    refused,
    status 2 (`:849-860`).
  - "Widened" is the last flag per part (`policy.rs:411-653`,
    `walk_part.rs:131-168`);
    `--no-ignore-files` counts only
    when an `--ignore-file` is named (`policy.rs:508-510`).
- `grep`,
  `egrep`,
  `fgrep`:
  a recursive form (`-r`,
  `-R`,
  `--recursive`,
  `--dereference-recursive`,
  `-d recurse`) with no operand
  or an operand that is a repository root,
  the home folder or `/`:
  refused (`policy_grep.rs:201-239`).
- `find`,
  `bfs`:
  any start point that is such a place with no `-maxdepth` of 3 or less:
  refused (`policy_find.rs:349-393`);
  leading options read as `-D`,
  `-S`,
  `-f` taking the next word (`-f`'s word is a start point),
  `-jN`,
  `-ON`,
  `-Sdfs` glued
  (`:258-283`);
  a `--help`,
  `--version`,
  `-help`,
  `-version` that is not a value is never refused (`:362-369`).
  `find_max_depth` takes the smallest `-maxdepth` (`:317-337`);
  GNU `find` and `bfs` use the last one,
  which this reading
  did not verify,
  so `find / -maxdepth 2 -maxdepth 99` would be let through if the last wins.
- Every other shadowed name,
  and `fd`:
  never refused (`policy.rs:950`).
- `PATH` that is not text:
  split as bytes,
  an entry that holds no folder is skipped,
  the rest searched (`real_binary.rs:238`).
- `PATH` not set:
  one line,
  127,
  no default list (`shim.rs:333-344`);
  set but holding no tool:
  another line, 127.
- Empty `PATH` entry:
  skipped on purpose (`real_binary.rs:251-253`).
- README against code on these:
  the pipe,
  wide-walk,
  `bfs` option,
  flag-pair and `PATH` paragraphs match;
  the configuration-file paragraph matches except the three lapses in M1.

## The cap, from the source

- Where bytes are counted:
  after each `write_all` into the caller's standard output handle (`passing_the_output_on.rs:356-367`),
  with the read size limited to what remains (`:324-336`),
  and one more byte asked for at exactly the cap (`:403-431`).
  The handle is Rust's `Stdout`,
  a `LineWriter`;
  `hand_over` flushes at the end of each `pass_everything` call (`:241-264`).
- Past the cap:
  one byte read and dropped,
  `Forwarding::Capped`;
  the pipe's read end is closed (`output_cap.rs:309`);
  anything the tool had already put in the pipe is dropped with it.
- The tool:
  no signal is sent by the shadow on the cap.
  The tool meets `EPIPE` or `SIGPIPE` at its next write to standard output (started by `Command`,
  so `SIGPIPE` is default,
  `output_cap.rs:223`);
  `stop` polls `try_wait` every 10 ms for 5 s,
  then `SIGKILL` to the tool's process number,
  then waits (H1).
  Descendants of the tool are not signalled.
- The shadow's status:
  124,
  whatever the tool's status was or would have been (`output_cap.rs:389-393`).
- The line:
  printed to standard error before the stop (`:390`),
  so it is there even if the stop hangs.
- Standard error:
  the tool inherits the caller's,
  never piped (`Command::stdout(Stdio::piped())` only,
  `output_cap.rs:213`),
  so
  its bytes are unbounded,
  reach the caller at the tool's own pace,
  and continue until the tool ends,
  which after the cap is its next write to standard output or the 5 s kill.
  The README's sentence (`:606-608`) is right.
  **Mended 2026-12-01** by the round that built the owner's answer of the same day
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "Four answers of the morning of 2026-12-01"):
  standard error now gets a pipe of its own,
  each stream is counted to 8,388,608 bytes by itself,
  and the shadow closes both pipes and prints one line naming the stream that passed
  (`output_cap/the_loop_that_waits_on_both_pipes.rs`,
  `output_cap/output_cap.rs`).
  So the sentence above describes 0.2.3-alpha.4 and no later release,
  and the README's "The output cap" passage now says what each stream keeps.
- `kill -9` of the shadow:
  the pipe's read end closes with it,
  the tool's next write to standard output ends it by `SIGPIPE`,
  and a quiet tool keeps running;
  of the shadow's process group:
  both end (`README.md:612-643`,
  held by `the_output_cap.rs:775-842`).
  Both README paragraphs match the code and the tests.
  The tests pin the leak as the expected result,
  so a later mend (a die-with-parent mechanism) turns
  `a_kill_of_the_search_alone_leaves_a_quiet_tool_running` red.
- What a person loses when it fires:
  bytes past 8 MiB,
  the tool's real status,
  the tool's work in progress (M6),
  a clean last
  line,
  and in a merged capture the line order (M5).
  What they are told:
  the stop line on standard error (the cap,
  "named `limit=output-cap`",
  124,
  the real tool's path,
  a
  per-tool sentence on printing less,
  the count-first advice),
  which matches the code at `what_a_stopped_or_failed_run_prints.rs:118-122`.
  The README's sample (`README.md:546-548`) is the same text.

## The earlier read, finding by finding

Findings of `doc/second-pass-read-of-0.2.3-alpha.3-of-2026-11-30.md` and what this release did about each.

- M1,
  process name a digit:
  mended in code by `8fc28fa670` (merge `3983d67b1d`) and `624d68ab71` for the child start
  (unit-held at `shadow_identity_tests.rs:447`);
  the replacing start has no test of its name (M8 here).
- L1,
  `--files` beside readable input:
  mended by `198ae03689` (`policy.rs:831`).
- L2,
  `-f=-`:
  mended by `198ae03689` (`policy.rs:288-301`).
- L3,
  the README's ring sentence:
  README changed by `8254930130`;
  the code now ends a child hand-off ring by carrying the count
  (`be76d85275`;
  `arrival_marker.rs:599-605`,
  `launch.rs:175-193`);
  the README's present sentence (`README.md:433-440`) is true.
- L4,
  a foreign marker's count:
  a test was added by `4a05dc88f1` and then reversed by `be76d85275` (L12 here).
- L5,
  tests that pass without testing:
  mended for the `rg` manual tests and the root returns by `4eef5c6517`;
  new ones of the same kind exist (L3 here).
- L6,
  the README's missing-loader paragraph:
  mended by `8254930130` (`README.md:264-280` now matches the code,
  which ends 126).
- L7,
  the container check:
  the two lines were changed to match on the command line (`a7796ef1c9`,
  runs kept by `20b80427ea`
  and `e3a9bf6897`);
  the check has no case for the cap,
  the configuration file,
  the `bfs` options or the stop line.
- Not answered then and answered now:
  finding 5 and 11 (6773, 6781) by `fd6e0be41d` and `dd4c4db0c6`;
  7 (6775) by `dd158c801b`;
  8 (6776,
  "caps its own output") by `7dd8b96dd1` and the README;
  9 (6779) by `8fc28fa670`;
  10 (6780) by `198ae03689` and `1c96f2f810`;
  12 (6782) by `8254930130`;
  13 (6783) by `dd1d51bea0`.

## The shared `shadow_identity` folder

- What this release changed there:
  `vetted_program.rs` (the start goes through a link named after the tool,
  `start_name_directory.rs`
  new,
  `arg0` is the typed name),
  `arrival_marker.rs` (fields found by name,
  the count carried whoever the marker names),
  `arrival_stops.rs` (new part:
  the stops and the line,
  now naming the stopped program by its path and the programs of that name
  on `PATH`).
  The failed start's cause and 126 are not in the folder:
  they are `refused_start.rs`,
  `exec_directly.rs` and `launch.rs`.
- The four copies are byte-identical at the release commit (the blob-list hash above);
  the copies test is itself a copy.
- This crate's use is right at the four points that matter:
  the lookup skips a shadow without starting it
  (`real_binary.rs:308`),
  both starts open the program once and start the file that was checked (`launch.rs:116`,
  `output_cap.rs:170`,
  `announce.rs:409`),
  every start writes a marker whose count continues the inherited one
  (`launch.rs:175-193`,
  `output_cap.rs:204`,
  `announce.rs:428`),
  and the arrival rule runs before any policy (`shim.rs:210-234`).
- The one place the use is not right is M2:
  `exec_directly.rs` replaced `Command::exec` and dropped what it did besides
  `execvp`.
- Two things the folder's own text overstates:
  the cap-on-hand-off assumption (`shim.rs:390-392`,
  "the outer cap already bounds
  those bytes") fails if the script a shadow started redirects the inner shadow's standard output,
  which nothing in the
  family does today;
  and the stop line in the README is stale (L4).

## What was not verified

- No build,
  test or run of any kind:
  every behaviour above is from reading.
  The kernel half of H1 (`SIGKILL` of a task in uninterruptible sleep),
  the bash half of M4 and the effect halves of M2,
  M3 and M7 were not reproduced.
- The full range diff (about 34,600 lines,
  mostly `table.json`,
  the probes,
  the readings and the documents) was not read linearly.
  I read the changed source files at the newer tag instead,
  and the diffs of the four named in "What was read".
- Not read:
  `tests/shim.rs` outside the two ranges named,
  `src/policy_tests.rs` outside lines 780 to 933,
  `src/widening_flag_pair_tests.rs`,
  `tests/widening_flag_pairs/table.json` and its script,
  `src/rg_flags_tests.rs`,
  `src/rg_flags.rs` whole,
  `src/link.rs` whole,
  `src/announce_tests.rs`,
  `src/link_tests.rs`,
  `src/real_binary_tests.rs`,
  `src/refused_start_tests.rs` outside lines 270 to 310,
  `tests/announce.rs`,
  `tests/never_start_another_shadow/*` outside the
  marker file's function list,
  `tests/shadow_identity_copies.rs`,
  the probes under `doc/`,
  the three container-check runs,
  `src/shadow_identity/launcher_chain.rs`,
  `elf_section.rs`,
  `identity_text.rs`,
  `same_file.rs` (unchanged by the release).
- The claim that 631 pairs were measured on ripgrep 16.0.0,
  the 8 MiB workload figures,
  the 45 closes,
  the start costs and
  the merged-file readings are the crate's own records;
  none was repeated.
- Whether ripgrep has a check like GNU grep's "input file is also the output" was not read (M7).
- Whether `find` and `bfs` take the last or the smallest `-maxdepth` was not read.
- A signal arriving while `eprintln!` writes to a closed standard error:
  with `SIGPIPE` ignored by the runtime and
  `panic = "abort"` (`Cargo.toml:67-71`) the shadow would abort rather than exit;
  not read further.
- No GitHub issue or workflow was read (`gh` was not used).
- Item 3 of the brief (every sentence of the README and of each changed printed line against the code) was done selectively,
  not sentence by sentence.
  Compared:
  the lead,
  "What it does",
  "Which program runs",
  "Never starts a shadow" (the arrival bullet and its quote),
  "The
  output cap" and its three sub-sections,
  "When a start fails",
  "Version and help",
  "Exit codes",
  the `link` paragraphs about
  bytes and `PATH`.
  Not compared line by line:
  "The name a started tool shows" and "When the name cannot be right" (only against
  `start_name_directory.rs` and `vetted_program.rs` as far as the findings go),
  "What a link names",
  "After an install or an
  upgrade",
  "Use",
  "Checks",
  "Owner answers of 2026-11-10",
  and the `egrep` and `fgrep` section beyond the claim that the cap
  runs once.
- Commit attributions were taken by commit subject and by `git log -S` on a few sentences (`8254930130`,
  `198ae03689`,
  `be76d85275`,
  `1c96f2f810`,
  `8fc28fa670`);
  the others in "The earlier read,
  finding by finding" are by subject only and no
  diff of them was read.
- Side effects of reading,
  for the record:
  the web-fetch tool saved its response as
  `response.json` under `node_modules/.monochromatic/search-fetch/` in the checkout (left in place;
  it is the tool's own cache,
  not mine to remove),
  and its other saved responses sit under the Claude project folder's `tool-results/`.
  I ran `python3 -I` over those saved files and over nothing in the repository.
  The extracted tag trees and the release diff are under this scratch folder (`new/`,
  `old/`,
  `release.diff`),
  outside `keep/`.
- The `search-shadow` installed on this host (version not checked) refused one of my own commands (an `rg` with `-r` I typed by
  mistake);
  it was not used for any measurement,
  and nothing above is from it.

Finished at the stamp on the last line of this file (`date --iso-8601=seconds`).

Finished at 2026-12-01T05:10:59-05:00.

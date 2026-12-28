# When the shell tests time out after a question

## Foreground command checks, 2026-12-27T04:54:34-05:00

The owner approved the change with "OKay,
do it."
Codex implemented and checked the test driver in `5df532af7ef` and `69b161ee523`.
The shipped hooks and the time a person waits for an answer are unchanged.

[The foreground wait](../tests/common/foreground.rs#L111) records the output offset before sending input.
It waits for a new prompt marker in Bash or zsh,
or for the end of command execution in fish,
then checks the file.
A command which finishes without creating the file gets a different failure from a missing prompt.
The five-second limit covered the delayed replies in the controlled replay,
and a longer stall still timed out:
on 2026-12-27 at 07:42 five tests ended there with everything in order,
while the programs of that computer waited for the disk almost half of the time.
The limit is a minute now,
in `SHELL_RESPONSE_LIMIT` of [the test driver](../tests/common/hooks.rs).
A test goes on as soon as its answer is there,
so only one whose answer never comes takes that long.

[Sessions observing a reply](../tests/common/foreground.rs#L64) mark a test copy of the generated hook
after it saves the checker’s result and exit status.
The driver records elapsed times in memory for the input write,
terminal cleanup,
hook receipt,
prompt and file check.
The failure reports include the shell and terminal reader states and omit the submitted text.
Times describe when the driver observed each event.
Several markers may arrive in one read.

The answer loop consumes each accepted command's prompt before sending another command.
Drop and edit return to the editor,
so those cases wait for hook receipt.
Escape gets a new prompt check for the next command.
The tests that deliberately queue several commands or observe a check still running keep the file wait.

### Regression checks

With the previous driver,
the [delayed checker](../tests/hooks.rs#L268) timed out and the [early write](../tests/hooks.rs#L383)
returned just `started` before `finished` was appended.
Both failed in `81a276bcdd1` and passed after the change.
The other controls exercise [a wrong file](../tests/hooks.rs#L303),
[a blocked read with a file already present](../tests/hooks.rs#L331) and [an exited shell](../tests/hooks.rs#L362).

The initial implementation passed all 188 tests through nextest.
After the other single foreground actions moved to the same wait,
all 52 tests in the `hooks` target passed with Bash,
zsh and fish installed.
Clippy and the Rust formatting check passed.

## Diagnosis, 2026-12-27T04:30:37-05:00

The tests can report a missing command after the program has already chosen the right answer.
A delay before that answer reaches the shell reproduced all the failures.
The original run recorded neither that handoff nor what would have happened after the deadlines.
A delay there is a candidate explanation for that run.

The owner asked to "Dig deeper."
Codex investigated in a disposable worktree.
At the time of diagnosis the experiments were confined to that worktree.

### Where each test stopped

Line numbers in the original failures refer to the code at `2b4f08b21bc`.
The links point to the updated tests.

The original Pants run started on 2026-12-27T03:42:36-05:00.
Its run tracker log for `//package/before-enter/cli:test` holds nextest run `29f9d8ff-04d3-4aa8-b915-a49bd82d2ffd`.
Of 183 tests,
73 passed and 4 failed before cancellation left 106 unrun.
The rerun at 03:45:16 passed all 183 with the same source.

- [Typeahead in Bash](../tests/hooks.rs#L1493) showed "what you typed before this question was thrown away".
  That message concerns the deliberately queued keys.
  The test then sent a fresh Enter and timed out waiting for `changed` at line 1398.
- [The zsh option test](../tests/hooks.rs#L1142) showed the hold under `setopt posixidentifiers`.
  The test answered Enter and timed out waiting for `held` at line 1052.
- [Pasted commands in zsh](../tests/hooks.rs#L1115) showed the expected multiline replacement.
  The test answered Enter and timed out waiting for `last` at line 1019.
- [The answer loop in Bash](../tests/hooks.rs#L1353) reached the Escape case.
  Its last visible text was `P> P> touch next`.
  The next command had reached the line editor.
  The assertion at line 1324 checked the file `next` from that new command.
  It failed before checking what happened to the held command.

[The test driver](../tests/common/hooks.rs#L1131) waits for the question's last row before sending an answer.
[The program](../src/answering_the_shell_and_the_person/asking_on_the_terminal.rs#L485)
discards early input before it draws that row.
A rejected key could redraw the question.
There was no such extra redraw in the failing exchanges.
The log omits terminal control sequences,
so the visible text alone cannot show when the program cleared the question.

[The Bash hook](../src/answering_the_shell_and_the_person/hook_for_bash.bash#L85)
and [the zsh hook](../src/answering_the_shell_and_the_person/hook_for_zsh.zsh#L46)
both wait for the result of `before-enter check` before submitting the line.
[The file wait](../tests/common/hooks.rs#L1081) checks existence before checking the deadline.
The [prompt marker change](../tests/common/hooks.rs#L899) in `652b4095872` covers `type_line`.
It left the file waits and the 250 ms quiet period after an answer unchanged.

### Controlled replay

The replay used `2ea572c6614`.
`git diff 2b4f08b21bc..2ea572c6614 -- package/before-enter/cli` showed only the manifest,
lockfile and README changed since the failing build.
For the command `pants --no-pantsd export-codegen //package/before-enter/cli:test`,
the disposable target passed `--test hooks --no-fail-fast --success-output final` to `cargo nextest run --release`
and used `--filterset` to select these exact names at normal concurrency.

- `keys_typed_ahead_answer_nothing`
- `options_of_zsh_do_not_switch_a_hold_off`
- `every_line_of_a_pasted_command_is_checked`
- `each_answer_does_what_it_says`

The unmodified cases passed.
For the instrumented replay the driver marked the test's private home before the relevant key.
[The check process](../src/answering_the_shell_and_the_person/running_the_command_line.rs#L595)
recorded its first `run` reply after the mark,
immediately before printing it.
For Escape this skipped the `drop` reply and selected the subsequent `touch next` check.
The driver recorded the original verdict and continued watching for one more timeout interval,
without sending more input.

Delaying that reply by 4.111252 seconds reproduced the same failing assertions in nextest run
`1f295e14-be05-450f-ba32-285449536cf8`.
At each deadline the shell was still running and the correct reply was recorded.
Times start when the driver entered the file wait.

- `held` timed out at 3.012 s and appeared at 3.978 s.
- `changed` timed out at 3.011 s and appeared at 3.872 s.
- `last` timed out at 3.010 s and appeared at 3.960 s.
- `next` timed out at 3.016 s and appeared at 4.169 s.

The instrumented control without the delay passed all four.
Putting the same delay in the observing thread alone also passed all four.
The files already existed when the observer resumed.

In a separate experiment the driver saved the output offset before the relevant input,
waited for a fresh `PROMPT_READY` marker within the five seconds the driver already allows for a question,
and checked the file at that point.
The delayed programs passed all four tests.
Replacing the selected command with the shell no-op `:` produced a marker but no file,
and all four failed.
The marker distinguishes an unfinished command from a completed command with the wrong effect.
The longer deadline also matters.
A marker alone cannot rescue a reply that arrives after the deadline.

### Evidence for a concurrent delay

The injected duration is the gap between adjacent system journal entries
at 03:44:05.366145 and 03:44:09.477397 local time on 2026-12-27.
Journal silence does not measure a pause in the shell.
Independent evidence comes from the once-per-minute `ivpn-ipv6-rule-repair.service`.
Its work reported the same "nothing to do" outcome at 03:43,
03:44 and 03:45.
The respective service durations from systemd's `_SOURCE_REALTIME_TIMESTAMP` were 66.350 ms,
4,276.893 ms and 74.834 ms.
The middle interval ran from 03:44:05.366130 to 03:44:09.643023.

The original file-wait failures occupied finish positions 63,
65,
66 and 67.
The intervening notification test took 13.303 s.
Pants recorded completion at 03:44:29.14 and nextest reported 32.839 s overall.
That puts the group near the slow service invocation.
Nextest printed durations and order,
not the individual start and end timestamps needed to pin the overlap down.

The `zram-idle-writeback.service` run overlapped the slow service invocation.
That alone cannot identify a cause.
Of 71 completed repair runs from 03:13 to 04:25,
the two longest took 9.738 s and 8.678 s and overlapped no writeback run.
Another writeback lasted 19.272 s while the overlapping repair took 50.564 ms.
A replay started on the 04:24 writeback notification missed the event:
writeback ended at 04:24:14.324 and Pants started its test task at 04:24:16.20.

The 03:50 `atop` sample retained 52,851 exited tasks.
Their latest start was 03:42:13,
before the suite began.
The kernel also logged six refused core dumps for `before-enter` in each of the failing and passing runs.
[The process-death test](../tests/hooks.rs#L1602) deliberately signals its stand-ins.
There is no process record linking a crash or a particular resource stall to one of the failing checks.

### What would settle the original ambiguity

Record monotonic times for the answer write,
terminal cleanup,
the hook receiving its result,
the next prompt marker and file detection.
Report whether the shell exited and whether the terminal reader disconnected.
Keep the trace in the disposable test home and print only event names and elapsed times on failure.
No user's command line needs to be recorded.

# guardrail

PreToolUse hook that guards Agent,
Bash,
PowerShell,
and file-editing tool calls with these checks:
poll blocking,
resume polling prevention,
`bun test` blocking,
process-name wait loop blocking,
mutating real-Git path blocking,
literal-deletion-path blocking,
and (for Bash) here-document blocking.
It also [notes heavy work on a loaded computer](#a-note-before-heavy-work-on-a-loaded-computer),
and refuses nothing for that.

## PowerShell tool

Claude Code's built-in `PowerShell` tool is named exactly `PowerShell`
([tools reference](https://code.claude.com/docs/en/tools-reference#powershell-tool)).
Its `PreToolUse` input carries the same fields as `Bash`
([hooks reference](https://code.claude.com/docs/en/hooks#pretooluse)):
`command` (the PowerShell command string),
`description`,
`timeout`,
and `run_in_background`.
The `PowerShellToolInput` type in `@monochromatic-dev/claude-code-plugin-hook-type` mirrors that shape.

Claude Code enables the tool on Linux,
macOS and WSL when `CLAUDE_CODE_USE_POWERSHELL_TOOL=1` is set in settings,
and then requires PowerShell 7 or newer (`pwsh` on `PATH`).
On Windows it detects PowerShell 7 or newer (`pwsh.exe`) automatically,
falling back to Windows PowerShell 5.1 when no 7 or newer is found
([tools reference](https://code.claude.com/docs/en/tools-reference),
[settings](https://code.claude.com/docs/en/settings)).
These guards cover PowerShell 7 or newer only.
The installed Claude Code 2.1.358 (`claude --version`) documents the same tool name and fields.

The plugin manifest for `guardrail` has no tool matcher,
so the hook already receives every `PowerShell` call,
and the handler now runs the checks that make sense for PowerShell 7:

- Bun test runner ban:
  `bun test` calls are refused,
  including through `&` and literal nested `pwsh -Command` scripts.
- Process-name wait loops:
  `pgrep` or `pidof` inside a PowerShell `while`,
  `do`,
  `for` or `foreach` loop is refused.
- Real-Git mutations:
  a mutating Git subcommand through a literal real-Git path
  (`& '/usr/bin/git' commit`,
  `C:\Git\bin\git.exe commit`) or after an `$env:PATH` assignment naming the real-Git folder is refused.
  Read-only Git subcommands and the wrapper `git` word stay allowed.
- Literal deletion paths:
  `Remove-Item` and its aliases (`rm`,
  `del`,
  `rd`,
  `ri`,
  `erase`),
  plus POSIX `rm`,
  `rmdir`,
  `unlink`,
  `shred` and `find -delete`,
  are refused when a target is a variable or subexpression,
  is supplied by a pipeline,
  or collapses to `/`,
  a drive root,
  the home folder,
  a top-level folder,
  a doubled separator,
  or a segment named `undefined` or `null`.
  Single-quoted paths such as `'$target'`,
  literal paths,
  globs and `~` stay allowed.
  A `.ps1` script file that the command runs (`./clean.ps1`,
  `. ./clean.ps1`,
  `pwsh -File clean.ps1`) is read and checked the same way.
- Here-strings,
  not here-documents:
  PowerShell has no here-document syntax;
  its here-strings (`@'...'@` and `@"..."@`) are string literals and stay allowed.
  The Bash here-document check does not run for PowerShell.
- Unread PowerShell syntax:
  when the PowerShell reader cannot follow a construct
  (an unterminated quote or here-string,
  a computed command name such as `& $command`,
  or an unsupported construct),
  the call is allowed with an `additionalContext` sentence for the agent naming what could not be read.

The checks do not run for Windows PowerShell 5.1 syntax,
and the file-editing tools' script checks still recognize Bash shell scripts only;
a `.ps1` file written or edited through `Write` or `Edit` is not judged by them.

## Problem

Claude sometimes polls background agents via `resume` calls instead of waiting
for automatic completion notifications,
which wastes context tokens on repeated error messages.
Separately,
`bun test` misreports under this repo's custom `@monochromatic-dev/test-harness-core` harness:
the harness runs tests as a side effect of module import,
so `bun test <file>` prints `PASS` lines and then
reports `0 pass / 0 fail` (bun's runner finds no `bun:test` registrations),
which looks like a broken run when every test passed.

General-purpose Agent calls are no longer blocked here.
The ban was lifted once the Claude Code UI let a human observe and message subagent sessions directly;
see `doc/decision/general-purpose-subagent-ban.md`.

A session that polls spends a full model turn on a question it already asked,
and every one of those turns starts every hook of every plugin.
On 2026-12-02 four sessions polled this way while one hook read a large log at every event,
and the machine's memory filled
(`doc/troubleshooting/claude-code-cost-dismissal-hook-read-its-whole-log-and-filled-host-memory.md`).
So a call that repeats its thread's previous call with nothing written between the two is denied,
and the section below says what counts as nothing.

## Solution

If the hook process meets its 45,000 ms runtime bound before its judgement finishes,
it returns a `PreToolUse` refusal naming that bound and telling the caller to run the call again,
so a call never runs unjudged (`DEFAULT_HOOK_DEADLINE_MS` in `package/claude-code-plugin/source/src/runtime/handler-runtime.ts`).
Because this entry passes `deadlineAnswer`,
the hook runtime also writes a claim about the run in the background while the handler works,
naming that bound (`package/claude-code-plugin/source/src/runtime/hook-run-claim.ts`),
and the watcher `package/claude-cpu-cap/daemon` leaves the run alone until its bound is over plus one watcher interval;
a run of it still standing past its bound is ended by the watcher with a line saying a call went through unjudged by it.

The handler implements denial responses for these cases:

1. Poll blocking:
    when a tool call names the same tool with the same whole input as the previous call of its thread,
   and the transcript gained no entry between the two,
   it is denied with a message beginning `poll blocked`
   whose remedies hold in a plain session,
   a Code Mode session,
   and a subagent,
   and which names no way to make the same call pass.
   "What an entry is" below is a list rather than a rule about what is not one,
   so a row kind the harness adds later cannot switch the block off without a word.
   See "Polls and the rows that belong to a call".

2. Resume blocking:
    when an Agent call includes a `resume` parameter,
   it is denied with a message explaining that background agents notify automatically.

3. `bun test` blocking:
    when a Bash or PowerShell call invokes `bun test`,
    it is denied with a message directing the caller to `pants --no-pantsd export-codegen //package/<path>:test.unit`
   (or `node <file>` for ad-hoc single-file runs).

4. Process-name wait loop blocking:
   when a Bash or PowerShell call runs `pgrep` or `pidof` inside a loop
   (`while` or `until` in Bash;
   `while`,
   `do`,
   `for` or `foreach` in PowerShell),
   including inside a `bash -c` script string,
   it is denied with a message explaining the self-match and pointing at PID-based waits
   (`timeout 600 tail --pid=<pid> --follow /dev/null`,
   or `systemd-run --user --wait`).
   Straight-line `pgrep` calls and `kill -0 "$pid"` loops stay allowed.
   `ps | grep` loops are not detected.

5. Mutating real-Git path blocking:
    when a Bash or PowerShell call runs a mutating Git subcommand outside the repository's `git` wrapper
   (as in `/usr/bin/git commit`,
   `PATH=/usr/bin:$PATH git commit`,
   `command -p git commit`,
   `env -i git commit`,
   `env -u PATH git commit`,
   `& '/usr/bin/git' commit`,
   or `$env:PATH = '<real-Git-folder>'; git commit`),
   it is denied with a message naming `git -C <repository-root> <subcommand>` instead.
   The repository's `git` on PATH is a wrapper that applies commit-time policies
   and pushes after a commit;
   each of those forms starts the real binary and skips all of them.

6. Literal deletion path blocking:
    when a Bash or PowerShell call would run a deletion whose target is written through a variable,
   a substitution,
   or an arithmetic expression,
   or whose target collapsed to a broader path,
   it is denied with a message naming the command,
   the offending word,
   and the check that fired,
   and that says to write each path literally in a single deletion command.
   In PowerShell the deletion programs are `Remove-Item` and its aliases plus `rm`,
    `rmdir`,
    `unlink`,
    `shred` and `find -delete`.
   A `Write`,
   `Edit`,
   or `MultiEdit` call is denied when the file it would leave on disk holds such a deletion the file does not hold now.

7. Here-document blocking (Bash only):
    when a Bash call holds a here-document (`<<WORD`),
   also inside `$(...)`,
   a process substitution or a `bash -c '...'` string,
   and also in a command the parser rejects,
   it is denied with a message that says to write the text with the file-writing tool and name the file.
   A here-string (`<<<`),
   a bit shift and a quoted `<<` stay allowed.
   A `Write`,
   `Edit` or `MultiEdit` call is denied when it would give a shell script its first here-document.
   Editing a script that already holds one stays allowed,
   and so does running it.
   The reason is in `doc/decision/no-here-documents-in-agent-shells.md`.

## Polls and the rows that belong to a call

The owner asked for this on 2026-12-02:
"Also make our Claude Code block an identical command called within no other events of another saying "poll blocked"."
Two answers of the same evening decide it
([the record][the-poll-record]):
the block covers every tool,
and any entry at all between the two calls lets the second one through,
which includes the assistant's own text.
A third answer,
recorded the same evening,
decides what is not an entry:
the rows a tool call leaves by itself belong to that call.

### What is part of a call

Two calls meet at this check:
the one the thread made before this one,
whose `tool_use_id` the record holds,
and the call being judged,
whose `tool_use_id` the hook input holds.
Both calls' own rows are no entry.

A call's own rows are the three the owner named,
and a survey of this machine's transcripts on 2026-12-02 found no others that belong to it:

- its own call,
  the `tool_use` row carrying its `tool_use_id`,
- its own result,
  the `tool_result` row naming that id,
  real or virtual as a Code Mode script's nested calls write them,
- the records of the hooks that ran for it,
  an `attachment` whose `hookEvent` is `PreToolUse` or `PostToolUse`
  and whose `toolUseID` is that id.

The harness also writes one row per model request,
`api-request`,
`api-request-shape` and `api-request-blob`.
The first two hold request parameters and digests and no message at all,
and the request they record is the one that carried this call,
so they are read as part of the call.
Without that,
an ordinary repeat would never be denied:
of 420 pairs of identical consecutive calls in this machine's 46 transcripts of that day,
255 had such a row between them,
205 of them with nothing else but the first call's own rows.
An `api-request-blob` row holds one message,
so it is read as part of the call only when every block in it is that call or its result;
one carrying the assistant's text or its thinking is an entry like any other.

A record of a hook that names no call,
which is what an asynchronous hook writes,
is the call's own when its event is `PreToolUse` or `PostToolUse` and its tool is the call's tool.

### The two calls, and the order the harness writes them in

Which order the harness writes a call's own assistant message in decides where that call's own rows lie in the bytes added
between two calls' hooks,
and the added bytes themselves say it.

In the live order,
measured on 2026-12-03 in a session of Claude Code 2.1.335,
the hook read the transcript before the assistant's own message reached it,
so the added bytes begin with the first call's own message,
and every row standing before that call's own `tool_use` row belongs to that message and is no entry:
a thought written before the call,
or a sentence,
never lets the repeat through.
The measurements,
including the bytes added at the first sample,
are in [What was measured](../../../doc/troubleshooting/claude-code-pretooluse-hook-reads-the-transcript-before-the-calls-own-message.md#what-was-measured).

A harness that wrote the message before the hook read leaves that row behind the added bytes instead,
and then every added row is judged by its kind.
The row of the call being judged tells the two apart:
it stands in the added bytes exactly when the harness wrote this call's message before this call's hook read.
In either order this call's own row is no entry,
so the same transcript answers the same way whichever order the harness uses,
and what stands after the previous call's own row is read by "What an entry is" below.

### The limit: a sentence in the same message as the repeated call

In the order a live session writes,
the assistant's own message is not in the transcript when the hook reads it,
so a sentence or a thought written in the same message as the repeated call cannot be seen,
and the check denies that call.
The project's owner decided this case on 2026-12-03 through the question tool,
in the words "Deny it,
state the limit (Recommended)",
and the answer is kept in [the owner's answers of 2026-11-29][the-limit-decision]:
the block denies that call,
and this page states the limit.
The check waits for nothing and reads the transcript no second time.
The denial's own words say the transcript may lag behind what happened,
and they name no way to make the same call pass.

### When the check cannot place the previous call's row

That row stands in the added bytes in one order and behind them in the other,
and this call's own row in the same bytes proves which.
The check cannot look behind the added bytes to prove it,
because that scan has no bound.
When neither row stands in the added bytes it writes one line on standard error,
never on standard output,
and judges every added row by its kind.
That reading is the safe one:
no row is taken for the previous call's message,
no row is invented as an entry,
a row that is an entry still lets the call through,
and bytes that hold only the harness's bookkeeping still deny it.
Bytes added between two calls that hold no row at all are the ordinary state of a transcript that did not grow,
which is judged as nothing between the two calls and writes no line.

### What an entry is

The check names what an entry is and reads every other row as part of the harness's own bookkeeping.
It asks the question this way round because the other way round,
"a row is an entry unless it is known to be part of the call",
lets one new harness row kind switch the block off for every call of a session,
and it does so with no word of its own.

These rows are entries,
and any one of them lets the second call through:

- a message of a person,
  which is a `user` row whose blocks are not just one of the two calls' results,
- a task notification,
- a queued command,
  whether the `queue-operation` row that queues it or the `queued_command` attachment that delivers it,
- a sentence or a thinking block of the assistant,
  which is an `assistant` row whose blocks are not all the two calls or their results,
- another tool call or its result,
  in a `user`,
  `assistant` or `api-request-blob` row,
- a record of a hook that ran for anything but the two calls' own `PreToolUse` and `PostToolUse`,
  which includes a `Stop` hook's record,
  a hook record naming another call,
  and a `stop_hook_summary` row,
- a `system` row whose subtype records something that happened:
  `compact_boundary`,
  `informational`,
  `local_command`,
  `permission_retry`,
  `scheduled_task_fire`.

Every other row kind the harness writes is no entry,
because it holds no message and is part of the harness's own bookkeeping:
`ai-title`,
`atis-latch`,
`cost-state`,
`data-flow-records`,
`data-flow-incomplete`,
`derived-from`,
`file-history-delta`,
`file-history-snapshot`,
`last-prompt`,
`mode`,
`permission-mode`,
`repl-mode`,
`session-owner`,
`tools-used`,
and the `attachment` and `system` rows whose kinds are listed in `guardrail-poll-row-kinds.ts`.
A survey of this project's transcripts of 2026-12-03,
16 files and 1,545,638 rows,
read by a script that printed kinds,
keys and counts and never a message's text,
found every one of those kinds and no other.
Under this reading,
6,501 of the 6,920 identical consecutive calls in those transcripts have nothing but the first call's own rows between them,
so they are denied.

Two calls made at the same moment in one assistant message are allowed when the row that carries them names a call
besides the two,
which is an entry;
two identical calls in one row are denied,
because that row then names the two calls and nothing between them.
A `Bash` call that differs only in its `description` is another call as well,
because this block names a call by its tool and its whole input,
and the description is part of that input.

### A row kind the check has never seen

A row whose kind is in none of those lists is no entry either,
and the check writes one warning line naming the kind to standard error,
never to standard output,
which carries the hook's answer and nothing else.
A kind is warned about once in a record's life,
so a session that writes such a row at every turn does not fill its log with the same line:
the record keeps the kinds it has warned about.

A person then classifies that kind in `guardrail-poll-row-kinds.ts`,
by adding it to the entries or to the bookkeeping.
That choice belongs to the coordinating session,
open to the project owner's veto.
Two failures were weighed against each other:
a guard that stops guarding without a word is the worse one,
and a wrong denial costs the caller one changed step and says so.

### Where the records live, and when they go

Between two calls nested in one Code Mode script the transcript does not change at all,
so the check cannot read the transcript's end alone.
It keeps one small record per thread,
184 bytes for a call whose `tool_use_id` has the shape a live session writes,
in `~/.local/state/monochromatic/guardrail-poll/`:
a digest of the previous call's tool and whole input,
its `tool_use_id`,
the transcript's size when its hook ran,
the row kinds it has already warned about,
which make the record longer by the kind's own name,
and the answer the check gave for that call.
The file name is a digest of the session id and the subagent id,
so no id can carry a path.
Each write replaces the whole file by an atomic rename.
A subagent has a record of its own and is judged on its own transcript,
`<dir of transcript_path>/<session_id>/subagents/agent-<agent_id>.jsonl`.

A hook input whose `tool_use_id` is the record's own is answered from the record with the answer it gave for that call,
and the record is left as it is,
so a harness that runs the hook twice for one call is answered the same way twice
and what the next call is judged against does not move.
A record written before the answer was kept holds none,
and its call is judged again,
as it was before.

Only the bytes added since the previous call are read,
never more than 262,144,
which is the next power of two above the largest gap the two measurements of that day saw between a call's own rows:
177,291 bytes over 6,049 pairs in a five-transcript sample,
and 30,369 bytes over 257 pairs in a 46-transcript sample.
A transcript that shrank,
or one that grew past that bound,
lets the call through.

A record untouched for 24 hours is treated as absent and removed when a thread writes its first record.
That age is what the folder costs:
50 threads were written to in the day before 2026-12-02T23:28:19-05:00,
which is about 9 KB of records at 184 bytes each,
and an older record would only be read to judge a thread that has been quiet for a day.

### What lets a call through, by design

- A transcript the hook cannot read:
  the call goes through with one line on standard error.
- A transcript whose added bytes are not JSON,
  which happens when the previous call's hook read the size in the middle of a write:
  the call goes through.
- A call denied for any reason is still recorded,
  so the identical call after it is denied too.

The sharp edge is the harness's own timing,
which Claude Code's hooks reference states in one line:
"The transcript file is written asynchronously and may lag the in-memory conversation".
A call that did follow something new can therefore be denied once,
and the denial says that it saw that lag,
not a call to repeat;
it names no way to make the same call pass.

[the-poll-record]: ../../../doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md#two-answers-of-2026-12-02-on-the-guardrails-block-of-polls-recorded-at-2026-12-02t222242-0500
[the-limit-decision]: ../../../doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md#the-block-of-polls-denies-a-repeated-call-that-follows-only-a-sentence-or-thought-in-its-own-message-read-at-2026-12-03t222110-0500

## Literal deletion paths

The hook refuses deletion commands whose paths are not written out,
such as one with `$HOME` or `${DIR}` in it
(`rm`,
`rmdir`,
`unlink`,
`shred` and `find -delete`),
plus every target that collapsed to a broader path than it looks like,
with globs and `~` left allowed.
The shared analyzer's [Literal deletion path guard](../../agent-harness-shared/shell-command-analyzer/README.md#literal-deletion-path-guard)
gives the reason a computed path can widen and lists every form it reads and every form it does not;
the owner's decision is in [`doc/decision/literal-rm-guard-in-claude-code-and-pi.md`][the-record].
The check lives in `@monochromatic-dev/agent-harness-shared-shell-command-analyzer`
as `findLiteralRmPaths`,
`findLiteralRmPathsInCommand`,
and `literalRmPathFindingsAddedToScriptFile`,
beside `invokesBunTest`.

### The surfaces this hook refuses

- Bash:
   a command that runs such a deletion with `rm`,
   `rmdir`,
   `unlink` or `shred`,
   including one behind a program wrapper (`sudo`,
   `env`,
   `timeout`,
   `systemd-run`,
   `flock`,
   `nice`,
   `command`,
   `xargs`),
   one written in a here-document body,
   one inside a `bash -c` string or an `eval` or `ssh` command line,
   one inside a function body,
   one that `find -exec` runs,
   one `find -delete` asks for whatever its starting points spell,
   one whose target is `/`,
   the home folder itself,
   a top-level folder,
   a path holding `//`,
   or a path with a segment `undefined` or `null`,
   and one inside a script file the command hands a shell
   (`bash deploy.sh`,
   `source env.sh`,
   or `./cleanup` with a shell shebang),
   read from disk relative to the call's working directory.
- PowerShell:
   a command that runs such a deletion with `Remove-Item`
   or its `rm`,
   `del`,
   `rd`,
   `ri` and `erase` aliases,
   or with `rm`,
   `rmdir`,
   `unlink`,
   `shred` or `find -delete`,
   one whose target another command supplies through a pipeline,
   one whose target is a variable or subexpression,
   or whose target collapsed to `/`,
   a drive root,
   the home folder,
   a top-level folder,
   a path holding `//`,
   or a segment named `undefined` or `null`,
   and one inside a `.ps1` script file the command runs
   (`./clean.ps1`,
   `. ./clean.ps1`,
   or `pwsh -File clean.ps1`),
   read from disk relative to the call's working directory.
- Write:
   a write of a shell script,
   judged by the text it leaves.
   A script is recognized by `.sh`,
   `.bash`,
   `.zsh`,
   `.ksh`,
   `.dash`,
   or `.bats`,
   or by a first line that asks for a shell.
   The same family and the same collapsed targets are refused there.
- **Edit** and **MultiEdit**:
   an edit of a shell script,
   judged by the text the call would leave on disk rather than by its new text,
   so two edits cannot split one violation between them.
   Only a violation the file does not already hold is refused,
   so an edit that repairs an old script is never blocked.
- Code mode:
   covered by the three surfaces above rather than by a check of its own.
   A code-mode script's nested calls arrive as ordinary tool calls with their own `tool_name` and `tool_input`,
   so a nested `Bash` or `Write` is refused exactly like one the model issued,
   and the script receives the rejection.
   The REPL call itself fires no PreToolUse event,
   so a command the script builds in JavaScript is not read here.

### What stays undetected on this surface

A deletion whose program word is computed (`"$RM" -rf x`) is not read,
because no known program stands in the command text.

A command a code-mode script assembles in JavaScript is not read:
`cmd = 'rm -rf ' + d` inside a REPL script reaches this hook only as the nested
`Bash` call whose `command` is the assembled text,
and that call is refused when the assembled text still holds the unreadable path
and allowed when it does not.
Deletions an interpreter performs (`python3 -c`,
`node -e`) are not read at all.
The shared analyzer README lists the rest.

### Globs and the home-folder tilde stay allowed

Globs and `~` stay allowed,
so `rm -rf build/*` and `rm -rf ~/temp/scratch` are not refused here,
although an empty `HOME` turns `~/x` into `/x`.
The owner's answers are under [Globs][globs] and [The home-folder tilde][tilde] in the record.

[the-record]: ../../../doc/decision/literal-rm-guard-in-claude-code-and-pi.md
[globs]: ../../../doc/decision/literal-rm-guard-in-claude-code-and-pi.md#globs
[tilde]: ../../../doc/decision/literal-rm-guard-in-claude-code-and-pi.md#the-home-folder-tilde

## Mutating real-Git paths

The check lives in `@monochromatic-dev/agent-harness-shared-shell-command-analyzer`
as `invokesMutatingGitThroughRealGitPath`,
beside `invokesBunTest`,
and it reads the executable name from `@monochromatic-dev/git-executable-core` rather than spelling a path.
Covered spellings include a quoted path,
`env X=1 /usr/bin/git commit`,
`sudo /usr/bin/git reset`,
`cd x && /usr/bin/git add .`,
`bash -c '/usr/bin/git commit'`,
a function body,
Git global options in front of the subcommand,
a `PATH` assignment on the same command line or in an earlier statement,
an attached or separated `env -S` payload,
and the default search path forms `command -p`,
`env -i` and `env -u PATH`.
Program wrappers in front of the command are read through,
including `systemd-run --user --scope -- /usr/bin/git commit`,
`find . -exec /usr/bin/git commit {} \;`,
`flock`,
`watch`,
`eval`,
`busybox sh -c`,
`taskset`,
`chrt`,
and `ssh build-host /usr/bin/git commit`.
Only a word carrying a path separator matches,
so `/usr/share/doc/git/RelNotes` and `/usr/bin/gitk` stay allowed,
and so does the PATH wrapper,
including `git -C <root> commit`.
Read-only subcommands (`for-each-ref`,
`rev-parse`,
`log`,
`show`,
`status`,
`ls-remote`,
`diff`,
`cat-file`,
`ls-files`,
`merge-base` and the rest of the read set)
stay allowed through the same absolute path and under any of those search-path forms.
A subcommand this analyzer has never seen counts as mutating.

A Git path known only at run time stays undetected:
`bash -c "$CMD commit"` and `G=/usr/bin/git; $G commit` are not refused,
because the check reads command text and runs no shell evaluator.
The shared analyzer README lists every undetected form.

The handler is asynchronous because the check resolves the real Git executable;
the hook runtime awaits every handler.
When resolution fails,
the check reports nothing and logs at debug level,
so a host without a resolvable Git does not fail every Bash call.

## Process-name wait loops

The Bash tool runs each command inside a wrapper shell whose command line contains the command text.
`pgrep --full <pattern>` therefore matches that wrapper,
and a loop waiting for the pattern to disappear never exits.
Measured on 2026-10-19:
`bash -c 'pgrep --list-full --full <unique-string>'` listed both the wrapper shell and the inner `bash -c`.
The check was verified through the live Claude Code host,
which denied a bounded probe loop.

## Resume blocking status

On 2026-10-15,
the user reported that resume blocking does not appear to work in Claude Code.
This is a user-observed discrepancy,
not a reproduced failure or an established explanation of the host's behavior.
The handler still returns a denial for an Agent input containing a string `resume` field.
That source behavior alone does not prove Claude Code invokes the hook or enforces its response.

The user wants resumes allowed but deferred removal of the existing check.
Their concern is that Claude Code's non-open-source implementation makes unproven changes undesirable.
Keep the check unchanged until host-level evidence supports a change.
No such runtime verification was performed for this observation.

Follow the [Claude Code upstream bugs policy](../../../.out-of-scope/claude-code-upstream-bugs.md):
do not file or track upstream Claude Code bugs as GitHub issues,
or develop elaborate local workarounds for upstream defects.
This observation does not establish an upstream defect.
Document the uncertainty without treating it as a request for investigation or a speculative workaround.

## A note before heavy work on a loaded computer

A `Bash` or `PowerShell` call that starts heavy work while the computer is loaded runs as asked,
and the hook answers it with `additionalContext` and no permission decision.
Claude Code puts that text beside the result of the call.
It says what is how busy and gives a command for this very work.
A call the guards refuse,
a subagent start,
a read and an edit never get it.

Which commands are heavy,
what counts as loaded and what the note does not see are written in the
[Pi guardrail's README](../../pi-plugin/guardrail/README.md#a-note-before-heavy-work-on-a-loaded-computer),
whose code this hook uses.
The handler is composed in `src/guardrail-with-heavy-work-note.ts`.
A computer that cannot be read means no note,
never a refused call.

## Setup

The `ccgr` bin name resolves only after a workspace install links the package bin;
a marketplace install instead runs the committed `bundle/node/index.mjs` through the plugin manifest.

Add to `.claude/settings.json`:

```jsonc
{
  "hooks": {
    "PreToolUse": [
      {
        "hooks": [{ "type": "command", "command": "ccgr" }],
      },
    ],
  },
}
```

## Binary

`ccgr`:
Claude Code GuardRail

## Maintenance

### Rebuilding the bundle

`bundle/node/index.mjs` is tracked because Claude Code's marketplace install runs it with no build step.
Rebuild it with `pants --no-pantsd export-codegen //package/claude-code-plugin/guardrail:build`,
never a raw bundler.
`git diff` on the bundle is a line diff over minified lines that are tens of kilobytes each,
so a rebuild that changes six lines can print a patch of hundreds of kilobytes.
Compare token by token instead:
split both files after `;`,
`{` and `}`,
then run `diff` on the split copies.
The rebuild on 2026-11-07 changed 6 lines (+604 bytes),
all attributable to sources.

The bundle inlines more than this repository's sources.
It carries the `unbash` parser,
so a catalog bump of `unbash` changes the bundle with no source commit in `package/`.
It also inlines `@monochromatic-dev/caught-value-core` from its gitignored `dist/final/neutral/index.mjs`,
because `@monochromatic-dev/logger-core` imports that package by its root export,
not its `/ts` subpath.
A fresh clone must build `//package/caught-value/core` before this bundle can be rebuilt faithfully.

Attributing drift:
list the sources with a transitive import walk from `src/index.ts`,
run `git log <last bundle commit>..main -- <those files> pnpm-lock.yaml pnpm-workspace.yaml`,
and diff the `unbash` package versions between the lock at the bundle's last commit and now.
A `git log` over this repository's sources alone misses dependency bumps.

### Why the bundle drifted

Nothing in the commit path builds it.
The bundle changes only when someone remembers to rebuild:
the last three bundle commits are `689c6e624d` (shipped with a source change),
`3597fe2748` (a sweep onto a dependency change) and `d2e83c095e` (a sweep onto a logging change).
Source commits that landed in between left the bundle behind:
`2619ea3af7` for the refusal text,
and the `unbash` bumps in `581190711e` and `d48e67b24e`.
Their effects stayed out of every session until this rebuild.
`file-enforcer check --outputs committed` is the check this repository has that committed outputs match their sources
(a search of the BUILD targets,
the workflows and the file-enforcer rules found no other),
and CI runs it in `.github/workflows/advisory-core.yml`;
Note 2026-12-06T15:40:00-05:00:
that workflow was deleted this day,
and the check is the `committed-file-drift` check of `.github/workflows/push-checks.yml`,
which renders the same outputs with the same command;
its rule kinds (concat,
mirror,
mode-only,
toml-keys and the like) have none that runs a bundler,
so the bundles are outside it.
`doc/decision/dist-in-git.md` accepted the "forgot to rebuild" risk
and names stale committed output as a condition to revisit.
This README does not edit that record.

### Proposal: check that the bundle matches its sources

Implemented by the `plugin-bundles` push check on 2026-12-16;
the owner chose the check after push in the decision of 2026-12-16T09:20:34-05:00
(`doc/decision/owner-answers-of-2026-12-15-the-backup-client-dead-issues-the-documentation-pass-the-watcher-fix-and-a-cpu-sign.md`,
section "A check after each push compares each plugin bundle with its source"),
and the check is described in `package/monorepo-task/core-exec/README.md`,
"The committed plugin bundle check".
The options below are the record of the choice.
Every option needs the same two preconditions,
and both hold today:
the rolldown output is byte-for-byte deterministic
(a second build after the 2026-11-07 commit left `git status` clean),
and the `caught-value-core` `dist` exists before the build.

Option A,
a cluster Pants target plus a CI step:
a task in `package/claude-code-plugin` builds every bundle into a scratch directory
and compares each file with its tracked copy.
CI runs it in `.github/workflows/advisory-core.yml` after `prepare:pnpm`,
next to the file-enforcer drift steps.
Note 2026-12-06T15:40:00-05:00:
that workflow was deleted this day,
and the same order holds in `.github/workflows/push-checks.yml`,
whose quick job runs `pants --no-pantsd export-codegen //:prepare.pnpm`,
then the `local-file-drift` and `pnpr-config-drift` checks;
the bundle comparison this paragraph proposes still has no CI step.
Pros:
it covers all plugin bundles at once
(`bash-output-filter` and `terminal-title` inline `unbash` too and had drifted the same way until their
2026-11-07 rebuilds),
it needs no new tool,
and it fails on the change that causes the drift.
Cons:
it reports drift after the push,
not at commit time,
and it must build into scratch so the tracked file is not rewritten.

Option B,
a file-enforcer rule kind that runs a command and compares its output:
Pros:
it reuses the existing `check` and `write` pair,
so `pants --no-pantsd export-codegen //:sync.files` would repair the bundles too.
Cons:
it makes a file-enforcer rewrite carry a build toolchain,
widens a tool that today renders text and TOML only,
and makes every `sync:files` run pay for bundling.

Option C,
a `monochromatic-git-policy-cli` guard at commit time
that refuses a commit touching bundle inputs while the bundle is stale:
Pros:
it stops the drift before it enters history.
Cons:
the input set includes the lock and the catalog,
so many commits would trigger a build,
and it adds that build to the commit path.

Ranking:
A > B > C.
A beats B because it needs no new rule kind and keeps bundling out of the file renderer.
B beats C because it checks in CI and by one local command instead of adding a bundle build to the commit path.

From lines 39162 to 39174 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

Old against new bundle on 3000 commands sampled evenly from 386294 distinct Bash commands in 1725 local transcripts
(owner:
"I approve personal data and transcript corpus commands.";
scratch `~/temp/agent/gbm`,
`extract-streaming.ts`,
`diff-run.ts`,
`diff-run2.ts`):
guardrail 3000 commands,
one deny on each side for the same command (an `until ! pgrep` loop),
differing only in the refusal text (`2619ea3af7`),
no non-zero exit;
`bash-output-filter` 1620 of 1620 identical;
`terminal-title` 800 of 800 identical title bytes on a private pty.

## The bundle rebuilt for the analyzer's file-read bound is live, recorded at 2026-12-04T06:52:39-05:00

The merge `a3607bba59` rebuilt `bundle/node/index.mjs`,
because the analyzer now reads the text of a file it judges to a stated bound;
`package/agent-harness-shared/shell-command-analyzer/README.md` says which bound and why.
The merge owner rebuilt the bundle on the merged tree,
found it byte for byte the committed one,
and ran the two matrices of piped calls against it with none failing.
The proof in the coordinating session,
straight after the merge:

- the bundle in the checkout carries the same SHA-256 as the one that was tested;
  it begins `897244ab2357`;
- the same Bash call made twice in a row,
  with nothing between,
  at 06:50:27 on 2026-12-04:
  the second came back denied,
  and the denial begins "poll blocked";
- one other call was made and went through;
- the same call again,
  at 06:50:37,
  went through.

An identical pair made a few seconds before that both went through:
a background command's notification was written between the two,
which is how the block is meant to count.
Not shown in a live session:
the warning line for a file past the bound.
The round's own piped log shows it,
and no live call was made to show it.

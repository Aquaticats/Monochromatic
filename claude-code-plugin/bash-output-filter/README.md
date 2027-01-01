# bash-output-filter

Claude Code plugin whose PostToolUse hook filters the output of Bash commands,
whose PreToolUse hook holds main-session Bash calls to a one-second foreground timeout,
and whose SessionStart hook warns when native background tasks are disabled.

## Problem

Bash tool outputs contain patterns that waste tokens without providing value to the model:

- Git commit boilerplate:
   `create mode 100644` lines repeated per file (~5% of all Bash output)
- Git transport progress:
   `Enumerating objects`,
   `Counting objects`,
   `Writing objects` counters
- Long lines:
   minified JS/CSS lines thousands of chars long (~5% of output)
- Repeated diagnostics:
   linters emitting the same message for every violation (~2%)
- Trailing whitespace:
   spaces and tabs at end of lines

Combined,
these account for ~12% of all Bash tool output tokens across typical sessions.

## How it works

Claude Code runs a Bash command as it was written.
When the command has ended,
the `PostToolUse` hook gets its result,
and Claude reads what the hook answers in `updatedToolOutput`
([hooks reference](https://code.claude.com/docs/en/hooks#posttooluse-decision-control)):
the same result with filtered `stdout`.
No command is changed for that,
so its exit code,
its shell state and its pipes are its own.

What stays unfiltered,
measured on Claude Code 2.1.358 on 2027-01-01 by what the model received:

- A command that fails.
  Claude Code then sends `PostToolUseFailure`,
  and an answer to that event cannot replace the output.
  The owner accepted this:
  "It's fine,
  our output filter can just not intervene when a command fails.
  We won't lose too much."
- What a command prints after it moved to the background.
  The hook runs when the command moves,
  and the rest goes into the file of the task.
- An output so long that Claude Code puts it into a file.
  Its result has `persistedOutputPath`,
  and the hook leaves it alone,
  so the start that Claude sees and the file say the same.
- A command on the denylist,
  or whose first character is not ASCII alphanumeric or one of `_/.~"'-`.

When filtering throws,
the output stays as it is and the reason goes to standard error.

## Filter transformations

Each line first has trailing whitespace removed,
then these transformations run in order:

1. Git file mode lines:
    strips `create mode`,
    `delete mode`,
    `copy mode`,
   `rename mode`,
    `mode change` lines from commit output
2. Git transport progress:
    strips `Enumerating objects`,
    `Counting objects`,
   `Compressing objects`,
    `Writing objects`,
    `Total`,
    `Resolving deltas`,
   `Unpacking objects`,
    `Delta compression`,
    and their `remote:` prefixed variants
3. Repeated character collapsing:
    runs of 10 or more identical non-word,
    non-whitespace characters become three copies of the character followed by `(xN repeated characters)`
4. Path collapsing:
    a line-initial path under the working directory becomes relative,
    and a line-initial path under the user's home directory becomes `~/...`
5. Long line truncation:
    lines over 500 characters are truncated with a `... [N chars]` marker
6. Consecutive duplicate collapsing:
    3+ identical consecutive lines become `line (xN repeated lines)` notation

## Denylist

Commands whose first character is not ASCII alphanumeric or one of `_/.~"'-`
are skipped by the allowlist before these checks.
Commands matching these patterns are **not** filtered:

- Binary/hex tools (`xxd`,
   `hexdump`,
   `base64`,
   `tar`,
   `gzip`,
   etc.)
- Output redirections (`> file`,
   `>> file`)
- Background commands (`&`,
   `nohup`,
   `setsid`)
- State-changing shell builtins (`cd`,
   `pushd`,
   `popd`,
   `export`,
   `unset`,
   `source`,
   `.`)
- `eval`
- Commands with command substitution,
   process substitution,
   or heredocs
- Commands the shell analyzer cannot parse or that use syntax it does not understand
- Interactive docker/podman exec/run
- `bun build` (structured output needed for verification)

## Never write a file from filtered text

Text a shell command printed is not the file's text any more:
long lines are cut,
repeats are collapsed,
and past the filter's size bound a line of the filter's own is added at the end.
A script that reads a file with `cat`,
changes it and writes it back puts all of that into the file.
On 2026-12-23 that cut thirteen lines of a Pants `BUILD` file
and left a stray last line in `.github/workflows/cargo-publish.yml`,
which kept every crate from publishing for four minutes.
Read a file you will write back with the file tools (`file(path).text()` in a REPL script,
or `Read`),
or redirect the command into a file and read that.

## Setup

The plugin is registered via `.claude-plugin/plugin.json`.
It hooks into `PreToolUse` and `PostToolUse` with a `Bash` matcher
and `SessionStart` with a `startup` matcher.
No manual configuration is needed beyond installing the plugin.

`bundle/node/index.mjs` is committed,
because every session on this machine runs it straight from the checkout,
and `pants --no-pantsd export-codegen //package/claude-code-plugin/bash-output-filter:check.bundle` is what keeps it equal to its build:
it runs this package's own build and fails,
naming each file with the digest the commit holds and the digest the build writes,
when a committed file under `bundle/node` differs from what that build writes.
The `plugin-bundles` push check also builds every committed plugin bundle and compares it with its commit
(`package/monorepo-task/core-exec/README.md`,
"The committed plugin bundle check").

## Blocking timeout

The hook gives every eligible main-agent Bash call a foreground timeout of at most `1000` milliseconds.
It no longer forces `run_in_background: true`.
A quick command returns synchronously.
A longer command uses Claude Code's native auto-background result with a task ID and output path,
and keeps running in the background.

### Accepted decision

The 2026-11-25 decision in
[`doc/decision/claude-code-bash-blocking-timeout.md`](../../../doc/decision/claude-code-bash-blocking-timeout.md)
supersedes the blanket forced-background decision of 2026-10-21.
Its amendment of 2026-11-27 clamps caller timeouts and prefixes a leading `sleep`,
after main sessions were measured waiting in front for up to 58 minutes on timeouts they passed themselves
([`doc/planning/claude-code-bash-caller-timeout-cap.md`](../../../doc/planning/claude-code-bash-caller-timeout-cap.md)).
The value comes from the owner's request,
not a workload measurement.

Native delivery is not guaranteed at one second.
Controlled headless and interactive probes on Claude Code 2.1.332 returned some commands around two seconds.
Commands finishing between the nominal timeout and native handoff can return complete output with a background notice.
The owner accepted that behavior.

### Eligibility and caller intent

The policy changes a call only when every condition holds:

- The event has no `agent_id`.
- `run_in_background` is not `true`.
- The policy is enabled.

Such a call keeps a caller timeout above 0 and at most `1000`;
every other value,
absent and `0` included,
becomes `1000`.
`run_in_background: false` counts as a foreground call.
A bare numeric sleep has no exemption:
it receives `1000` and the prefix,
and moves to the background like any other command.

Explicit background calls preserve their flag and their present or absent timeout,
because that timeout is how long the command may run in the background.
When `CLAUDE_CODE_DISABLE_BACKGROUND_TASKS` holds a value Claude Code reads as true
(`1`,
`true`,
`yes` or `on`,
in any case),
a caller timeout stays as given and no prefix is added,
because a timeout there stops the command instead of moving it;
only an absent timeout becomes `1000`.

### Leading sleep prefix

Claude Code moves a foreground command to the background at its timeout,
unless the command starts with `sleep`,
which it stops instead (exit 143,
"Command timed out after 1s").
For a policy call the hook adds `true && ` in front when the first command word,
after blanks,
backslash-newlines and whole comment lines,
is `sleep`,
or when the first statement starts with a redirection such as `> log`,
which Claude Code skips when it looks for the first word:
`sleep 20 && check > out` runs as `true && sleep 20 && check > out`
and moves instead of being stopped.
Output,
exit status and working directory are unchanged;
only `$!` after a prefixed `sleep N &` names the background subshell instead of the `sleep`.
Claude Code itself refuses a leading `sleep` of 25 seconds or more before the hook runs;
[the foreground sleep block record](../../../doc/troubleshooting/claude-code-foreground-sleep-block.md#claude-code-21274-blocks-a-leading-foreground-sleep-of-25-seconds-or-more-in-the-bash-tool)
documents the guard,
and
[the timeout record](../../../doc/troubleshooting/claude-code-bash-timeout-moves-or-stops-a-command.md#a-refusal-keyed-on-the-same-subcommand)
records the live probe and the check the rule follows.
Re-probe it after a Claude Code upgrade.

Native subagent execution fields and command text remain untouched,
but output filtering still applies to subagents.
A main session started with `--agent` has `agent_type` without `agent_id`
and remains in scope.
Separate `spawn-claude` child sessions are main sessions in their own processes and remain in scope.
PowerShell is unchanged:
its `PreToolUse` calls get neither output filtering nor the one-second foreground timeout.
Covering it would need its own `PowerShell` matcher,
the fields of its result,
and its own foreground timeout handling.

### Timeout and filtering are independent

The timeout does not look at the allowlist and denylist of the filter.
A changed input keeps every other field of the original,
including `description`.

### Configuration

`MONOCHROMATIC_BASH_BLOCKING_TIMEOUT_ENABLED` controls the policy.
Exact lowercase `0`,
`false`,
and `off` disable it.
Unset and every other value enable it.
The duration is fixed,
not a configurable setting.

`MONOCHROMATIC_BASH_FORCE_BACKGROUND` has no effect.
Sessions using the old `off` setting return to the enabled default unless they migrate.

### Disabled native background tasks

When `CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1` and the timeout policy is enabled,
a synchronous `SessionStart` handler emits one `systemMessage` at startup.
It does not re-warn on resume or clear.
No warning appears when the timeout policy is disabled.

The warning does not change the command,
timeout,
or background mode.
A timeout can therefore terminate the command when native auto-backgrounding is unavailable.
Bare mode has the same termination risk without a promised warning.
Interactive warning visibility is verified.
Headless evidence is structured hook output,
not a claim that every output surface displays the message.

### Results and working directory

A moved command returns a task ID and output path.
In an unattended session (`-p`,
SDK,
CI or cloud),
Claude Code stops a moved command 30 minutes after the move,
or 10 in a `-p` run with a text prompt;
start a longer run there with `run_in_background: true` and its own `timeout`.
The agent reads output with `Read` after the exit notification arrives.
Claude Code's native result is sufficient;
the hook adds no second completion notice.

A successful `cd` in a foreground result can persist.
A `cd` in a command returning as a background task does not persist.
The owner accepted this timing-dependent behavior.

### Follow-through

Backgrounding does not finish the work:
retain the task or run identifier,
collect its terminal result,
and investigate its failures.
Starting a watcher is not completion.
Resource containment and successful follow-through cannot be inferred from background execution alone.

### Verification

Real Claude Code 2.1.332 probes verified quick and moved commands,
caller values,
explicit flags,
wrapped and unwrapped sleeps,
`agent_id` versus `agent_type`,
working-directory persistence,
and startup-warning behavior.
[The decision's Evidence](../../../doc/decision/claude-code-bash-blocking-timeout.md#evidence)
records the probes and the final **READY** review;
[the blocking-timeout planning record](../../../doc/planning/claude-code-bash-blocking-timeout.md)
holds the full evidence;
[the caller-timeout planning record](../../../doc/planning/claude-code-bash-caller-timeout-cap.md#implementation-and-verification)
holds the measured rows.

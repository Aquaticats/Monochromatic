# bash-output-filter

Claude Code plugin whose PreToolUse hook filters Bash output,
holds main-session Bash calls to a one-second foreground timeout,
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

The hook intercepts Bash tool calls at PreToolUse and rewrites the command to pipe
its merged output through a filter beside the hook bundle:

```text
set -o pipefail && original_command 2>&1 | node '.../filter.mjs' && true
```

The filter script path is quoted for the shell,
so an install path with spaces or other metacharacters still runs the filter.

Key design decisions:

- Allowlist gate with denylist:
   commands whose first character is not ASCII alphanumeric or one of `_/.~"'-` are left alone;
   the rest are filtered unless they match a denylist (binary tools,
   file redirects,
   background processes,
   state-changing builtins,
   double-wrapping)
- Runs inside the sandbox:
   the filter executes as the right side of a pipe,
  inheriting the sandbox's filesystem and network restrictions
- Preserves exit codes:
   `set -o pipefail` makes the pipeline report the original command's status rather than the filter's,
   so a failure still reaches Claude Code while the filter reads the stream
- Works with the pipe bug:
   the sandbox's `< /dev/null` redirect lands on `true` (the last simple command),
   not the filter

The retired wrapper replayed `PIPESTATUS[0]` after a `;` boundary instead;
[`TROUBLESHOOTING.md`](TROUBLESHOOTING.md) records why the sandbox made that form fail
(its "Constraint 2").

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
- Commands already piping through the filter (`filter.mjs`,
   `filter.ts`) or carrying the retired `___BOF_EC:` marker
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
It hooks into `PreToolUse` with a `Bash` matcher
and `SessionStart` with a `startup` matcher.
No manual configuration is needed beyond installing the plugin.

`bundle/node/index.mjs` and `bundle/node/filter.mjs` are committed,
because every session on this machine runs them straight from the checkout,
and `pants --no-pantsd export-codegen //package/claude-code-plugin/bash-output-filter:check.bundle` is what keeps them equal to their build:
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
it receives `1000` and,
being filter-wrapped,
moves to the background like any other command.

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
A filter-wrapped command starts with `set -o pipefail`,
so it always moves.
For a policy call the filter leaves unwrapped,
the hook adds `true && ` in front when the first command word,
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
a PowerShell 7 wrapper that filters output without losing `$LASTEXITCODE`,
and its own foreground timeout handling.

### Output filtering and buffering

Timeout eligibility is independent of the output-filter allowlist and denylist.
A filter-skipped command retains its original command text and still receives the timeout when eligible.
All rewrites preserve the complete original input,
including `description`.

The filter holds at most a stated number of bytes of a command's output,
so no command's output size decides how much memory the filter holds.
That bound is Claude Code's own read-back window read at run time from `BASH_MAX_OUTPUT_LENGTH`:
its documented default of `30000` characters,
raised by a session up to the documented ceiling of `150000`,
times `4`,
the most bytes one UTF-8 code point can take.
The filter therefore holds `120000` bytes by default and `600000` at the ceiling,
which covers every byte of the window the harness can keep,
whatever text fills it.

Everything the filter holds is filtered as the transformations above describe.
Past the bound each chunk is written through unchanged as it arrives,
waiting for a slow reader rather than buffering it,
and one line on stderr names the bound and counts the bytes it forwarded:

```text
bash-output-filter: output passed the filter's 120000-byte bound, forwarding 228894 bytes after it unfiltered
```

The line goes to stderr because stdout carries the command's output.
A session that raises the window only through the `bashOutputMaxChars` setting
leaves the filter at the `BASH_MAX_OUTPUT_LENGTH` it sees or at the default,
so bytes past the bound are forwarded unfiltered rather than lost.

The bound comes from the harness's documented default and ceiling;
no workload measurement set it.

Below the bound the filter still reads stdin to EOF before emitting filtered text.
A moved filtered command therefore has no filtered interim output,
and a filtered command terminated at its foreground timeout can lose buffered diagnostics.
The owner explicitly accepted that limitation.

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

## The filter's bound is live, recorded at 2026-12-04T07:04:15-05:00

The merge `692360cf3c` rebuilt `bundle/node/filter.mjs`,
the file every wrapped Bash call of a session runs:
the filter now holds at most 120,000 bytes of a command's output and forwards the rest unfiltered.
The merge owner rebuilt the bundle on the merged tree,
found it byte for byte the committed one,
and ran its piped checks against the rebuilt bundle,
the branch's committed one and `main`'s,
with none failing.
The proof in the coordinating session,
straight after the merge:

- the filter in the checkout carries the SHA-256 the merge owner's logs hold;
  it begins `c03d6649653c`;
- 40 copies of one line,
  under the bound:
  one line came back,
  ending "(x40 repeated lines)",
  as before the merge;
- 3,770 copies of one 32-byte line,
  120,640 bytes,
  just past the bound:
  one line came back for the first 3,750 copies,
  ending "(x3750 repeated lines)",
  then the last 20 copies whole,
  then one line on standard error,
  `bash-output-filter: output passed the filter's 120000-byte bound, forwarding 640 bytes after it unfiltered`.

The hook entry beside it,
`bundle/node/index.mjs`,
is byte for byte what `main` held before the merge.
The merge owner found that a build of `main` alone writes a different `index.mjs`,
33 bytes longer than the committed one:
the committed hook entry is older than its own source,
by a change this merge did not make,
and a round takes that up.

## The hook entry is what its source builds, recorded at 2026-12-04T08:59:34-05:00

The round that took that up rebuilt `bundle/node/index.mjs` with the package's own `build:js:node` task,
and committed what that build wrote,
byte for byte.
A build of the same tree writes the same file,
`sha256 9d48f8415d73`;
the committed one before it began `61b678545c01`,
and was 33 bytes shorter.

The difference is two tokens on one line:
one more `tagged({ tag: 'literal-rm-paths' })` construction at load,
which commit `0821a3a8a3` added to
`package/agent-harness-shared/shell-command-analyzer/src/literal-rm-paths-a-file-call-adds.ts`
while rebuilding the guardrail's bundle only.
Neither bundle holds a function of that module,
so no command is judged or wrapped differently:
the round's 30 payload cases asked of the committed and the rebuilt entry,
including the same Bash call twice in a row
and one other call between two identical ones,
answered byte for byte alike;
so did the 23 commands those two entries wrapped,
each run beside its twin.

The check that keeps this true is `check:bundle`,
which `lint` runs before `lint:types` and `lint:oxlint`,
so a commit that leaves the bundle behind fails the package's lint,
and a lint run that dies in this machine's TypeScript panic still reported the bundle.

## The rebuilt hook entry is live, recorded at 2026-12-04T10:57:51-05:00

Unapproved and non-final.
The merge `deedfc2d0c` put the rebuilt `bundle/node/index.mjs` on `main`,
the file a session runs at each Bash call.
The proof in the coordinating session,
straight after the merge:

- the hook entry in the checkout carries the SHA-256 the merge owner's logs hold,
  beginning `9d48f8415d73`,
  and the filter beside it is unchanged,
  beginning `c03d6649653c`;
- 40 copies of one line from one command with no pipe:
  one line came back,
  ending "(x40 repeated lines)",
  as the proof of 2026-12-04T07:04:15-05:00 records for the entry before it;
- the same 40 lines from a command that ends in `head`:
  all 40 came back whole,
  because the entry leaves alone a command that already filters its own output.

The session's first probe was the second of these,
and it read as a filter that no longer ran until the first was tried:
a probe of this hook uses a command with no pipe.

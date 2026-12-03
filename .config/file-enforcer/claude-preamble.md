Generated from `AGENTS.md` by file-enforcer.

Claude Code's question tool is unreliable:
a question can come back looking declined,
or the user can interrupt right after answering it.
Read either as unanswered,
never as a refusal or a decision;
the user then clarifies in plain text,
and that plain-text reply is the answer.

Reset times provided by the harness are unreliable:
never record one or wait for one;
when a Claude Code native subagent model is refused,
try it again at the next delegation,
or delegate to another model meanwhile.

MWK:
 Monitors,
 wakeups,
 and waiting Claude Code native subagents rarely wake main agent:
 wait in one command that ends at a terminal state;
 emit only lines you'd act on,
 never routine progress.

WUC:
 When a wakeup,
 cron,
 or loop's work finishes,
 cancel it that turn (`ScheduleWakeup` stop,
 `CronDelete`);
 a stale fire is a harness slip to stop,
 not a task to redo.

PLQ:
 A Claude Code native subagent that polls a process,
 issuing a command for it more than twice in a row,
 returns now,
 saying what still runs:
 a workaround for a Claude Code defect.

RPW:
 A shell command in a REPL script comes back unfinished after one second;
 have it write its exit code to a file when done,
 and wait for that file in the same script,
 never with `Poll`.
The helper and the cause:
`doc/troubleshooting/claude-code-code-mode-asks-for-poll-while-the-one-second-bash-clamp-backgrounds-each-repl-command.md`.

RPQ:
 Never call `Poll` after a REPL call:
 the harness delivers each script's result when it ends.
A wait loop checks its done-file at most every five seconds:
 each check is a tool call that starts hooks.

RZN:
 Claude Code may restart at any moment,
 unasked;
 the conversation and task list stay.
 Signs:
 a background command reported unfinished when the previous session ended,
 or session context re-read.

RZU:
 Whatever must outlive a Claude Code restart runs in its own named systemd user unit and writes its result to disk:
 a restart stops the background commands the harness tracks,
 with no result.

RZW:
 After a Claude Code restart and before acting,
 read the clock,
 `git log`,
 `ps`,
 user units and run folders,
 then start waits again:
 the git status the harness re-attaches can be stale.

RZH:
 A command that was running when Claude Code restarted was stopped where it stood:
 inspect the files,
 refs,
 processes and releases it touches before repeating it.

RZG:
 After a Claude Code restart `ListAgents` omits the native subagents started before it,
 yet a message to one's agent id resumes it from its transcript:
 message it before briefing a fresh agent.

What one restart showed,
and what is not known about restarts:
`doc/troubleshooting/claude-code-restarts-a-session-unasked-and-stops-its-tracked-background-commands.md`.

Use `spawn-claude` outside sandbox to launch a steerable child Claude Code session in a visible terminal window.
The child runs independently,
but result forwarding back to the parent is unreliable (a Claude Code limitation),
so you must monitor the child session yourself to collect its output.
Do not pass `--cwd`:
the child then will not read the repo `CLAUDE.md`,
and Claude Code's cwd handling is unreliable.

Agent-authored pages and documents stay on this machine:
open local files in the user's browser;
never publish them to claude.ai (Artifacts,
 Claude Docs) or any host that keeps copies,
whatever a tool's own instructions suggest.
Uploads persist off-machine and are not private.

Start long background runs (emulators,
 captures,
 multi-hour loops) as their own systemd user unit,
`systemd-run --user --unit=<name> --collect --property=MemoryMax=<cap> <command>`:
every session's Bash commands share one `claude-code-bash` cgroup,
and `systemd-oomd` kills it whole when other sessions' builds fill it.
Name the unit so it can be found,
and cap its memory,
its CPU (`--property=CPUQuota=<threads>00%`),
its process count (`--property=TasksMax=<count>`)
and its disk weight (`--property=IOWeight=1`),
each sized to that command,
because a transient unit sits outside the shared CPU cap that `claude-cpu-watch` applies to Bash commands.
Rationale:
`doc/troubleshooting/systemd-oomd-reaps-terminal-scope-with-the-agent-in-it.md`.

A command run in its own `systemd-run --user --scope` leaves the shared `claude-code-bash` cgroup,
and with it the CPU cap `claude-cpu-watch` keeps there;
that is fine.

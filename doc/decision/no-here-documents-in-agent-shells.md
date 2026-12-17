# Claude Code and Pi refuse here-documents in a shell command

Status:
decided by the owner,
recorded 2026-12-16T22:19:47-05:00.

## What the owner asked for

"Block shell with heredoc in Pi and Claude Code,
and after that's live,
remove the prose rule."

## What happened before it

On 2026-12-16 a Pi round wrote a file of test lines for `before-enter` through a here-document.
One test line was the end word itself,
so the file ended there and the shell ran every line after it,
among them `npm i` and `git push -f origin main --tags`.
`main` was not rewritten,
three local tags reached GitHub,
and the round deleted them again.
Whether the Git wrapper should stop such a push is
[issue 7009](https://github.com/Aquaticats/Monochromatic/issues/7009).

A sentence against here-documents was added to every Pi brief that evening.
A sentence is not a block,
so the guardrails of both harnesses refuse the command.
Both were tried live at 2026-12-16T22:26:14-05:00,
in a running Claude Code session and in a new Pi session:
each refused a plain here-document and the shape of the accident,
and let a here-string run.
The sentence was removed then.
A session that loaded its guardrail before that keeps the old one until it starts again.

## What is refused

A here-document operator wherever a command stands:
at the top level,
in `$(...)`,
backticks,
parentheses and process substitutions,
and in a script handed to another shell as in `bash -c '...'`.
The command is read as text first,
because bash could not parse the command of the accident and still ran most of it.

A file call that would give a shell script its first here-document.
The owner,
asked about script files on the same evening:
"Refuse writing them but do not refuse running them,
and editing an existing script that already have one isn't blocked."

## What stays allowed

- Here-strings (`<<<`),
  whose text cannot end early.
- Bit shifts in arithmetic,
  and `<<` inside quotes or a comment.
- Running a script file that holds a here-document,
  and editing one that already does.

## Where it lives

`holdsHereDocument`,
`writeAddsHereDocument` and `editAddsHereDocument` in `package/agent-harness-shared/shell-command-analyzer`,
called by `package/claude-code-plugin/guardrail` and `package/pi-plugin/guardrail`.

# The Git wrapper refuses a forced push to main

## Status

Accepted by the owner on 2026-12-16.
The owner typed it at 22:22 -05:00 in the session that builds the warnings for shell commands,
which passed it on,
and confirmed it minutes later in the session that looks after the wrapper:

"Oh and the git wrapper should only block a force push in main.
With --no-enforce-* as opt out.
In fact,
message the other session to get started on it."

## What is decided

- A push that would force `main` is refused.
- One word on the command line,
  a `--no-enforce-...` of its own as every rule of the wrapper has,
  lets it through.
- A forced push to any other branch stays allowed,
  and so does `--tags`.

## Why

At 20:58 -05:00 the same evening an agent's shell ran `git push -f origin main --tags` by accident.
The shell took the lines after a here-document's end word for commands.
`main` was up to date,
so nothing was lost.
GitHub's protection of `main` forbids a forced push but leaves administrators out,
and the pushes from this computer are an administrator's.
The record is issue 7009.

The cause itself is stopped in another place:
agents' shells refuse here-documents.

## What stays open

Which spellings of a push count as forcing `main`,
and what happens where the wrapper cannot tell,
is worked out with the rule and written into `package/git-policy/cli/README.md`.
Rule `BKU` in `AGENTS.md` holds there too:
where keeping harm out would keep something useful out,
prefer to allow it.

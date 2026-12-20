# async-prompt

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

Nothing of the prompt works yet.
The only thing this package builds is an `async-prompt` program whose `--version` prints its name and version.

## What the program will be

`async-prompt` will draw the prompt in bash,
zsh,
fish and PowerShell,
on Linux and for PowerShell on Windows too,
in place of Starship.
Every segment whose value is known at once will appear at once,
a slow segment will show its last value until its fresh result arrives,
and each fresh result will replace its own segment when it arrives.
The design that says how the pieces fit is
[async-prompt: a shell prompt whose segments arrive on their own](../../../doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
which the owner accepted as the plan to build from on 2026-12-20
([owner answers](../../../doc/decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md)).

## What stands in this package

- `src/naming_the_program/` holds the name of the program once.
- `src/reading_the_command_line/` describes the command line and turns its arguments into an exit code.
- `tests/version.rs` starts the built binary with `--version`.

## Checks

```text
pants --no-pantsd export-codegen //package/async-prompt/cli:lint
pants --no-pantsd export-codegen //package/async-prompt/cli:test
```

## Status

Unapproved and non-final (rule `SGO`).
Written by Pi on 2026-12-20T17:34:41-05:00.
Built,
linted and tested on Linux by Pi;
no reviewer from another vendor has read it.
Nothing of the prompt's behaviour is built yet,
and the rest of the design is open.

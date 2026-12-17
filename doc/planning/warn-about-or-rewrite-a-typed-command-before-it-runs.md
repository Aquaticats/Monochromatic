# Warn about or rewrite a typed command before it runs

A tool for bash,
fish and zsh that matches the command line a person just typed against rules in `.jsonc` files,
then warns about it,
rewrites it,
or both.

## Status

In design since 2026-12-16.
Nothing is built,
and the owner has not yet confirmed a shared understanding.
Prior art and measurements:
[the research record](../research/warning-about-or-rewriting-a-typed-command-before-it-runs-prior-art.md).

## The owner's answers of 2026-12-16

Recorded 2026-12-16T20:10:28-05:00.

- Rules act when the line is accepted,
  not while it is being typed.
- It is a nudge,
  not a safety guard:
  with a missing program or a broken rule file,
  commands still run.
- A rule can see the whole line or each command in it.
  The owner answered "Both.";
  how a rule chooses is open.
- Rules come only from the person's own config folder,
  never from a project.
- It is published,
  like the shadow tools.
- Rules combine with and,
  or and not.
  The owner's words:
  "also we support and, or, not natively on a rule vs rule level."
  The exact shape is open.
- The pattern engine is the `regex` crate.
  The owner first asked for an engine with look-around,
  then chose `regex` after the candidates were measured.
  "X without Y" is therefore written with not,
  never with look-around.

## Put to the owner and not objected to

- One small Rust program does the matching.
- `monochromatic-jsonc-edit` reads the rule files.
- It works in interactive shells only.
- Each shell gets a thin hook printed by the program,
  an exception to the rule against shell scripts.
- The hand-written `codex` warning in the owner's bash and fish configuration becomes the first rule.

## Open

- What splits a line into commands.
- The shape of and,
  or and not.
- What a warning and a rewrite do to the line.
- How a rule chooses the whole line or each command,
  what happens when several rules match,
  how to skip a rule once,
  and the tool's name.

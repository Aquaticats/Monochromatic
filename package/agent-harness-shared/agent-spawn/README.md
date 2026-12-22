# Child sessions for Pi and Claude Code

The [owner's decision](../../../doc/decision/ownership-of-mvm-git-pi-chromapm-and-the-shadows.md)
keeps the user interfaces and host events separate.
The commands share the generation limit.

Each launch checks the current generation before opening a terminal or writing initial state.
`spawn-pi` advances `PI_SPAWN_DEPTH`.
`spawn-claude` advances `CLAUDE_SPAWN_DEPTH`.
Neither resets or advances the other command's counter.

The default allows three generations.
Set `MONOCHROMATIC_SPAWN_MAX_DEPTH` to a positive whole number to change it for both commands.
An invalid override leaves the default in effect.
An unreadable generation marker stops that chain and identifies the setting to correct.
The limit applies to depth.
A parent may launch multiple children.

## Delivery of completed results

The caller writes an unclaimed record before starting the terminal.
The launcher reports the spawn identifier only after the terminal starts.
A failed start can discard its own unclaimed record.
A child that has claimed the record or finished before the launcher returns keeps its result.

A parent previews only its own stopped children.
Delivery locks the current file,
checks its owner and final message again,
then renames it to `.reported`.
A second caller leaves a reported result alone.
Malformed records are named on standard error and the other children remain readable.
The scan closes each record before opening another,
so the number of saved records does not determine the number of open descriptors.
Pi keeps its session file and working directory.
Claude Code keeps its transcript path.
The [verification record](../../../doc/planning/the-pi-and-claude-spawn-commands.md) covers both hosts.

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

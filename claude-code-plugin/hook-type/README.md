# @monochromatic-dev/claude-code-plugin-hook-type

TypeScript type definitions for all 18 Claude Code hook events,
sourced from the [official hooks reference](https://docs.anthropic.com/en/docs/claude-code/hooks).

## Usage

```ts
import type { HookInput } from '@monochromatic-dev/claude-code-plugin-hook-type';

function isHookInput(value: unknown): value is HookInput {
  return typeof value === 'object'
    && value !== null
    && 'hook_event_name' in value
    && typeof value.hook_event_name === 'string';
}

const parsed: unknown = JSON.parse(raw,);

if (!isHookInput(parsed,)) {
  throw new TypeError('Expected a Claude Code hook input');
}

if (parsed.hook_event_name === 'PreToolUse') {
  console.log(parsed.tool_name, parsed.tool_input,);
} else if (parsed.hook_event_name === 'Stop') {
  console.log(parsed.stop_hook_active,);
}
```

The `HookInput` discriminated union narrows via `hook_event_name`,
giving you typed access to event-specific fields after a type guard.

## Covered events

SessionStart,
InstructionsLoaded,
UserPromptSubmit,
PreToolUse,
PermissionRequest,
PostToolUse,
PostToolUseFailure,
Notification,
SubagentStart,
SubagentStop,
Stop,
TeammateIdle,
TaskCompleted,
ConfigChange,
WorktreeCreate,
WorktreeRemove,
PreCompact,
SessionEnd.

## Tool input types

Built-in tool input shapes are exported individually
(`BashToolInput`,
`PowerShellToolInput`,
`EditToolInput`,
`ReadToolInput`,
etc.)
and as a `BuiltInToolInputMap` for indexed access by tool name.
MCP tool inputs remain `Record<string, unknown>`.

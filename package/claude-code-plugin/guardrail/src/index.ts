#!/usr/bin/env node

/**
 Claude Code PreToolUse hook that guards Agent tool calls,
 and adds a note to a shell call that starts heavy work on a loaded computer.
 
 Thin shim; handler logic, parser, and writer live in
 `@monochromatic-dev/claude-code-plugin-source/handler/guardrail`.
 This file exists so the standard rolldown build produces an installable plugin
 entry at `bundle/node/index.mjs` for Claude Code's marketplace install.
 
 @example
 ```jsonc
 // In .claude/settings.json hooks config:
 "PreToolUse": [
   {
     "hooks": [{ "type": "command", "command": "${CLAUDE_PLUGIN_ROOT}/bundle/node/index.mjs" }]
   }
 ]
 ```
 
 @module
 */

import { runHookPlugin, } from '@monochromatic-dev/claude-code-plugin-source/runtime';
import { GUARDRAIL_HOOK, } from '@monochromatic-dev/claude-code-plugin-source/hook-entry/hook-entries';

await runHookPlugin(GUARDRAIL_HOOK,);

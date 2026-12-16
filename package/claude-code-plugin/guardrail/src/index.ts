#!/usr/bin/env node

/**
 Claude Code PreToolUse hook that guards Agent tool calls.
 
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

import type {
  GuardrailOutput,
} from '@monochromatic-dev/claude-code-plugin-source/handler/guardrail';
import {
  guardrailHandler,
  guardrailParser,
  guardrailWriter,
} from '@monochromatic-dev/claude-code-plugin-source/handler/guardrail';
import { runHookPlugin, } from '@monochromatic-dev/claude-code-plugin-source/runtime';

await runHookPlugin({
  name: 'guardrail',
  deadlineAnswer: function deadlineAnswer({ deadlineMs, },): GuardrailOutput {
    return {
      hookSpecificOutput: {
        hookEventName: 'PreToolUse',
        permissionDecision: 'deny',
        permissionDecisionReason: `guardrail met its ${String(deadlineMs,)} ms bound before it finished judging this call, so the call was refused and did not run. Run the call again.`,
      },
    };
  },
  parser: guardrailParser,
  handler: guardrailHandler,
  writer: guardrailWriter,
},);

#!/usr/bin/env node

/**
 Claude Code UserPromptSubmit hook that injects the current local system
 time into Claude's conversation context as `<time>HH:MM</time>`.
 
 Thin shim; handler logic, parser, and writer live in
 `@monochromatic-dev/claude-code-plugin-source/handler/prompt-time`.
 This file exists so the standard rolldown build produces an installable plugin
 entry at `bundle/node/index.mjs` for Claude Code's marketplace install.
 
 @example
 ```jsonc
 // In .claude/settings.json hooks config:
 "UserPromptSubmit": [
   {
     "hooks": [{ "type": "command", "command": "${CLAUDE_PLUGIN_ROOT}/bundle/node/index.mjs" }]
   }
 ]
 ```
 
 @module
 */

import {
  promptTimeHandler,
  promptTimeParser,
  promptTimeWriter,
} from '@monochromatic-dev/claude-code-plugin-source/handler/prompt-time';
import { runHookPlugin, } from '@monochromatic-dev/claude-code-plugin-source/runtime';

await runHookPlugin({
  name: 'prompt-time',
  parser: promptTimeParser,
  handler: promptTimeHandler,
  writer: promptTimeWriter,
},);

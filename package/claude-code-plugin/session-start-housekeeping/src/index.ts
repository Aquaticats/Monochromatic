#!/usr/bin/env node

/**
 Claude Code SessionStart hook that performs housekeeping on session startup or resume.
 
 Thin shim; handler logic, parser, and writer live in
 `@monochromatic-dev/claude-code-plugin-source/handler/session-start-housekeeping`.
 This file exists so the standard rolldown build produces an installable plugin
 entry at `bundle/node/index.mjs` for Claude Code's marketplace install.
 
 @example
 ```jsonc
 // In .claude/settings.json hooks config:
 "SessionStart": [
   {
     "matcher": "startup|resume",
     "hooks": [{ "type": "command", "command": "${CLAUDE_PLUGIN_ROOT}/bundle/node/index.mjs" }]
   }
 ]
 ```
 
 @module
 */

import {
  sessionStartHousekeepingHandler,
  sessionStartHousekeepingParser,
  sessionStartHousekeepingWriter,
} from '@monochromatic-dev/claude-code-plugin-source/handler/session-start-housekeeping';
import { runHookPlugin, } from '@monochromatic-dev/claude-code-plugin-source/runtime';

await runHookPlugin({
  name: 'session-start-housekeeping',
  parser: sessionStartHousekeepingParser,
  handler: sessionStartHousekeepingHandler,
  writer: sessionStartHousekeepingWriter,
},);

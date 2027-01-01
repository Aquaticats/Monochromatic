#!/usr/bin/env node

/**
 Claude Code hook that filters the output of Bash commands after they ran,
 applies a default foreground timeout,
 and warns at startup when native background tasks are disabled.
 
 Thin shim; handler logic, validation, and the filter pipeline live in
 `@monochromatic-dev/claude-code-plugin-source/handler/bash-output-filter`.
 This file exists so the standard rolldown build produces an installable plugin
 entry at `bundle/node/index.mjs`.
 
 @example
 ```jsonc
 "SessionStart": [
   {
     "matcher": "startup",
     "hooks": [{ "type": "command", "command": "${CLAUDE_PLUGIN_ROOT}/bundle/node/index.mjs" }]
   }
 ],
 "PreToolUse": [
   {
     "matcher": "Bash",
     "hooks": [{ "type": "command", "command": "${CLAUDE_PLUGIN_ROOT}/bundle/node/index.mjs" }]
   }
 ],
 "PostToolUse": [
   {
     "matcher": "Bash",
     "hooks": [{ "type": "command", "command": "${CLAUDE_PLUGIN_ROOT}/bundle/node/index.mjs" }]
   }
 ]
 ```
 
 @module
 */

import {
  bashOutputFilterHandler,
  bashOutputFilterParser,
  bashOutputFilterWriter,
} from '@monochromatic-dev/claude-code-plugin-source/handler/bash-output-filter';
import { runHookPlugin, } from '@monochromatic-dev/claude-code-plugin-source/runtime';

await runHookPlugin({
  name: 'bash-output-filter',
  parser: bashOutputFilterParser,
  handler: bashOutputFilterHandler,
  writer: bashOutputFilterWriter,
},);

#!/usr/bin/env node

/**
 The same Stop command serves Claude Code and Codex.
 Host-specific evidence is normalized by the source package before the shared
 decision runs. Rolldown packages it as `bundle/node/index.mjs`.

  @example
 ```jsonc
 // In .claude/settings.json hooks config:
 "Stop": [
   {
     "hooks": [{ "type": "command", "command": "${CLAUDE_PLUGIN_ROOT}/bundle/node/index.mjs" }]
   }
 ]
 ```
 
 @module
 */

import {
  stopRemindersHandler,
  stopRemindersParser,
  stopRemindersWriter,
} from '@monochromatic-dev/claude-code-plugin-source/handler/stop-reminder';
import { runHookPlugin, } from '@monochromatic-dev/claude-code-plugin-source/runtime';

await runHookPlugin({
  name: 'stop-reminder',
  parser: stopRemindersParser,
  handler: stopRemindersHandler,
  writer: stopRemindersWriter,
},);

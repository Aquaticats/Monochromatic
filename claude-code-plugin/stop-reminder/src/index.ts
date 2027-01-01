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
  createStopRemindersHandler,
  stopRemindersParser,
  stopRemindersWriter,
} from '@monochromatic-dev/claude-code-plugin-source/handler/stop-reminder';
import { runHookPlugin, } from '@monochromatic-dev/claude-code-plugin-source/runtime';
import { join, } from 'node:path';

/**
 Library that posts the desktop notice, in the checkout, reached from where the committed bundle stands:
 `package/claude-code-plugin/stop-reminder/bundle/node`. This package does not depend on the notification
 package, so its name alone would not be found from here. Built on Linux only; where the file is missing, the hook
 answers as it does without a notice.
 */
const NOTIFICATION_LIBRARY = join(
  import.meta.dirname,
  '../../../../desktop-notification/core/dist/native',
  `desktop-notification-${process.platform}-${process.arch}.so`,
);

await runHookPlugin({
  name: 'stop-reminder',
  parser: stopRemindersParser,
  handler: createStopRemindersHandler({ notificationLibrary: NOTIFICATION_LIBRARY, },),
  writer: stopRemindersWriter,
},);
// The answer is written. A notice the desktop has not taken would keep Node running until the notification package
// gives up, and the host waits for this process to end.
process.exit(0,);

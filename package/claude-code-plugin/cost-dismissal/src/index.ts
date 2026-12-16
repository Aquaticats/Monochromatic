#!/usr/bin/env node

/**
 Entry of the cost-dismissal plugin, turned off on 2026-12-02.

 The hook is off by the owner's word of that day: "For now turn off cost-dismissal entirely.
 In the long term we'll fix it." Each run read its whole shadow log, which had grown to 318 MB,
 and held about 850 MiB while it did. Claude Code neither waits for nor ends a hook that runs
 with `async: true`, so the runs of four sessions filled the host's memory
 (`doc/troubleshooting/claude-code-cost-dismissal-hook-read-its-whole-log-and-filled-host-memory.md`).

 While it is off the manifest registers no hook event. This file still builds to
 `bundle/node/index.mjs`, because a session that loaded the plugin before the change keeps
 starting that path at every event until it loads its plugins again: such a run now ends
 here, reading nothing and writing nothing.

 The handler, its parser and its writer stay untouched in
 `@monochromatic-dev/claude-code-plugin-source/handler/cost-dismissal`, for the fix. To turn
 the hook on again, restore this file and the manifest's `hooks` from the commit before the
 one that turned it off.

 @module
 */

// Nothing runs: the module holds no import, so starting it loads no handler and opens no file.
export {};

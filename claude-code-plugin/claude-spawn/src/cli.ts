#!/usr/bin/env node

/**
 spawn-claude CLI shim. The real CLI implementation lives at
 `@monochromatic-dev/claude-code-plugin-source/cli/spawn-claude` and is
 also exposed on PATH via the source package's `bin` field after
 `pnpm install`.
 
 This shim is the source entry for the committed CLI bundle
 (`${PLUGIN_ROOT}/bundle/node/cli.mjs`), which is the SessionStart hook's
 auto-symlink target, so a marketplace install that does not run pnpm gets a
 self-contained `spawn-claude`.
 
 @module
 */

import { SPAWN_CLAUDE_CLI_MODULE, } from '@monochromatic-dev/claude-code-plugin-source/cli/spawn-claude';

// The imported module runs the CLI at top level; reading its marker keeps a
// bundler from dropping the module as side-effect-free.
if (SPAWN_CLAUDE_CLI_MODULE.length === 0)
  throw new Error('spawn-claude CLI module marker must not be empty',);

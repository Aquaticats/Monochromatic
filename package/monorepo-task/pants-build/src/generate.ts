#!/usr/bin/env node

/**
 Writes and checks `sandbox-deps.json`, the manifest Pants sandbox setup reads
 to link workspace packages and store packages into a sandbox's node_modules.

 The committed Pants `BUILD` files are the repository's task definitions; this
 program only maintains the manifest derived from pnpm-lock.yaml.

 Usage:
   node package/monorepo-task/pants-build/src/generate.ts --write --sandbox-deps-only
   node package/monorepo-task/pants-build/src/generate.ts --check
 */


import {
  runCli,
} from './cli.ts';

if (import.meta.main) {
  process.exitCode = runCli();
}

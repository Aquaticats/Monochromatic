#!/usr/bin/env node

/**
 A step of the plan job of `.github/workflows/pnpr-publish.yml`, taken by a rebuild check only: starts an empty registry from the image the
 package's `Containerfile` pins, which the later steps plan against and upload nothing to. Run from the repository root.

 @module
 */

import { startRebuildCheckRegistry, } from './disposable-registry.ts';

await startRebuildCheckRegistry({
  repository: process.cwd(),
  say: function say(line,) {
    process.stdout
      .write(`${line}\n`,);
  },
},);

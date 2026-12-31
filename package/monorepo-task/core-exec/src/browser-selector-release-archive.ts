#!/usr/bin/env node

/**
 The two steps of a Browser Selector release workflow that make and check its Linux archive, one subcommand each:

 - `package`: stages the built programs with their launcher entry, licenses and install notes and writes the archive.
 - `check`: unpacks the archive and checks what a user would get.

 `package` and `check` read `VERSION`, `ARCH`, `MACHINE`, `RUNNER_TEMP`, whose `browser-selector-assets` folder holds
 `browser-selector-<version>-third-party-licenses.txt` and receives the archive, and `PROGRAM_DIR` holding the three built
 programs while the memory probe may stand beside them.

 Both import modules Node before 24 cannot parse, so they run after the step that installs the pinned Node.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/browser-selector-release-archive.ts package
 ```
 */

import { runProductReleaseArchive, } from './product-release-archive.ts';
import { BROWSER_SELECTOR_RELEASE_PRODUCT, } from './product-release-layout.ts';

await runProductReleaseArchive({
  product: BROWSER_SELECTOR_RELEASE_PRODUCT,
  programFileName: 'browser-selector-release-archive.ts',
},);

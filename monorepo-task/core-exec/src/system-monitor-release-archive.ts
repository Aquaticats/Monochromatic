#!/usr/bin/env node

/**
 The two steps of `.github/workflows/system-monitor-release.yml` that make and check the system monitor's Linux archive,
 one subcommand each:

 - `package`: stages the built program with its licenses and install notes and writes the archive.
 - `check`: unpacks the archive and checks what a user would get.

 Both import modules Node before 24 cannot parse, so they run after the step that installs the pinned Node.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/system-monitor-release-archive.ts package
 ```
 */

import { runProductReleaseArchive, } from './product-release-archive.ts';
import { SYSTEM_MONITOR_RELEASE_PRODUCT, } from './product-release-layout.ts';

await runProductReleaseArchive({
  product: SYSTEM_MONITOR_RELEASE_PRODUCT,
  programFileName: 'system-monitor-release-archive.ts',
},);

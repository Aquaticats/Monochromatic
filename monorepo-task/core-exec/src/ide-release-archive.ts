#!/usr/bin/env node

/**
 The two steps of `.github/workflows/ide-release.yml` that make and check the IDE's Linux archive, one subcommand each:

 - `package`: stages the built program with its licenses and install notes and writes the archive.
 - `check`: unpacks the archive and checks what a user would get.

 Both import modules Node before 24 cannot parse, so they run after the step that installs the pinned Node.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/ide-release-archive.ts package
 ```
 */

import { runProductReleaseArchive, } from './product-release-archive.ts';
import { IDE_RELEASE_PRODUCT, } from './product-release-layout.ts';

await runProductReleaseArchive({
  product: IDE_RELEASE_PRODUCT,
  programFileName: 'ide-release-archive.ts',
},);

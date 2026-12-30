#!/usr/bin/env node

/**
 The daily update's step that writes the Windows x64 pnpm archive checksum `mvm`'s Windows dev-tools recipe checks
 against, from the pnpm release `chromapm.lock.json` names and the GitHub release asset digest.

 Run from the repository root. When the file already records the locked release nothing is written and GitHub is not
 asked; when the release moved and its digest cannot be read the step fails and leaves the file as it was.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/write-windows-pnpm-checksum.ts
 ```

 @module
 */

import { writeWindowsPnpmChecksumFromLock, } from './windows-pnpm-checksum.ts';
import { WINDOWS_PNPM_CHECKSUM_PATH, } from './windows-pnpm-release-digest.ts';

/**
 The repository root: the working directory the daily update runs in.
 */
const repository = process.cwd();

/**
 Whether the file changed, and what it records now.
 */
const {
  outcome,
  checksum,
} = await writeWindowsPnpmChecksumFromLock({ repository, },);

console.log(
  `windows-pnpm-checksum: ${outcome} ${WINDOWS_PNPM_CHECKSUM_PATH} (pnpm ${checksum.release})`,
);

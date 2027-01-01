#!/usr/bin/env node

/**
 The "Install cargo-nextest" step of a Windows job of `.github/workflows/push-checks.yml`: cargo-nextest at the version
 `chromapm.lock.json` records, so a Windows job and a developer's machine run one version and the daily update moves
 both.

 The lock holds the version and no Windows archive, so the SHA-256 the archive is checked against is the one the release
 publishes beside it. That catches a damaged or cut-off download, and not a release that was replaced together with its
 checksum file.

 Reads `chromapm.lock.json` from the current directory. Imports only `node:` modules and sibling files that do, because
 the workflow runs it with the runner's Node.

 @example
 ```bash
 RUNNER_TEMP="$RUNNER_TEMP" node package/monorepo-task/core-exec/src/windows-nextest-setup.ts
 ```

 @module
 */

import {
  requiredEnvironment,
  runStep,
} from './github-actions-step-support.ts';
import { installLockedNextestOnWindows, } from './windows-nextest-install.ts';

/**
 Installs cargo-nextest at the version the lock records.

 @throws {@link StepExitError} With status 1 when the lock records no version or the runner's processor has no archive,
 or with the failing download's or check's status

 @example
 ```ts
 await installLockedNextest();
 ```
 */
async function installLockedNextest(): Promise<void> {
  await installLockedNextestOnWindows({
    runnerTemp: requiredEnvironment('RUNNER_TEMP',),
  },);
}

if (import.meta.main) await runStep(installLockedNextest,);

#!/usr/bin/env node

/**
 The step of `.github/workflows/push-checks.yml` that installs the Ubuntu packages the closure rule check needs.

 It reads the package names the previous step wrote into `LIBRARIES`, updates the package lists, downloads the
 archives under a whole-download bound, switches the runner's mirror list when that bound is reached, and then
 installs the archives already downloaded. The logic lives in `ci-push-checks-closure-libraries-install.ts`.

 @example
 ```bash
 LIBRARIES='cmake libclang-dev' node package/monorepo-task/core-exec/src/ci-push-checks-closure-install.ts
 ```
 */

import { installClosureSystemLibraries, } from './ci-push-checks-closure-libraries-install.ts';
import { runStep, } from './github-actions-step-support.ts';

await runStep(installClosureSystemLibraries,);

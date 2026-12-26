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

import {
  failWith,
  runStep,
} from './github-actions-step-support.ts';
import { checkReleaseArchive, } from './ide-release-check-archive.ts';
import { packageReleaseArchive, } from './ide-release-package.ts';
import { SYSTEM_MONITOR_RELEASE_PRODUCT, } from './product-release-layout.ts';

/**
 The subcommands of this program, one per step.
 */
const STEPS: Readonly<Record<string, () => Promise<void>>> = {
  package: async function packageSystemMonitor(): Promise<void> {
    await packageReleaseArchive(SYSTEM_MONITOR_RELEASE_PRODUCT,);
  },
  check: async function checkSystemMonitor(): Promise<void> {
    await checkReleaseArchive(SYSTEM_MONITOR_RELEASE_PRODUCT,);
  },
};

await runStep(async function systemMonitorReleaseArchive(): Promise<void> {
  /**
   The subcommand the workflow passes.
   */
  const name = process.argv[2] ?? '';
  /**
   The work of that subcommand.
   */
  const work = Object.hasOwn(
    STEPS,
    name,
  )
    ? STEPS[name]
    : undefined;
  if (work === undefined) {
    failWith({
      message: `::error::system-monitor-release-archive.ts takes one of the subcommands ${Object.keys(STEPS,)
        .join(', ',)}, not '${name}'. Name one in the step's run line.`,
      status: 1,
    },);
  }
  await work();
},);

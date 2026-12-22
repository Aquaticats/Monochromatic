#!/usr/bin/env node
/**
 pnpm installs this TypeScript entry in the root workspace even on a fresh
 checkout. Pi can explain missing build output before the launcher exists.
 Never catch and retry after handing control to the launcher.
 */

import { access, } from 'node:fs/promises';

import { driverOwnsTheRun, } from '@monochromatic-dev/agent-harness-shared-agent-spawn/ts/driver-run.ts';

import {
  fallbackNotice,
  terminalWarning,
} from '../src/diagnostic.ts';
import { invokePi, } from '../src/host-cli.ts';

//region Workspace entry

/**
 The built application imports normally without starting a second Pi instance.
 */
const LAUNCHER_FILE = new URL(
  '../dist/final/node/session-launcher.mjs',
  import.meta.url,
);

/**
 Check presence before running anything. The Pi subagent driver owns its
 resource budget and supplies descriptors that must stay open until Pi reads them.

 @returns whether this entry should start the session controller
 */
async function useController(): Promise<boolean> {
  if (driverOwnsTheRun(process.env,)) return false;
  try {
    await access(LAUNCHER_FILE,);
    return true;
  } catch (error) {
    terminalWarning(fallbackNotice({
      surface: 'session',
      parent: false,
      error,
    },),);
    terminalWarning('Build the workspace launcher with pants --no-pantsd export-codegen //package/pi-plugin/resource-limit:build from the checkout root.',);
    return false;
  }
}

if (await useController()) {
  /**
   Import failure after this point is a launch error and cannot trigger a retry.
   */
  const { runLauncher, } = await import('../dist/final/node/session-launcher.mjs');
  await runLauncher();
} else {
  await invokePi();
}

//endregion Workspace entry

#!/usr/bin/env node
/**
 The program this run reaches as `systemctl`, as `systemd-run`, and as any of the four names this machine links to `systemctl`: it
 refuses a call that would ask the system service manager or end the machine, and otherwise becomes the real tool in this same
 process, so a call that is let through keeps its exit status, its output and its signals. What it does is
 `the-call-a-stand-in-runs.ts`; this entry only says which program named it and how a refusal ends.

 @module
 */

import {
  argv,
  env,
  stderr,
} from 'node:process';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { SYSTEM_MANAGER_REFUSAL_EXIT_STATUS, } from './refusal-of-a-call-to-the-system-manager.ts';
import {
  outcomeOfACallToTheSystemManager,
  programOfThisStandIn,
} from './the-call-a-stand-in-runs.ts';

/**
 The work of one call, which either ends this process with a refusal's status or replaces it with the real tool.
 */
async function answerTheCallItWasGiven(): Promise<void> {
  /**
   What the call came to: the run is answered with a sentence, or this process becomes the real tool and never returns.
   */
  const outcome = await outcomeOfACallToTheSystemManager({
    program: programOfThisStandIn({ argv, },),
    words: argv.slice(2,),
    environment: env,
    invokedAs: argv[1] ?? '',
  },);
  if ('refused' in outcome) {
    stderr.write(`${outcome.refused}\n`,);
    process.exitCode = SYSTEM_MANAGER_REFUSAL_EXIT_STATUS;
  }
}

try {
  await answerTheCallItWasGiven();
}
catch (error) {
  // A guard that cannot run is not a manager that was busy: it says so, and ends with the refusal's own status.
  stderr.write(`${caughtValueText(error,)}\n`,);
  process.exitCode = SYSTEM_MANAGER_REFUSAL_EXIT_STATUS;
}

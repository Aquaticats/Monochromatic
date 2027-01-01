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
} from './the-call-a-stand-in-runs.ts';
import { theCallAStandInWasGiven, } from './the-call-a-stand-in-was-given.ts';

/**
 The work of one call, which either ends this process with a refusal's status or replaces it with the real tool.

 A link of a run's guard names the program this process stands in for, and the words of the call follow that name; a shell of a run's
 guard names the link first. Which of the two it was is read in one place, `the-call-a-stand-in-was-given.ts`, so that neither shape
 can lose a call's first word here.
 */
async function answerTheCallItWasGiven(): Promise<void> {
  /**
   The program this entry stands in for, the link the call was made through, and the words after the program's own name.
   */
  const given = theCallAStandInWasGiven({ argv, },);
  /**
   What the call came to: the run is answered with a sentence, or this process becomes the real tool and never returns.
   */
  const outcome = await outcomeOfACallToTheSystemManager({
    program: given.program,
    words: given.words,
    environment: env,
    invokedAs: given.invokedAs,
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

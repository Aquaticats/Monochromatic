#!/usr/bin/env node
/**
 `mvm-scan-a-branch`: the command a round runs on its own branch before it pushes,
 which scans what the branch adds for the traces a branch may not publish.

 The manifest's `bin` map names this file, which holds no build output between the
 command and its source: `src/cli.ts` gave the reason for `mvm`, and this command
 follows it (`./the-mvm-command-runs-the-source-beside-it.unit.test.ts`).

 Its status is its own: 1 for a finding, 2 for a scan that could not be made, so a
 round's script can tell a branch to mend from a scan to repeat.
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  REFUSAL_EXIT_STATUS,
  runBranchScan,
} from './branch-scan-main.ts';

try {
  process.exitCode = await runBranchScan({ argv: process.argv.slice(2,), },);
}
catch (error) {
  // Exact terminal output: the message is the diagnostic, and a stack through a
  // bundled line would bury it.
  console.error(`mvm-scan-a-branch: ${caughtValueText(error,)}`,);
  process.exitCode = REFUSAL_EXIT_STATUS;
}

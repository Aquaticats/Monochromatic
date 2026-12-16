// Entry point of the root unit's timer: one pass over this machine, then the status.
//
// The unit runs the built copy of this file, `/etc/ivpn-ipv6-rule-repair/repair.mjs`, with `/usr/bin/node`.

import {
  EXIT_FAILED,
  LEVEL_ERROR,
  PROGRAM_NAME,
} from '../limit.ts';
import {
  thisMachine,
} from '../machine.ts';
import {
  main,
  passDeadline,
} from '../pass.ts';

/**
 The word that makes one pass decide and report without changing a rule.
 */
const CHECK_ONLY_ARGUMENT = '--check';

/**
 The words the unit started this program with, which decide whether it may change a rule.
 */
const words = process.argv
  .slice(2,);
try {
  process.exitCode = await main({
    machine: thisMachine({ signal: passDeadline(), },),
    checkOnly: words.includes(CHECK_ONLY_ARGUMENT,),
  },);
}
catch (error) {
  process.stderr
    .write(`[${PROGRAM_NAME}] ${LEVEL_ERROR}: ${String(error,)}\n`,);
  process.exitCode = EXIT_FAILED;
}

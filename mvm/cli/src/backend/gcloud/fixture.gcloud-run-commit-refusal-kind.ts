/**
 Asks the Google Cloud `run-commit` port for a machine no option can make and
 prints the kind of the failure, which the built command does not print. Run as a
 child of a test, so the create sees that case's disposable home and stand-in.

 @module
 */

import {
  createGcloudRunCommitPort,
  kindOfGcloudRunCommitFailure,
} from '../../../dist/final/node/index.mjs';

try {
  await createGcloudRunCommitPort()
    .createMachine({
      name: 'probe',
      templateName: 'wt-e1a2b3c4',
      templatePresent: false,
    },);
}
catch (error: unknown) {
  /**
   The kind the chain of providers reads.
   */
  const kind = kindOfGcloudRunCommitFailure(error,);
  // The logger writes to this stream too, so the word stands on a line of its own.
  process
    .stdout
    .write(`\nfailure kind: ${kind}\n`,);
}

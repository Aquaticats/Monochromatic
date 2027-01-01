/**
 Asks the AWS `run-commit` port for a machine no offer can make and prints the
 kind of the refusal and whether another offer would be tried. Run as a child of
 a test, so the create sees that case's disposable home and stand-ins.

 @module
 */

import {
  createAwsRunCommitPort,
  isRecoverableAwsRunCommitFailure,
  kindOfAwsRunCommitFailure,
} from '../../../dist/final/node/index.mjs';

try {
  await createAwsRunCommitPort()
    .createMachine({
      location: 'us-east-1',
      name: 'probe',
      templateName: 'wt-e1a2b3c4',
      templatePresent: false,
    },);
}
catch (error: unknown) {
  /**
   Kind of the refusal and whether another offer would be tried.
   */
  const kind = kindOfAwsRunCommitFailure(error,);
  /**
   Whether the refusal is recoverable.
   */
  const recoverable = String(isRecoverableAwsRunCommitFailure(error,),);
  process.stdout
    .write(`\nfailure kind: ${kind} recoverable: ${recoverable}\n`,);
}

/**
 Parts of the backends the built-artifact tests call directly.

 @module
 */

export * from './gcloud/exports-for-built-artifact-verification.ts';
export * from './rental-kind.ts';
export * from './gcloud/exports-for-iap-tunnel-verification.ts';
export { runCommitInAMachine, } from '../run-commit-command.ts';
export { RUN_COMMIT_NO_MACHINE_EXIT_STATUS, } from './run-commit/machine-gone.ts';
export { RunCommitNoMachineError, } from './run-commit/no-machine-error.ts';
export { runCommitRefusedForNoMachine, } from './run-commit/no-machine-refusal.ts';
export * from './aws/exports-for-built-artifact-verification.ts';
export * from './disk-size-providers.ts';
export { createMachineScript, } from './hyper-v/create-scripts.ts';
export { windowsMachineCreateScript, } from './hyper-v/windows-machine-scripts.ts';
export * from './quota-wait-report.ts';
export * from './running-a-command-keeping-its-output.ts';

/**
 Provider record builders and the record's text, exposed for built-artifact
 verification of the rental kind a record carries.

 @internal
 */
export {
  providerRecordOf,
  readyProviderRecordOf,
} from './provider-record-construction.ts';
export { recordText, } from './provider-record-types.ts';
/**
 Run-commit command records and their wrapped guest line, exposed for
 built-artifact verification.

 @internal
 */
export {
  commandInRunCommitMachineOf,
  NO_RUN_COMMIT_COMMAND_CONTEXT,
  NO_RUN_COMMIT_COMMAND_USER,
  runCommitCommandContextOfName,
  runCommitCommandUserForPortOf,
  runCommitCommandUserOf,
  RUN_COMMIT_ROOT_ACCOUNT,
  wordsInRunCommitMachineOf,
} from './run-commit/exec-context.ts';

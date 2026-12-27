// Reading what an archive `mvm run-commit` answered, by status and its cleanup sentence.

import type {
  StandingMachine,
} from './the-add-suite-standing-machines.ts';

//region Constants

/**
 The status `mvm run-commit` ends with when its command succeeded and the destroy of its machine did not confirm the
 machine gone (`package/mvm/cli/src/run-commit-command.ts:69-72`, constant at
 `package/mvm/cli/src/machine-may-still-stand.ts:36`). Status 3 without the cleanup sentence is the command's own
 exit status and the machine is confirmed gone.
 */
export const RUN_COMMIT_MACHINE_MAY_STILL_STAND_EXIT_STATUS = 3;

/**
 What a successful archive build says about its machine.
 */
export type AddTestsBuildAnswer = {
  /**
   The machine whose cleanup was not confirmed, when it may still stand.
   */
  readonly mayStillStandMachine?: StandingMachine;
};

/**
 An archive build failure that still names a machine the cleanup of which did not confirm gone.
 */
export class AddTestsBuildError extends Error {
  readonly mayStillStandMachine: StandingMachine | undefined;

  /**
   @param message - what failed

   @param mayStillStandMachine - the machine that may still stand, when one may
   */
  constructor({
    message,
    mayStillStandMachine,
  }: {
    readonly message: string;
    readonly mayStillStandMachine?: StandingMachine;
  },) {
    super(message,);
    this.name = 'AddTestsBuildError';
    this.mayStillStandMachine = mayStillStandMachine;
  }
}

//endregion Constants

//region Reading the answer

/**
 Whether `mvm run-commit`'s log carries the sentence that says the destroy of its machine did not confirm it gone.

 The sentence is written to standard error by `package/mvm/cli/src/backend/run-commit/run-commit-core.ts:320-321`
 and its wording is `package/mvm/cli/src/machine-may-still-stand.ts:75` and the Google Cloud port's
 `package/mvm/cli/src/backend/gcloud/run-commit-port.ts:220-224`.

 @param logText - the whole `zfs-suite-archive.log`

 @returns whether the cleanup sentence stands in the log
 */
export function runCommitLogSaysMachineMayStillStand(logText: string,): boolean {
  return logText.includes('did not confirm it gone',) && logText.includes('may still stand',);
}

/**
 The reason line an archive `mvm run-commit` log gives, for a failure that names what mvm itself said.

 @param logText - the whole archive command log

 @returns a line beginning `mvm:` when one stands in the log, otherwise the last non-empty line
 */
export function archiveRunCommitReason(logText: string,): string {
  /**
   Every non-empty trimmed line of the log.
   */
  const lines = logText.split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .filter(function hasText(line: string,): boolean {
      return line.length > 0;
    },);
  return lines.findLast(function isMvmLine(line: string,): boolean {
    return line.startsWith('mvm:',);
  },) ?? lines.at(-1,) ?? '';
}

//endregion Reading the answer

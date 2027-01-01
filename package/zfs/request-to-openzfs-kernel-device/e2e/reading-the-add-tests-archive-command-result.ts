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
  /**
   The machine whose cleanup was not confirmed, when it may still stand.
   */
  readonly mayStillStandMachine?: StandingMachine;

  /**
   Whether mvm refused because no machine could be rented, so the caller may run the suite elsewhere.
   */
  readonly noMachine?: boolean;

  /**
   @param message - what failed

   @param mayStillStandMachine - the machine that may still stand, when one may

   @param noMachine - whether mvm refused because no machine could be rented
   */
  constructor({
    message,
    mayStillStandMachine,
    noMachine,
  }: {
    readonly message: string;
    readonly mayStillStandMachine?: StandingMachine;
    readonly noMachine?: boolean;
  },) {
    super(message,);
    this.name = 'AddTestsBuildError';
    if (mayStillStandMachine !== undefined)
      this.mayStillStandMachine = mayStillStandMachine;
    if (noMachine === true)
      this.noMachine = true;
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

 @example
 ```ts
 runCommitLogSaysMachineMayStillStand('mvm: the destroy of mvm-x did not confirm it gone, so the machine may still stand');
 ```
 */
export function runCommitLogSaysMachineMayStillStand(logText: string,): boolean {
  return logText.includes('did not confirm it gone',) && logText.includes('may still stand',);
}

/**
 Whether an archive `mvm run-commit` log carries the refusal sentence of a run that rented no machine.

 `mvm` returns a command's own status 120 as it is, so status 120 alone does not say no machine was rented
 (`package/mvm/cli/doc/running-a-command-on-a-pushed-commit.md`: "A command whose own exit status is 120 is returned
 as it is, and the refusal sentence on standard error tells that apart from a run that rented no machine").

 @param logText - the whole `zfs-suite-archive.log`

 @returns whether a line begins with mvm's no-machine refusal for the Google Cloud backend

 @example
 ```ts
 runCommitLogSaysNoMachine('mvm: mvm run-commit could not create mvm-x on any provider: quota refused\n');
 ```
 */
export function runCommitLogSaysNoMachine(logText: string,): boolean {
  return logText.split('\n',)
    .some(function isNoMachineLine(line: string,): boolean {
      /**
       The line without surrounding whitespace, so only its words decide.
       */
      const trimmed = line.trim();
      return trimmed.startsWith('mvm: mvm run-commit could not create ',)
        || trimmed.startsWith('mvm: mvm run-commit: no provider offer can run this job',)
        || trimmed.startsWith('mvm: creating ',)
        || trimmed.startsWith('mvm: no Google Cloud zone ',)
        || trimmed.startsWith('mvm: Google Cloud answered ',)
        || trimmed.startsWith('mvm: Google Cloud\'s project quota refused ',);
    },);
}

/**
 The reason line an archive `mvm run-commit` log gives, for a failure that names what mvm itself said.

 @param logText - the whole archive command log

 @returns a line beginning `mvm:` when one stands in the log, otherwise the last non-empty line

 @example
 ```ts
 archiveRunCommitReason('mvm: refused\n');
 ```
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
  /**
   The last line that begins with mvm's own marker, when one stands.
   */
  const lastMvmLine = lines.findLast(function isMvmLine(line: string,): boolean {
    return line.startsWith('mvm:',);
  },);
  /**
   The last non-empty line, when no line begins with mvm's marker.
   */
  const lastLine = lines.at(-1,);
  return lastMvmLine
    ?? lastLine
    ?? '';
}

//endregion Reading the answer

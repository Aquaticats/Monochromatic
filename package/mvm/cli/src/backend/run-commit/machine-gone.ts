/**
 The exit status a `run-commit` run ends with when the machine its command ran
 on is gone (reclaimed, ended or deleted) before the caller read the command's
 own exit status.

 A command can answer any status from 0 to 255, so no status can be kept apart
 from every command's own on a Unix process alone. This follows the package's
 existing reserved statuses: `3` for a machine that may still stand, `75` for a
 busy checkout, `125` for a command that never started, and `130` or `143` for a
 signal. `121` is unused by the package and by the shells' own conventions (126
 and 127 are the shells' command-not-executable and command-not-found), so a
 caller can tell the machine's fate from every other status as it can with
 `125`.

 @module
 */

//region Status

/**
 Exit status meaning the machine was gone before the command's own status could
 be read; no command status is mixed up with it beyond any command's ability to
 pick the same number itself, as with
 {@link RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS}.
 */
export const RUN_COMMIT_MACHINE_GONE_EXIT_STATUS = 121;

//endregion Status

//region Sentence

/**
 The line printed on standard error when a run gives up because its machine is
 gone.

 @param fullName - the machine's name as the provider knows it

 @param provider - provider word the run named

 @param spotTakenBack - whether the provider took back a spot machine rather than ending it at its time

 @returns one sentence naming the machine and why the run stopped

 @example
 ```ts
 runCommitMachineGoneSentence({ fullName: 'mvm-wt-e1a2b3c4', provider: 'gcloud' });
 ```
 */
export function runCommitMachineGoneSentence({
  fullName,
  provider,
  spotTakenBack = false,
}: {
  readonly fullName: string;
  readonly provider: string;
  readonly spotTakenBack?: boolean;
},): string {
  if (spotTakenBack) {
    return `mvm: the spot machine ${fullName} on ${provider} was taken back by Amazon, so the run cannot read the command's output or exit status any more; the command is lost with the machine`;
  }
  return `mvm: the machine ${fullName} on ${provider} is gone, so the run cannot read the command's output or exit status any more; the command is lost with the machine`;
}

//endregion Sentence

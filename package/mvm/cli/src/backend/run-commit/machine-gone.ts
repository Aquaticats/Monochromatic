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

/**
 Exit status meaning no machine could be rented for the command, so the command
 was never started: the quota was still full at its deadline, no zone or type
 had room, a provider did not answer its create, every place of `--backend auto`
 refused for lack of machines or was passed over because its listing could not
 be read, or a provider refused its create for lack of machines. A machine that
 was made and then did not answer SSH keeps status 1.

 `121` says a machine is gone, `122` and `123` say a connection to the machine
 carried no record, and `125` says the guest failed before the command started.
 `120` is unused by the package and by the shells' own conventions, so a caller
 such as a GitHub job can tell a run that rented no machine from a command that
 ran and failed. It is neither `122`, which `RUN_COMMIT_NO_RECORD_EXIT_STATUS`
 already means, nor `124`, which coreutils `timeout` returns when it ended a
 command, so a run-commit whose command ran under timeout would look as if no
 machine had been rented and a caller would rent again instead of showing the
 red command.
 */
export const RUN_COMMIT_NO_MACHINE_EXIT_STATUS = 120;

/**
 Sentinel a provider answers when it was asked whether its machine still
 exists and it says the machine does.
 */
export const MACHINE_STILL_STANDS: unique symbol = Symbol('asked whether it exists, the provider answered yes',);

//endregion Status

//region Sentence

/**
 Why a provider's machine is gone, in the words the gone sentence uses.
 */
export type RunCommitMachineGoneReason =
  | {
    /**
     Set when the provider ended the machine by itself, so the command had no part in it.
     */
    readonly byProvider?: true;
    readonly kind: 'because';
    readonly words: string;
  }
    | {
      readonly kind: 'spot-taken-back';
    }
    | {
      readonly kind: 'unknown';
    };

/**
 The names of the providers that take a spot machine back, by the provider word
 a run names.
 */
const SPOT_PROVIDER_NAMES: Readonly<Record<string, string>> = {
  aws: 'Amazon',
  beam: 'Beam',
  gcloud: 'Google',
};

/**
 The line printed on standard error when a run gives up because its machine is
 gone.

 @param fullName - the machine's name as the provider knows it

 @param provider - provider word the run named

 @param reason - provider's reason for the end, or omitted when the provider gives none

 @returns one sentence naming the machine and why the run stopped

 @example
 ```ts
 runCommitMachineGoneSentence({ fullName: 'mvm-wt-e1a2b3c4', provider: 'gcloud' });
 ```
 */
export function runCommitMachineGoneSentence({
  fullName,
  provider,
  reason,
}: {
  readonly fullName: string;
  readonly provider: string;
  readonly reason?: RunCommitMachineGoneReason;
},): string {
  /**
   Tail every sentence ends with.
   */
  const tail = 'so the run cannot read the command\'s output or exit status any more; the command is lost with the machine';
  if (reason?.kind === 'spot-taken-back') {
    return `mvm: the spot machine ${fullName} on ${provider} was taken back by ${SPOT_PROVIDER_NAMES[provider] ?? provider}, ${tail}`;
  }
  if (reason?.kind === 'because') {
    return `mvm: the machine ${fullName} on ${provider} is gone because ${reason.words}, ${tail}`;
  }
  if (reason?.kind === 'unknown') {
    return `mvm: the machine ${fullName} on ${provider} is gone and no reason is known, ${tail}`;
  }
  return `mvm: the machine ${fullName} on ${provider} is gone, ${tail}`;
}

//endregion Sentence

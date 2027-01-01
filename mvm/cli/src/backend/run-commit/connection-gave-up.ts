/**
 The statuses a streamed `run-commit` command ends with when no connection to
 its machine carried a record for the bounded retry window.

 A first connection that never carried a record is kept apart from one that
 carried records before it stopped carrying them: in the first case the guest
 runner never answered, so the command most likely never started; in the second
 the command already started in the guest and may still be running there.

 `121` is the gone-machine status (`./machine-gone.ts`), `122` and `123` are
 these two, `125` is the command-not-started status
 (`./command-not-started.ts`), and `3`, `75`, `130`, `143` keep their existing
 meanings.

 @module
 */

//region Statuses

/**
 Exit status meaning no connection carried any record within the retry window,
 so the guest runner never answered; the command may not have started.
 */
export const RUN_COMMIT_NO_RECORD_EXIT_STATUS = 122;

/**
 Exit status meaning the command had started in the guest but no connection
 carried a record within the retry window after that; the command may still be
 running in the guest.
 */
export const RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS = 123;

//endregion Statuses

//region Sentences

/**
 One sentence naming a connection that gave up before any record reached the
 caller.

 @param fullName - machine name as the provider knows it

 @param giveUpMs - bounded time without a record, in milliseconds

 @param sshWords - last lines of SSH's standard error, or empty text

 @returns the sentence for standard error

 @example
 ```ts
 noRecordSentence({ fullName: 'mvm-wt-e1a2b3c4', giveUpMs: 30_000, sshWords: 'Permission denied' });
 ```
 */
export function noRecordSentence({
  fullName,
  giveUpMs,
  sshWords,
}: {
  readonly fullName: string;
  readonly giveUpMs: number;
  readonly sshWords: string;
},): string {
  /**
   SSH's own words when it wrote any.
   */
  const said = (sshWords === '') ? '' : `; SSH said: ${sshWords}`;
  return `mvm: no connection to ${fullName} carried a record for ${String(giveUpMs)}ms${said}; the guest runner never answered, so the command probably did not start, though if the guest runner did begin it may still be running there`;
}

/**
 One sentence naming a connection that gave up after the command had already
 started in the guest.

 @param fullName - machine name as the provider knows it

 @param giveUpMs - bounded time without a record, in milliseconds

 @param sshWords - last lines of SSH's standard error, or empty text

 @returns the sentence for standard error

 @example
 ```ts
 connectionLostSentence({ fullName: 'mvm-wt-e1a2b3c4', giveUpMs: 30_000, sshWords: 'Connection timed out' });
 ```
 */
export function connectionLostSentence({
  fullName,
  giveUpMs,
  sshWords,
}: {
  readonly fullName: string;
  readonly giveUpMs: number;
  readonly sshWords: string;
},): string {
  /**
   SSH's own words when it wrote any.
   */
  const said = (sshWords === '') ? '' : `; SSH said: ${sshWords}`;
  return `mvm: no record came from ${fullName} for ${String(giveUpMs)}ms after the command started${said}; the command may still be running in the guest`;
}

/**
 One sentence naming a connection that broke off while its machine still ran,
 for a provider that does not reconnect.

 @param fullName - machine name as the provider knows it

 @returns the sentence for standard error

 @example
 ```ts
 connectionBrokeWhileRunningSentence({ fullName: 'mvm-wt-e1a2b3c4' });
 ```
 */
export function connectionBrokeWhileRunningSentence({
  fullName,
}: {
  readonly fullName: string;
},): string {
  return `mvm: the connection to ${fullName} broke off while its machine still runs, so the run cannot read the command's output or exit status any more; the command may still be running in the guest`;
}

/**
 One sentence naming a connection that broke off when the provider could not be
 asked whether its machine still runs.

 @param fullName - machine name as the provider knows it

 @returns the sentence for standard error

 @example
 ```ts
 connectionBrokeAmazonUnansweredSentence({ fullName: 'mvm-wt-e1a2b3c4' });
 ```
 */
export function connectionBrokeAmazonUnansweredSentence({
  fullName,
}: {
  readonly fullName: string;
},): string {
  return `mvm: the connection to ${fullName} broke off and Amazon could not be asked whether its machine still runs, so the run cannot read the command's output or exit status any more; the command may still be running in the guest`;
}

/**
 One sentence naming a connection that broke off when Beam could not be asked
 whether its machine still runs.

 @param fullName - machine name as Beam knows it

 @returns the sentence for standard error

 @example
 ```ts
 connectionBrokeBeamUnansweredSentence({ fullName: 'mvm-wt-e1a2b3c4' });
 ```
 */
export function connectionBrokeBeamUnansweredSentence({
  fullName,
}: {
  readonly fullName: string;
},): string {
  return `mvm: the connection to ${fullName} broke off and Beam could not be asked whether its machine still runs, so the run cannot read the command's output or exit status any more; the command may still be running in the guest`;
}

//endregion Sentences

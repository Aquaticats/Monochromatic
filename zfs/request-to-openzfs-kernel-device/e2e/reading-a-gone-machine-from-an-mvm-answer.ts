// Reading mvm's own words for a machine that is gone, and the sentence that ends a wait with them.
//
// What:  takes the gone-machine sentence from `package/mvm/cli`'s owner module and recognizes the Google Cloud
//        backend's missing-machine line, so a wait that reconnects ends with mvm's own words when the provider took
//        the machine back.

import type { Options, } from './the-options-a-guest-run-names.ts';

//region The owner's gone-machine sentence

/**
 The machine-gone sentence mvm's own owner writes
 (`package/mvm/cli/src/backend/run-commit/machine-gone.ts`).
 */
/* oxlint-disable typescript/no-unsafe-type-assertion -- a dynamic import's value is untyped; this shape is the owner module's own export. */
const { runCommitMachineGoneSentence, } = await import(
  new URL(
    '../../../mvm/cli/src/backend/run-commit/machine-gone.ts',
    import.meta.url,
  ).href
) as {
  readonly runCommitMachineGoneSentence: (input: {
    readonly fullName: string;
    readonly provider: string;
  },) => string;
};
/* oxlint-enable typescript/no-unsafe-type-assertion */

/**
 Words `mvm` writes when its Google Cloud backend finds no machine of the asked name
 (`package/mvm/cli/src/backend/gcloud/find-machine.ts:113`, `GcloudMachineNotFoundError`'s message).
 */
const MVM_NO_GOOGLE_CLOUD_MACHINE_WORDS = 'no Google Cloud machine is named ';

/**
 The answer of {@link machineGoneWordsOf} when the failure named no missing machine.
 */
export const NO_MISSING_MACHINE_WORDS: unique symbol = Symbol('the attempt failure named no missing machine',);

//endregion The owner's gone-machine sentence

//region Reading a gone machine

/**
 The line of one attempt's standard error that says `mvm` named no Google Cloud machine.

 @param stderr - what the failed attempt wrote

 @returns the trimmed line naming the missing machine, or the sentinel for another failure

 @example
 ```ts
 machineGoneWordsOf(''); // NO_MISSING_MACHINE_WORDS
 ```
 */
export function machineGoneWordsOf(stderr: string,): string | typeof NO_MISSING_MACHINE_WORDS {
  for (const line of stderr.split('\n',)) {
    if (line.includes(MVM_NO_GOOGLE_CLOUD_MACHINE_WORDS,))
      return line.trim();
  }
  return NO_MISSING_MACHINE_WORDS;
}

/**
 Whether a value is the sentinel saying no missing machine was named.

 @param value - answer of {@link machineGoneWordsOf}

 @returns whether the failure named no missing machine

 @example
 ```ts
 namesNoMissingMachine(NO_MISSING_MACHINE_WORDS); // true
 ```
 */
export function namesNoMissingMachine(value: string | typeof NO_MISSING_MACHINE_WORDS,): value is typeof NO_MISSING_MACHINE_WORDS {
  return (typeof value) === 'symbol';
}

/**
 The error one gone machine ends a wait with.

 @param mvmWords - the words `mvm` wrote naming the missing machine

 @param options - the run's options, whose backend and guest the sentence names

 @returns the error naming the machine, its provider and mvm's own words

 @example
 ```ts
 machineGoneErrorOf({ mvmWords: 'gone', options });
 ```
 */
export function machineGoneErrorOf({
  mvmWords,
  options,
}: {
  readonly mvmWords: string;
  readonly options: Options;
},): Error {
  return new Error(
    `${runCommitMachineGoneSentence({
      fullName: options.backend
        .hostnameOf(options.name,),
      provider: options.backend
        .kind,
    },)} (${mvmWords})`,
  );
}

//endregion Reading a gone machine

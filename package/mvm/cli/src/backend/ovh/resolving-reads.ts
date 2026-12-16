/**
 One read of the provider's state that a command resolves a machine by, sent again
 as the provider's own client sends a request it could not answer, inside the
 bound that client states, and the sentence the bound says.

 A command that resolves a machine by the project's listing, or that reads the
 listing to report it, makes one read and then acts on what it read. That read is
 not a wait: nothing it follows changes on its own, and a read that gave no answer
 says nothing about the machines the listing holds. So a read the provider did not
 answer is sent again by the statuses `./repeatable-reads.ts` names for a wait's
 read, and a read the provider refused as a wrong request ends the command at once,
 because no number of repeats mends a missing right.

 The bound is the one the provider states for one request, not one this package
 measured for a machine: `./polling.ts` states the pause between two reads, and
 {@link RESOLVING_READ_ATTEMPTS} states how many reads one resolving read may make.
 A command that makes no read past that bound ends with
 {@link resolvingReadFailedMessage}, which says what failed, how many reads failed,
 that nothing at the provider was changed, and that the same command can be run
 again.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { POLL_INTERVAL_MS, } from './polling.ts';
import {
  failedReadsSentence,
  readForWait,
} from './repeatable-reads.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 The most reads one resolving read may make, the first one included.

 Three is the most attempts the provider's own client allows one request
 (`github.com/ovh/sdk-python`, `src/ovhcloud/_core/_retry.py`, `MAX_RETRY_ATTEMPTS`:
 "The most attempts a request may make, the first one included", read on
 2026-12-01), and that file's own comment says those limits "protect the API from
 clients that would retry too often or too fast". So a command that resolves a
 machine asks the listing no more often than the provider's own client would ask
 any request, which is a bound this package did not have to measure: the provider
 states it, and one resolving read is one request of the provider's.

 Two pauses of {@link POLL_INTERVAL_MS} stand between the three reads, so one
 resolving read waits six seconds at most, well inside the 120 seconds the same
 file calls `MAX_RETRY_WAIT`, "The longest total time one request may spend waiting
 between attempts".
 */
export const RESOLVING_READ_ATTEMPTS = 3;

//endregion Constants

//region One resolving read

/**
 Reads the provider's state for a command that resolves a machine by it, sending
 the read again when the provider answered nothing the read can use, and ending at
 {@link RESOLVING_READ_ATTEMPTS} reads with the sentence naming every failed read.

 A read the provider refused as a wrong request is thrown at once, in the words
 {@link readForWait} throws for one, because no number of repeats mends a missing
 right or a signature the API will not accept. A read that answered is the answer,
 whatever the state it names: this function never reads a second time for shape.

 @param read - one resource read, such as `() => listInstances()`

 @param subject - what is read, as a noun phrase the sentence can name, such as `the project's listing`

 @returns the state the first answering read read

 @throws Error from {@link resolvingReadFailedMessage} when every read failed

 @throws {@link OvhApiError} when the provider answered a status that says the
 request itself is wrong, which the first read throws and which is never read again

 @example
 ```ts
 const instances = await readForResolution({ read: listInstances, subject: "the project's listing" });
 ```
 */
export async function readForResolution<T>({
  read,
  subject,
}: {
  readonly read: () => Promise<T>;
  readonly subject: string;
},): Promise<T> {
  /**
   Logger scoped to this read so its lines are namespaced.
   */
  const rl = tagged({
    tag: readForResolution.name,
    l,
  },);
  /**
   Every read that gave no answer, in the words it gave, oldest first.
   */
  const readFailures: string[] = [];
  for (let attempt = 1;; attempt += 1) {
    /**
     The state as this read read it, or what the provider said instead.
     */
    // oxlint-disable-next-line no-await-in-loop -- deliberate serial read of one resource
    const answered = await readForWait({ read, },);
    if (answered.kind === 'answer') {
      return answered.value;
    }
    readFailures.push(answered.detail,);
    if (attempt >= RESOLVING_READ_ATTEMPTS) {
      throw new Error(resolvingReadFailedMessage({
        readFailures,
        subject,
      },),);
    }
    rl.warn(
      `${subject} gave no answer: ${answered.detail}; reading it again in ${String(POLL_INTERVAL_MS,)}ms`,
    );
    // oxlint-disable-next-line no-await-in-loop -- deliberate pause before the next read of one resource
    await wait(POLL_INTERVAL_MS,);
  }
}

//endregion One resolving read

//region The sentence a resolving read ends with

/**
 Says that every read of one resource failed, in the words each answer gave, that
 nothing at the provider was touched, and that the same command can be run again.

 The sentence is the one a person reads when a push, an exec, a pull, a shell, a
 list, a create or a destroy could not resolve its machine: the command made reads
 only, so nothing was created, deleted, started or copied, and the command that
 failed is the command to repeat.

 @param readFailures - every read that gave no answer, in the words it gave

 @param subject - what was read, as a noun phrase the sentence can name, such as `the project's listing`

 @returns the sentence the bound throws

 @example
 ```ts
 resolvingReadFailedMessage({ readFailures: ['OVHcloud GET ... answered 500: Internal server error'], subject: "the project's listing" });
 ```
 */
export function resolvingReadFailedMessage({
  readFailures,
  subject,
}: {
  readonly readFailures: readonly string[];
  readonly subject: string;
},): string {
  return `${
    failedReadsSentence({
      readFailures,
      subject,
    },)
  }: no machine was touched, nothing was created, deleted, started or copied, and the same command can be run again.`;
}

//endregion The sentence a resolving read ends with

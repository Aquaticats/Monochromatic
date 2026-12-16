/**
 Reads the secret values the driver wrote into the descriptor this process was started with, and closes it.

 `secret-value-masking-extension.ts` re-exports `readTheSecretValuesHandedOver` at the path callers knew.

 @module
 */

import {
  closeSync,
  readSync,
} from 'node:fs';
import type { SecretValue, } from './secret-value-masking.ts';
import {
  SecretValuesHandoverError,
  valuesOfSecretValuesHandover,
} from './secret-values-handed-to-pi.ts';

/**
 The longest payload the descriptor may hold, which is a few kilobytes of names and values for every source of one machine, and far
 below what a pipe of its own would need before a writer had to wait.
 */
const LONGEST_HANDOVER_BYTES = 1_048_576;

//region Reading what the driver handed over

/**
 Reads the payload the driver wrote into the descriptor this process was started with, and closes the descriptor so no command
 started later can read what is left.

 The read is synchronous because it must finish, and the descriptor must be closed, before this process takes a prompt: a command
 Pi starts would inherit the descriptor, and every later reader of `/proc/self/fd` inside a run would find it.

 @param fd - the descriptor the driver opened

 @returns the payload as text

 @throws SecretValuesHandoverError when the descriptor is not there, or holds more than a handover of this size

 @example
 ```ts
 const payload = payloadHandedOver({ fd: 3, },);
 ```
 */
function payloadHandedOver({ fd, }: { readonly fd: number },): string {
  /**
   What reading the descriptor gave.
   */
  const read = readAndCloseTheDescriptor({ fd, },);
  if ('failure' in read) {
    throw new SecretValuesHandoverError(
      `the descriptor the secret values are handed over on could not be read, so this run would work with its masking off: ${Error.isError(read.failure,) ? read.failure
        .name : 'a failure'}`,
    );
  }
  return read.text;
}

/**
 Reads a descriptor's payload and closes it, whatever the read gave.

 @param fd - the descriptor to read and close

 @returns the payload, or what the read threw
 */
function readAndCloseTheDescriptor({ fd, }: { readonly fd: number },): { readonly text: string } | {
  readonly failure: unknown;
} {
  /**
   The payload's bytes, which is a pipe: one read gives whatever has arrived, so the reads go on until the writer's end closes.
   */
  const buffer = Buffer.alloc(LONGEST_HANDOVER_BYTES,);
  /**
   How many bytes have been read so far, which is the place in the buffer the next read writes to. The count is in a holder rather
   than a binding so the drain stays one expression of the loop's bound.
   */
  const read: { filled: number } = { filled: 0, };
  try {
    while (read.filled < buffer.length) {
      /**
       How many bytes this read gave, which is zero once the writer has closed its end.
       */
      /* oxlint-disable-next-line no-restricted-syntax/no-sync -- the descriptor must be drained before a prompt is taken. */
      const bytes = readSync(
        fd,
        buffer,
        read.filled,
        buffer.length - read.filled,
        null,
      );
      if (bytes === 0) {
        break;
      }
      read.filled += bytes;
    }
    closeTheDescriptor({ fd, },);
    return { text: buffer.subarray(
      0,
      read.filled,
    )
      .toString('utf8',), };
  }
  catch (error) {
    closeTheDescriptor({ fd, },);
    return { failure: error, };
  }
}

/**
 Closes the descriptor the values came on, saying nothing when it is already gone.

 @param fd - the descriptor to close
 */
function closeTheDescriptor({ fd, }: { readonly fd: number },): void {
  try {
    /* oxlint-disable-next-line no-restricted-syntax/no-sync -- the descriptor must be closed before a command can inherit it. */
    closeSync(fd,);
  }
  catch (error) {
    // A descriptor already gone is exactly what closing it wanted, and nothing about it is worth a run's standard error.
    if (!Error.isError(error,)) {
      throw error;
    }
  }
}

/**
 Reads the values the driver wrote into the descriptor, and closes it.

 @param fd - the descriptor the driver opened

 @returns the values, which are kept in this process for masking and nowhere else

 @throws SecretValuesHandoverError when the descriptor is not there or does not hold a handover, which is how a run started
 without a driver that read the values refuses to work

 @example
 ```ts
 const values = readTheSecretValuesHandedOver({ fd: 3, },);
 ```
 */
export function readTheSecretValuesHandedOver({ fd, }: { readonly fd: number },): readonly SecretValue[] {
  return valuesOfSecretValuesHandover({ payload: payloadHandedOver({ fd, },), },);
}

//endregion Reading what the driver handed over

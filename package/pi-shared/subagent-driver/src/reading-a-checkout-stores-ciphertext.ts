/**
 Reads and parses a checkout's store ciphertext, which is read for its names rather than decrypted here.

 `secret-values-in-the-checkout-store.ts` uses the store file name and these readers.

 @module
 */

import { readOrdinaryFile, } from './read-ordinary-file.ts';
import {
  isMissingPathFailure,
  plainCauseOf,
} from './secret-values-in-the-files-of-this-machine.ts';

/**
 The store's own file name, which the reader's discovery looks for.
 */
export const STORE_FILE_NAME = '.env.local.json';

/**
 Reads a store's ciphertext.

 @param storePath - the store

 @returns its text, or why it could not be read

 @example
 ```ts
 const read = await textOfTheStore({ storePath: '/repo/.env.local.json' },);
 ```
 */
export async function textOfTheStore({ storePath, }: { readonly storePath: string },): Promise<
  | { readonly text: string }
    | { readonly cause: string }
  > {
  try {
    return { text: await readOrdinaryFile(storePath,), };
  }
  catch (error) {
    if (isMissingPathFailure({ error, },)) {
      return { cause: `${storePath} is not there to read`, };
    }
    // A named pipe, a device or a folder is there and cannot be read as a store: the read refuses it instead of waiting on it.
    return { cause: plainCauseOf(error,), };
  }
}

/**
 Parses a store's ciphertext, which is read for its names rather than decrypted here.

 @param ciphertext - the store's text

 @returns what it parsed to, or why it is not the JSON a store is

 @example
 ```ts
 const parsed = parseStore({ ciphertext: '{"SOPS_KEY":"value"}', },);
 ```
 */
export function parseStore({ ciphertext, }: { readonly ciphertext: string },):
  | { readonly parsed: unknown }
    | { readonly cause: string } {
  try {
    return { parsed: JSON.parse(ciphertext,), };
  }
  catch (error) {
    return { cause: `${STORE_FILE_NAME} is not the JSON a sops store is (${plainCauseOf(error,)})`, };
  }
}

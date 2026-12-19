/**
 The Rust library `package/fs-id/c-library`, opened with `node:ffi`.
 
 Every `node:ffi` call holds up everything else in Node until it returns. The
 library therefore works on a thread of its own, and `rustAnswer` asks for the
 answer between short pauses.
 
 @module
 */

import {
  dlopen,
  suffix,
  toString as textAt,
} from 'node:ffi';
import { fileURLToPath, } from 'node:url';

import { wait, } from '@monochromatic-dev/async-time-core/ts';

/**
 Milliseconds between two questions about an answer.
 
 Measured on Linux on 2026-12-18: an answer took 3.6 ms when Node waited for it
 and 4.3 ms with this pause, and nothing else was held up for more than 2.1 ms.
 */
const PAUSE_MS = 1;

/**
 Library file for this operating system and processor.
 
 Resolved by package name, so it is found from `src`, from `dist` and from a
 bundle of another package alike.
 */
const LIBRARY_PATH = fileURLToPath(import.meta.resolve(
  `@monochromatic-dev/fs-id-core/native/fs-id-${process.platform}-${process.arch}.${suffix}`,
),);

/**
 Functions of the library. The names and types are those of
 `package/fs-id/c-library/src/lib.rs`, and nothing checks that they agree: a
 wrong one can end the process.
 */
const { functions: rust, } = dlopen(
  LIBRARY_PATH,
  {
    fs_id_start: {
      arguments: [
        'string',
        'uint8',
      ],
      return: 'pointer',
    },
    fs_id_take: {
      arguments: ['pointer',],
      return: 'pointer',
    },
    fs_id_free_text: {
      arguments: ['pointer',],
      return: 'void',
    },
    fs_id_is_valid: {
      arguments: ['string',],
      return: 'uint8',
    },
  },
);

/**
 Address the library gives when it has nothing to give.
 */
const NO_ADDRESS = 0n;

/**
 Copies a text out of the library and frees it there.
 
 @param address - text from `fs_id_take`, unusable afterwards
 
 @returns the text
 */
function takenText(address: bigint,): string {
  /**
   The text, freed by the library that made it when this function ends.
   */
  using borrowed = {
    address,
    [Symbol.dispose](): void {
      rust.fs_id_free_text(address,);
    },
  };
  return textAt(borrowed.address,) ?? '';
}

/**
 Asks the library which filesystem holds a path.
 
 @param path - path without a zero character, which would cut it short
 
 @param preserveTargetPath - whether to skip canonicalizing the path; relative paths are made absolute without resolving links, and the operating system may still follow a link when asked
 
 @returns lines written by `package/fs-id/c-library/src/answer_text.rs`
 
 @example
 ```ts
 await rustAnswer({ path: '/', preserveTargetPath: false, },);
 ```
 */
export function rustAnswer({
  path,
  preserveTargetPath,
}: {
  readonly path: string;
  readonly preserveTargetPath: boolean;
},): Promise<string> {
  /**
   Work that was started, used up by the first answer.
   */
  const ticket = rust.fs_id_start(
    path,
    preserveTargetPath ? 1 : 0,
  );
  return (async function askUntilAnswered(): Promise<string> {
    /**
     Address of the answer once there is one.
     */
    let address = rust.fs_id_take(ticket,);
    while (address === NO_ADDRESS) {
      // oxlint-disable-next-line no-await-in-loop -- each question has to wait for the pause after the one before it
      await wait(PAUSE_MS,);
      address = rust.fs_id_take(ticket,);
    }
    return takenText(address,);
  })();
}

/**
 Asks the library whether a text is an identity.
 
 @param text - text without a zero character, which would cut it short
 
 @returns whether the library accepts it
 
 @example
 ```ts
 rustAccepts('fs-uuid_abcd',); // true
 ```
 */
export function rustAccepts(text: string,): boolean {
  return rust.fs_id_is_valid(text,) === 1;
}

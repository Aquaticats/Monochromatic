/**
 The Rust library `package/desktop-notification/c-library`, opened with `node:ffi` at the first notification.

 Every `node:ffi` call holds up everything else in Node until it returns. The library therefore posts on a
 thread of its own, and `libraryAnswer` asks for the answer between short pauses.

 Nothing is loaded when this module is imported, `node:ffi` included: a program whose library is missing or
 not built still starts and does its work, and Node prints its `ExperimentalWarning` only in a program that posts.

 @module
 */

import { fileURLToPath, } from 'node:url';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { DesktopNotificationError, } from './errors.ts';

/**
 Milliseconds between two questions about an answer, the pause `@monochromatic-dev/fs-id-core` uses.

 Measured on Linux on 2026-12-18 for that package: an answer took 3.6 ms when Node waited for it and 4.3 ms
 with this pause, and nothing else was held up for more than 2.1 ms.
 */
const PAUSE_MS = 1;

/**
 Address the library gives when it has nothing to give.
 */
const NO_ADDRESS = 0n;

/**
 Package logger root.
 */
const l = tagged({ tag: 'desktop-notification', },);

/**
 Opens the library file and names its functions. The names and types are those of
 `package/desktop-notification/c-library/src/functions_called_from_c.rs`, and nothing checks that they agree:
 a wrong one can end the process. Everything about a notification travels in one JSON text, so these
 types do not change with what a notification can say.

 @param libraryFile - file to open, or nothing for the one this package's build made

 @returns the functions, and Node's reader of a text at an address

 @throws when `node:ffi` is missing, or the file is missing or is not this library
 */
async function open(libraryFile?: string,) {
  /**
   Node's foreign function interface, imported only now.
   */
  const ffi = await import('node:ffi');
  /**
   Resolved by package name, so it is found from `src`, from `dist` and from a bundle of another package alike.
   */
  const file = libraryFile ?? fileURLToPath(import.meta.resolve(
    `@monochromatic-dev/desktop-notification-core/native/desktop-notification-${process.platform}-${process.arch}.${ffi.suffix}`,
  ),);
  l.debug(`opening the library ${file}`,);
  return {
    ...ffi.dlopen(
      file,
      {
        desktop_notification_start: {
          arguments: ['string',],
          return: 'pointer',
        },
        desktop_notification_take: {
          arguments: ['pointer',],
          return: 'pointer',
        },
        desktop_notification_free_text: {
          arguments: ['pointer',],
          return: 'void',
        },
      },
    ),
    textAt: ffi.toString,
  };
}

/**
 Libraries opened so far, by the file a caller named; the empty name is the package's own. An attempt that
 failed is not kept, so a long-running program posts once the library has been built.
 */
const opened = new Map<string, ReturnType<typeof open>>();

/**
 Opens a library once and keeps it.

 @param libraryFile - file to open, or nothing for the one this package's build made

 @returns the opened library

 @throws DesktopNotificationError when it cannot be opened
 */
async function openedLibrary(libraryFile?: string,): ReturnType<typeof open> {
  /**
   Name under which this library is kept.
   */
  const name = libraryFile ?? '';
  /**
   The attempt already made or running for this file.
   */
  const attempt = opened.get(name,) ?? open(libraryFile,);
  opened.set(
    name,
    attempt,
  );
  try {
    return await attempt;
  }
  catch (error: unknown) {
    opened.delete(name,);
    l.debug(`the library cannot be opened: ${caughtValueText(error,)}`,);
    throw new DesktopNotificationError({
      reason: 'library-unavailable',
      words: `${
        libraryFile === undefined ? 'the library this package builds' : `the library file ${libraryFile}`
      } cannot be opened: ${caughtValueText(error,)}. Build it with `
        + '`pants --no-pantsd export-codegen //package/desktop-notification/core:build`, or name a built file '
        + 'with the option libraryFile.',
      cause: error,
    },);
  }
}

/**
 Hands one request to the library and gives its answer.

 @param request - JSON text as `package/desktop-notification/c-library/src/request.rs` reads it

 @param libraryFile - file to open, or nothing for the one this package's build made

 @returns lines written by `package/desktop-notification/c-library/src/answer_text.rs`

 @throws DesktopNotificationError when the library cannot be opened

 @example
 ```ts
 await libraryAnswer({ request: JSON.stringify(fields,), },);
 ```
 */
export async function libraryAnswer({
  request,
  libraryFile,
}: {
  readonly request: string;
  readonly libraryFile?: string | undefined;
},): Promise<string> {
  /**
   The opened functions.
   */
  const {
    functions,
    textAt,
  } = await openedLibrary(libraryFile,);
  /**
   Post that was started, used up by the first answer.
   */
  const ticket = functions.desktop_notification_start(request,);
  /**
   Asks until the answer is there. The timers of the pauses keep Node running meanwhile, so a program that
   only awaits its notification does not end before it is posted.

   @returns address of the answer
   */
  async function answerAddress(): Promise<bigint> {
    /**
     Address of the answer once there is one.
     */
    let address = functions.desktop_notification_take(ticket,);
    while (address === NO_ADDRESS) {
      // oxlint-disable-next-line no-await-in-loop -- each question has to wait for the pause after the one before it
      await wait(PAUSE_MS,);
      address = functions.desktop_notification_take(ticket,);
    }
    return address;
  }
  /**
   The answer, freed by the library that made it when this function ends.
   */
  using borrowed = {
    address: await answerAddress(),
    [Symbol.dispose](): void {
      functions.desktop_notification_free_text(this.address,);
    },
  };
  return textAt(borrowed.address,) ?? '';
}

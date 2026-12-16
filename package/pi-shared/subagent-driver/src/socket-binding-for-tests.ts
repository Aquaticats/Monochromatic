/**
 Sockets bound in a test: at one path, at a browser's depth under a folder a run is handed, and at the longest path the platform
 answers for.

 These are a test's own instruments and not the shipped code's: the driver answers whether a folder can hold a browser's socket by
 binding one (`socket-under-the-temporary-folder-of-a-run.ts`), and a test that relied on that answer to say whether a bind works
 would be asking the code under test. So the binds here are made again, and the platform's limit is found by binding sockets of
 growing length rather than read from a figure.

 Every folder a socket is bound in is one the caller made and removes.

 @module
 */

import {
  mkdir,
  rm,
} from 'node:fs/promises';
import { once, } from 'node:events';
import {
  createServer,
  type Server,
} from 'node:net';
import {
  dirname,
  join,
} from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

//region What a bind answers

/**
 What binding a socket at one path answered.
 */
export type BindAnswer =
  | { readonly bound: true }
    | {
    /**
     Nothing is listening at that path, and this is what the operating system said about the bind.
     */
      readonly bound: false;

    /**
     The operating system's own words, which name the call and the path it was about.
     */
      readonly reason: string;
    };

/**
 How many random characters Chrome's own template leaves for `mkdtemp` to replace, from the `XXXXXX` that
 `base/files/file_util_posix.cc` appends to a prefix before calling it.
 */
const BROWSER_SOCKET_FOLDER_RANDOM_CHARACTERS = 6;

/**
 The folder Chrome makes under the temporary folder it is given, from `base/files/file_util_posix.cc`: `FormatTemporaryFileName`
 names the prefix `org.chromium.Chromium` in a build without Google Chrome branding, followed by those random characters.
 */
const BROWSER_SOCKET_FOLDER_NAME = `org.chromium.Chromium.${'0'.repeat(BROWSER_SOCKET_FOLDER_RANDOM_CHARACTERS,)}`;

/**
 The bytes a path adds to the folder it starts in at the least: the separator and one character of a name.
 */
const SHORTEST_PATH_OVER_FOLDER = 2;

/**
 The socket's own name, from `kSingletonSocketFilename` in `chrome/common/chrome_constants.h`.
 */
const BROWSER_SOCKET_FILE_NAME = 'SingletonSocket';

//endregion What a bind answers

//region Binding a socket

/**
 What closes a server and removes the folder its socket was made in, however the bind ended.

 @param server - the server that listened, or did not

 @param folder - the folder the socket was made in, which the caller made

 @returns an object whose disposal closes the server and removes that folder

 @example
 ```ts
 await using closed = serverClosed({ server, folder: '/home/a/.cache/test-scratch/x/s' });
 ```
 */
function serverClosed({
  server,
  folder,
}: {
  readonly server: Server;
  readonly folder: string;
},): AsyncDisposable {
  return {
    async [Symbol.asyncDispose](): Promise<void> {
      if (server.listening) {
        server.close();
        await once(
          server,
          'close',
        );
      }
      await rm(
        folder,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

/**
 Binds a socket at one path, or says why it cannot.

 The folder the path is in is made first, so a bind answers about the path's length rather than about a folder that is not there.

 @param path - the path to bind at

 @returns whether anything is listening there, and what the operating system said when nothing is

 @example
 ```ts
 const answer = await bindsSocketAt({ path: '/home/a/.cache/test-scratch/x/s' });
 ```
 */
export async function bindsSocketAt({ path, }: { readonly path: string },): Promise<BindAnswer> {
  /**
   The server whose bind answers the question, closed again whatever the answer was.
   */
  const server: Server = createServer();
  /**
   The folder the socket is made in, which is the one the caller named.
   */
  const folder = dirname(path,);
  /**
   What closes the server and removes the folder, however the bind ends.
   */
  await using closed = serverClosed({
    server,
    folder,
  },);
  try {
    await mkdir(
      folder,
      { recursive: true, },
    );
    server.listen(path,);
    await once(
      server,
      'listening',
    );
    return { bound: true, };
  }
  catch (error) {
    return {
      bound: false,
      reason: caughtValueText(error,),
    };
  }
}

/**
 Whether a socket can be bound at the depth a browser binds one under a folder, which is the question the driver asks.

 @param folder - the folder a program's temporary files are given

 @returns whether anything listened there

 @example
 ```ts
 const bound = await bindsABrowsersSocketUnder({ folder: '/home/a/temp/agent/temporary-folder-links/9f2c1ab3d4e5' });
 ```
 */
export async function bindsABrowsersSocketUnder({ folder, }: { readonly folder: string },): Promise<boolean> {
  /**
   What binding at a browser's depth under the folder answered.
   */
  const answer = await bindsSocketAt({
    path: join(
      folder,
      BROWSER_SOCKET_FOLDER_NAME,
      BROWSER_SOCKET_FILE_NAME,
    ),
  },);
  return answer.bound;
}

//endregion Binding a socket

//region The platform's limit

/**
 Longest name one folder of a padded path may carry, kept below the 255 bytes a name holds so that a path is stopped by the length
 asked for and never by a name that may not be that long.
 */
const LONGEST_PADDING_FOLDER_NAME = 100;

/**
 The longest socket path {@link platformSocketPathLimit} looks for a limit up to, which is above every limit a unix socket path
 has on a platform this package runs on, and short enough that building the paths it probes costs a few folders.
 */
const LONGEST_PROBED_SOCKET_PATH = 512;

/**
 Builds a path under a folder that is exactly a number of bytes long.

 The characters are spread over folders of at most {@link LONGEST_PADDING_FOLDER_NAME} so that a long path is stopped by the length
 asked for and never by a name longer than a name may be.

 @param folder - the folder the path starts in, which the path's own folders are not made in yet

 @param bytes - the whole length the path is to have in bytes, which is the same as its length in characters for ASCII

 @returns the path, whose folders the caller makes before binding anything at it

 @throws Error when the folder is already too long for the length asked for

 @example
 ```ts
 const path = pathWithLength({ folder: '/home/a/x', bytes: 200 });
 ```
 */
export function pathWithLength({
  folder,
  bytes,
}: {
  readonly folder: string;
  readonly bytes: number;
},): string {
  /**
   The characters and the separator after the folder that the length asked for leaves.
   */
  const wanted = bytes - folder.length;
  if (wanted < 2) {
    throw new Error(`a path of ${String(bytes,)} bytes cannot be made under a folder of ${String(folder.length,)} bytes`,);
  }
  /**
   How many folders the characters are spread over: each costs one separator, and each holds at least one character.
   */
  const folders = Math.max(
    1,
    Math.ceil((wanted - 1) / (LONGEST_PADDING_FOLDER_NAME + 1),),
  );
  /**
   The characters left once every separator is counted.
   */
  const characters = wanted - folders;
  if (characters < folders) {
    throw new Error(`a path of ${String(bytes,)} bytes holds too few characters for the folders it needs`,);
  }
  /**
   The character count of each folder, the last of which takes what an even split leaves over.
   */
  const lengths = Array.from(
    { length: folders, },
    function evenShare() {
      return Math.floor(characters / folders,);
    },
  );
  lengths[lengths.length - 1] = (lengths.at(-1,) ?? 0) + (characters - ((lengths[0] ?? 0)
    * folders));
  return join(
    folder,
    ...lengths.map(function paddingOf(length,) {
      return 'p'.repeat(length,);
    },),
  );
}

/**
 The longest socket path this platform's kernel accepts under a folder, found by binding sockets of growing length.

 The length is taken from the platform at run time rather than from a figure written here: a unix socket's path holds as many
 bytes as the platform's own address structure does, and this answer is what the kernel's `bind` accepts.

 @param folder - a folder the probe sockets are made under, which the caller removes

 @returns the longest path, in bytes, that a socket bound under that folder may have

 @example
 ```ts
 const limit = await platformSocketPathLimit({ folder: '/home/a/x' });
 ```
 */
export async function platformSocketPathLimit({ folder, }: { readonly folder: string },): Promise<number> {
  /**
   The longest length that bound and the shortest length that was refused, which the search below narrows to neighbours.
   */
  const bounds = {
    binds: folder.length + SHORTEST_PATH_OVER_FOLDER,
    refused: Math.max(
      folder.length + SHORTEST_PATH_OVER_FOLDER
        + 1,
      LONGEST_PROBED_SOCKET_PATH,
    ),
  };
  // The shortest path there is binds whenever the folder can hold a socket at all, and a folder that cannot is a failure of the
  // caller's fixture rather than a limit of the platform.
  if (!(await bindsSocketAt({ path: pathWithLength({
    folder,
    bytes: bounds.binds,
  },), },)).bound) {
    throw new Error(
      `not even the shortest socket path under ${folder} (${String(bounds.binds,)} bytes) could be bound, so this folder is no place to ask about the limit`,
    );
  }
  // The bound is widened by doubling until the platform refuses one, so that a limit above the first guess costs a few binds
  // rather than every length from one upwards.
  // oxlint-disable-next-line eslint/no-await-in-loop -- one length's answer decides the next length, so the binds cannot be asked at once
  while (await bindsSocketAt({ path: pathWithLength({
    folder,
    bytes: bounds.refused,
  },), },)
    .then(function bound(answer,) {
      return answer.bound;
    },)) {
    bounds.binds = bounds.refused;
    bounds.refused *= 2;
    // A platform that takes a longer path than this file probes for is not a platform this package runs on, and guessing further
    // would bind sockets for no answer.
    if (bounds.refused > LONGEST_PROBED_SOCKET_PATH) {
      throw new Error(`a socket bound at ${String(LONGEST_PROBED_SOCKET_PATH,)} bytes, so this fixture cannot find the limit`,);
    }
  }
  // The limit sits between the longest that bound and the shortest that was refused, and halving that gap finds it: the two lengths
  // are neighbours when nothing sits between them.
  while ((bounds.refused - bounds.binds) > 1) {
    /**
     The length to try next, halfway between what bound and what was refused.
     */
    const middle = Math.floor((bounds.binds + bounds.refused) / 2,);
    /**
     What binding at that length answered, which says which half holds the limit.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- the answer decides which half holds the limit, so one bind follows the last
    const answer = await bindsSocketAt({ path: pathWithLength({
      folder,
      bytes: middle,
    },), },);
    if (answer.bound) {
      bounds.binds = middle;
    }
    else {
      bounds.refused = middle;
    }
  }
  return bounds.binds;
}

//endregion The platform's limit

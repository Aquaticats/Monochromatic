/**
 The socket a browser binds under the folder a run's temporary files are given, and the answer a program's own attempt gives.

 Chrome keeps a process singleton socket under the temporary folder it is given, one folder deeper than that folder, and refuses a
 path whose length reaches the platform's socket address. The path it makes, and the length it refuses at, come from Chromium's own
 source:

 - the folder is `org.chromium.Chromium.<six characters>`, from `base/files/file_util_posix.cc`: `FormatTemporaryFileName` names
   the prefix `org.chromium.Chromium` in a build without Google Chrome branding, and the `XXXXXX` that `GetTempTemplate` appends is
   what `mkdtemp` replaces, six characters long;
 - the socket inside it is `SingletonSocket`, from `kSingletonSocketFilename` in `chrome/common/chrome_constants.h`;
 - the refusal is `SetupSockAddr` in `chrome/browser/process_singleton_posix.cc`, which answers `path.length() >=
   std::size(addr->sun_path)` with the fatal line `Socket path too long: <path>`.

 A path is answered here by binding a socket at it rather than by comparing its length with a figure: a platform states how long a
 socket path may be through its own `bind`, and the folder a program keeps its socket in is asked about where that program puts it.

 `package/pi-shared/subagent-driver/doc/troubleshooting/a-socket-path-under-a-runs-temporary-folder-is-too-long-for-a-browser.md`
 walks the measurements this module's caller was built from.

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
import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

//region What a browser binds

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
 The socket's own name, from `kSingletonSocketFilename` in `chrome/common/chrome_constants.h`, and from the failure this
 repository's rounds met, which read
 `Socket path too long: <run folder>/temporary-files-pi-wrote/org.chromium.Chromium.3LoIQr/SingletonSocket`.
 */
const BROWSER_SOCKET_FILE_NAME = 'SingletonSocket';

/**
 What binding a socket at the depth a browser binds one under a folder answered.
 */
export type BindAnswer =
  | { readonly bound: true }
    | {
    /**
     Nothing is listening there, and this is what the operating system said about the bind.
     */
      readonly bound: false;

    /**
     The operating system's own words, which name the call and the path it was about.
     */
      readonly reason: string;
    };

//endregion What a browser binds

//region The folder the bind is made in

/**
 What closes a server and removes the folder a probe socket was made in, however the probe ends.

 The answer is taken by the caller and the cleanup is this object's, so the arm that bound and the arm that was refused leave the
 same folder behind: none.

 @param server - the server that listened, or did not

 @param folder - the folder the socket was made in, which is the browser's own folder under the temporary one

 @returns an object whose disposal closes the server and removes that folder

 @example
 ```ts
 await using closed = probeFolderRemoved({ server, folder: '/home/a/temp/agent/temporary-folder-links/9f2c/org.chromium.Chromium.0' });
 ```
 */
function probeFolderRemoved({
  server,
  folder,
}: {
  readonly server: Server;
  readonly folder: string;
},): AsyncDisposable {
  return {
    async [Symbol.asyncDispose](): Promise<void> {
      // A server that never listened has nothing to close, and closing one that did ends when the socket is gone, so the folder is
      // removed after the close rather than beside it.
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
 The path a browser keeps its socket at under the folder a run's temporary files are given.

 @param temporaryFolder - the folder a program's temporary files are given, which the variables `TMPDIR`, `TMP` and `TEMP` name

 @returns the socket's path, which is what the platform's limit is about

 @example
 ```ts
 const socketPath = browserSocketPathUnder({ temporaryFolder: '/home/a/temp/agent/temporary-folder-links/9f2c1ab3d4e5' });
 ```
 */
export function browserSocketPathUnder({ temporaryFolder, }: { readonly temporaryFolder: string },): string {
  return join(
    temporaryFolder,
    BROWSER_SOCKET_FOLDER_NAME,
    BROWSER_SOCKET_FILE_NAME,
  );
}

/**
 Binds a socket at the depth a browser binds one under a folder, inside a folder of its own that is removed again.

 @param folder - the folder a program's temporary files are given

 @returns whether a socket could be bound there, and what the operating system said when it could not

 @example
 ```ts
 const answer = await bindsATemporaryFolderSocket({ folder: '/home/a/temp/agent/temporary-folder-links/9f2c1ab3d4e5' });
 ```
 */
export async function bindsATemporaryFolderSocket({ folder, }: { readonly folder: string },): Promise<BindAnswer> {
  /**
   The folder the browser makes for its socket, which is the folder a program is handed and never a folder of somebody else's.
   */
  const browserFolder = join(
    folder,
    BROWSER_SOCKET_FOLDER_NAME,
  );
  /**
   The server whose bind answers the question, closed again whatever the answer was.
   */
  const server: Server = createServer();
  /**
   What closes the server and removes the folder the probe socket was made in, however the bind ends.
   */
  await using closed = probeFolderRemoved({
    server,
    folder: browserFolder,
  },);
  try {
    await mkdir(browserFolder,);
    server.listen(browserSocketPathUnder({ temporaryFolder: folder, },),);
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

//endregion The folder the bind is made in

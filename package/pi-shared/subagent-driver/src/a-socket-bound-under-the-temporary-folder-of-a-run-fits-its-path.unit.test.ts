/**
 The socket a browser binds under the folder a run's temporary files are given, held against the path the driver hands that run.

 Chrome keeps its singleton socket under the temporary folder it is given, one folder deeper than that folder:
 `chrome/browser/process_singleton_posix.cc` makes the socket at `<temporary folder>/org.chromium.Chromium.<six characters>/SingletonSocket`
 and refuses a path whose length reaches `sun_path` (`SetupSockAddr`, whose refusal reads `Socket path too long: <path>` in a
 Chromium build). A run folder is named for its round, and a round's name is long on purpose, so the folder
 `temporary-files-pi-wrote` sits under is as long as the longest run folder measured here, and the socket under it has to bind.

 Every folder this file makes is disposable, and every socket it binds is bound inside one and removed.

 @module
 */

import {
  mkdir,
  mkdtemp,
  rm,
} from 'node:fs/promises';
import {
  createServer,
  type Server,
} from 'node:net';
import {
  dirname,
  join,
} from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { makeTemporaryFolderOfARun, } from '../dist/final/node/index.mjs';

//region What Chrome binds, and how long a run folder is

/**
 The longest run folder path measured under the runs folder this machine writes them in.

 Measured on 2026-11-28 with `find ${HOME}/temp/agent/pi-runs -mindepth 1 -maxdepth 1 -type d -printf '%p\n' | awk '{print
 length($0)}' | sort --numeric-sort | tail --lines=1`, which answered `178` over `3081` run folders, the longest being
 `review-git-policy-cli-landed-removal-passes-every-control-main-passes-shell-aliases-forwarded-unread-and-three-removal-names-settled-at-00ba90b007-1`.
 A round's name is long on purpose: it says what the round holds to a reader who only lists the runs folder.
 */
const LONGEST_RUN_FOLDER_PATH_BYTES = 178;

/**
 The first part of the folder Chrome makes for its socket, from `base/files/file_util_posix.cc` (`FormatTemporaryFileName` names
 the prefix `org.chromium.Chromium` in a build without Google Chrome branding), followed by a dot.
 */
const CHROME_SOCKET_FOLDER_NAME_START = 'org.chromium.Chromium.';

/**
 How many random characters Chrome's own template leaves for `mkdtemp` to replace, from the `XXXXXX` that
 `base/files/file_util_posix.cc` appends to a prefix before calling it.
 */
const CHROME_SOCKET_FOLDER_RANDOM_CHARACTERS = 6;

/**
 The socket's own name, from `kSingletonSocketFilename` in `chrome/common/chrome_constants.cc`, and from the failure this
 repository's rounds met, which read
 `Socket path too long: <run folder>/temporary-files-pi-wrote/org.chromium.Chromium.3LoIQr/SingletonSocket`.
 */
const CHROME_SOCKET_FILE_NAME = 'SingletonSocket';

/**
 Longest name one folder of a padded path may carry, kept below the 255 bytes a name holds so that a path is stopped by the length
 asked for and never by a name that may not be that long.
 */
const LONGEST_PADDING_FOLDER_NAME = 100;

/**
 The longest socket path this file looks for a limit up to, which is above every limit a unix socket path has on a platform this
 package runs on, and short enough that building the paths it probes costs a few folders.
 */
const LONGEST_PROBED_SOCKET_PATH = 512;

//endregion What Chrome binds, and how long a run folder is

//region Binding a socket

/**
 What binding a socket at one path answered.
 */
type BindAnswer =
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
 Binds a socket at one path, or says why it cannot.

 The folder the path is in is made first, so that a bind answers about the path's length rather than about a folder that is not
 there.

 @param path - the path to bind at

 @returns whether anything is listening there, and what the operating system said when nothing is

 @example
 ```ts
 const answer = await bindsSocketAt({ path: '/home/a/.cache/test-scratch/x/s' });
 ```
 */
async function bindsSocketAt({ path, }: { readonly path: string },): Promise<BindAnswer> {
  await mkdir(dirname(path,), { recursive: true, },);
  /**
   The server whose bind answers the question, closed again whatever the answer was.
   */
  const server: Server = createServer();
  try {
    await new Promise<void>(
      function startsListening(resolve, reject,) {
        server.once('error', reject,);
        server.listen(path, function listening() {
          resolve();
        },);
      },
    );
    return { bound: true, };
  }
  catch (error) {
    return { bound: false, reason: String(error,), };
  }
  finally {
    await new Promise<void>(
      function closes(resolve,) {
        server.close(function closed() {
          resolve();
        },);
      },
    );
    await rm(path, { force: true, },);
  }
}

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
function pathWithLength({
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
  lengths[lengths.length - 1] = (lengths[lengths.length - 1] ?? 0) + (characters - (lengths[0] ?? 0) * folders);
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
async function platformSocketPathLimit({ folder, }: { readonly folder: string },): Promise<number> {
  /**
   The shortest path that can be made under the folder, which is the folder, a separator and one character: no socket path is
   shorter than this one, so the search starts here rather than below the folder's own length.
   */
  const shortest = folder.length + 2;
  /**
   The longest length that bound and the shortest length that was refused, which the search below narrows to neighbours.
   */
  const bounds = {
    binds: shortest,
    refused: Math.max(shortest + 1, LONGEST_PROBED_SOCKET_PATH),
  };
  /**
   What binding at the shortest path answered, which is no answer about the limit when the folder cannot hold a socket at all.
   */
  const atTheShortest = await bindsSocketAt({ path: pathWithLength({ folder, bytes: shortest, },), },);
  if (!atTheShortest.bound) {
    throw new Error(
      `not even the shortest socket path under ${folder} (${String(shortest,)} bytes) could be bound: ${atTheShortest.reason}`,
    );
  }
  // The bound is widened by doubling until the platform refuses one, so that a limit above the first guess costs a few binds
  // rather than every length from one upwards.
  // oxlint-disable-next-line eslint/no-await-in-loop -- one length's answer decides the next length, so the binds cannot be asked at once
  while (await bindsSocketAt({ path: pathWithLength({ folder, bytes: bounds.refused, },), },).then(function bound(answer,) {
    return answer.bound;
  },)) {
    bounds.binds = bounds.refused;
    bounds.refused *= 2;
    // A platform that takes a longer path than this file probes for is not a platform this package runs on, and guessing further
    // would bind sockets for no answer.
    if (bounds.refused > LONGEST_PROBED_SOCKET_PATH) {
      throw new Error(`a socket bound at ${String(LONGEST_PROBED_SOCKET_PATH,)} bytes, so this file cannot find the limit`,);
    }
  }
  // The limit sits between the longest that bound and the shortest that was refused, and halving that gap finds it: the two
  // lengths are neighbours when nothing sits between them.
  while ((bounds.refused - bounds.binds) > 1) {
    /**
     The length to try next, halfway between what bound and what was refused.
     */
    const middle = Math.floor((bounds.binds + bounds.refused) / 2,);
    // oxlint-disable-next-line eslint/no-await-in-loop -- the answer decides which half holds the limit, so one bind follows the last
    const answer = await bindsSocketAt({ path: pathWithLength({ folder, bytes: middle, },), },);
    if (answer.bound) {
      bounds.binds = middle;
    }
    else {
      bounds.refused = middle;
    }
  }
  return bounds.binds;
}

/**
 The path Chrome keeps its singleton socket at, under the temporary folder one of these runs is given.

 @param temporaryFolder - the folder a run's temporary files are given, which the variables `TMPDIR`, `TMP` and `TEMP` name

 @returns the socket path Chrome makes there

 @example
 ```ts
 const socketPath = chromeSocketPathUnder({ temporaryFolder: '/runs/a-1/temporary-files-pi-wrote' });
 ```
 */
function chromeSocketPathUnder({ temporaryFolder, }: { readonly temporaryFolder: string },): string {
  return join(
    temporaryFolder,
    `${CHROME_SOCKET_FOLDER_NAME_START}${'0'.repeat(CHROME_SOCKET_FOLDER_RANDOM_CHARACTERS,)}`,
    CHROME_SOCKET_FILE_NAME,
  );
}

/**
 A folder this test may write in, removed however the test ends.
 */
type DisposableFolder = {
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a folder of the test's own.

 @returns the folder and its disposer

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<DisposableFolder> {
  /**
   The folder, named after what the test holds in it.
   */
  const path = await mkdtemp(join(
    scratchRoot(),
    'pi-driver-socket-under-temporary-folder-',
  ),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(
        path,
        { recursive: true, force: true, },
      );
    },
  };
}

//endregion Binding a socket

//region The path a run is handed

/**
 The run folder a test asks the driver about: one whose path is as long as the longest measured here, so that the answer says
 what the longest round of this machine meets.

 @param folder - the disposable folder the run's runs folder is made in

 @returns the run folder's path, whose folder the driver's maker makes

 @example
 ```ts
 const runFolder = runFolderAsLongAsTheLongest({ folder: '/home/a/.cache/test-scratch/x' });
 ```
 */
function runFolderAsLongAsTheLongest({ folder, }: { readonly folder: string },): string {
  /**
   The folder this run's runs folder is in, which the driver's maker makes together with the run folder.
   */
  const runsFolder = join(folder, 'runs',);
  /**
   The characters the run folder's own name needs to reach the measured longest path.
   */
  const nameCharacters = LONGEST_RUN_FOLDER_PATH_BYTES - runsFolder.length - 1;
  if (nameCharacters < 1) {
    throw new Error(
      `a runs folder of ${String(runsFolder.length,)} bytes leaves no room for a run folder of ${
        String(LONGEST_RUN_FOLDER_PATH_BYTES,)
      } bytes`,
    );
  }
  return join(
    runsFolder,
    // Letters, because the run folder's name is a syllable of the round's own name rather than a shape under test.
    'a'.repeat(nameCharacters,),
  );
}

//endregion The path a run is handed

await describe({
  name: '',
  children: [
    describe({
      name: 'a socket bound at the depth Chrome binds one',
      children: [
        it({
          name: 'binds under the folder a run named as long as the longest measured one is handed',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The run folder whose path is as long as the longest measured on this machine.
             */
            const runFolder = runFolderAsLongAsTheLongest({ folder: folder.path, },);
            expect(runFolder.length,).toBe(LONGEST_RUN_FOLDER_PATH_BYTES,);
            /**
             The folder this run's temporary files are given, as the driver makes it and names it in the variables a program
             reads its temporary folder from.
             */
            const made = await makeTemporaryFolderOfARun({ runFolder, },);
            /**
             The path Chrome would keep its singleton socket at, one folder deeper than the folder it is given.
             */
            const socketPath = chromeSocketPathUnder({ temporaryFolder: made.folder, },);
            /**
             What binding at that path answered.
             */
            const answer = await bindsSocketAt({ path: socketPath, },);
            // The path and what the operating system said are in the failure, so a red reads like the round's own: a socket that
            // could not be bound under the folder the run was handed. Chrome's own refusal names the same path and reads
            // `Socket path too long: <path>`.
            if (!answer.bound) {
              throw new Error(
                `no socket could be bound at the depth Chrome binds one under the temporary folder of a run named as long as the longest one measured: ${
                  String(socketPath.length,)
                } bytes, in ${socketPath}: ${answer.reason}`,
              );
            }
          },
        },),
        it({
          name: 'finds the platform\'s own limit at run time, and sees a bind at that length succeed where one byte more is refused',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The longest socket path this platform accepts under the test's folder, measured by binding sockets of growing length.
             */
            const limit = await platformSocketPathLimit({ folder: folder.path, },);
            /**
             What binding at exactly the limit answered.
             */
            const atTheLimit = await bindsSocketAt({
              path: pathWithLength({ folder: folder.path, bytes: limit, },),
            },);
            /**
             What binding one byte longer answered.
             */
            const oneMore = await bindsSocketAt({
              path: pathWithLength({ folder: folder.path, bytes: limit + 1, },),
            },);
            // The measurement is a control and not a note: a length the platform accepts has to bind, and the length after it has
            // to be refused, or this file cannot tell a short path from a long one.
            expect(atTheLimit.bound,).toBe(true,);
            expect(oneMore.bound,).toBe(false,);
            expect(limit,).toBeGreaterThan(0,);
          },
        },),
      ],
    },),
  ],
},);

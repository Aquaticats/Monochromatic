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
  mkdtemp,
  realpath,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  bindsSocketAt,
  makeTemporaryFolderOfARun,
  pathWithLength,
  platformSocketPathLimit,
  shortPathToTheTemporaryFolderOfARun,
} from '../dist/final/node/index.mjs';

//region What a browser binds, and how long a run folder is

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
 The socket's own name, from `kSingletonSocketFilename` in `chrome/common/chrome_constants.h`, and from the failure this
 repository's rounds met, which read
 `Socket path too long: <run folder>/temporary-files-pi-wrote/org.chromium.Chromium.3LoIQr/SingletonSocket`.
 */
const CHROME_SOCKET_FILE_NAME = 'SingletonSocket';

/**
 The path Chrome keeps its singleton socket at, under the temporary folder one of these runs is given.

 It is built here from Chromium's own source rather than taken from this package, so the control does not trust the code it holds.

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
 The bytes Chrome puts after the folder it is given, which is its own folder and the socket's name.

 @returns that many bytes, read from the path the builder makes for a folder named by nothing
 */
function chromeSocketDepth(): number {
  return chromeSocketPathUnder({ temporaryFolder: '', },).length;
}

//endregion What a browser binds, and how long a run folder is

//region The folders this file makes

/**
 A folder this test may write in, removed however the test ends.
 */
type DisposableFolder = {
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a folder of the test's own, under the scratch folder the harness names.

 @returns the folder and its disposer

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<DisposableFolder> {
  return disposable(
    await mkdtemp(join(
      scratchRoot(),
      'pi-driver-socket-under-temporary-folder-',
    ),),
  );
}

/**
 Makes a scratch folder short enough that the short path made inside it leaves room for the socket a browser binds under it.

 The harness's own scratch folder is longer than that: a socket path holds about a hundred and eight bytes, a browser's own folder
 and name take 45 of them, and the link the driver makes is the scratch folder's path plus the links folder's name and the key.

 @returns the folder and its disposer

 @example
 ```ts
 await using shortRoot = await makeShortScratchRoot();
 ```
 */
async function makeShortScratchRoot(): Promise<DisposableFolder> {
  return disposable(
    // The empty home's path is too long for the socket path, so the account's short standard runtime folder holds this fixture.
    await mkdtemp(join('/run/user', String(process.getuid?.() ?? 1_000,), 'p',),),
  );
}

/**
 What removes a folder once its test has ended.

 @param path - the folder to remove

 @returns the folder and its disposer

 @example
 ```ts
 await using folder = disposable('~/.cache/test-scratch/x');
 ```
 */
function disposable(path: string,): DisposableFolder {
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

//endregion The folders this file makes

//region The path a run is handed

/**
 The run folder a test asks the driver about: one whose path is as long as the longest measured here, so that the answer says
 what the longest round of this machine meets.

 @param folder - the disposable folder the run's runs folder is made in

 @returns the run folder's path, whose folder the driver's maker makes

 @example
 ```ts
 const runFolder = runFolderAsLongAsTheLongest({ folder: '~/.cache/test-scratch/x' });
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
          name: 'binds under the short path a run named as long as the longest measured one is handed',
          fn: async () => {
            await using folder = await makeFolder();
            await using shortRoot = await makeShortScratchRoot();
            /**
             The run folder whose path is as long as the longest measured on this machine.
             */
            const runFolder = runFolderAsLongAsTheLongest({ folder: folder.path, },);
            expect(runFolder.length,).toBe(LONGEST_RUN_FOLDER_PATH_BYTES,);
            /**
             The folder this run's Pi writes its temporary files in, which the driver makes inside the run folder.
             */
            const made = await makeTemporaryFolderOfARun({ runFolder, },);
            /**
             What the driver hands the run's programs: the short path that stands for that folder.
             */
            const short = await shortPathToTheTemporaryFolderOfARun({
              temporaryFolder: made.folder,
              scratchRoot: shortRoot.path,
            },);
            // The path a program is handed holds a socket at a browser's depth, and the driver's own answer says so: no problem was
            // left for the run's feed.
            expect(short.socketProblem,).toBeUndefined();
            /**
             The path Chrome would keep its singleton socket at, one folder deeper than the folder it is given.
             */
            const socketPath = chromeSocketPathUnder({ temporaryFolder: short.path, },);
            /**
             What binding at that path answered.
             */
            const answer = await bindsSocketAt({ path: socketPath, },);
            // The path and what the operating system said are in the failure, so a red reads like the round's own: a socket that
            // could not be bound under the folder the run was handed. Chrome's own refusal names the same path and reads
            // `Socket path too long: <path>`.
            if (!answer.bound) {
              throw new Error(
                `no socket could be bound at the depth Chrome binds one under the short path a run named as long as the longest one measured is handed: ${
                  String(socketPath.length,)
                } bytes, in ${socketPath}: ${answer.reason}`,
              );
            }
            // The files still land in the folder inside the run folder, which is what a run keeps and what its session transcript's
            // paths lead to once the link is followed.
            expect(await realpath(short.path,),).toBe(made.folder,);
          },
        },),
        it({
          name: 'cannot bind under the folder inside the run folder, which is why the run is handed a short path to it',
          fn: async () => {
            await using folder = await makeFolder();
            await using shortRoot = await makeShortScratchRoot();
            /**
             The run folder whose path is as long as the longest measured on this machine.
             */
            const runFolder = runFolderAsLongAsTheLongest({ folder: folder.path, },);
            /**
             The folder this run's Pi writes its temporary files in.
             */
            const made = await makeTemporaryFolderOfARun({ runFolder, },);
            /**
             What the driver hands the run's programs.
             */
            const short = await shortPathToTheTemporaryFolderOfARun({
              temporaryFolder: made.folder,
              scratchRoot: shortRoot.path,
            },);
            /**
             The longest socket path this platform accepts, measured here rather than written down.
             */
            const limit = await platformSocketPathLimit({ folder: folder.path, },);
            // The two lengths, held against the platform's own limit: the folder inside the run folder has no room for the socket,
            // and the short path the run is handed has.
            expect(made.folder.length + chromeSocketDepth(),).toBeGreaterThan(limit,);
            expect(short.path.length + chromeSocketDepth(),).toBeLessThanOrEqual(limit,);
            // And the bind itself says the same, so this is not a comparison of figures alone.
            expect((await bindsSocketAt({ path: chromeSocketPathUnder({ temporaryFolder: made.folder, },), },)).bound,).toBe(false,);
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

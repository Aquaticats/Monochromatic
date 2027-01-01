/**
 The `podman` a run's unit has first on its `PATH`, and the `PATH` that puts it there.

 Why: a unit with any path property runs in a user namespace of its own, and a rootless container needs a namespace range that one
 cannot give, so `podman` started inside the unit fails. The program here hands each `podman` command to a service of the account's
 manager, which is outside that namespace and outside the unit's mounts, so the containers a run's brief tells it to start work.

 What it is: a link named `podman` in the run's own folder, pointing at this package's
 `hand-a-podman-command-to-the-manager` entry, so the package's own code is what runs and no shell line is built anywhere. Beside
 the link the launcher or driver writes the account podman's path in `ACCOUNT_PODMAN_RECORD_NAME`, so the hand-over finds the account's
 podman even when it is started with no search path, as Pants fingerprints a `system_binary` candidate.
 The link's mode is not changed: a symbolic link's own permission bits are not used to run it, and `chmod` on the link's path
 changes the entry file's mode in the checkout instead.

 @module
 */

import {
  mkdir,
  readlink,
  symlink,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';
import {
  NO_ACCOUNT_PODMAN,
  accountPodmanOnPathIfAny,
  writeAccountPodmanRecord,
} from './the-account-podman-of-a-run.ts';
import { siblingCommandEntry, } from './sibling-command-entry.ts';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 What the run's own folder calls the folder holding its `podman`, which the launcher or driver makes for this start and no earlier attempt did.
 */
export const PODMAN_FOLDER_NAME_IN_A_RUN_FOLDER: string = 'bin';

/**
 What the link is called, which is the name a run types.
 */
const PODMAN_NAME: string = 'podman';

/**
 What making the run's `podman` needs.
 */
export type PodmanOfARunRequest = {
  /**
   The run's own folder, which this start made.
   */
  readonly runFolder: string;

  /**
   The entry of the program that hands one `podman` command to the account's manager, which the link names.
   */
  readonly entry: string;
};

/**
 Makes the `podman` a run's unit finds first on its `PATH`.

 @param request - the run's own folder and the entry of the program that hands a command to the manager

 @returns the folder to put first on the unit's `PATH`

 @throws the error the link gives, such as a run folder that is not there

 @example
 ```ts
 const folder = await makeThePodmanOfARun({ runFolder: '/runs/a-1', entry: '/pkg/src/hand-a-podman-command-to-the-manager.ts', });
 ```
 */
export async function makeThePodmanOfARun(request: PodmanOfARunRequest,): Promise<string> {
  /**
   The run's own folder and the entry the link names, each on its own line.
   */
  const {
    runFolder,
    entry,
  } = request;
  /**
   The folder the link lives in.
   */
  const folder = join(
    runFolder,
    PODMAN_FOLDER_NAME_IN_A_RUN_FOLDER,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   The link the run's folder holds, which a launcher that already made it left pointing at the entry.
   */
  const link = join(
    folder,
    PODMAN_NAME,
  );
  try {
    await readlink(link,);
  }
  catch (error) {
    // A link that is not there is the one this makes; any other refusal is one this reports.
    if (errorCodeOf(error,) !== MISSING_PATH_CODE) {
      throw error;
    }
    await symlink(
      entry,
      link,
    );
  }
  return folder;
}

/**
 Puts the run's own `podman` first on a `PATH`.

 Why first: a run that types `podman` must reach this program, not the account's own `podman`, which cannot start a container inside
 the unit at all.

 @param folder - the folder the run's `podman` is in, which `makeThePodmanOfARun` made

 @param path - the `PATH` the session has

 @returns that `PATH` with the folder first

 @example
 ```ts
 const path = pathWithThePodmanOfARun({ folder: '/runs/a-1/bin', path: '/usr/bin:/bin', });
 ```
 */
export function pathWithThePodmanOfARun({
  folder,
  path
}: {
  readonly folder: string;
  readonly path: string
},): string {
  // A launcher that already put the folder first left the path as it is, so a second look at the same run adds no entry twice.
  if ((path === folder) || path.startsWith(`${folder}:`,)) {
    return path;
  }
  return `${folder}:${path}`;
}

/**
 Makes the run's `podman` and puts it first on the `PATH` a run's units get.

 @param request - the run's own folder, the package folder the program's entry is found in, and the `PATH` the session has

 @returns the `PATH` that finds the run's own `podman` first

 @throws Error when the program's entry cannot be found, and the error the link gives

 @example
 ```ts
 const path = await pathOfARunThatCanStartContainers({ runFolder: '/runs/a-1', packageFolder: '/pkg/src', path: '/usr/bin:/bin', });
 ```
 */
export async function pathOfARunThatCanStartContainers(request: {
  readonly runFolder: string;
  readonly packageFolder: string;
  readonly path: string;
}): Promise<string> {
  /**
   The run's folder, the package folder the entry is found in, and the session's `PATH`, each on its own line.
   */
  const {
    runFolder,
    packageFolder,
    path,
  } = request;
  /**
   The folder the run's own `podman` is in.
   */
  const folder = await makeThePodmanOfARun({
    runFolder,
    entry: await siblingCommandEntry({
      folder: packageFolder,
      command: 'hand-a-podman-command-to-the-manager',
    },),
  },);
  /**
   The account podman the session's search path resolves, when one is there.
   */
  const account = await accountPodmanOnPathIfAny({
    path,
    ownFolder: folder,
  },);
  if (account !== NO_ACCOUNT_PODMAN) {
    await writeAccountPodmanRecord({
      folder,
      podman: resolve(account.podman,),
    },);
  }
  return pathWithThePodmanOfARun({
    folder,
    path,
  },);
}

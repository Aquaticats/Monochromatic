/**
 The `gh` a run's unit has first on its `PATH`: a link to this package's `run-gh-outside-its-apparmor-profile` entry, which starts
 the account's own `gh` under the unconfined AppArmor profile.

 Why: a unit with any path property, such as the run's `ReadOnlyPaths=`, runs in a user and mount namespace of its own. On this
 machine `gh` has an AppArmor profile that cannot reach the session bus socket `/run/user/<uid>/bus` from a private mount namespace:
 the connect succeeds and the first write of the D-Bus authentication ends with `EACCES`, so `gh` never reaches the keyring and asks
 GitHub without a login. The host profile is not ours to widen from a run, so the run's own `PATH` puts a wrapper under the name
 `gh`; the mount namespace and its read-only checkout stay exactly as they were.

 @module
 */

import {
  chmod,
  mkdir,
  rm,
  symlink,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { siblingCommandEntry, } from './sibling-command-entry.ts';
import { RUN_BIN_FOLDER_NAME, } from './the-bin-folder-of-a-run.ts';

/**
 The name the run's `gh` link carries, which is the name a run types.
 */
export const GH_NAME_IN_A_RUN_FOLDER: string = 'gh';

/**
 The mode the link is given, which makes it a program the unit can run: the owner may read, write and run it, and nobody else may.
 */
const EXECUTABLE_ONLY_BY_ITS_OWNER = 0o700;

/**
 Makes the `gh` a run's unit finds first on its `PATH`.

 The link points at this package's `run-gh-outside-its-apparmor-profile` entry, which starts the real `gh` under the unconfined
 AppArmor profile, and it is written after the package's `podman` link in the same folder, so both are made for a start that asks
 for the unit.

 @param runFolder - the run's own folder, which this start made

 @param packageFolder - the folder this package's own command entries are in

 @returns the link's path, inside the run's `bin/` folder

 @throws the error the link gives, such as a run folder that is not there, or the entry lookup's error when this package has no such
 command

 @example
 ```ts
 const link = await makeTheGhOfARun({ runFolder: '/runs/a-1', packageFolder: '/pkg/src', });
 ```
 */
export async function makeTheGhOfARun({
  runFolder,
  packageFolder,
}: {
  /**
   The run's own folder, which this start made.
   */
  readonly runFolder: string;

  /**
   The folder this package's own command entries are in, which a test replaces with a folder of its own.
   */
  readonly packageFolder: string;
},): Promise<string> {
  /**
   The folder the run's own programs are in.
   */
  const folder = join(
    runFolder,
    RUN_BIN_FOLDER_NAME,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   The link the run finds as `gh`.
   */
  const link = join(
    folder,
    GH_NAME_IN_A_RUN_FOLDER,
  );
  // A start that runs twice over one run folder leaves the link it needs rather than an error.
  await rm(
    link,
    { force: true, },
  );
  await symlink(
    await siblingCommandEntry({
      folder: packageFolder,
      command: 'run-gh-outside-its-apparmor-profile',
    },),
    link,
  );
  // The entry is already executable when the package is installed; a link to a source file in a checkout keeps its own mode, which
  // is the executable one this package's entries carry.
  await chmod(
    link,
    EXECUTABLE_ONLY_BY_ITS_OWNER,
  );
  return link;
}

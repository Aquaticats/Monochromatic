/**
 The folder inside a run folder that holds the programs a run's unit finds first on its `PATH`.

 Two programs of this package live there, both of them programs the run needs because its unit runs in namespaces of its own: its
 `podman`, which hands a command to a service of the account's manager (`./podman-for-a-run.ts`), and its `gh`, which runs under the
 account's unconfined AppArmor profile so that it can reach the session bus of its keyring
 (`./gh-for-a-run.ts`). Both links point at entries beside this package's other commands, and no shell line is built anywhere.

 @module
 */

/**
 The folder's name under the run folder, which the launcher makes for this start and no earlier attempt did.
 */
export const RUN_BIN_FOLDER_NAME: string = 'bin';

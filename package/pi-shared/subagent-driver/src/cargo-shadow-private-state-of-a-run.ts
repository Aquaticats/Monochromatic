/**
 Names the folder inside one run's folder that gives every local Cargo command of that run a package-cache lock of its own, so
 no build of the run waits behind another agent's fetch or resolution and the shared Cargo registry is never written by a build.

 The folder is not made here: the Cargo shadow creates it the first time a local Cargo command of the run enters its private mount
 namespace. Naming the variable in the run's environment is what tells the shadow to enter that namespace; the folder is inside the
 run folder, so the state it holds belongs to this run and no other.

 @module
 */

import { join, } from 'node:path';

//region Constants

/**
 The variable the driver puts in its Pi's environment, holding the folder where this run's private Cargo state lives.
 */
export const CARGO_SHADOW_PRIVATE_CARGO_STATE_VARIABLE = 'CARGO_SHADOW_PRIVATE_CARGO_STATE';

/**
 The folder's name inside a run's folder.
 */
export const CARGO_SHADOW_PRIVATE_CARGO_STATE_FOLDER_NAME = 'cargo-shadow-private-cargo-state';

//endregion Constants

//region Where the folder is

/**
 The folder inside one run's folder where the Cargo shadow keeps that run's private package-cache lock and private view of the
 shared Cargo home.

 @param runFolder - the folder this run writes

 @returns the folder's path

 @example
 ```ts
 const folder = cargoShadowPrivateCargoStateOfARun({ runFolder: '/runs/copy-route-4', });
 ```
 */
export function cargoShadowPrivateCargoStateOfARun({ runFolder, }: { readonly runFolder: string },): string {
  return join(
    runFolder,
    CARGO_SHADOW_PRIVATE_CARGO_STATE_FOLDER_NAME,
  );
}

//endregion Where the folder is

/**
 The one recipe that prepares a plain Ubuntu 26.04 or plain CachyOS for the
 repository's dev tools: a shell script made from the pins and a digest that
 names the result.

 The recipe is the interface other image writers share: a cloud image or a
 template runs `script` as root and stores `digest` in the image's name and
 marker. The digest changes with the pins, the packages and the script itself.

 @module
 */

import { createHash, } from 'node:crypto';

import {
  COMPILED_PROGRAM_BUILD_VERSION,
  type CompiledProgramRecipeEntries,
} from './dev-tools-compiled-programs.ts';
import { cargoShadowMainCommitOf, } from './dev-tools-recipe-cargo-shadow.ts';
import { DEV_TOOLS_DIGEST_PLACEHOLDER, } from './dev-tools-recipe-paths.ts';
import {
  devToolsPinsOf,
} from './dev-tools-recipe-pins.ts';
import { devToolsRecipeTemplateOf, } from './dev-tools-recipe-shell-lines.ts';
import {
  devToolsPackagesOf,
  type DevToolsArchitecture,
  type DevToolsSystem,
} from './dev-tools-recipe-systems.ts';
import { machineTracesRemovalLinesOf, } from './dev-tools-recipe-guest-lines.ts';
import { PACMAN_HOOKS_IN_A_CONTAINER_COMMAND, } from './pacman-hooks-in-a-container.ts';
import type { PacmanKeyringMaker, } from './pacman-keyring.ts';

//region Constants

/**
 Hexadecimal characters the returned digest keeps.
 */
const DIGEST_HEX_LENGTH = 32;

//endregion Constants

//region Shapes

/**
 The prepared recipe: one POSIX shell script and the digest naming its result.

 @example
 ```ts
 const { digest, script } = await devToolsRecipeOf({ root: process.cwd() });
 ```
 */
export type DevToolsRecipe = {
  /**
   Lower-case hexadecimal digest of the pins, packages and script.
   */
  readonly digest: string;
  /**
   One POSIX shell script that prepares plain Ubuntu 26.04 or plain CachyOS
  when run as root.
   */
  readonly script: string;
  /**
   Finished archives the script installs instead of compiling Git and OpenSSH.
   */
  readonly compiledPrograms?: CompiledProgramRecipeEntries;
};

//endregion Shapes

//region Recipe

/**
 Builds the dev-tools recipe from the repository's lock file and the recorded
 release pins.

 @param root - folder holding `chromapm.lock.json`

 @param system - system the script prepares, Ubuntu 26.04 when omitted

 @param architecture - architecture the downloads must run on, x64 when omitted

 @param lockText - lock text to read instead of the folder's own file

 @param compiledPrograms - finished archives to install instead of compiling, absent to compile

 @returns the recipe's digest and shell script, with the digest written into the
 script's marker

 @throws Error when the lock cannot be read or lacks a release the recipe needs

 @example
 ```ts
 const { digest, script } = await devToolsRecipeOf({ root: '/work/monochromatic' });
 ```
 */
export async function devToolsRecipeOf({
  architecture = 'x64',
  compiledPrograms,
  root,
  system = 'ubuntu',
  lockText,
}: {
  readonly architecture?: DevToolsArchitecture;
  readonly compiledPrograms?: CompiledProgramRecipeEntries;
  readonly root: string;
  readonly system?: DevToolsSystem;
  readonly lockText?: string;
},): Promise<DevToolsRecipe> {
  /**
   Every release and component the recipe holds.
   */
  const pins = await devToolsPinsOf({
    architecture,
    root,
    ...((lockText === undefined) ? {} : { lockText, }),
  },);
  /**
   Commit of main that last touched cargo-shadow or a crate it uses.
   */
  const cargoShadowCommit = await cargoShadowMainCommitOf({ root, },);
  /**
   Script with the digest left as a placeholder so the digest covers every line.
   The digest uses the source-build form either way, so a cached bake and a
   cloud source bake of one lock carry the same recipe digest.
   */
  const digestTemplate = devToolsRecipeTemplateOf({
    cargoShadowCommit,
    pins,
    system,
  },);
  /**
   Script the caller receives, installing finished archives when given.
   */
  const template = (compiledPrograms === undefined)
    ? digestTemplate
    : devToolsRecipeTemplateOf({
      cargoShadowCommit,
      compiledPrograms,
      pins,
      system,
    },);
  /**
   Package names the script installs on this system.
   */
  const packages = devToolsPackagesOf(system,);
  /**
   Digest of the pins, the package list and the script before the digest is
   written into it.
   */
  const digest = createHash('sha256',)
    .update(JSON.stringify({
      // Each way CachyOS is cleared, so a change to either bakes its images anew.
      cleanup: (system === 'cachyos')
        ? [
          machineTracesRemovalScript({ pacmanKeyringMadeBy: 'boot-service', },),
          machineTracesRemovalScript({ pacmanKeyringMadeBy: 'image-build', },),
        ].join('\n',)
        : machineTracesRemovalScript(),
      // x64 stays out of the digest so every image made before Arm support carries the same digest.
      ...((architecture === 'x64') ? {} : { architecture, }),
      // What the CachyOS container image adds around the recipe, so a change to it bakes the image anew.
      ...((system === 'cachyos') ? { containerImageSteps: PACMAN_HOOKS_IN_A_CONTAINER_COMMAND, } : {}),
      compiledProgramDeliveryVersion: COMPILED_PROGRAM_BUILD_VERSION,
      packages,
      pins,
      ...((system === 'ubuntu') ? { ubuntuRelease: '26.04', } : {}),
    },),)
    .update('\n',)
    .update(digestTemplate,)
    .digest('hex',)
    .slice(
    0,
    DIGEST_HEX_LENGTH,
    );
  return {
    ...(compiledPrograms === undefined ? {} : { compiledPrograms, }),
    digest,
    script: template.replaceAll(
      DEV_TOOLS_DIGEST_PLACEHOLDER,
      digest,
    ),
  };
}

//endregion Recipe

//region Machine traces

/**
 One POSIX shell script that removes what belongs to one machine or account and
 must not reach a baked image: machine identity, SSH host keys, snakeoil key,
 shell histories, account SSH folders, cloud-init's instance state and, on a
 system with pacman, pacman's keyring with its private key. Run it
 as root at the end of a bake, right before shutdown, when the bake's machine is
 not one a job goes on using; `run-commit` does not run it.

 @param traces - who makes the next pacman keyring, given for a system with
 pacman and absent for any other; an image specification says it itself

 @returns a POSIX shell script ending nonzero when a removal fails

 @example
 ```ts
 const script = machineTracesRemovalScript({ pacmanKeyringMadeBy: 'boot-service' });
 ```
 */
export function machineTracesRemovalScript(traces: {
  readonly pacmanKeyringMadeBy?: PacmanKeyringMaker;
} = {},): string {
  return machineTracesRemovalLinesOf(traces,)
    .join('\n',);
}

//endregion Machine traces

/**
 The parts of the compiled-program identity the dev-tools recipe holds: the
 build recipe version and the guest folder a finished archive is read from.

 @module
 */

//region Constants

/**
 Version of the remote build recipe, part of each cache key so a changed build
 recipe makes a fresh archive.
 */
export const COMPILED_PROGRAM_BUILD_VERSION = 1;

/**
 Folder inside a baked image where the recipe reads the finished archives.
 */
export const COMPILED_PROGRAM_GUEST_DIR = '/root/mvm-dev-tools-compiled';

//endregion Constants

//region Shapes

/**
 What the recipe needs to install one program from a finished archive.
 */
export type CompiledProgramRecipeEntry = {
  /**
   Sha256 of the finished archive.
   */
  readonly sha256: string;
};

/**
 Recipe entries for the compiled archives, one optional per program.
 */
export type CompiledProgramRecipeEntries = {
  readonly git?: CompiledProgramRecipeEntry;
  readonly openssh?: CompiledProgramRecipeEntry;
};

//endregion Shapes

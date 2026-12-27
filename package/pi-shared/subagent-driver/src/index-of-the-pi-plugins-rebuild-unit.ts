/**
 The library surface of the two units that rebuild Pi's built plugin files at each move of `main`: the units themselves, the three steps
 that install, remove and check them, the program the service runs, and the words it says when it could not rebuild or when a move landed
 while it ran. `index.ts` re-exports it.

 @module
 */

export {
  INSTALL_COMMAND,
  INTERPRETER_NAME,
  PATH_UNIT_NAME,
  REBUILD_PROGRAM_PARTS,
  REFLOG_FILE_PARTS,
  SERVICE_LIMITS,
  SERVICE_UNIT_NAME,
  UNIT_FOLDER_PARTS,
  UNIT_SOURCE_FOLDER_PARTS,
  pathNamedOnPath,
  reflogOf,
  renderUnit,
  renderedUnitsOf,
  requireMainCheckout,
  unitFolderOf,
  valuesOf,
} from './the-pi-plugins-rebuild-unit.ts';
export {
  type UnitReport,
  type UnitStep,
  checkTheUnits,
  installTheUnits,
  removeTheUnits,
} from './the-steps-of-the-pi-plugins-rebuild-unit.ts';
export { main as mainOfThePiPluginsRebuildUnit, } from './the-pi-plugins-rebuild-unit-command.ts';
export {
  type LingeringAnswer,
  theLingeringAnswerOf,
  whenTheManagerNextReadsItsUnitFiles,
} from '@monochromatic-dev/installing-a-user-unit-core-ts/ts';
export {
  type RebuildEnding,
  type RebuildWhileMainMoves,
  type ReadTheCommit,
  type RefreshOnePass,
  type Say,
  type WhatStoppedTheRebuild,
  PASSES_PER_RUN,
  RUN_SECONDS,
  lineOfAMoveThatLandedDuringAPass,
  lineOfARunThatStoppedOnItsDeadline,
  lineOfARunThatStoppedOnItsPasses,
  linesOfWhatAPersonCanDo,
  rebuildWhileMainMoves,
} from './refreshing-the-built-files-while-main-moves.ts';

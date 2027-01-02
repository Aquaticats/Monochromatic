/**
 The library surface of what a program installing a user unit asks the user manager without ever reloading it: the command runner's
 shape, the questions and steps that make the manager let go of an older copy, the lingering question, the sentence a person reads
 when it keeps that copy, the unit template and checkout helpers the installer shares, and the bounded command runner.
 `package/installing-a-user-unit/core-rust` carries the same steps for Rust programs.

 @module
 */

export {
  absentUnit,
  COMMAND_MILLISECONDS,
  complaintOf,
  type CommandOutput,
  MANAGER_LET_GO_MILLISECONDS,
  MANAGER_LOOK_AGAIN_MILLISECONDS,
  RELOAD_RECORD_PATH,
  type RunCommand,
} from './a-command-of-the-machine.ts';
export {
  answerWithinABound,
  type BoundOnAnAnswer,
} from './an-answer-within-a-bound.ts';
export {
  CHECKOUT_MARKER,
  type CheckoutAndWorktree,
  CheckoutNotFoundError,
  checkoutAndWorktreeOf,
  checkoutFolderOf,
  type GitAnswer,
  GitFolderAboveTheCheckoutError,
  GitFoldersUnreadableError,
  type GitRunner,
  gitFoldersOf,
  gitFoldersTheFilesName,
  gitPathFromAnswer,
} from './checkout-of-a-command.ts';
export { errorCodeOf, } from '@monochromatic-dev/caught-value-core/ts';
export {
  INTERPRETER_NAME,
  renderedTemplateOf,
  renderUnit,
  requireMainCheckout,
  UNIT_FOLDER_PARTS,
  unitFolderOf,
  pathNamedOnPath,
  type WrittenUnit,
  writeFileOnlyWhenItDiffers,
} from './installing-a-user-unit.ts';
export {
  type HeldUnits,
  heldUnits,
  resetTheLastRun,
  runOrExplain,
  stopTheUnit,
  theManagerStillHoldsThese,
  waitForTheManagerToLetGo,
} from './a-manager-command-of-a-unit-install.ts';
export {
  NotAnOrdinaryFileError,
  type OpenAFile,
  ORDINARY_FILE_READ_MILLISECONDS,
  ReadThatTookTooLongError,
  readOrdinaryFile,
  readOrdinaryFileWithin,
} from './read-ordinary-file.ts';
export {
  COMMAND_OUTPUT_BYTES,
  outputOfACommandThatThrew,
  runCommandShowingItsOutput,
  runCommandWithChildProcess,
  type ShownCommandEnding,
} from './running-a-command.ts';
export {
  type WhatRuns,
  theOlderWordsSentence,
} from './the-older-words-sentence.ts';
export {
  type LingeringAnswer,
  theLingeringAnswerOf,
  whenTheManagerNextReadsItsUnitFiles,
} from './when-the-manager-next-reads-its-unit-files.ts';

/**
 The library surface of what a program installing a user unit asks the user manager without ever reloading it: the command runner's
 shape, the questions and steps that make the manager let go of an older copy, the lingering question, and the sentence a person reads
 when it keeps that copy. `package/installing-a-user-unit/core-rust` carries the same steps for Rust programs.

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
  type HeldUnits,
  heldUnits,
  resetTheLastRun,
  runOrExplain,
  stopTheUnit,
  theManagerStillHoldsThese,
  waitForTheManagerToLetGo,
} from './a-manager-command-of-a-unit-install.ts';
export {
  type WhatRuns,
  theOlderWordsSentence,
} from './the-older-words-sentence.ts';
export {
  type LingeringAnswer,
  theLingeringAnswerOf,
  whenTheManagerNextReadsItsUnitFiles,
} from './when-the-manager-next-reads-its-unit-files.ts';

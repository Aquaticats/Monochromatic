/**
 The library surface of one run's scratch folder: the folder a run writes everything outside its worktree in, the folder that stays
 when its launcher clears it, and the words both of those answer with. `index.ts` re-exports it.

 @module
 */

export {
  type AnEntryThatStayed,
  type EntryTheRemovalTook,
  type RemovalOfAnEntry,
  foldersTextOf,
  removeAnEntry,
  sentenceOfARemoval,
} from './an-entry-the-operating-system-refused-to-remove.ts';
export {
  type EntriesOfTheScratchFolder,
  detailOfTheLine,
  entriesOrTheAnswer,
  entriesTextOf,
  keptClauseOf,
  removedClauseOf,
} from './words-of-a-cleared-scratch-folder.ts';
export {
  type FilesTheReportNames,
  type WhatBecameOfAPathTheReportNames,
  REPORT_FILE_NAME,
  keepTheFilesTheReportNames,
  pathsTheReportNames,
} from './the-paths-a-runs-report-names.ts';
export {
  type BitsOfAFolder,
  type OwnerBitsGivenBack,
  type OwnerBitsInsideAnEntry,
  giveBackOwnerBitsInside,
  giveBackOwnerBitsOf,
  modeShownAs,
} from './giving-back-the-owner-bits-of-a-refused-folder.ts';
export { shellWordOf, } from './shell-word-of-a-path.ts';
export {
  AGENT_SCRATCH_FOLDER_PARTS,
  KEPT_FOLDER_NAME,
  MISSING_PATH_CODE,
  SCRATCH_FOLDER_NAME_END,
  type ScratchFolderOutcome,
  ScratchFolderNotNamedError,
  clearScratchFolderOfARun,
  namedScratchFolderOfARun,
  scratchFolderOfARun,
} from './scratch-folder-of-a-run.ts';
export {
  type ScratchFolderMade,
  ScratchFolderNotMadeError,
  makeScratchFolderOfAStart,
  makeScratchFolderOfARun,
} from './making-the-scratch-folder-of-a-run.ts';

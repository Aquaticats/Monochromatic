/**
 The name of one run's scratch folder under `${HOME}/temp/agent`: the parts of the root, the words that name the folder and the
 keep folder, and the refusal a start gives when no folder may be named.

 @module
 */

import {
  isAbsolute,
  join,
} from 'node:path';
import type { FilesTheReportNames, } from './the-paths-a-runs-report-names.ts';

//region The folder

/**
 The end of the name a run's scratch folder carries under the folder every run's scratch lives in: the brief of a run named `copy-route` names `${HOME}/temp/agent/copy-route-scratch`.
 */
export const SCRATCH_FOLDER_NAME_END = '-scratch';

/**
 The subfolder that stays when the run ends: its report, the logs and the measurements a reader of the report needs.
 */
export const KEPT_FOLDER_NAME = 'keep';

/**
 The parts of the folder every run's scratch lives in below the home directory, which rule `ATH` names as `${HOME}/temp/agent`.

 The caller joins them to the home directory it gives its run, so no path here is a username's: a test hands over a home of its own
 and no run reads the home of the account it runs under.
 */
export const AGENT_SCRATCH_FOLDER_PARTS: readonly string[] = [
  'temp',
  'agent',
];

/**
 The code the operating system gives a path that is not there, which both halves of a run's scratch folder read: one to clear a folder
 that is gone, and the making beside it to make one that is not there yet.
 */
export const MISSING_PATH_CODE = 'ENOENT';

/**
 What a folder that keeps no `keep/` answers about a report: a folder with no kept folder holds no report to read, so nothing is
 named and nothing is kept.
 */
const NO_FILES_KEPT: FilesTheReportNames = {
  kept: 0,
  sentences: [],
};

/**
 Names the scratch folder one run's agent writes in, or says why no folder may be named.

 A name holding a path separator would put the folder outside the folder every run's scratch lives in, and a root that is not
 absolute names no place at all, so both are refused before any folder is read or deleted: an empty variable widens what gets
 deleted (`AGENTS.md` rule `RLW`).

 @param agentScratchFolder - the folder every run's scratch lives in, which is absolute

 @param runName - the run's name, which the folder's name starts with

 @returns the folder, or the refusal in words for a reader

 @example
 ```ts
 const named = scratchFolderOfARun({ agentScratchFolder: '/home/a/temp/agent', runName: 'copy-route', },);
 ```
 */
export function scratchFolderOfARun({
  agentScratchFolder,
  runName,
}: {
  readonly agentScratchFolder: string;
  readonly runName: string;
},): { readonly folder: string } | { readonly refusal: string } {
  if (!isAbsolute(agentScratchFolder,)) {
    return {
      refusal: `the folder every run's scratch lives in is not an absolute path, so no folder of a run may be named from it (${(agentScratchFolder === '') ? 'it is empty' : agentScratchFolder})`,
    };
  }
  if (runName === '') {
    return { refusal: 'the run has no name, so no scratch folder of its own may be named', };
  }
  if (runName.includes('/',) || runName.includes('\\',)) {
    return { refusal: `the run's name ${runName} holds a path separator, so it would name a folder outside ${agentScratchFolder}`, };
  }
  return { folder: join(
    agentScratchFolder,
    `${runName}${SCRATCH_FOLDER_NAME_END}`,
  ), };
}

/**
 A start that may not name a scratch folder for its run, which is a start that makes nothing.
 */
export class ScratchFolderNotNamedError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'ScratchFolderNotNamedError';

  /**
   What stopped the folder from being named, in the words a coordinator acts on.
   */
  readonly refusal: string;

  /**
   Builds the failure.

   @param refusal - what `scratchFolderOfARun` answered instead of a folder

   @example
   ```ts
   throw new ScratchFolderNotNamedError({ refusal: 'the run has no name, so no scratch folder of its own may be named', },);
   ```
   */
  constructor({ refusal, }: { readonly refusal: string },) {
    super(refusal,);
    this.refusal = refusal;
  }
}

/**
 Names the scratch folder one run's agent writes in, for a caller that cannot go on without it.

 The refusals are `scratchFolderOfARun`'s own, so a start that asks this after its checks passed answers the same sentence it would
 have refused the start with.

 @param agentScratchFolder - the folder every run's scratch lives in, which is absolute

 @param runName - the run's name, which the folder's name starts with

 @returns the folder

 @throws ScratchFolderNotNamedError when no folder may be named: a home that is not absolute, an empty name, or a name holding a
 path separator

 @example
 ```ts
 const folder = namedScratchFolderOfARun({ agentScratchFolder: '/home/a/temp/agent', runName: 'copy-route', },);
 ```
 */
export function namedScratchFolderOfARun({
  agentScratchFolder,
  runName,
}: {
  readonly agentScratchFolder: string;
  readonly runName: string;
},): string {
  /**
   The folder this run's agent writes in, or why none may be named.
   */
  const named = scratchFolderOfARun({
    agentScratchFolder,
    runName,
  },);
  if (!('folder' in named)) {
    throw new ScratchFolderNotNamedError({ refusal: named.refusal, },);
  }
  return named.folder;
}

//endregion The folder

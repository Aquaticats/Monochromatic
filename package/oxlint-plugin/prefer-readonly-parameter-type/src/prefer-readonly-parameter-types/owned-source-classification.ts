/**
 Classification of a program file as owned source for effect analysis.

 Split out of `shared-analysis-key.ts` so the ownership test and the ownership
 record's explanation share one named module.

 @module
 */

import { isDeclarationFileName, } from './declaration-file-name.ts';
import { isWorkspaceSourceFileName, } from './workspace-source-path.ts';

//region Owned source
// Whether the effect analysis treats a program file as owned source it can
// inspect.

/**
 Tests whether the effect analysis treats a program file as owned source it can inspect.
 
 This is the classification `indexedSourceFileMap` and the owned-callable resolution apply,
 not the raw library flag: a workspace package reached through a symlink in
 `node_modules` is classified as external while its source stays inspectable,
 so a package's own project and a project importing it must agree on it.
 
 @param fileName - Program file path.
 
 @param isFromExternalLibrary - Program metadata flag for the file.
 
 @param analysisRoot - External implementation root included despite library classification.
 
 @returns whether the analysis indexes the file.
 
 @example
 ```ts
 const owned = isOwnedSource({ fileName, isFromExternalLibrary: false });
 ```
 */
export function isOwnedSource({
  fileName,
  isFromExternalLibrary,
  analysisRoot,
}: {
  readonly fileName: string;
  readonly isFromExternalLibrary: boolean;
  readonly analysisRoot?: string;
},): boolean {
  if (isDeclarationFileName(fileName,))
    return false;
  return (!isFromExternalLibrary)
    || isWorkspaceSourceFileName(fileName,)
    || ((analysisRoot !== undefined) && fileName
      .startsWith(analysisRoot,));
}

//endregion Owned source

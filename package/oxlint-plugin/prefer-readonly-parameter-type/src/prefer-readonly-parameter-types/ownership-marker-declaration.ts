/**
 Exact source identity check for declarations of the ownership marker module.
 
 Foreign-borrowed and host-capability markers are declared in the same shipped
 module. Both identity checks resolve marker declaration handles and compare the
 normalized file name against that module, so the path test lives here once.
 
 @module
 */

import type {
  Project,
  Symbol as TypeScriptSymbol,
} from 'typescript/sync';

//region Marker declaration identity
// The normalized marker-module suffix and the declaration check both identity tests use.

/**
 Suffix of the shipped ownership marker declaration module after separator normalization.
 */
const OWNERSHIP_MARKER_DECLARATION_SUFFIX = '/ownership-marker/foreign-borrowed/src/index.ts';

/**
 Tests whether any declaration handle resolves into the ownership marker module.
 
 @param project - TypeScript project resolving declaration handles.
 
 @param declarations - Declaration handles carrying the marker alias.
 
 @returns whether a declaration belongs to the exact shipped marker module.
 
 @example
 ```ts
 isOwnershipMarkerDeclaration({ project, declarations: alias.declarations });
 ```
 */
export function isOwnershipMarkerDeclaration({
  project,
  declarations,
}: {
  readonly project: Project;
  readonly declarations: TypeScriptSymbol['declarations'];
},): boolean {
  return declarations
    .some(function resolvesToOwnershipMarker(handle,): boolean {
      /**
       Resolved marker declaration node, absent when handle cannot resolve.
       */
      const declaration = handle.resolve(project,);
      return (declaration !== undefined)
        && declaration.getSourceFile()
          .fileName
          .replaceAll(
          '\\',
          '/',
          )
          .endsWith(OWNERSHIP_MARKER_DECLARATION_SUFFIX,);
    },);
}

//endregion Marker declaration identity

/**
 Exact semantic identity check for foreign ownership marker.
 
 @module
 */

import type {
  Project,
  Type,
} from 'typescript/sync';

import { isOwnershipMarkerDeclaration, } from './ownership-marker-declaration.ts';

/**
 Detects exact project-owned foreign ownership marker.
 
 @param project - TypeScript project resolving alias declarations.
 
 @param type - TypeScript semantic type.
 
 @returns whether type uses marker declared by this plugin.
 
 @example
 ```ts
 isForeignBorrowedType({ project, type });
 ```
 */
export function isForeignBorrowedType({
  project,
  type,
}: {
  readonly project: Project;
  readonly type: Type;
},): boolean {
  /**
   Authored alias symbol retained by generic marker instantiation.
   */
  const alias = type.getAliasSymbol();
  if ((alias === undefined)
    || ((alias.name !== 'ForeignBorrowed')
      && (alias.name !== 'ForeignHostCapability')))
    return false;
  return isOwnershipMarkerDeclaration({
    project,
    declarations: alias.declarations,
  },);
}

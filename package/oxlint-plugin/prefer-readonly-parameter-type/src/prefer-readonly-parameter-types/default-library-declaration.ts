/**
 Whether one resolved declaration belongs to TypeScript's default library.
 
 Both question owners ask it, one about an iterator member declared outside the
 library and one about a collection owner declared inside it. Each caller states
 its polarity by negating the positive predicate where it asks for an outside
 declaration.
 
 @module
 */

import type {
  Node,
  SourceFile,
} from 'typescript/ast';
import type { Project, } from 'typescript/sync';

//region Default-library predicate
// The one positive test every default-library ownership question delegates to.

/**
 Tests whether one source file belongs to the default library.
 
 @param project - TypeScript project exposing the resolved program.
 
 @param sourceFile - Semantic source file to test.
 
 @returns whether program marks source file as default library.
 
 @example
 ```ts
 if (isDefaultLibrarySourceFile({ project, sourceFile })) {
   void sourceFile;
 }
 ```
 */
export function isDefaultLibrarySourceFile({
  project,
  sourceFile,
}: {
  readonly project: Project;
  readonly sourceFile: SourceFile;
},): boolean {
  return project.program
    .isSourceFileDefaultLibrary(sourceFile,);
}

/**
 Tests whether one resolved declaration belongs to the default library.
 
 @param project - TypeScript project exposing the resolved program.
 
 @param declaration - Resolved declaration node to test.
 
 @returns whether declaring source file is a default-library file.
 
 @example
 ```ts
 if (isDefaultLibraryDeclaration({ project, declaration })) {
   void declaration;
 }
 ```
 */
export function isDefaultLibraryDeclaration({
  project,
  declaration,
}: {
  readonly project: Project;
  readonly declaration: Node;
},): boolean {
  return isDefaultLibrarySourceFile({
    project,
    sourceFile: declaration.getSourceFile(),
  },);
}

//endregion Default-library predicate

/**
 Names the built programs a product's release archive is made of and checked against.

 @module
 */

import { join, } from 'node:path';

import { requiredEnvironment, } from './github-actions-step-support.ts';
import type { ReleaseProduct, } from './product-release-layout.ts';

/**
 The built programs of the product: `PROGRAM` for one program, or `PROGRAM_DIR` holding each program by its name.

 @param product - The product released

 @returns Each built program's path

 @throws {@link StepExitError} With status 1 when the variable is not set

 @example
 ```ts
 const built = builtProgramPaths(IDE_RELEASE_PRODUCT,);
 ```
 */
export function builtProgramPaths(product: ReleaseProduct,): readonly string[] {
  /**
   The product's program names.
   */
  const programNames = product.programs;
  if (programNames.length === 1) {
    return [requiredEnvironment('PROGRAM',),];
  }
  /**
   Folder holding the built programs of this release.
   */
  const folder = requiredEnvironment('PROGRAM_DIR',);
  return programNames
    .map(function inFolder(name: string,): string {
      return join(
        folder,
        name,
      );
    },);
}

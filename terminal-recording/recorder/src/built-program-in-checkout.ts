/**
 Finding a program this repository builds, in the checkout that records.
 */

import { access, } from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { RecordingBuildError, } from './errors.ts';

/**
 A program of this repository: where its build puts it and which task builds it.
 */
export type RepositoryProgram = {
  readonly path: string;
  readonly buildCommand: string;
};

/**
 Finds a built program in the checkout that holds a file.

 @param checkoutFilePath - absolute path of a file in the checkout

 @param program - program to find

 @returns absolute path of the built program

 @throws RecordingBuildError when no folder above the file holds it

 @example
 ```ts
 const path = await builtProgramInCheckout({ checkoutFilePath: recorderBundlePath, program: PROMPT_PROGRAM });
 ```
 */
export async function builtProgramInCheckout({
  checkoutFilePath,
  program,
}: {
  readonly checkoutFilePath: string;
  readonly program: RepositoryProgram;
},): Promise<string> {
  for (let folder = dirname(checkoutFilePath,); ; folder = dirname(folder,)) {
    /**
     Where the program stands when this folder is the repository root.
     */
    const candidate = join(
      folder,
      program.path,
    );
    try {
      // oxlint-disable-next-line eslint/no-await-in-loop -- each folder is asked only when the one below it has no program.
      await access(candidate,);
      return candidate;
    }
    catch (error) {
      if (dirname(folder,) === folder) {
        throw new RecordingBuildError(
          `no built ${program.path} stands above ${checkoutFilePath}; build it with \`${program.buildCommand}\` (${caughtValueText(error,)})`,
        );
      }
    }
  }
}

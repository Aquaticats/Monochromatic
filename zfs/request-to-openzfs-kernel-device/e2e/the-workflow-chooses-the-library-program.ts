// Whether the workflow that starts the ZFS suite chooses the library program for the tests that stand in it.

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

/**
 The workflow that starts the suite, whose `select` job holds the one expression that chooses the programs.
 */
const SUITE_WORKFLOW: string = join(
  import.meta.dirname,
  '../../../../.github/workflows/git-wrapper-zfs-worktree-tests.yml',
);

/**
 Whether the workflow chooses the library program for a suite-only word that names any of the given tests.

 @param names - Full names of library tests, whose last part is the word a person types

 @returns whether the workflow's expression names each of them

 @throws Error when the workflow cannot be read

 @example
 ```ts
 await theWorkflowChoosesTheLibraryFor(['a_module::the_removal_lineage_guest_arms',],); // true
 ```
 */
export async function theWorkflowChoosesTheLibraryFor(names: readonly string[],): Promise<boolean> {
  /**
   The text of the workflow.
   */
  const workflow = await readFile(
    SUITE_WORKFLOW,
    'utf8',
  );
  return names.every(function isNamed(name: string,): boolean {
    /**
     The short function name the suite-only word spells.
     */
    const word = name.slice(name.lastIndexOf('::',) + 2,);
    return workflow.includes(`contains(inputs.suite-only || '', '${word}')`,);
  },);
}

// The source texts the guest backend check reads, each read once before the claims about it are made.
//
// What:  reads `mvm`'s backend registry, this package's recipe, its create step and its `BUILD` file, so the claims
//        about those words are claims about the files a run uses rather than about a copy kept here.
// Why once: a claim about a literal at a call site is about the text as it stands when the check runs, and every part
//        of the split check reads the same reading.

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { theRecipesOwnText, } from './the-recipe-files-a-check-reads.ts';

//region The texts

/**
 The source texts every claim of the guest backend check is made against.
 */
export type TheTextsTheGuestBackendCheckReads = {
  /**
   `mvm`'s backend registry, which resolves a backend for every `mvm` command.
   */
  readonly registry: string;
  /**
   This package's recipe, which starts every guest command.
   */
  readonly recipeText: string;
  /**
   The create step, which makes the folder a cloud guest's pushes land in.
   */
  readonly createStepText: string;
  /**
   This package's own `BUILD` file, whose targets start the recipe and no backend themselves.
   */
  readonly packageBuild: string;
};

/**
 Say whether one source file of the recipe contributes to the recipe's own text this check reads: every module
 run-fixture.ts reaches but the backend module and the create step the check names separately.

 @param name - the source file's name in this folder

 @returns true when its text is part of the recipe text
 */
function isRecipeText(name: string,): boolean {
  return (name !== 'guest-backend.ts') && (name !== 'create-the-machine-step.ts');
}

/**
 Read the four source texts the guest backend check makes its claims against.

 @returns each file's whole text

 @example
 ```ts
 const texts = await readTheTextsTheGuestBackendCheckReads();
 texts.registry.includes('MVM_BACKEND');
 ```
 */
export async function readTheTextsTheGuestBackendCheckReads(): Promise<TheTextsTheGuestBackendCheckReads> {
  /**
   The path of `mvm`'s backend registry, relative to this file's folder.
   */
  const registryPath = join(
    import.meta.dirname,
    '..',
    '..',
    '..',
    'mvm',
    'cli',
    'src',
    'backend',
    'registry.ts',
  );
  /**
   The path of this package's create step.
   */
  const createStepPath = join(
    import.meta.dirname,
    'create-the-machine-step.ts',
  );
  /**
   The path of this package's `BUILD` file.
   */
  const packageBuildPath = join(
    import.meta.dirname,
    '..',
    'BUILD',
  );
  /**
   The texts, read together so one slow file delays no other; the recipe's own text is every module run-fixture.ts
   reaches but the backend module and the create step the check names separately.
   */
  const [registry, recipeText, createStepText, packageBuild,] = await Promise.all([
    readFile(
      registryPath,
      'utf8',
    ),
    theRecipesOwnText({ keeps: isRecipeText, },),
    readFile(
      createStepPath,
      'utf8',
    ),
    readFile(
      packageBuildPath,
      'utf8',
    ),
  ],);
  return {
    registry,
    recipeText,
    createStepText,
    packageBuild,
  };
}

//endregion The texts

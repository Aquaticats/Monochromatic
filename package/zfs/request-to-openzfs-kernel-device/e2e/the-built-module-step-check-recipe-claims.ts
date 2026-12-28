// Holding that the recipe's own text uses the built module step and loads no module itself.
//
// What:  reads the recipe's source files, checks that it imports the step and calls it at each place that loads a
//        module, and checks that no line of it asks `modprobe` to remove a module or `insmod` to insert one.

import {
  textHoldsCode,
  theRecipesOwnText,
} from './the-recipe-files-a-check-reads.ts';
import { hold as holdAClaim, } from './the-claims-a-check-holds.ts';

//region Constants

/**
 The number of places in the recipe that call the built module step.
 */
const MODULE_LOAD_CALL_SITES = 4;

//endregion Constants

//region The recipe's call sites

/**
 Whether one source file of the recipe is one of the files that load a module.

 @param name - the module name in this folder

 @returns whether the file's text belongs to the claim about the step's call sites

 @example
 ```ts
 isBuiltModuleCallSite('preparing-the-guest.ts'); // true
 ```
 */
function isBuiltModuleCallSite(name: string,): boolean {
  return [
    'run-fixture.ts',
    'preparing-the-guest.ts',
    'the-step-6-gate-arms-a-guest-runs.ts',
    'which-loaded-module-a-worktree-add-checks.ts',
  ].includes(name,);
}

//endregion The recipe's call sites

//region The claims

/**
 Hold the claims about the recipe's own text, which must not remove or insert a module anywhere else.

 @throws Error naming the module step and the claim that no longer holds

 @example
 ```ts
 await holdTheBuiltModuleStepRecipeClaims();
 ```
 */
export async function holdTheBuiltModuleStepRecipeClaims(): Promise<void> {
  // The recipe's own text, which must not remove or insert a module anywhere else: a
  // second copy of the old lines would be a second place with the old fault.
  /**
   The recipe's own source text at the files that load a module.
   */
  const recipe = await theRecipesOwnText({ keeps: isBuiltModuleCallSite, },);
  holdAClaim({
    claim: 'the recipe imports the step rather than repeating its shell',
    holds: textHoldsCode({
      text: recipe,
      fragment: `from './load-the-built-module-step.ts'`,
    },),
    subject: 'the module step',
  },);
  holdAClaim({
    claim: 'no line of the recipe asks modprobe to remove a module itself',
    holds: !recipe.includes('modprobe --remove',),
    subject: 'the module step',
  },);
  holdAClaim({
    claim: 'no line of the recipe asks insmod to insert a module itself',
    holds: !recipe.includes('insmod',),
    subject: 'the module step',
  },);
  holdAClaim({
    claim: 'the recipe calls the step at each of the four places that load a module',
    holds: textHoldsCode({
      text: recipe,
      fragment: 'loadTheBuiltModuleStep(',
    },)
      && ((recipe.split('loadTheBuiltModuleStep(',)
        .length
        - 1) >= MODULE_LOAD_CALL_SITES),
    subject: 'the module step',
  },);
}

//endregion The claims

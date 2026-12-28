// Holding that the recipe's template prepare uses the template module step and loads no module itself.
//
// What:  reads the recipe's source files, checks that the template's prepare calls the step and that worktree adds
//        share the module source for both templates, and checks that the old hidden load is gone.

import {
  textHoldsCode,
  theRecipesOwnText,
} from './the-recipe-files-a-check-reads.ts';
import { hold as holdAClaim, } from './the-claims-a-check-holds.ts';

//region The recipe's call sites

/**
 Whether one source file of the recipe is one of the files that load a module for the template.

 @param name - the module name in this folder

 @returns whether the file's text belongs to the claim about the template's call sites

 @example
 ```ts
 isTemplateModuleCallSite('the-step-10-add-suite-a-guest-runs.ts'); // true
 ```
 */
function isTemplateModuleCallSite(name: string,): boolean {
  return [
    'run-fixture.ts',
    'preparing-the-guest.ts',
    'the-step-6-gate-arms-a-guest-runs.ts',
    'which-loaded-module-a-worktree-add-checks.ts',
    'the-step-10-add-suite-a-guest-runs.ts',
  ].includes(name,);
}

//endregion The recipe's call sites

//region The claims

/**
 Hold the claims about the recipe's own text, which must not repeat the old module load.

 @throws Error naming the template module step and the claim that no longer holds

 @example
 ```ts
 await holdTheTemplateModuleStepRecipeClaims();
 ```
 */
export async function holdTheTemplateModuleStepRecipeClaims(): Promise<void> {
  // The recipe's own text: the template's prepare calls this step, and no line of it loads
  // a module of its own, because a second copy of the old lines would be a second place
  // with the old fault.
  /**
   The recipe's own source text at the files that load a module.
   */
  const recipe = await theRecipesOwnText({ keeps: isTemplateModuleCallSite, },);
  /**
   The template's prepare function, whose text must call the step and load nothing itself.
   */
  const templatePrepare = recipe.split('function prepareFromTemplate(',)[1]
    ?.split('function prepare(',)[0]
    ?? '';
  holdAClaim({
    claim: 'the recipe imports the template step rather than repeating its shell',
    holds: textHoldsCode({
      text: recipe,
      fragment: `from './load-the-template-module-step.ts'`,
    },),
    subject: 'the template module step',
  },);
  holdAClaim({
    claim: 'the template`s prepare calls the step',
    holds: textHoldsCode({
      text: templatePrepare,
      fragment: 'loadTheTemplateModuleStep(',
    },),
    subject: 'the template module step',
  },);
  // A function that takes its input as one object ends that object's list of names with a brace at the line's start
  // as well, so the end of the function is the brace that stands alone on its line.
  /**
   The recipe's function that chooses the module source a worktree add uses.
   */
  const worktreeLoader = recipe.split('function worktreeAddModuleStep(',)[1]
    ?.split('\n}\n',)[0]
    ?? '';
  holdAClaim({
    claim: 'worktree adds use the same module source as prepare for both templates and guest builds',
    holds: textHoldsCode({
      text: worktreeLoader,
      fragment: 'options.image !== undefined',
    },)
      && textHoldsCode({
        text: worktreeLoader,
        fragment: 'loadTheTemplateModuleStep(',
      },)
      && textHoldsCode({
        text: worktreeLoader,
        fragment: 'loadTheBuiltModuleStep(',
      },),
    subject: 'the template module step',
  },);
  for (const step of [
    'step10Pool',
    'step10Arms',
  ]) {
    /**
     The body of one step-10 function that must check the worktree guest module before using the pool.
     */
    const body = recipe.split(`function ${step}(`,)[1]
      ?.split('\n}\n',)[0]
      ?? '';
    holdAClaim({
      claim: `${step} checks the worktree guest module before using the pool`,
      holds: textHoldsCode({
        text: body,
        fragment: 'worktreeAddModuleStep({ options',
      },)
        || textHoldsCode({
          text: body,
          fragment: 'worktreeAddModuleStep(options',
        },),
      subject: 'the template module step',
    },);
  }
  holdAClaim({
    claim: 'no line of the template`s prepare loads a module itself',
    holds: !templatePrepare.includes('modprobe',),
    subject: 'the template module step',
  },);
  holdAClaim({
    claim: 'the load whose failure was hidden is gone from the recipe',
    holds: !recipe.includes('modprobe --quiet zfs',),
    subject: 'the template module step',
  },);
}

//endregion The claims

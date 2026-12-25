// What this package's own recipe text says about a guest backend.
//
// What:  holds that the recipe names no backend or shared folder of its own, starts every `mvm` command with the
//        resolved backend's own words, refuses a power-cycle step through the module, makes its pushed folder through
//        the module before any step pushes, and hands every guest arm the backend's own hostname.
// Why the recipe's own text: the fault this change was written against is a literal at a call site, not a wrong answer
//        in one function. A step that names `'libvirt'` or `/mnt/shared` itself works on one backend whatever the
//        module answers.

import { hold, } from './the-claims-the-guest-backend-check-holds.ts';
import { textHoldsCode, } from './the-recipe-files-a-check-reads.ts';

//region The recipe's own text

/**
 Hold what this package's recipe text and its create step say about a guest backend.

 @param recipeText - this package's recipe, read as text

 @param createStepText - the create step, read as text

 @example
 ```ts
 holdWhatTheGuestRecipesOwnTextSaysAboutABackend({
   recipeText: 'createTheMachine(',
   createStepText: 'makesThePushedFolder mvm-shared-folder.log',
 });
 ```
 */
export function holdWhatTheGuestRecipesOwnTextSaysAboutABackend({
  recipeText,
  createStepText,
}: {
  readonly recipeText: string;
  readonly createStepText: string;
}): void {
  hold({
    claim: 'the recipe names no backend of its own',
    holds: !recipeText.includes('\'libvirt\'',),
  },);
  hold({
    claim: 'the recipe names no backend\'s shared folder of its own',
    holds: !recipeText.includes('/mnt/shared',),
  },);
  hold({
    claim: 'the recipe starts every mvm command with the resolved backend\'s own words',
    holds: textHoldsCode({
      text: recipeText,
      fragment: 'options.backend.mvmArgumentWords',
    },),
  },);
  hold({
    claim: 'the recipe refuses a power-cycle step through the module rather than itself',
    holds: textHoldsCode({
      text: recipeText,
      fragment: 'refuseAStepThatNeedsAPowerCycle(',
    },),
  },);
  hold({
    claim: 'the recipe makes the folder its pushes land in, through the module, before any step pushes',
    holds: textHoldsCode({
      text: recipeText,
      fragment: 'createTheMachine(',
    },)
      && createStepText.includes('makesThePushedFolder',)
      && createStepText.includes('mvm-shared-folder.log',),
  },);
  hold({
    claim: 'every guest variable the arms read carries the guest hostname, which is what they compare `gethostname()` with',
    holds: (!recipeText.includes(`*GUEST=\${options.name}`,))
      && (!recipeText.includes(`_GUEST=\${options.name}`,)),
  },);
  hold({
    claim: 'the recipe hands the arms that hostname through the backend',
    holds: textHoldsCode({
      text: recipeText,
      fragment: `_GUEST=\${options.backend.hostnameOf(options.name)}`,
    },),
  },);
}

//endregion The recipe's own text

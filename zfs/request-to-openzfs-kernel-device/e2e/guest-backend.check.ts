// Holds the one place the recipe takes its backend from, without a guest.
//
// What:  resolves the backend from a run's own word and its environment, and refuses a run that
//        names neither; reads what each backend answers for the four facts a guest step needs;
//        refuses the steps whose subject is a reboot or a power cut on a backend that cannot
//        power-cycle; and holds that no task of this package names a backend for a run.
// Why the mvm source too: the variable, the kinds it drives, and the refusal it now makes for a run
//        that names nothing are told apart by reading `package/mvm/cli/src/backend/registry.ts`
//        rather than trusting a copy. A recipe that drifted from mvm's variable or its kinds would
//        still pass its own tests and would quietly make a machine of another kind than the run asked for.
// Why the recipe's own text: the fault this change was written against is a literal at a
//        call site, not a wrong answer in one function. A step that names `'libvirt'` or
//        `/mnt/shared` itself works on one backend whatever this module answers.
//
// The claims are held in sibling modules named for the part of the backend they cover, so this file
// is the order they run in and the count they add up to.
//
// Usage: node e2e/guest-backend.check.ts

import { useTheHomeACheckWritesUnder, } from './fixture.the-home-a-check-writes-under.ts';
import { claimsHeld, } from './the-claims-a-check-holds.ts';
import { holdWhatTheGuestRecipesOwnTextSaysAboutABackend, } from './the-guest-recipes-own-text-about-a-backend.ts';
import { holdTheStepsAGuestBackendRefusesByName, } from './the-steps-a-guest-backend-refuses-by-name.ts';
import { readTheTextsTheGuestBackendCheckReads, } from './the-texts-the-guest-backend-check-reads.ts';
import { holdWhatEachGuestBackendAnswers, } from './what-each-guest-backend-answers.ts';
import { holdWhatMvmSaysAboutTheGuestBackend, } from './what-mvm-says-about-a-guest-backend.ts';
import { holdWhatResolvingAGuestBackendAnswers, } from './what-resolving-a-guest-backend-answers.ts';
import { holdWhoseFolderThePushedFolderIs, } from './whose-folder-the-pushed-folder-is.ts';

//region The home this check writes under

/**
 The home this check writes under, made before anything else runs: a folder of this check's own, so no subject this
 folder's checks start can reach the account's home, whatever this check goes on to read (issue 6716; `AGENTS.md`, rule
 `THR`).
 */
await useTheHomeACheckWritesUnder({ name: 'guest-backend', },);

//endregion The home this check writes under

//region The claims, in the order they run in

/**
 The source texts every part of this check makes its claims against, read once before the first claim.
 */
const texts = await readTheTextsTheGuestBackendCheckReads();

holdWhatMvmSaysAboutTheGuestBackend({
  registry: texts.registry,
  packageBuild: texts.packageBuild,
});
await holdWhatResolvingAGuestBackendAnswers();
holdWhatEachGuestBackendAnswers();
await holdWhoseFolderThePushedFolderIs();
holdTheStepsAGuestBackendRefusesByName({ recipeText: texts.recipeText, });
holdWhatTheGuestRecipesOwnTextSaysAboutABackend({
  recipeText: texts.recipeText,
  createStepText: texts.createStepText,
});

//endregion The claims, in the order they run in

console.log(`the guest backend holds ${String(claimsHeld.length,)} claims, and no guest was needed for any of them`,);

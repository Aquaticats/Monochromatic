// Holds the shell that leaves a guest running the built module, without a guest.
//
// What:  runs the step's own shell in `sh` once per state a guest can be in, against
//        stand-in trees and stand-in kmod programs, and reads what it printed, what it
//        ran and what it left loaded.
// Why stand-ins: the step asks the kernel to load a module, so only a guest can show
//        it working against a real kernel. What a host can hold is the decision it
//        makes from the two versions it reads; the stand-ins stand for `/sys`, `/proc`,
//        the module files kmod reads and kmod's three programs, and no claim about a
//        real kernel rests on them. The runs this change was measured with are in
//        [`../doc/prepare-in-a-prepared-guest-2026-11-27.md`](../doc/prepare-in-a-prepared-guest-2026-11-27.md).
// Why behaviour and not the text alone: the fault this step was written against is a
//        state, not a sentence. A step that compared only one module, or that inserted
//        over a removal that failed, would still carry every sentence it must say.

import { useTheHomeACheckWritesUnder, } from './fixture.the-home-a-check-writes-under.ts';
import { holdTheBuiltModuleStepRecipeClaims, } from './the-built-module-step-check-recipe-claims.ts';
import { holdTheBuiltModuleStepScenarioClaims, } from './the-built-module-step-check-scenario-claims.ts';
import { claimsHeld, } from './the-claims-a-check-holds.ts';

/**
 The home every subject this check starts is given: a folder of this check's own, so a stand-in that wrote a file home
 would write it there and never in the account's home (issue 6716; `AGENTS.md`, rule `THR`).
 */
const THE_HOME = await useTheHomeACheckWritesUnder({ name: 'load-the-built-module-step', },);

await holdTheBuiltModuleStepScenarioClaims({ homeFolder: THE_HOME, },);
await holdTheBuiltModuleStepRecipeClaims();

console.log(`the module step holds ${String(claimsHeld.length,)} claims, and no guest was needed for any of them`,);

// Holds the shell a template guest's prepare runs to load its module, without a guest.
//
// What:  runs the step's own shell in `sh` once per state a guest made from the step 23
//        template can be in, against a stand-in `/sys` tree and stand-in `modinfo` and
//        `modprobe`, and reads what it printed, what it ran and what it left loaded.
// Why stand-ins: the step asks the kernel to load a module, so only a guest shows it
//        working against a real kernel. What a host can hold is the decision it makes
//        from the version files it reads; the stand-ins stand for `/sys/module`, the
//        module files `modinfo` reads and `modprobe` itself, and no claim about a real
//        kernel rests on them. The guest runs the change was measured with are in
//        [`../doc/prepare-in-a-prepared-guest-2026-11-27.md`](../doc/prepare-in-a-prepared-guest-2026-11-27.md).
// Why the template has its own step: the template installs its module as a package, in
//        `extramodules/`, and builds none, so the built module's step would look for
//        files that are not there and insert with `insmod` where the package's own
//        `modprobe` is what loads it. This step is the smaller one that reads what the
//        template holds.
// Why behaviour and not the text alone: the fault is a state, not a sentence. A step
//        that hid `modprobe`'s failure, or that compared no version, would still carry
//        every sentence it must say.

import { useTheHomeACheckWritesUnder, } from './fixture.the-home-a-check-writes-under.ts';
import { holdTheTemplateModuleStepRecipeClaims, } from './the-template-module-step-check-recipe-claims.ts';
import { holdTheTemplateModuleStepScenarioClaims, } from './the-template-module-step-check-scenario-claims.ts';
import { claimsHeld, } from './the-claims-a-check-holds.ts';

/**
 The home every subject this check starts is given: a folder of this check's own, so a stand-in that wrote a file home
 would write it there and never in the account's home (issue 6716; `AGENTS.md`, rule `THR`).
 */
const THE_HOME = await useTheHomeACheckWritesUnder({ name: 'load-the-template-module-step', },);

await holdTheTemplateModuleStepScenarioClaims({ homeFolder: THE_HOME, },);
await holdTheTemplateModuleStepRecipeClaims();

console.log(`the template module step holds ${String(claimsHeld.length,)} claims, and no guest was needed for any of them`,);

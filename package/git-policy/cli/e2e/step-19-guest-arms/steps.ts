/**
 One entry per step this driver answers, so the command line's word and the work it names live in one table, and each
 other file stays inside this package's line bound.

 The three steps that are the ZFS binding's guest recipe are here too, with the driver's own template words, so every name
 a person may type answers from this one map.

 @example
 ```ts
 await theSteps({ chosen, extraArgumentWords: [] }).get('layout')?.();
 ```
 */

import type { GuestFacts, } from '../../bin/mvm-guest-guest-facts.ts';
import { runGuestRecipeStep, } from '../../bin/mvm-guest-recipe-step.ts';

import {
  theImmutableEntry,
  theRefusals,
  theSnapdirInheritance,
  theUnitsReadBack,
} from './arms.ts';
import {
  installThePlan,
  makeTheClone,
  readTheBoot,
  rebootTheGuest,
  removeThePlan,
  theFailingBoots,
} from './boot.ts';
import {
  buildInGuest,
  harnessInGuest,
} from './build.ts';
import { theChangeover, } from './changeover.ts';
import { theEnclosedUnitArm, } from './enclosed-unit.ts';
import { releaseBinary, } from './fixture.ts';
import {
  buildAndInstall,
  guestLayout,
  installTheProgram,
  recordTheCheckout,
} from './layout.ts';
import { migrateAndRollBack, } from './migration.ts';
import { theRefusedRemovalArm, } from './refused-removal.ts';
import { theStopsPassInARealShutdown, } from './shutdown.ts';
import { theBuiltRemovalArm, } from './the-built-removal-arm.ts';
import { theClaimOwnerControl, } from './the-claim-owner-control.ts';

/**
 One step of the ZFS binding's guest recipe, run with the driver's own template words.

 @param chosen - the run's guest, whose name the recipe hands to every later step

 @param step - the recipe's own step

 @param extraArgumentWords - the template words the driver's command line gave

 @returns the step

 @example
 ```ts
 recipeStep({ chosen, step: 'create', extraArgumentWords: [] });
 ```
 */
function recipeStep({
  chosen,
  step,
  extraArgumentWords,
}: {
  readonly chosen: GuestFacts;
  readonly step: string;
  readonly extraArgumentWords: readonly string[];
},): () => Promise<void> {
  return async function runTheRecipeStep() {
    await runGuestRecipeStep({
      name: chosen.name,
      logDirectory: chosen.logDir,
      step,
      extraArgumentWords,
    },);
  };
}

/**
 The steps this driver knows, and nothing else.

 @param chosen - the run's guest and log folder

 @param extraArgumentWords - the template words the driver's command line gave, which the recipe steps take

 @returns one call per step name

 @example
 ```ts
 theSteps({ chosen, extraArgumentWords: ['--image', 'cachyos-7.3.5-1-zfs-2.4.4'] });
 ```
 */
export function theSteps({
  chosen,
  extraArgumentWords,
}: {
  readonly chosen: GuestFacts;
  readonly extraArgumentWords: readonly string[];
},): ReadonlyMap<string, () => Promise<void>> {
  return new Map([
    [
      'create',
      recipeStep({
        chosen,
        step: 'create',
        extraArgumentWords,
      },),
    ],
    [
      'prepare',
      recipeStep({
        chosen,
        step: 'prepare',
        extraArgumentWords,
      },),
    ],
    [
      'destroy',
      recipeStep({
        chosen,
        step: 'destroy',
        extraArgumentWords,
      },),
    ],
    [
      'layout',
      async function layout(): Promise<void> {
        await guestLayout({ chosen, },);
      },
    ],
    [
      'build',
      async function build(): Promise<void> {
        await buildAndInstall({ chosen, },);
      },
    ],
    [
      'rebuild',
      async function rebuild(): Promise<void> {
        // A build over the tree the last one left, so cargo reuses every dependency artifact.
        await buildInGuest({
          chosen,
          fresh: false,
        },);
        await installTheProgram({
          chosen,
          releaseBinary,
        },);
        await recordTheCheckout({ chosen, },);
      },
    ],
    [
      'harness',
      async function harness(): Promise<void> {
        await harnessInGuest({ chosen, },);
      },
    ],
    [
      'record',
      async function record(): Promise<void> {
        await recordTheCheckout({ chosen, },);
      },
    ],
    [
      'units',
      async function units(): Promise<void> {
        await theUnitsReadBack({ chosen, },);
      },
    ],
    [
      'refusals',
      async function refusals(): Promise<void> {
        await theRefusals({ chosen, },);
      },
    ],
    [
      'underlay',
      async function underlay(): Promise<void> {
        await theImmutableEntry({ chosen, },);
      },
    ],
    [
      'snapdir',
      async function snapdir(): Promise<void> {
        await theSnapdirInheritance({ chosen, },);
      },
    ],
    [
      'boot',
      async function boot(): Promise<void> {
        await installThePlan({ chosen, },);
        await rebootTheGuest({ chosen, },);
        await readTheBoot({
          chosen,
          expect: 'healthy',
        },);
        await makeTheClone({ chosen, },);
        await rebootTheGuest({ chosen, },);
        await readTheBoot({
          chosen,
          expect: 'healthy',
        },);
        await theFailingBoots({ chosen, },);
      },
    ],
    [
      'boot-install',
      async function bootInstall(): Promise<void> {
        await installThePlan({ chosen, },);
      },
    ],
    [
      'boot-clone',
      async function bootClone(): Promise<void> {
        await makeTheClone({ chosen, },);
      },
    ],
    [
      'boot-reboot',
      async function bootReboot(): Promise<void> {
        await rebootTheGuest({ chosen, },);
      },
    ],
    [
      'boot-read',
      async function bootRead(): Promise<void> {
        await readTheBoot({
          chosen,
          expect: 'healthy',
        },);
      },
    ],
    [
      'boot-read-failed',
      async function bootReadFailed(): Promise<void> {
        await readTheBoot({
          chosen,
          expect: 'failed',
        },);
      },
    ],
    [
      'migration',
      async function migration(): Promise<void> {
        await migrateAndRollBack({ chosen, },);
      },
    ],
    [
      'shutdown',
      async function shutdown(): Promise<void> {
        await theStopsPassInARealShutdown({ chosen, },);
      },
    ],
    [
      'changeover',
      async function changeover(): Promise<void> {
        await theChangeover({ chosen, },);
      },
    ],
    [
      'refused-removal',
      async function refusedRemoval(): Promise<void> {
        await theRefusedRemovalArm({ chosen, },);
      },
    ],
    [
      'enclosed-unit',
      async function enclosedUnit(): Promise<void> {
        await theEnclosedUnitArm({ chosen, },);
      },
    ],
    [
      'claim-owner',
      async function claimOwner(): Promise<void> {
        await theClaimOwnerControl({ chosen, },);
      },
    ],
    [
      'built-removal',
      async function builtRemoval(): Promise<void> {
        await theBuiltRemovalArm({ chosen, },);
      },
    ],
    [
      'remove',
      async function remove(): Promise<void> {
        await removeThePlan({ chosen, },);
      },
    ],
  ],);
}

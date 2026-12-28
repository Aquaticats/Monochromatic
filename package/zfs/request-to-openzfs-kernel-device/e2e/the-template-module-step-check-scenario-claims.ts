// Holding the template module step's scenario claims.
//
// What:  runs every scenario's stand-in trees and step, in the order the check has always held them, and holds what
//        each run printed, ran and left loaded.

import type { TheHomeACheckWritesUnder, } from './fixture.the-home-a-check-writes-under.ts';
import type { Expectation, } from './the-template-module-step-check-expected-calls.ts';
import { LOADING_SCENARIOS, } from './the-template-module-step-check-scenarios-of-loading.ts';
import { REFUSING_SCENARIOS, } from './the-template-module-step-check-scenarios-of-refusing.ts';
import {
  makeTrees,
  runTemplateModuleStep,
  THE_TEMPLATE_MODULE_STEP_CHECK_WORK,
} from './the-template-module-step-check-trees.ts';
import { hold as holdAClaim, } from './the-claims-a-check-holds.ts';

//region The claims

/**
 Every claim of a scenario that a template module step run makes, in the order the check holds them.
 */
const EXPECTATIONS: readonly Expectation[] = [
  ...LOADING_SCENARIOS,
  ...REFUSING_SCENARIOS,
];

/**
 Hold one scenario's claims, or end the check naming the claim that no longer holds.

 @param expectation - the scenario and the claims it makes

 @param homeFolder - the check's own home and folders, which the shell is given

 @throws Error naming the template module step and the claim that no longer holds

 @example
 ```ts
 await holdOneScenario({ expectation: EXPECTATIONS[0], homeFolder });
 ```
 */
async function holdOneScenario({
  expectation,
  homeFolder,
}: {
  readonly expectation: Expectation;
  readonly homeFolder: TheHomeACheckWritesUnder;
},): Promise<void> {
  /**
   The stand-in trees the scenario starts from.
   */
  const trees = await makeTrees({
    work: THE_TEMPLATE_MODULE_STEP_CHECK_WORK,
    scenario: expectation.scenario,
  },);
  /**
   What the step printed, ran and left loaded.
   */
  const run = await runTemplateModuleStep({
    trees,
    homeFolder,
  },);
  /**
   The step's output and error together, which the words claims read.
   */
  const said = `${run.out}${run.err}`;
  if (expectation.status === 'zero') {
    holdAClaim({
      claim: `${expectation.scenario
        .name}: ends 0`,
      holds: run.status === 0,
      subject: 'the template module step',
    },);
  }
  else {
    holdAClaim({
      claim: `${expectation.scenario
        .name}: refuses`,
      holds: run.status !== 0,
      subject: 'the template module step',
    },);
  }
  for (const words of expectation.says) {
    holdAClaim({
      claim: `${expectation.scenario
        .name}: says ${words}`,
      holds: said.includes(words,),
      subject: 'the template module step',
    },);
  }
  holdAClaim({
    claim: `${expectation.scenario
      .name}: runs ${expectation.calls
        .join(', ')
        || 'nothing'}`,
    holds: JSON.stringify(run.calls,) === JSON.stringify(expectation.calls,),
    subject: 'the template module step',
  },);
  holdAClaim({
    claim: `${expectation.scenario
      .name}: leaves ${expectation.loaded
        .join(', ')
        || 'nothing'} loaded`,
    holds: JSON.stringify(run.loaded
      .toSorted(),) === JSON.stringify(expectation.loaded
        .toSorted(),),
    subject: 'the template module step',
  },);
}

/**
 Hold every scenario claim of the template module step check, one scenario after another.

 @param homeFolder - the check's own home and folders, which each shell is given

 @example
 ```ts
 await holdTheTemplateModuleStepScenarioClaims({ homeFolder });
 ```
 */
export async function holdTheTemplateModuleStepScenarioClaims({
  homeFolder,
}: {
  readonly homeFolder: TheHomeACheckWritesUnder;
},): Promise<void> {
  await EXPECTATIONS.reduce(
    async function holdAfterPrevious(
      previous: Promise<void>,
      expectation: Expectation,
    ): Promise<void> {
      await previous;
      await holdOneScenario({
        expectation,
        homeFolder,
      },);
    },
    Promise.resolve(),
  );
}

//endregion The claims

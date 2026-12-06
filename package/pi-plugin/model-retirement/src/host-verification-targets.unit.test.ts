/**
 What the gated host task looks at, over hand-built catalog readings.

 The gated task itself needs a live pi host, so the branch that matters when a catalog
 moves is exercised here: which provider earns each claim, why the wrapper claim says so
 by name when no provider fits, and the error the task raises when nothing honest is left
 to assert. No case reads the installed catalog, so a catalog bump cannot change them.

 The package entry exports `chooseHostTargets` so this file can assert on the artifact the
 plugin ships rather than on a sibling source file.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  chooseHostTargets,
  type AbstentionCounts,
  type HostTargets,
  type InstalledCatalog,
  type InstalledChatModel,
  type Retirement,
  type RetirementDecision,
} from '../dist/final/node/index.mjs';

//region Constants

/**
 Context window the throwaway `models.json` sets, as the gated task's own input.
 */
const OVERRIDE_WINDOW = 750_000;

/**
 Context window a model declares in these readings, distinct from the override.
 */
const CATALOG_WINDOW = 1_000_000;

/**
 Thinking levels a model maps in these readings, so the override claim is not vacuous.
 */
const THINKING_LEVELS = 3;

/**
 Tally of a decision built here, which declines nothing.
 */
const NO_ABSTENTIONS: AbstentionCounts = {
  keeperAmbiguity: 0,
  unorderedPair: 0,
  loserNewerThanKeeper: 0,
  versionlessProtected: 0,
  duplicateIdentity: 0,
};

//endregion Constants

//region Fixtures

/**
 Build one chat model for a reading.

 @param provider - provider owning the model

 @param id - model id

 @param baseUrl - endpoint the catalog declares, empty for an endpoint-less provider

 @param contextWindow - window the catalog declares

 @param thinkingLevels - how many thinking levels the model maps

 @returns the model as the reader reports it

 @example
 ```typescript
 model({ provider: 'alpha', id: 'glm-5.2', baseUrl: '' }); // endpoint-less
 ```
 */
function model(
  {
    provider,
    id,
    baseUrl,
    contextWindow = CATALOG_WINDOW,
    thinkingLevels = THINKING_LEVELS,
  }: {
    readonly provider: string;
    readonly id: string;
    readonly baseUrl: string;
    readonly contextWindow?: number;
    readonly thinkingLevels?: number;
  },
): InstalledChatModel {
  return {
    provider,
    api: `${provider}-api`,
    id,
    baseUrl,
    contextWindow,
    thinkingLevels,
  };
}

/**
 Build one catalog reading from models.

 @param models - chat models the reading holds

 @returns a reading stamped so a failure names which catalog it was

 @example
 ```typescript
 catalogOf({ models: [...] });
 ```
 */
function catalogOf(
  {
    models,
  }: {
    readonly models: readonly InstalledChatModel[];
  },
): InstalledCatalog {
  return {
    generatedAt: 'a stamp this fixture states',
    schemaVersion: 1,
    chatModels: models,
  };
}

/**
 Build one retirement row.

 @param provider - provider both ids belong to

 @param retiredId - id the rule stops offering

 @param keeperId - id that supersedes it

 @returns the row the rule would report

 @example
 ```typescript
 retirement({ provider: 'alpha', retiredId: 'glm-5.2', keeperId: 'glm-5.3' });
 ```
 */
function retirement(
  {
    provider,
    retiredId,
    keeperId,
  }: {
    readonly provider: string;
    readonly retiredId: string;
    readonly keeperId: string;
  },
): Retirement {
  return {
    provider,
    api: `${provider}-api`,
    retiredId,
    keeperId,
  };
}

/**
 Build one decision from retirement rows.

 @param retirements - rows the rule decided, in catalog order

 @returns a decision carrying those rows and no abstentions

 @example
 ```typescript
 decisionOf({ retirements: [...] });
 ```
 */
function decisionOf(
  {
    retirements,
  }: {
    readonly retirements: readonly Retirement[];
  },
): RetirementDecision {
  return {
    retirements,
    abstentions: NO_ABSTENTIONS,
  };
}

/**
 Choose targets over one reading and decision.

 @param catalog - reading to choose from

 @param retirements - rows the rule decided over it

 @returns the targets the gated task would assert over

 @example
 ```typescript
 targetsFor({ catalog, retirements: [...] });
 ```
 */
function targetsFor(
  {
    catalog,
    retirements,
  }: {
    readonly catalog: InstalledCatalog;
    readonly retirements: readonly Retirement[];
  },
): HostTargets {
  return chooseHostTargets({
    catalog,
    decision: decisionOf({ retirements, },),
    overriddenContextWindow: OVERRIDE_WINDOW,
  },);
}

/**
 Choose targets and return the error they raised instead.

 @param catalog - reading to choose from

 @param retirements - rows the rule decided over it

 @returns the caught value, which a passing case expects to be an Error

 @example
 ```typescript
 caughtFrom({ catalog, retirements: [...] });
 ```
 */
function caughtFrom(
  {
    catalog,
    retirements,
  }: {
    readonly catalog: InstalledCatalog;
    readonly retirements: readonly Retirement[];
  },
): unknown {
  try {
    targetsFor({ catalog, retirements, },);
  } catch (error) {
    return error;
  }
  return undefined;
}

//endregion Fixtures

await describe({
  name: chooseHostTargets.name,
  children: [
    //region The wrapper claim's provider

    it({
      name: 'picks the first endpoint-less provider in name order',
      fn: async function runEndpointless(): Promise<void> {
        /**
         Targets over two endpoint-less providers that both retire a model.
         */
        const targets = targetsFor({
          catalog: catalogOf({
            models: [
              model({ provider: 'omega', id: 'glm-5.2', baseUrl: '', },),
              model({ provider: 'omega', id: 'glm-5.3', baseUrl: '', },),
              model({ provider: 'alpha', id: 'glm-5.2', baseUrl: '', },),
              model({ provider: 'alpha', id: 'glm-5.3', baseUrl: '', },),
              model({ provider: 'beta', id: 'glm-5.2', baseUrl: 'https://beta.example', },),
              model({ provider: 'beta', id: 'glm-5.3', baseUrl: 'https://beta.example', },),
            ],
          },),
          retirements: [
            retirement({ provider: 'omega', retiredId: 'glm-5.2', keeperId: 'glm-5.3', },),
            retirement({ provider: 'alpha', retiredId: 'glm-5.2', keeperId: 'glm-5.3', },),
            retirement({ provider: 'beta', retiredId: 'glm-5.2', keeperId: 'glm-5.3', },),
          ],
        },);
        expect(targets.wrapped.kind,).toBe('present',);
        expect(targets.wrapped.kind === 'present' ? targets.wrapped.retirement.provider : '',)
          .toBe('alpha',);
      },
    },),
    it({
      name: 'says so by name when no provider holds only endpoint-less models',
      fn: async function runNoEndpointless(): Promise<void> {
        /**
         Targets over a reading whose every provider carries an endpoint.
         */
        const targets = targetsFor({
          catalog: catalogOf({
            models: [
              model({ provider: 'alpha', id: 'glm-5.2', baseUrl: 'https://alpha.example', },),
              model({ provider: 'alpha', id: 'glm-5.3', baseUrl: 'https://alpha.example', },),
            ],
          },),
          retirements: [
            retirement({ provider: 'alpha', retiredId: 'glm-5.2', keeperId: 'glm-5.3', },),
          ],
        },);
        expect(targets.wrapped.kind,).toBe('absent',);
        expect(targets.wrapped.kind === 'absent' ? targets.wrapped.reason : '',)
          .toContain('no provider with a decided retirement has every chat model without a baseUrl',);
      },
    },),
    it({
      name: 'leaves a provider whose models mix endpoints out of both claims',
      fn: async function runMixedEndpoints(): Promise<void> {
        /**
         Targets over one provider that mixes endpoints and one that carries none.
         */
        const targets = targetsFor({
          catalog: catalogOf({
            models: [
              model({ provider: 'alpha', id: 'glm-5.2', baseUrl: '', },),
              model({ provider: 'alpha', id: 'glm-5.3', baseUrl: 'https://alpha.example', },),
              model({ provider: 'beta', id: 'glm-5.2', baseUrl: 'https://beta.example', },),
              model({ provider: 'beta', id: 'glm-5.3', baseUrl: 'https://beta.example', },),
            ],
          },),
          retirements: [
            retirement({ provider: 'alpha', retiredId: 'glm-5.2', keeperId: 'glm-5.3', },),
            retirement({ provider: 'beta', retiredId: 'glm-5.2', keeperId: 'glm-5.3', },),
          ],
        },);
        expect(targets.wrapped.kind,).toBe('absent',);
        expect(targets.retirement.provider,).toBe('beta',);
      },
    },),

    //endregion The wrapper claim's provider

    //region The retirement claim's provider

    it({
      name: 'keeps the wrapped provider out of the retirement claim',
      fn: async function runExcludedProvider(): Promise<void> {
        /**
         Targets over an endpoint-less provider that sorts first and one that does not.
         */
        const targets = targetsFor({
          catalog: catalogOf({
            models: [
              model({ provider: 'alpha', id: 'glm-5.2', baseUrl: '', },),
              model({ provider: 'alpha', id: 'glm-5.3', baseUrl: '', },),
              model({ provider: 'beta', id: 'glm-5.2', baseUrl: 'https://beta.example', },),
              model({ provider: 'beta', id: 'glm-5.3', baseUrl: 'https://beta.example', },),
            ],
          },),
          retirements: [
            retirement({ provider: 'alpha', retiredId: 'glm-5.2', keeperId: 'glm-5.3', },),
            retirement({ provider: 'beta', retiredId: 'glm-5.2', keeperId: 'glm-5.3', },),
          ],
        },);
        expect(targets.retirement.provider,).toBe('beta',);
        expect(targets.override.provider,).toBe('beta',);
      },
    },),
    it({
      name: 'passes over a keeper whose window is the overridden one',
      fn: async function runWindowEqualsOverride(): Promise<void> {
        /**
         Targets over a provider whose keeper already carries the override value.
         */
        const targets = targetsFor({
          catalog: catalogOf({
            models: [
              model({ provider: 'alpha', id: 'glm-5.2', baseUrl: 'https://alpha.example', },),
              model({
                provider: 'alpha',
                id: 'glm-5.3',
                baseUrl: 'https://alpha.example',
                contextWindow: OVERRIDE_WINDOW,
              },),
              model({ provider: 'beta', id: 'glm-5.2', baseUrl: 'https://beta.example', },),
              model({ provider: 'beta', id: 'glm-5.3', baseUrl: 'https://beta.example', },),
            ],
          },),
          retirements: [
            retirement({ provider: 'alpha', retiredId: 'glm-5.2', keeperId: 'glm-5.3', },),
            retirement({ provider: 'beta', retiredId: 'glm-5.2', keeperId: 'glm-5.3', },),
          ],
        },);
        expect(targets.retirement.provider,).toBe('beta',);
      },
    },),
    it({
      name: 'carries the keeper window and thinking levels into the override',
      fn: async function runOverrideTarget(): Promise<void> {
        /**
         Targets over one eligible provider.
         */
        const targets = targetsFor({
          catalog: catalogOf({
            models: [
              model({ provider: 'alpha', id: 'glm-5.2', baseUrl: 'https://alpha.example', },),
              model({ provider: 'alpha', id: 'glm-5.3', baseUrl: 'https://alpha.example', },),
            ],
          },),
          retirements: [
            retirement({ provider: 'alpha', retiredId: 'glm-5.2', keeperId: 'glm-5.3', },),
          ],
        },);
        expect(targets.override.bundledContextWindow,).toBe(CATALOG_WINDOW,);
        expect(targets.override.thinkingLevels,).toBe(THINKING_LEVELS,);
        expect(targets.override.modelId,).toBe('glm-5.3',);
        expect(targets.override.api,).toBe('alpha-api',);
      },
    },),
    it({
      name: 'refuses a reading where no keeper can prove an override survived',
      fn: async function runNoOverridableKeeper(): Promise<void> {
        /**
         Error raised over a provider whose keeper maps no thinking levels.
         */
        const caught = caughtFrom({
          catalog: catalogOf({
            models: [
              model({ provider: 'alpha', id: 'glm-5.2', baseUrl: 'https://alpha.example', },),
              model({
                provider: 'alpha',
                id: 'glm-5.3',
                baseUrl: 'https://alpha.example',
                thinkingLevels: 0,
              },),
            ],
          },),
          retirements: [
            retirement({ provider: 'alpha', retiredId: 'glm-5.2', keeperId: 'glm-5.3', },),
          ],
        },);
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('thinking levels',);
      },
    },),

    //endregion The retirement claim's provider
  ],
},);

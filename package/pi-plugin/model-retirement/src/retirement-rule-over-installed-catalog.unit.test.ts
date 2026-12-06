/**
 The retirement rule's own claims, asserted over the catalog pi installs.

 Nothing here pins the catalog. Every figure comes from the installed
 `@earendil-works/pi-ai` catalog read when the test runs, because a catalog Pi ships is a
 legitimate change and a committed copy of it turns one into a failure nobody acts on.
 What is left is what this package claims about its own rule: a retirement's keeper
 orders strictly newer, neither side of a retirement carries an empty version vector, and
 both sides are one family of one provider, one API, and one name shape.

 The rule is decided over chat models alone, which is what
 `ModelRegistry.getAll()` reports and therefore what the plugin's pass decides over.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  compareRecency,
  decideRetirements,
  parseModelId,
  readInstalledCatalog,
  toCatalogEntries,
  type Retirement,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Catalog pi has installed, read once for every case in this file.
 */
const CATALOG = await readInstalledCatalog();

/**
 Entries the rule orders, one per chat model the catalog declares.
 */
const ENTRIES = toCatalogEntries({ models: CATALOG.chatModels, },);

/**
 Rule outcome over the installed chat catalog.
 */
const DECISION = decideRetirements({ entries: ENTRIES, },);

//endregion Fixtures

//region Guards

/**
 Render one retirement as a single comparable row.

 @param retirement - retirement to render

 @returns row naming provider, API, retired id, and keeper

 @example
 ```typescript
 retirementRow({ provider: 'hyper', api: 'a', retiredId: 'glm-5.2', keeperId: 'glm-5.3' });
 ```
 */
function retirementRow(retirement: Retirement,): string {
  return `${retirement.provider} ${retirement.api} ${retirement.retiredId} -> ${retirement.keeperId}`;
}

/**
 Test whether a retirement reaches outside one family.

 A family is what the rule's family key groups: one provider, one API, and one name shape.
 A retirement row names one provider and one API itself, and `decideRetirements` builds
 both of its ids from entries of the reading it was given, so those two components and the
 ids' presence cannot differ here. What can differ is the name shape the ids parse to, and
 whether a row names one model twice.

 @param retirement - retirement to test

 @returns whether the row names two different models of one name shape

 @example
 ```typescript
 staysInFamily(retirement); // true
 ```
 */
function staysInFamily(retirement: Retirement,): boolean {
  if (retirement.retiredId === retirement.keeperId)
    return false;
  return parseModelId(retirement.retiredId,).nameShape
    === parseModelId(retirement.keeperId,).nameShape;
}

/**
 Test whether an id carries any version evidence at all.

 @param modelId - id to parse

 @returns whether the id carries at least one version component

 @example
 ```typescript
 hasVersionToken('glm-5.3'); // true
 ```
 */
function hasVersionToken(modelId: string,): boolean {
  return parseModelId(modelId,).versionParts.length > 0;
}

//endregion Guards

await describe({
  name: 'retirement rule over the installed catalog',
  children: [
    //region The reading itself

    it({
      name: 'reads a catalog with chat models and retirements to check',
      fn: async function runReading(): Promise<void> {
        expect(CATALOG.chatModels.length,).toBeGreaterThan(0,);
        expect(DECISION.retirements.length,).toBeGreaterThan(0,);
      },
    },),

    //endregion The reading itself

    //region The rule's claims

    it({
      name: 'never retires a model whose keeper does not order strictly newer',
      fn: async function runKeeperInvariant(): Promise<void> {
        /**
         Retirements whose keeper does not order strictly newer than the retired entry.
         */
        const misordered = DECISION.retirements.filter(function keeperIsNotNewer(retirement,) {
          return compareRecency({
            left: parseModelId(retirement.keeperId,),
            right: parseModelId(retirement.retiredId,),
          },) !== 'left';
        },);
        expect(misordered.map(retirementRow,),).toEqual([],);
      },
    },),
    it({
      name: 'never retires or keeps an entry that carries no version token',
      fn: async function runVersionlessInvariant(): Promise<void> {
        /**
         Retirements with an empty version vector on either side.
         */
        const versionless = DECISION.retirements.filter(function namesVersionless(retirement,) {
          return (!hasVersionToken(retirement.retiredId,))
            || (!hasVersionToken(retirement.keeperId,));
        },);
        expect(versionless.map(retirementRow,),).toEqual([],);
      },
    },),
    it({
      name: 'retires only inside one provider, one API, and one name shape',
      fn: async function runFamilyInvariant(): Promise<void> {
        /**
         Retirements whose two ids are not two catalog entries of one family.
         */
        const crossed = DECISION.retirements.filter(function crossesFamily(retirement,) {
          return !staysInFamily(retirement,);
        },);
        expect(crossed.map(retirementRow,),).toEqual([],);
      },
    },),

    //endregion The rule's claims
  ],
},);

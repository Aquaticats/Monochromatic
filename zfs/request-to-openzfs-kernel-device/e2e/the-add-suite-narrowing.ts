// Narrowing the add-suite test list and refusing a word that matches no test.

import {
  ADD_FAMILY_MODULE_NAMES,
  ADD_SUITE_MODULES,
  isMeasurementOnlyTestName,
} from './the-add-suite-selected-modules.ts';

//region Narrowing the test list

/**
 Narrow the add-suite test names to those whose full name holds `only`, refusing a word that matches no test.

 @param allNames - every test name the archive listed

 @param only - the word `--suite-only` named, absent for every test

 @returns the selected names

 @throws Error when the word is empty or matches no test

 @example
 ```ts
 narrowAddSuiteTests({ allNames: ['zfs_add_guest::a'], only: '::a' });
 ```
 */
export function narrowAddSuiteTests({
  allNames,
  only,
}: {
  readonly allNames: readonly string[];
  readonly only?: string;
},): readonly string[] {
  if (only === undefined)
    return [...allNames];
  if (only === '')
    throw new Error('--suite-only must name a word of a test, and it was empty',);
  /**
   The test names whose full name holds the word, or every joined module's test when the word is `joined-modules`.
   */
  const selected = (only === 'joined-modules')
    ? allNames.filter(function joined(name: string,): boolean {
      return (!ADD_FAMILY_MODULE_NAMES.some(function addFamily(module: string,): boolean {
        return name.startsWith(`${module}::`,);
      },))
        && (!isMeasurementOnlyTestName(name,));
    },)
    : allNames.filter(function named(name: string,): boolean {
      return name.includes(only,);
    },);
  if (selected.length === 0) {
    /**
     The selected module names the refusal lists.
     */
    const modules = ADD_SUITE_MODULES.map(function nameOf(entry: { readonly name: string },): string {
      return entry.name;
    },)
      .join(', ',);
    throw new Error(`--suite-only '${only}' matches no test of the add suite modules (${modules})`,);
  }
  return selected;
}

/**
 The words a narrowed run adds to its summary so it cannot read like a whole one.

 @param expectedCount - the tests this run selected

 @param wholeTestCount - every test the whole suite holds

 @returns the extra summary words, or empty text

 @example
 ```ts
 narrowedWordsOf({ expectedCount: 1, wholeTestCount: 75 });
 ```
 */
export function narrowedWordsOf({
  expectedCount,
  wholeTestCount,
}: {
  readonly expectedCount: number;
  readonly wholeTestCount?: number;
},): string {
  if ((wholeTestCount === undefined) || (wholeTestCount <= expectedCount))
    return '';
  return `, only ${expectedCount} of ${wholeTestCount} tests ran`;
}

//endregion Narrowing the test list

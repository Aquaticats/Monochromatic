// Narrowing the add-suite test list and refusing a word that matches no test.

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
   The test names whose full name holds the word.
   */
  const selected = allNames.filter(function named(name: string,): boolean {
    return name.includes(only,);
  },);
  if (selected.length === 0)
    throw new Error(`--suite-only '${only}' matches no zfs_add_guest test`,);
  return selected;
}

//endregion Narrowing the test list

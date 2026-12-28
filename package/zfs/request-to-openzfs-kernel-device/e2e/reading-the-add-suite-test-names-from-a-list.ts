// Reading the full `zfs_add_guest` test names out of the rented machine's nextest list JSON.

//region Constants

/**
 The prefix of a test module name in the add suite.
 */
export const ADD_TEST_PREFIX = 'zfs_add_guest::';

//endregion Constants

//region Reading the list

/**
 Whether a parsed JSON value is a plain record.

 @param value - value from JSON.parse

 @returns whether it is a non-null object
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null);
}

/**
 Read the full nextest test names of `zfs_add_guest` from a `cargo nextest list --message-format json` answer.

 @param jsonText - the JSON the archive build step wrote

 @returns the full test names, sorted

 @throws Error when the JSON names no test of the add suite

 @example
 ```ts
 addSuiteTestNamesFromListJson('{"rust-suites":{}}');
 ```
 */
export function addSuiteTestNamesFromListJson(jsonText: string,): readonly string[] {
  /**
   The parsed list document, checked before any field is read.
   */
  const parsed: unknown = JSON.parse(jsonText,);
  if (!isRecord(parsed,))
    throw new Error('the add tests list is not a JSON object',);
  /**
   The suites object the list document holds.
   */
  const suites = parsed['rust-suites'];
  if (!isRecord(suites,))
    throw new Error('the add tests list holds no rust-suites object',);
  /**
   Every test name listed under a suite.
   */
  const names: string[] = [];
  for (const suite of Object.values(suites,)) {
    if (!isRecord(suite,))
      continue;
    /**
     The test cases object one suite holds.
     */
    const { testcases, } = suite;
    if (!isRecord(testcases,))
      continue;
    for (const testName of Object.keys(testcases,)) {
      if (testName.startsWith(ADD_TEST_PREFIX,))
        names.push(testName,);
    }
  }
  if (names.length === 0)
    throw new Error('the add tests archive listed no zfs_add_guest test',);
  return names.toSorted();
}

//endregion Reading the list

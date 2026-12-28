// Comparing the test names the share logs ran with the names the archive listed.

/**
 Compare the test names that produced result rows with the names the archive lists.

 A name the archive lists and no row names never ran; a name more than one row names ran twice; a name no archive entry
 names is not from this archive. The check job fails on any of these.

 @param expectedNames - every test name the archive listed for this run
 
 @param ranNames - every test name a result row in the share logs named

 @param expectedRuns - how many rows each selected test must have, one unless a repeat was asked

 @returns one problem per missing, repeated or unknown name, empty when both lists match

 @example
 ```ts
 addSuiteCoverageProblemsOf({ expectedNames: ['a'], ranNames: ['a'] });
 ```
 */
export function addSuiteCoverageProblemsOf({
  expectedNames,
  ranNames,
  expectedRuns = 1,
}: {
  readonly expectedNames: readonly string[];
  readonly ranNames: readonly string[];
  readonly expectedRuns?: number;
},): readonly string[] {
  /**
   Tally of result rows per test name, so a name from two shares or from a repeated row is visible.
   */
  const counts = new Map<string, number>();
  for (const name of ranNames)
    counts.set(
      name,
      (counts.get(name,) ?? 0) + 1
    );
  /**
   Sentences naming each mismatch between the archive list and the rows, kept in archive order.
   */
  const problems: string[] = [];
  for (const name of expectedNames) {
    /**
     How many result rows named this test across every share log.
     */
    const count = counts.get(name,) ?? 0;
    if (count === 0)
      problems.push(`never ran: ${name}`,);
    else if (count !== expectedRuns)
      problems.push(`ran ${String(count,)} times: ${name}`,);
  }
  /**
   The archive names as a set, so rows from another archive are recognised as foreign.
   */
  const expected = new Set(expectedNames,);
  for (const name of counts.keys()) {
    if (!expected.has(name,))
      problems.push(`not in the archive: ${name}`,);
  }
  return problems;
}

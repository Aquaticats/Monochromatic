// final report for inspect-language-toolchain.
import { writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { results } from './inspect-language-toolchain.fixtures-and-toolchains.ts';
import { runPositiveControl } from './inspect-language-toolchain.positive-control.ts';
import {
  report,
  summary,
  failed
} from './inspect-language-toolchain.snapshots-and-results.ts';

/**
 Run the positive control, write the results file and report the verdict.

 @internal
 */
export async function finishInspection(): Promise<void> {
  (await runPositiveControl());
  /**
   The results path value.
   */
  const resultsPath = join(
    results,
    'results.json'
  );
  (await writeFile(
    resultsPath,
    JSON.stringify(
      summary,
      null,
      2
    )
  ));
  if (failed.happened) throw new Error(`Language toolchain inspection FAILED: ${  resultsPath}`);
  console.log(`Language toolchain inspection passed: ${  resultsPath}`);
}

/**
 Report each check result for one case.

 @param name - The case name.
 
 @param checks - The check pairs.

 @internal
 */
export function reportChecks({
  name,
  checks
}: {
  readonly name: string;
  readonly checks: readonly (readonly [
    string,
    boolean
  ])[]
}): void {
  for (const [check, passed] of checks) report({
    name: `${name  }: ${  check}`,
    passed
  });
}

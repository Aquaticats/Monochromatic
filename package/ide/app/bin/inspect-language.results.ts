// Result artifacts for inspect-language.
import { writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import type { LanguagePlan } from './inspect-language.plans-and-cases.ts';

/**
 Write one case plan and return its path.
 
 @param results - The results directory.
 *
 @param name - The case name.
 *
 @param plan - The case plan.
 
 @returns The path of the written plan.

 @internal
 */
export async function writePlan({
  results,
  name,
  plan
}: {
  readonly results: string;
  readonly name: string;
  readonly plan: LanguagePlan;
}): Promise<string> {
  /**
   The path of the written plan.
   */
  const planPath = join(
    results,
    `${name  }.plan.json`
  );
  (await writeFile(
    planPath,
    JSON.stringify(
      plan,
      null,
      2
    )
  ));
  return planPath;
}

/**
 Write the summary and report whether the inspection passed.
 
 @param results - The results directory.
 *
 @param summary - The summary to write.
 *
 @param failed - Whether the inspection failed.
 
 @returns The path of the written summary.

 @internal
 */
export async function writeReport({
  results,
  summary,
  failed
}: {
  readonly results: string;
  readonly summary: { readonly cases: unknown[] };
  readonly failed: boolean;
}): Promise<string> {
  /**
   The path of the written summary.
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
  if (failed) throw new Error(`Language inspection FAILED: ${  resultsPath}`);
  console.log(`Language inspection passed: ${  resultsPath}`);
  return resultsPath;
}

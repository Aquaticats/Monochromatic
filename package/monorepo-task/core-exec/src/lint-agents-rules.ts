#!/usr/bin/env node

/**
 The root `lint:agents-rules` run: check the tagged rule blocks of `AGENTS.md`, the skills and the package docs.

 @example
 ```bash
 mise run lint:agents-rules
 ```
 */

import {
  checkAgentsRules,
  collectRuleSources,
} from './agents-rules-check.ts';

/**
 Runs the check over one checkout.

 @param root - checkout root

 @returns the process exit status

 @example
 ```ts
 const status = await runLintAgentsRules({ root: process.cwd() });
 ```
 */
export async function runLintAgentsRules({ root, }: { readonly root: string; },): Promise<number> {
  /**
   Documents and appendixes the checkout holds.
   */
  const sources = await collectRuleSources({ root, },);
  /**
   Violations the documents hold.
   */
  const result = checkAgentsRules({
    files: sources.files,
    appendices: sources.appendices,
  },);
  for (const violation of result.violations) {
    if (violation.known) console.error(`known: ${violation.message}`,);
    else console.error(`problem: ${violation.message}`,);
  }
  /**
   One summary line naming the rule count, new violations and known violations.
   */
  const summary = `lint:agents-rules: ${String(result.rules
    .length,)} rules checked, `
    + `${String(result.newViolations
      .length,)} problems, ${String(result.knownViolations
        .length,)} known`;
  if (result.newViolations
    .length
    > 0) {
    console.error(summary,);
    return 1;
  }
  console.log(summary,);
  return 0;
}

/**
 The checkout root this run checks.
 */
const root = process.env
  .MISE_MONOREPO_ROOT
  ?? process.cwd();

if (import.meta.main) {
  process.exitCode = await runLintAgentsRules({ root, },);
}

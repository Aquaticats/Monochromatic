#!/usr/bin/env node

/**
 Reads every mise task of one repository and prints the machine-readable inventory the
 Pants migration works from, or a short human summary.

 Run from a checkout:

   node package/monorepo-task/core-exec/src/task-inventory.ts --root . --format json

 The program reads mise's own listing (`mise tasks ls --all --hidden --json`) and one
 `mise tasks info --json` per distinct usage string, compares both with every root and
 package `mise.toml`, scans repository files for task names, and classifies each task.
 Every classification is derived from the task's text; none is a runtime observation.

 Options: `--root <path>` (default the current folder), `--format json|summary`
 (default json), `--no-info` (skip the representative `mise tasks info` reads).

 @module
 */

import {
  buildInventory,
} from './task-inventory-build.ts';
import {
  summaryText,
  type InventoryReport,
} from './task-inventory-report.ts';

//region Command line

/**
 Parsed command-line options.
 */
type Options = {
  readonly root: string;
  readonly format: 'json' | 'summary';
  readonly withInfo: boolean;
};

/**
 Parses the command line.

 @param argv - words after the script name

 @returns options

 @throws Error when an option is unknown or lacks its value
 */
function optionsFrom({ argv, }: { readonly argv: readonly string[]; },): Options {
  /**
   The state value.
   */
  const state = {
    root: process.cwd(),
    format: 'json' as 'json' | 'summary',
    withInfo: true,
  };
  /**
   The index value.
   */
  let index = 0;
  while (index < argv.length) {
    /**
     The word value.
     */
    const word = argv[index];
    index += 1;
    if (word === '--no-info') {
      state.withInfo = false;
      continue;
    }
    if ((word === '--root') || (word === '--format')) {
      /**
       The value value.
       */
      const value = argv[index];
      index += 1;
      if (value === undefined)
        throw new Error(`task-inventory: ${word} needs a value`,);
      if (word === '--root') {
        state.root = value;
        continue;
      }
      if ((value !== 'json') && (value !== 'summary'))
        throw new Error(`task-inventory: unknown format ${value}`,);
      state.format = value;
      continue;
    }
    throw new Error(`task-inventory: unknown option ${word ?? ''}`,);
  }
  return state;
}

/**
 Whether a report has a declaration or duplicate-name mismatch.

 @param report - built report

 @returns whether the program should end nonzero
 */
function hasMismatch({ report, }: { readonly report: InventoryReport; },): boolean {
  /**
   The anonymous value.
   */
  const {mismatches} = report;
  return (mismatches.declaredNotListed
    .length
    > 0)
    || (mismatches.listedNotDeclared
      .length
      > 0)
    || (mismatches.duplicateNames
      .length
      > 0)
    || (mismatches.duplicateDeclarations
      .length
      > 0);
}

//endregion Command line

/**
 Runs the command line on load.
 */
const options = optionsFrom({ argv: process.argv
  .slice(2,), },);
/**
 The report value.
 */
const report = await buildInventory({
  root: options.root,
  withInfo: options.withInfo,
},);
if (options.format === 'summary')
  console.log(summaryText({ report, },),);
else
  console.log(JSON.stringify(report,),);
if (hasMismatch({ report, },))
  process.exitCode = 1;

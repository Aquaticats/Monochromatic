#!/usr/bin/env node

/**
 The package test kinds check as a program: judges the checkout it runs in, prints what it refuses, and ends with status 1
 when it refuses anything.

 Beside the kinds of test each package has, it asks whether every test task, lint task and inspection is run by a job or
 listed with what keeps it out (`ci-push-checks-test-tasks-run-check.ts`), whether every file outside its package that a
 TypeScript unit test or Rust test names is declared for the package (`package-test-kinds-foreign-reads.ts`), and, when the range in
 `SINCE` changed a `BUILD` file or `pants.toml`, whether Pants can read every `BUILD` file
 (`ci-push-checks-pants-reads-build-files.ts`). Without `SINCE` it asks Pants whatever changed.

 It imports `node:` builtins and sibling modules only, so the push-checks quick job runs it before any dependency is
 installed.

 @module
 */

import { resolve, } from 'node:path';

import { reportPantsReadsBuildFiles, } from './ci-push-checks-pants-reads-build-files.ts';
import { reportTestTasks, } from './ci-push-checks-test-tasks-run-check.ts';
import { checkPackageTestKinds, } from './package-test-kinds-check.ts';
import { reportForeignFileReads, } from './package-test-kinds-foreign-reads.ts';
import { messageOf, } from './package-test-kinds-messages.ts';
import { reportQuickChecks, } from './package-test-kinds-quick-checks.ts';
import {
  checkoutTreeOf,
  type CheckoutTree,
} from './package-test-kinds-tree.ts';

/**
 Judges the kinds of test each package has and reports.

 @param tree - the checkout

 @returns whether it refused anything

 @throws Error when a file cannot be read

 @example
 ```ts
 await reportPackageTestKinds({ tree: await checkoutTreeOf({ root: process.cwd() }) });
 ```
 */
export async function reportPackageTestKinds({ tree, }: { readonly tree: CheckoutTree; },): Promise<boolean> {
  /**
   What the check found.
   */
  const result = await checkPackageTestKinds({ tree, },);
  if (result.findings
    .length
    === 0) {
    console.log(`package test kinds: all ${String(result.packages,)} packages have the tests their kind needs, or an entry that says why`,);
    return false;
  }
  console.error(result.findings
    .map(function wordsOf(finding,): string {
      return messageOf(finding,);
    },)
    .join('\n\n',),);
  console.error(`\npackage test kinds: ${String(result.findings
    .length,)} finding(s) in ${String(result.packages,)} packages`,);
  return true;
}

/**
 Runs every part of the check on the checkout at a root, each whatever the one before answered, so one run names
 everything.

 @param root - the checkout

 @returns whether any part refused anything

 @throws Error when the tree cannot be listed or read

 @example
 ```ts
 await reportEverything({ root: process.cwd() });
 ```
 */
async function reportEverything({ root, }: { readonly root: string; },): Promise<boolean> {
  /**
   The files of the checkout.
   */
  const tree = await checkoutTreeOf({ root, },);
  /**
   Whether Pants cannot read the `BUILD` files, asked of a checkout Pants is set up in. Asked first: its error names the
   file and the line, which reading a broken file another way would not.
   */
  const unreadable = tree.paths
    .includes('pants.toml',)
    && (await reportPantsReadsBuildFiles({
      since: process.env
        .SINCE
        ?? '',
      cwd: root,
    },));
  /**
   Whether a package lacks a kind of test.
   */
  const kinds = await reportPackageTestKinds({ tree, },);
  /**
   Whether a unit test names a file of another package that no declaration covers.
   */
  const foreignReads = await reportForeignFileReads({ tree, },);
  /**
   Whether a test that reads much of the repository failed, run only on this checkout rather than a planted one.
   */
  const quickChecks = resolve(root,) === resolve(process.cwd(),)
    ? await reportQuickChecks({ root, },)
    : false;
  if (unreadable) {
    console.error('test tasks: not judged, since a file Pants cannot read may have lost targets',);
    return true;
  }
  /**
   Whether a test task is run by nobody, or the list says wrong.
   */
  const tasks = await reportTestTasks({ tree, },);
  return kinds
    || foreignReads
    || quickChecks
    || tasks;
}

if (import.meta.main && (await reportEverything({ root: resolve(process.argv[2] ?? '.',), },))) process.exitCode = 1;

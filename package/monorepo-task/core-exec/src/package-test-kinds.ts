#!/usr/bin/env node

/**
 The package test kinds check as a program: judges the checkout it runs in, prints what it refuses, and ends with status 1
 when it refuses anything.

 It imports `node:` builtins and sibling modules only, so the push-checks quick job runs it before any dependency is
 installed.

 @module
 */

import { resolve, } from 'node:path';

import { checkPackageTestKinds, } from './package-test-kinds-check.ts';
import { messageOf, } from './package-test-kinds-messages.ts';
import { checkoutTreeOf, } from './package-test-kinds-tree.ts';

/**
 Judges the repository at a root and reports.

 @param root - the checkout

 @returns whether it refused anything

 @throws Error when the tree cannot be listed or read

 @example
 ```ts
 await reportPackageTestKinds({ root: process.cwd() });
 ```
 */
export async function reportPackageTestKinds({ root, }: { readonly root: string; },): Promise<boolean> {
  /**
   What the check found.
   */
  const result = await checkPackageTestKinds({ tree: await checkoutTreeOf({ root, },), },);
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

if (import.meta.main && (await reportPackageTestKinds({ root: resolve(process.argv[2] ?? '.',), },))) process.exitCode = 1;

/**
 Tests that read much of this repository, run by the `package-test-kinds` quick check on every push instead of the
 package's unit test task.

 A test here reads whole trees (every package file, every BUILD file, documentation folders or tracked files), so a
 declaration of what it opens would select the whole package test task on almost every push. They run from source with
 the repository's installed dependencies, which the quick job has before its checks.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { resolve, } from 'node:path';

/**
 The repository-relative paths of the tests the quick check runs, each once.
 */
export const QUICK_CHECK_TEST_FILES: readonly string[] = [
  'package/monorepo-task/core-exec/src/every-checkout-before-pants-setup-holds-its-programs.unit.test.ts',
  'package/monorepo-task/core-exec/src/every-command-of-the-repository-runs-its-own-source.unit.test.ts',
  'package/monorepo-task/core-exec/src/idea-config-paths.unit.test.ts',
  'package/monorepo-task/core-exec/src/package-declared-dependencies-have-references.unit.test.ts',
  'package/monorepo-task/core-exec/src/package-declared-imports.unit.test.ts',
  'package/monorepo-task/core-exec/src/pants-goal-target-compatibility.unit.test.ts',
  'package/monorepo-task/core-exec/src/repository-document-claims.unit.test.ts',
  'package/monorepo-task/core-exec/src/throwaway-repository-git-environment-guard.unit.test.ts',
  'package/monorepo-task/core-exec/src/typescript-compiler-callers.unit.test.ts',
  'package/monorepo-task/core-exec/src/workspace-import-built-output-sites.unit.test.ts',
].filter(function isATestFile(path: string,): boolean {
  return path.endsWith('.unit.test.ts',);
},);

/**
 The test files the quick check runs, as paths from the repository root, so the unit test runner leaves them to it.
 */
export const QUICK_CHECK_TEST_FILE_SET: ReadonlySet<string> = new Set(QUICK_CHECK_TEST_FILES,);

/**
 The program that refuses a test file ending with status 0 without a test.
 */
const PRELOAD = new URL('../../../test-harness/core/src/refuse-a-test-file-that-ran-no-test.ts', import.meta.url,).href;

/**
 Runs one quick check test file.

 @param root - the repository root

 @param file - the repository-relative test path

 @returns whether the file passed
 */
async function runOne({
  root,
  file,
}: {
  readonly root: string;
  readonly file: string;
}): Promise<boolean> {
  /**
   The child process.
   */
  const child = spawn(
    process.execPath,
    [`--import=${PRELOAD}`, resolve(root, file,),],
    {
      cwd: root,
      env: { ...process.env, },
      stdio: ['ignore', 'pipe', 'pipe',],
    },
  );
  /**
   What the file printed.
   */
  const output: string[] = [];
  child.stdout.on('data', function keepStdout(chunk: Buffer,): void {
    output.push(chunk.toString('utf8',),);
  },);
  child.stderr.on('data', function keepStderr(chunk: Buffer,): void {
    output.push(chunk.toString('utf8',),);
  },);
  /**
   The child's exit status, or null when a signal ended it.
   */
  const [code,] = await once(child, 'exit',) as readonly unknown[];
  if (code === 0) {
    console.log(`quick check passed: ${file}`,);
    return true;
  }
  console.error(`quick check failed: ${file}`,);
  console.error(output.join('',).trimEnd(),);
  return false;
}

/**
 Runs every test that reads much of the repository, in parallel, and reports whether each passed.

 @param root - the repository root

 @returns whether every test passed
 */
export async function reportQuickChecks({ root, }: { readonly root: string; },): Promise<boolean> {
  const results = await Promise.all(QUICK_CHECK_TEST_FILES.map(async function run(file: string,): Promise<boolean> {
    return await runOne({
      root,
      file,
    },);
  },),);
  return results.includes(false,);
}

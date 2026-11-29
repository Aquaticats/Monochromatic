/**
 The package's `lint` task that fails when a sidecar crate beside it no longer compiles against the types it publishes.

 The check itself is `native-sidecar-compile-check.ts`; this file only reads this package's directory, prints what
 refused to compile and sets the exit code. The package's `lint` reaches it through the shared `lint` template, which runs
 every direct `lint:*` child, so a round that changes a published type meets the failure in the same run that type
 changed.
 */
import { resolve, } from 'node:path';

import {
  describeCompileProblem,
  sidecarCompileProblems,
} from './native-sidecar-compile-check.ts';

/**
 Directory of the package this run checks: the one this task runs in.
 */
const packageDirectory = resolve(
  import.meta.dirname,
  '..',
);
/**
 Every sidecar beside this package that cargo refused to compile.
 */
const problems = await sidecarCompileProblems({ packageDirectory, });
for (const problem of problems) {
  console.error(describeCompileProblem({ problem, },));
}
// A script reads the result from the exit code: zero only when every sidecar compiled against this package.
if (problems.length > 0)
  process.exitCode = 1;

/**
 Function-count coverage gate for the upstream-fork/p-memoize fuzz sidecar.

 Delegates to the shared gate. `test-support.ts` is excluded explicitly:
 it is unreachable from the package's public API and is covered by its own
 unit test and the mutation run instead.

 @module
 */

import { runFunctionCoverageGate, } from '@monochromatic-dev/fuzz-coverage-gate/ts';

await runFunctionCoverageGate({
  subjectPackagePath: 'package/upstream-fork/p-memoize',
  excludedSourcePaths: ['test-support.ts',],
  argv: process.argv
    .slice(2,),
},);

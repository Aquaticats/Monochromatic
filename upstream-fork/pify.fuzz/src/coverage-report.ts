/**
 Function-count coverage gate for the upstream-fork/pify fuzz sidecar.

 Delegates to the shared gate and keeps this sidecar's explicit
 `test-support.ts` exclusion; the package has no such helper file today.

 @module
 */

import { runFunctionCoverageGate, } from '@monochromatic-dev/fuzz-coverage-gate/ts';

await runFunctionCoverageGate({
  subjectPackagePath: 'package/upstream-fork/pify',
  excludedSourcePaths: ['test-support.ts',],
  argv: process.argv
    .slice(2,),
},);

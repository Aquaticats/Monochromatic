/**
 Function-count coverage gate for the upstream-fork/matcher fuzz sidecar.

 Delegates to the shared gate; this package has no `test-support.ts` helper,
 so its explicit exclusion list is empty.

 @module
 */

import { runFunctionCoverageGate, } from '@monochromatic-dev/fuzz-coverage-gate/ts';

await runFunctionCoverageGate({
  subjectPackagePath: 'package/upstream-fork/matcher',
  excludedSourcePaths: [],
  argv: process.argv
    .slice(2,),
},);

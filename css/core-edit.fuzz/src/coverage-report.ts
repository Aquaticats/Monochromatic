/**
 Function-count coverage gate for the css/core-edit fuzz sidecar.

 Delegates to the shared gate; this package has no `test-support.ts` helper,
 so its explicit exclusion list is empty.

 @module
 */

import { runFunctionCoverageGate, } from '@monochromatic-dev/fuzz-coverage-gate/ts';

await runFunctionCoverageGate({
  subjectPackagePath: 'package/css/core-edit',
  excludedSourcePaths: [],
  argv: process.argv
    .slice(2,),
},);

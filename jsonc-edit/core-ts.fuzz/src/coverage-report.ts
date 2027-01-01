/**
 Function-count coverage gate for the jsonc-edit/core-ts fuzz sidecar.

 Delegates to the shared gate; this package has no `test-support.ts` helper,
 so its explicit exclusion list is empty.

 @module
 */

import { runFunctionCoverageGate, } from '@monochromatic-dev/fuzz-coverage-gate/ts';

await runFunctionCoverageGate({
  subjectPackagePath: 'package/jsonc-edit/core-ts',
  excludedSourcePaths: [],
  argv: process.argv
    .slice(2,),
},);

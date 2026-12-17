/**
 Line-coverage gate for the module-logger fuzz sidecar.

 Delegates to the shared gate, keeping this sidecar's summary title and target
 exclusions. Logger's runtime src has no conformance directory, so only test
 files are non-targets.

 @module
 */

import { runLineCoverageGate, } from '@monochromatic-dev/fuzz-coverage-gate/ts';

await runLineCoverageGate({
  subjectEntryUrl: import.meta.resolve('@monochromatic-dev/logger-core/ts',),
  summaryTitle: 'module-logger fuzz coverage (runtime src files, V8 line coverage):',
  nonTargetFragments: ['.test.',],
  argv: process.argv
    .slice(2,),
},);

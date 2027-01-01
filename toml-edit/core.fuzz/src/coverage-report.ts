/**
 Line-coverage gate for the toml-edit fuzz sidecar.

 Delegates to the shared gate, keeping this sidecar's summary title and target
 exclusions. Test files are non-targets; the conformance adapters live in
 their own sidecar package, outside the runtime src this gate measures.

 @module
 */

import { runLineCoverageGate, } from '@monochromatic-dev/fuzz-coverage-gate/ts';

await runLineCoverageGate({
  subjectEntryUrl: import.meta.resolve('@monochromatic-dev/toml-edit-core/ts',),
  summaryTitle: 'toml-edit fuzz coverage (target src files, V8 line coverage):',
  nonTargetFragments: [
    '.test.',
  ],
  argv: process.argv
    .slice(2,),
},);

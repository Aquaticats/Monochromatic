/**
 Line-coverage gate for the toml-edit fuzz sidecar.

 Delegates to the shared gate, keeping this sidecar's summary title and target
 exclusions. The runtime src holds conformance adapters beside its
 implementation files, so both conformance adapters and tests are non-targets.

 @module
 */

import { runLineCoverageGate, } from '@monochromatic-dev/fuzz-coverage-gate/ts';

await runLineCoverageGate({
  subjectEntryUrl: import.meta.resolve('@monochromatic-dev/toml-edit-core/ts',),
  summaryTitle: 'toml-edit fuzz coverage (target src files, V8 line coverage):',
  nonTargetFragments: [
    '/conformance/',
    '.test.',
  ],
  argv: process.argv
    .slice(2,),
},);

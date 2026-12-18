/**
 Package tasks for `@monochromatic-dev/toml-edit-core.conformance`, mirroring
 `mise.toml` for the mise-free task runner CI uses.
 */

import type { PackageTaskFile, } from '../../monorepo-task/cli/src/types.ts';

export default {
  'lint': { extends: 'lint', },
  'lint:oxlint': { extends: 'lint:oxlint', },
  'format:oxlint': { extends: 'format:oxlint', },
  'lint:types': { extends: 'lint:types', },
  'test:unit': { extends: 'test:unit', },
  'test:conformance': {
    description: "Run the upstream toml-test suite against this package's decode and encode adapters for TOML 1.0 and 1.1",
    depends: ['//package/toml-edit/core:build',],
    run: 'node src/run-conformance.ts',
  },
} satisfies PackageTaskFile;

/**
 CI build tasks for `@monochromatic-dev/config-opensnitch-ebpf-module-rebuild`.
 */

import type { PackageTaskFile, } from '../../monorepo-task/cli/src/types.ts';

export default {
  'build': { extends: 'build', },
  'build:js': { extends: 'build:js', },
  'build:js:node': { extends: 'build:js:node', },
} satisfies PackageTaskFile;

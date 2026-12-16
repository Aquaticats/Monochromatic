/**
 CI build tasks for `@monochromatic-dev/done-app`.
 */

import type { PackageTaskFile, } from '../../monorepo-task/cli/src/types.ts';

export default {
  'build': { extends: 'build', },
  'build:js': { extends: 'build:js', },
  'build:js:client': { extends: 'build:js:client', },
  'build:js:node': { extends: 'build:js:node', },
} satisfies PackageTaskFile;

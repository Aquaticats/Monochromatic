/**
 CI build tasks for `@monochromatic-dev/wc-app`.

 The lint reads this package's built node surface, so a runner without `mise` has to be able to build it.
 */

import type { PackageTaskFile, } from '../../monorepo-task/cli/src/types.ts';

export default {
  'build:js': { extends: 'build:js', },
  'build:js:client': { extends: 'build:js:client', },
  'build:js:node': { extends: 'build:js:node', },
} satisfies PackageTaskFile;

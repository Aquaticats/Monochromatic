/**
 CI build tasks for `@monochromatic-dev/doodle-widget-app`.
 */

import type { PackageTaskFile, } from '../../monorepo-task/cli/src/types.ts';

export default {
  'build': {
    description: 'Bundle client JS and the unit-test surface, then generate self-contained HTML',
    depends: [
      'build:js:client',
      'build:js:node',
    ],
    run: 'node src/build.ts',
  },
  'build:js:client': { extends: 'build:js:client', },
  'build:js:node': { extends: 'build:js:node', },
} satisfies PackageTaskFile;

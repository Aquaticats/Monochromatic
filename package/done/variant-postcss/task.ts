/**
 CI build tasks for `@monochromatic-dev/done-variant-postcss`.
 */

import type { PackageTaskFile, } from '../../monorepo-task/cli/src/types.ts';

export default {
  'build': { extends: 'build', },
  'build:css': {
    description: 'Compile global CSS, resolving @apply rules',
    run: {
      shell: 'node --input-type=module-typescript -e',
      run: "runWorkspaceNode('package/css/cli', 'cli', ['./src/client/styles.css', './dist/css/styles.css'])",
    },
  },
  'build:js': {
    description: 'Build CSS, bundle client JS, then build the server library the unit tests load',
    depends: ['build:css',],
    extends: 'build:js',
  },
  'build:js:client': { extends: 'build:js:client', },
  'build:js:node': { extends: 'build:js:node', },
} satisfies PackageTaskFile;

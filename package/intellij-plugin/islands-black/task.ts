/**
 CI build tasks for `@monochromatic-dev/intellij-plugin-islands-black`.
 */

import type { PackageTaskFile, } from '../../monorepo-task/cli/src/types.ts';

export default {
  'build': {
    description: 'Build islands-black.jar for installing the plugin from disk',
    run: 'node src/build.ts',
  },
  'build:js': { extends: 'build:js', },
  'build:js:node': { extends: 'build:js:node', },
} satisfies PackageTaskFile;

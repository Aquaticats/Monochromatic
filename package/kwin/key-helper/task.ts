/**
 CI build tasks for `@monochromatic-dev/kwin-key-helper`.
 */

import type { PackageTaskFile, } from '../../monorepo-task/cli/src/types.ts';

export default {
  'build': {
    description: "Write the KWin script's browser classes from src/browsers.ts, then bundle the package",
    depends: [
      'build:generate',
      'build:js',
    ],
  },
  'build:generate': {
    description: "Rewrite the KWin script's BROWSERS block from src/browsers.ts",
    run: 'node src/generate-kwin-script-browsers.ts',
  },
  'build:js': { extends: 'build:js', },
  'build:js:node': { extends: 'build:js:node', },
} satisfies PackageTaskFile;

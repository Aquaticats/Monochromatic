/**
 CI build tasks for `@monochromatic-dev/firewall-ivpn-ipv6-rule-repair`.
 */

import type { PackageTaskFile, } from '../../monorepo-task/cli/src/types.ts';

export default {
  'build': { extends: 'build', },
  'build:js': { extends: 'build:js', },
  'build:js:node': { extends: 'build:js:node', },
} satisfies PackageTaskFile;

/**
 Package tasks for `@monochromatic-dev/git-policy-cli`, the node-native definitions of the `mise.toml` tasks for
 `@monochromatic-dev/monorepo-task-cli`, so CI's `task-run` reaches this package's TypeScript unit tests.

 Only the tasks CI runs live here: `test:unit` is the check `unit-git-policy-cli` of `.github/workflows/push-checks.yml`
 runs through `task-run`. The package's Rust tasks, its lint tasks and its native guest drivers stay in `mise.toml`,
 which is what a person runs locally.
 */

import type { PackageTaskFile, } from '../../monorepo-task/cli/src/types.ts';

export default {
  'test:unit': { extends: 'test:unit', },
} satisfies PackageTaskFile;

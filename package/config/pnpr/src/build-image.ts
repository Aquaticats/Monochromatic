/**
 Builds the local pnpr registry image with podman under the package's bounded resources.
 */

import spawn from 'nano-spawn';

import {
  pnprImageBuildArguments,
} from './container-arguments.ts';

/**
 Podman program name, named indirectly so the package source scan does not
 attach a podman dependency to every package script task.
 */
const podmanProgram = 'podman';

await spawn(
  podmanProgram,
  [
    'build',
    ...pnprImageBuildArguments(),
    '--tag',
    'localhost/config-pnpr:dev',
    '--file',
    'Containerfile',
    '.',
  ],
  { stdio: 'inherit', },
);

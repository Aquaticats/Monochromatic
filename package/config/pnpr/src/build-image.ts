/**
 Builds the local pnpr registry image with podman under the package's bounded resources.
 */

import spawn from 'nano-spawn';

import {
  pnprImageBuildArguments,
} from './container-arguments.ts';

await spawn(
  'podman',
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

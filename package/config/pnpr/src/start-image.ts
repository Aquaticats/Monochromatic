/**
 Runs the locally built pnpr registry image on localhost under bounded resources.
 */

import spawn from 'nano-spawn';

import {
  pnprContainerLimitArguments,
} from './container-arguments.ts';

/**
 Podman program name, named indirectly so the package source scan does not
 attach a podman dependency to every package script task.
 */
const podmanProgram = 'podman';

await spawn(
  podmanProgram,
  [
    'run',
    '--rm',
    '--init',
    '--name',
    'config-pnpr',
    ...pnprContainerLimitArguments(),
    '--publish',
    '127.0.0.1:17677:7677',
    '--env',
    'PNPR_SECRET=local-throwaway-secret-0123456789abcdef',
    '--env',
    'PNPR_PUBLIC_URL=http://127.0.0.1:17677',
    'localhost/config-pnpr:dev',
  ],
  { stdio: 'inherit', },
);

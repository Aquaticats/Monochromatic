/**
 Beam image reporting.

 Beam manages VM images server-side, so there is nothing to download or bake
 locally. `update` reads the workspace's machine listing to confirm the `beam`
 command answers, and reports that images are Beam's own.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { listBeamMachines, } from './machine-presence.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 Confirms the `beam` command answers and reports that Beam manages images
 server-side.
 
 Unlike the libvirt backend, there is no local image cache or template build.
 
 @throws Error when the `beam` command cannot be run or its listing fails
 
 @example
 ```ts
 await beamUpdate();
 ```
 */
export async function beamUpdate(): Promise<void> {
  /**
   Logger scoped to this report so output is namespaced.
   */
  const rl = tagged({
    tag: beamUpdate.name,
    l,
  },);
  /**
   The machines the workspace lists, read to confirm the command answers.
   */
  const machines = await listBeamMachines();
  rl.info(
    `Beam manages images server-side; ${String(machines.length,)} mvm-owned machines listed, nothing to build locally.`,
  );
}

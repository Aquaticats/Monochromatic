/**
 The default `run-commit` ports of the virtual provider: this workstation's
 libvirt qcow2-template port, Beam's template port, Google Cloud's kept-disk
 port, this workstation's Podman container route, and Beam's container sandbox
 route.

 Neither container route has a kept template, so each run starts a fresh
 container, the same Debian-family image the Beam and Google Cloud templates
 prepare for `run-commit` (`apt-get`, `/root`, and the pinned toolchain).
 Podman names an Ubuntu image, while Beam's container CLI takes no image
 reference and starts its own default Ubuntu sandbox image, so no image is
 passed there.

 @module
 */

import { PODMAN_BASE_IMAGE, } from '../podman/config.ts';
import { createAwsRunCommitPort, } from '../aws/run-commit-port.ts';
import { beamRunCommitPort, } from '../beam/run-commit-port.ts';
import { createGcloudRunCommitPort, } from '../gcloud/run-commit-port.ts';
import { createLibvirtRunCommitPort, } from '../libvirt/run-commit-port.ts';
import {
  containerRunCommitPort,
} from '../run-commit/backend-run-commit-port.ts';
import type { RunCommitPort, } from '../run-commit/port.ts';
import type { ProviderName, } from '../provider-records.ts';
import type { Backend, } from '../types.ts';

//region Constants

/**
 Plain Ubuntu image the Podman route falls back to when no lock file is found;
 the dev-tools recipe image is what the route normally starts from.
 */
export const RUN_COMMIT_PODMAN_IMAGE: string = PODMAN_BASE_IMAGE;

//endregion Constants

//region Ports

/**
 Builds the default `run-commit` port map over the resolved providers.

 @param providers - the resolved provider backends

 @returns ports keyed by provider name, for every provider that implements one

 @example
 ```ts
 const ports = defaultRunCommitPorts(providers);
 ```
 */
export function defaultRunCommitPorts(
  providers: Readonly<Record<ProviderName, Backend>>,
): ReadonlyMap<ProviderName, RunCommitPort> {
  return new Map<ProviderName, RunCommitPort>([
    [
      'aws',
      createAwsRunCommitPort(),
    ],
    [
      'beam',
      beamRunCommitPort,
    ],
    [
      'gcloud',
      createGcloudRunCommitPort(),
    ],
    [
      'libvirt',
      createLibvirtRunCommitPort({ operations: providers.libvirt, },),
    ],
    [
      'podman',
      containerRunCommitPort({
        backend: providers.podman,
        kind: 'podman',
        provider: 'podman',
      },),
    ],
    [
      'beam-container',
      containerRunCommitPort({
        backend: providers['beam-container'],
        kind: 'beam-container',
        provider: 'beam-container',
      },),
    ],
  ],);
}

//endregion Ports

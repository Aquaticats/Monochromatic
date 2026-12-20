/**
 The default `run-commit` ports of the virtual provider: this workstation's
 libvirt qcow2-template port, Beam's template port, Google Cloud's kept-disk
 port, and this workstation's Podman container route.

 The Podman route has no kept template, so each run starts a fresh Ubuntu
 container, the same Debian-family image the Beam and Google Cloud templates
 prepare for `run-commit` (`apt-get`, `/root`, and the pinned toolchain).

 @module
 */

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
 Ubuntu image a Podman `run-commit` container starts from: the preparation
 installs Debian-family packages with `apt-get` and keeps `/root`, as Beam's and
 Google Cloud's Ubuntu images do.
 */
export const RUN_COMMIT_PODMAN_IMAGE = 'docker.io/library/ubuntu:24.04';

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
        image: RUN_COMMIT_PODMAN_IMAGE,
        kind: 'podman',
        provider: 'podman',
      },),
    ],
  ],);
}

//endregion Ports

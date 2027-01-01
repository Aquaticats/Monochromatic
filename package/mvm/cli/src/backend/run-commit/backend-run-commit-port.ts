/**
 A `run-commit` port over any backend that creates a machine, runs commands in
 it, pulls files and destroys it, for a container route that can carry the
 prepared Ubuntu checkout.

 A container route has no kept template, so each run starts a fresh container
 and the template operations do nothing.

 @module
 */

import { machineMayStillStandSentence, } from '../../machine-may-still-stand.ts';
import { kindOfContainerRouteFailure, } from '../route-failure.ts';
import type {
  Backend,
  BackendKind,
  CreatedMachine,
} from '../types.ts';
import { RUN_COMMIT_FETCH_BOUNDS, } from './commit-fetch-retry.ts';
import type { RunCommitPort, } from './port.ts';

//region Constants

/**
 Exit status a shell reports for a command ended by `SIGINT`: 128 plus signal 2.
 */
const SIGINT_EXIT_STATUS = 130;

//endregion Constants

//region Port

/**
 Builds a template-less `run-commit` port over a container backend.

 @param backend - backend whose create, exec, pullFile and destroy the port uses

 @param image - image the container is created from, or omitted for the backend's default

 @param kind - backend kind named in the may-still-stand sentence

 @param provider - provider word the core names in its answer

 @returns the port

 @example
 ```ts
 const port = containerRunCommitPort({ backend: podmanBackend, image: 'docker.io/library/ubuntu:26.04', kind: 'podman', provider: 'podman' });
 ```
 */
export function containerRunCommitPort({
  backend,
  image,
  kind: backendKind,
  provider,
}: {
  readonly backend: Backend;
  readonly image?: string;
  readonly kind: BackendKind;
  readonly provider: string;
},): RunCommitPort {
  return {
    checkoutFetchLowSpeedLimitBytesPerSecond: RUN_COMMIT_FETCH_BOUNDS.localLowSpeedLimitBytesPerSecond,
    keepsNoNewTemplate: true,
    noKeptTemplateReason: 'this provider keeps no new template for this run',
    async createMachine(request,): Promise<CreatedMachine> {
      return await backend.create({
        forOneCommand: true,
        ...((image === undefined) ? {} : { image, }),
        ...(request.cpuTier === undefined ? {} : { cpuTier: request.cpuTier, }),
        ...(request.location === undefined ? {} : { location: request.location, }),
        ...(request.memoryGiB === undefined ? {} : { memoryGiB: request.memoryGiB, }),
        name: request.name,
        ...(request.provisioningModel === undefined ? {} : { provisioningModel: request.provisioningModel, }),
        ...(request.quotaWaitSeconds === undefined ? {} : { quotaWaitSeconds: request.quotaWaitSeconds, }),
        ...(request.rental === undefined ? {} : { rental: request.rental, }),
        ...(request.serverType === undefined ? {} : { serverType: request.serverType, }),
        ...(request.vcpus === undefined ? {} : { vcpus: request.vcpus, }),
      },);
    },
    createTemplate(): Promise<void> {
      // A container route keeps no template between runs.
      return Promise.resolve();
    },
    async destroyMachine({ name, },): Promise<void> {
      await backend.destroy({ word: name, },);
    },
    fullNameOf(name: string,): string {
      return `mvm-${name}`;
    },
    isRecoverableCreateFailure(error: unknown,): boolean {
      /**
       Kind of refusal this container route ended with.
       */
      const failureKind = kindOfContainerRouteFailure(error,);
      return (failureKind === 'capacity') || (failureKind === 'outage')
        || (failureKind === 'quota');
    },
    kind: provider,
    listTemplates(): Promise<readonly string[]> {
      return Promise.resolve([],);
    },
    mayStillStandSentence(name: string,): string {
      return machineMayStillStandSentence({
        kind: backendKind,
        name,
      },);
    },
    normalUserRefusal: 'containers have no normal user account and run the command as root alone',
    async pullFile({
      guestPath,
      name,
    },): Promise<Buffer> {
      return await backend.pullFile({
        guestPath,
        name,
      },);
    },
    removeTemplate(): Promise<void> {
      // A container route keeps no template between runs.
      return Promise.resolve();
    },
    async streamCommand({
      name,
      signal,
      words,
    },): Promise<number> {
      if (signal?.aborted === true)
        return SIGINT_EXIT_STATUS;
      if (backend.streamExec !== undefined) {
        return await backend.streamExec({
          name,
          ...(signal === undefined ? {} : { signal, }),
          words,
        },);
      }
      /**
       Captured answer of the one guest command.
       */
      const result = await backend.exec({
        name,
        words,
      },);
      if (result.stdout !== '')
        process.stdout
          .write(result.stdout,);
      if (result.stderr !== '')
        process.stderr
          .write(result.stderr,);
      return result.exitCode;
    },
    validateName(name: string,): void {
      if (name === '')
        throw new Error('a container machine name must not be empty',);
    },
  };
}

//endregion Port

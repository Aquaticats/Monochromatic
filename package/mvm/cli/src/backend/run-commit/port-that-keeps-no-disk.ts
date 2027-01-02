/**
 A `run-commit` port for `--keep-no-disk`: every run starts from a fresh boot
 disk or base image, saves no template, and leaves no disk, snapshot or
 template of its own behind.

 @module
 */

import type { RunCommitPort, } from './port.ts';
import type { CreatedMachine, } from '../types.ts';

//region Port

/**
 Wraps a port so one run keeps no disk, snapshot or template of its own: it
 lists no template to boot, saves none, and asks the provider for a fresh disk
 where the port names it.

 @param port - port of the provider that runs the job

 @returns the port to run the job through

 @example
 ```ts
 const port = keepingNoNewDisk(createGcloudRunCommitPort());
 ```
 */
export function keepingNoNewDisk(port: RunCommitPort,): RunCommitPort {
  return {
    ...port,
    keepsNoNewTemplate: true,
    noKeptTemplateReason: '--keep-no-disk was asked for',
    listTemplates(): Promise<readonly string[]> {
      return Promise.resolve([],);
    },
    createTemplate(): Promise<void> {
      // A run with --keep-no-disk saves no template of its own.
      return Promise.resolve();
    },
    createMachine(request,): Promise<CreatedMachine> {
      return port.createMachine({
        ...request,
        keepNoDisk: true,
        templatePresent: false,
      },);
    },
  };
}

//endregion Port

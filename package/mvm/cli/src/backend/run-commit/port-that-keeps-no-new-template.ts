/**
 A `run-commit` port that leaves nothing new standing after the run.

 A job a container could have run is prepared for a container, which keeps no
 state, and its caller removes none. When a virtual machine takes such a job
 because it costs less, the state a machine's port would keep is not wanted: at
 Google Cloud it is a disk that is billed until somebody removes it.

 @module
 */

import type { RunCommitPort, } from './port.ts';

//region Port

/**
 Wraps a port so that a run saves its state only over a template that already
 stood, and otherwise ends with none.

 @param port - port of the provider that runs the job

 @returns the port to run the job through

 @example
 ```ts
 const port = keepingNoNewTemplate(createGcloudRunCommitPort());
 ```
 */
export function keepingNoNewTemplate(port: RunCommitPort,): RunCommitPort {
  return {
    ...port,
    keepsNoNewTemplate: true,
    noKeptTemplateReason: port.noKeptTemplateReason ?? 'this job could run in a container, and containers keep nothing, so no template is kept for it on a virtual machine',
    async createTemplate(input,): Promise<void> {
      if (input.templatePresent)
        await port.createTemplate(input,);
    },
    async destroyMachine(input,): Promise<void> {
      await port.destroyMachine({
        ...input,
        templateSaved: input.templateSaved && input.templatePresent,
      },);
    },
  };
}

//endregion Port

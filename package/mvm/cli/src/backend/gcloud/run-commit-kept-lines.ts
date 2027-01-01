/**
 The plain kept-template lines of the Google Cloud `run-commit` port: how long
 a kept boot disk stands and how a person removes it sooner, and why a run kept
 none when its region had too little disk quota room.

 @module
 */

import type { RunCommitPort, } from '../run-commit/port.ts';
import type { GcloudRunCommitMachineState, } from './run-commit-machine-state.ts';

//region Lines

/**
 How long a kept Google Cloud boot disk stands, and how a person removes it
 sooner.

 @param templateName - worktree template name

 @returns the plain words

 @example
 ```ts
 keptTemplateLifetimeOf('wt-a');
 ```
 */
function keptTemplateLifetimeOf(templateName: string,): string {
  return `the disk expires 24 hours after it was made, or remove it sooner with \`mvm --backend gcloud remove-template ${templateName}\``;
}

/**
 The kept-template fields of the Google Cloud `run-commit` port.

 @param machines - per-port map of the machines this port created

 @returns the fields the port spreads into itself

 @example
 ```ts
 const fields = gcloudRunCommitKeptLines({ machines });
 ```
 */
export function gcloudRunCommitKeptLines({
  machines,
}: {
  readonly machines: ReadonlyMap<string, GcloudRunCommitMachineState>;
},): Pick<RunCommitPort, 'keptTemplateLifetimeOf' | 'templateNotKeptReason'> {
  return {
    keptTemplateLifetimeOf,
    templateNotKeptReason: function templateNotKeptReason(machineName,): { readonly reason?: string } {
      return (((machines.get(machineName,)
        ?.templateDropped) === true))
        ? { reason: 'this region has less disk quota left than one disk of this size needs', }
        : {};
    },
  };
}

//endregion Lines

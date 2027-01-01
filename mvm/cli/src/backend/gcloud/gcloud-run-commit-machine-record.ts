/**
 Recording what one successful Google Cloud `run-commit` create made: the
 machine and disk state destroy and template save reach.

 @module
 */

import type { GcloudCreateOption, } from './create-size.ts';
import type { GcloudRunCommitSetup, } from './run-commit-machine-setup.ts';
import type { GcloudRunCommitMachineState, } from './run-commit-machine-state.ts';
import {
  NO_RUN_COMMIT_TEMPLATE_DISK,
} from './run-commit-templates.ts';
import type { RunCommitCreateRequest, } from '../run-commit/port.ts';

//region Record

/**
 What the record takes from the setup. The setup itself changes while a machine
 is tried for (its kept disk can turn out to be gone); these fields do not.
 */
type FixedPartOfTheSetup = Pick<
  GcloudRunCommitSetup,
  | 'diskSizeGb'
    | 'fullName'
    | 'hostMark'
    | 'project'
    | 'templateDiskName'
    | 'zones'
  >;

/**
 The state recorded for one successful run-commit create: the machine, its
 disk, the kept template disk it booted when it did, and the run's names.

 @param bootDisk - kept template disk the machine booted, or its sentinel

 @param madeOption - priced option the create that made the machine tried

 @param request - machine name, template state and offer arguments

 @param setup - resolved project, zones and names

 @returns the recorded state

 @example
 ```ts
 const record = runCommitMachineStateOf({ bootDisk, madeOption, request, setup });
 ```
 */
export function runCommitMachineStateOf({
  bootDisk,
  madeOption,
  request,
  setup,
}: {
  readonly bootDisk: GcloudRunCommitSetup['keptDisk'];
  readonly madeOption: GcloudCreateOption;
  readonly request: RunCommitCreateRequest;
  readonly setup: FixedPartOfTheSetup;
},): GcloudRunCommitMachineState {
  return {
    bootDiskType: madeOption.attempt
      .bootDiskType,
    diskName: ((bootDisk !== NO_RUN_COMMIT_TEMPLATE_DISK)
      && (madeOption.attempt
        .zone
        === bootDisk
          .zone)) ? bootDisk
            .name : setup.templateDiskName,
    diskType: madeOption.attempt
      .bootDiskType,
    templateDiskName: setup.templateDiskName,
    diskSizeGb: setup.diskSizeGb,
    diskWasCreatedThisRun: true,
    fullName: setup.fullName,
    hostMark: setup.hostMark,
    ...((request.keepNoDisk === true) ? { keepNoDisk: true, } : {}),
    name: request.name,
    project: setup.project,
    region: madeOption.attempt
      .region,
    templateName: request.templateName,
    templateSaved: false,
    zone: madeOption.attempt
      .zone,
    zones: setup.zones,
  };
}

//endregion Record

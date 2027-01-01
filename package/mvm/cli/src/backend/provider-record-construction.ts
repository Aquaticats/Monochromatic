/**
 Builds provider records in one place, so a run-commit record and a machine
 created to end with a process cannot disagree on the fields or their order.

 @module
 */

import {
  PROVIDER_RECORD_VERSION,
  type ProviderRecord,
  type RecordProviderName,
} from './provider-record-types.ts';
import type { RentalKind, } from './rental-kind.ts';

//region Types

/**
 Identity of the process a record names as its owner.
 */
export type RecordOwnerIdentity = {
  readonly pid: number;
  readonly processStart: string;
  readonly processNamespace?: string;
  readonly computer?: string;
};

//endregion Types

//region Construction

/**
 Builds a fresh creating record for one attempt.

 @param attempt - random identifier of this create attempt

 @param createdAt - ISO 8601 timestamp with offset when the record is written

 @param identity - owner process identity, including its start time and computer

 @param name - machine name without mvm's prefix

 @param owner - whether this machine belongs to the run that made it

 @param provider - provider that was asked for the machine

 @param host - SSH alias of the host computer, when a host backend

 @param note - sentence written for the owner

 @param project - Compute Engine project, when known

 @param providerName - provider's own name for the machine

 @param state - record state to write

 @param worktree - words naming the worktree, when a run made the machine

 @param commandUser - account a `run-commit` command ran as, when one did

 @param zone - Compute Engine zone, when known

 @returns the record, without absent optional fields

 @example
 ```ts
 const record = providerRecordOf({ attempt: 'a', createdAt: '2026-12-26T12:00:00+00:00', identity: { pid: 42, processStart: 's' }, name: 'dev-01', owner: 'run', provider: 'beam', state: 'creating' });
 ```
 */
export function providerRecordOf({
  attempt,
  createdAt,
  host,
  identity,
  name,
  note,
  owner,
  project,
  provider,
  providerName,
  rental,
  state,
  commandUser,
  worktree,
  zone,
}: {
  readonly attempt: string;
  readonly commandUser?: string;
  readonly createdAt: string;
  readonly host?: string;
  readonly identity: RecordOwnerIdentity;
  readonly name: string;
  readonly note?: string;
  readonly owner?: ProviderRecord['owner'];
  readonly project?: string;
  readonly provider: RecordProviderName;
  readonly providerName?: string;
  readonly rental?: RentalKind;
  readonly state: ProviderRecord['state'];
  readonly worktree?: string;
  readonly zone?: string;
},): ProviderRecord {
  return {
    attempt,
    ...(commandUser === undefined ? {} : { commandUser, }),
    ...(identity.computer === undefined ? {} : { computer: identity.computer, }),
    createdAt,
    ...(host === undefined ? {} : { host, }),
    name,
    ...(note === undefined ? {} : { note, }),
    ...(owner === undefined ? {} : { owner, }),
    pid: identity.pid,
    ...((identity.processNamespace === undefined) || (identity.processNamespace === '') ? {} : { processNamespace: identity.processNamespace, }),
    processStart: identity.processStart,
    ...(project === undefined ? {} : { project, }),
    provider,
    ...(providerName === undefined ? {} : { providerName, }),
    ...(rental === undefined ? {} : { rental, }),
    state,
    version: PROVIDER_RECORD_VERSION,
    ...(worktree === undefined ? {} : { worktree, }),
    ...(zone === undefined ? {} : { zone, }),
  };
}

/**
 Builds a ready record from a creating one, keeping its owner and attempt and
 adding what the provider answered.

 @param creating - record written before the provider call

 @param note - sentence written for the owner

 @param project - Compute Engine project, when known

 @param providerName - provider's own name for the machine

 @param zone - Compute Engine zone, when known

 @returns the ready record

 @example
 ```ts
 const ready = readyProviderRecordOf({ creating: record, providerName: 'mvm-dev-01' });
 ```
 */
export function readyProviderRecordOf({
  creating,
  note,
  project,
  providerName,
  rental,
  zone,
}: {
  readonly creating: ProviderRecord;
  readonly note?: string;
  readonly project?: string;
  readonly providerName?: string;
  readonly rental?: RentalKind;
  readonly zone?: string;
},): ProviderRecord {
  return {
    ...creating,
    ...(note === undefined ? {} : { note, }),
    ...(project === undefined ? {} : { project, }),
    ...(providerName === undefined ? {} : { providerName, }),
    ...(rental === undefined ? {} : { rental, }),
    state: 'ready',
    ...(zone === undefined ? {} : { zone, }),
  };
}

//endregion Construction

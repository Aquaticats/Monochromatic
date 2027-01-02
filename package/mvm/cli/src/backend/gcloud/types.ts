/**
 The record shapes mvm reads out of Google Cloud's JSON answers: a machine, a
 machine type, a zone and a disk, each carrying only the fields mvm needs and
 no project id, address, link or provider identifier.

 @module
 */

//region Shapes

/**
 What a connection to one instance needs and no listing or message carries.

 @example
 ```ts
 const facts: GcloudConnectionFacts = { instanceId: '123', externalAddress: '' };
 ```
 */
export type GcloudConnectionFacts = {
  /**
   Number Compute Engine gave this instance, which a machine made again under
   the same name does not share, and under which SSH records its host key; empty
   when the listing named none.
   */
  readonly instanceId: string;
  /**
   Ephemeral external address, empty when the instance has none.
   */
  readonly externalAddress: string;
};

/**
 One machine as mvm reads it from a Compute Engine instance record.

 @example
 ```ts
 const machine: GcloudMachine = {
   fullName: 'mvm-dev',
   labels: { mvm: 'true' },
   machineType: 'n4-highcpu-4',
   region: 'northamerica-northeast1',
   status: 'running',
   zone: 'northamerica-northeast1-a',
 };
 ```
 */
export type GcloudMachine = {
  /**
   Full machine name, with mvm's prefix.
   */
  readonly fullName: string;
  /**
   Zone the machine stands in.
   */
  readonly zone: string;
  /**
   Region the zone belongs to, read from the zone's name.
   */
  readonly region: string;
  /**
   State Compute Engine reports for the machine, lower-cased.
   */
  readonly status: string;
  /**
   Machine type name the instance runs, or empty text when the record named
   none.
   */
  readonly machineType: string;
  /**
   Labels the instance carries, copying only text values.
   */
  readonly labels: Readonly<Record<string, string>>;
  /**
   RFC 3339 time Compute Engine says it will delete the instance, when the
   instance has a run-time limit, or absent when it has none.
   */
  readonly terminatesAt?: string;
  /**
   Names of the disks the instance's record lists as attached.
   */
  readonly attachedDiskNames: readonly string[];
  /**
   Accelerator types Compute Engine says the instance has attached, such as
   `nvidia-tesla-t4`; empty when it has none.
   */
  readonly acceleratorTypes: readonly string[];
  /**
   What only a connection to the instance needs, behind a function so that no
   printing of this record carries it.
   */
  readonly connectionFacts?: () => GcloudConnectionFacts;
};

/**
 One machine type offered in one zone, as mvm reads it from a Compute Engine
 machine-types listing.

 @example
 ```ts
 const type: GcloudMachineType = {
   accelerators: [],
   memoryGiB: 8,
   name: 'n4-highcpu-4',
   region: 'northamerica-northeast1',
   vcpus: 4,
   zone: 'northamerica-northeast1-a',
 };
 ```
 */
export type GcloudMachineType = {
  /**
   Machine type name.
   */
  readonly name: string;
  /**
   Accelerator types built into the machine itself, as Compute Engine names
   them under `accelerators`; empty when the type carries none.
   */
  readonly accelerators: readonly string[];
  /**
   Architecture Compute Engine reports for the type, such as `ARM64`, or absent
   when gcloud omits the field (an X86_64 type).
   */
  readonly architecture?: string;
  /**
   Virtual CPUs the type has.
   */
  readonly vcpus: number;
  /**
   Memory the type has, in gibibytes.
   */
  readonly memoryGiB: number;
  /**
   Zone the listing offered the type in.
   */
  readonly zone: string;
  /**
   Region the zone belongs to.
   */
  readonly region: string;
};

/**
 One zone as mvm reads it from a Compute Engine zones listing.

 @example
 ```ts
 const zone: GcloudZone = {
   name: 'northamerica-northeast1-a',
   region: 'northamerica-northeast1',
   status: 'UP',
 };
 ```
 */
export type GcloudZone = {
  /**
   Zone name.
   */
  readonly name: string;
  /**
   Region the zone stands in.
   */
  readonly region: string;
  /**
   Status Compute Engine reports, as printed.
   */
  readonly status: string;
};

/**
 One disk as mvm reads it from a Compute Engine disks listing.

 @example
 ```ts
 const disk: GcloudDisk = {
   labels: { mvm: 'true' },
   name: 'mvm-dev',
   region: 'northamerica-northeast1',
   status: 'READY',
   type: 'hyperdisk-balanced',
   zone: 'northamerica-northeast1-a',
 };
 ```
 */
export type GcloudDisk = {
  /**
   Disk name.
   */
  readonly name: string;
  /**
   Zone the disk stands in.
   */
  readonly zone: string;
  /**
   Region the zone belongs to.
   */
  readonly region: string;
  /**
   Disk status, as printed.
   */
  readonly status: string;
  /**
   Disk type name, or empty text when the record named none.
   */
  readonly type: string;
  /**
   Names of the machines the disk's record says use it, empty when none does.
   */
  readonly usedBy: readonly string[];
  /**
   Labels the disk carries, copying only text values.
   */
  readonly labels: Readonly<Record<string, string>>;
  /**
   Time Compute Engine says the disk was created, in milliseconds since the
   Unix epoch, when the record carried a readable `creationTimestamp`.
   */
  readonly createdAtMs?: number;
  /**
   Time Compute Engine says the disk was last detached from a machine, in
   milliseconds since the Unix epoch, when the record carried a readable
   `lastDetachTimestamp`.
   */
  readonly lastDetachedAtMs?: number;
  /**
   Disk size in gibibytes, when the record carried one.
   */
  readonly sizeGb?: number;
};

//endregion Shapes

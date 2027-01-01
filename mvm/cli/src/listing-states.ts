/**
 The words a listing prints where one machine's state stands, one list for each
 backend `mvm list` reads, and the whole set the kept-listing scan reads a line by.

 A line of a listing is read by the shape the printer writes, so the state words
 are the printers' own and never a guess at what a state might be spelled. Each
 list below names the source it was taken from: the backend prints the state it is
 handed, lowercased or not, and nothing in this tool spells a state of its own.

 @module
 */

//region The state words each backend's printer can write

/**
 The state strings `virsh list --all` prints in its state column, which the libvirt
 backend hands to the printer unchanged.

 `tools/virsh-domain-monitor.c:129-140` (libvirt master, commit `d6c09bf`) is the
 enum virsh renders them from, quoted whole in
 `doc/troubleshooting/libvirt-undefine-leaves-an-active-domain-running.md:37-51`:
 `no state`, `running`, `idle`, `paused`, `in shutdown`, `shut off`, `crashed` and
 `pmsuspended`. Two of them are two words, and the whitespace inside one is a single
 space because `src/list.ts:272` trims the column.

 @example
 ```ts
 LIBVIRT_LISTING_STATES.includes('shut off'); // true
 ```
 */
export const LIBVIRT_LISTING_STATES: readonly string[] = [
  'no state',
  'running',
  'idle',
  'paused',
  'in shutdown',
  'shut off',
  'crashed',
  'pmsuspended',
];

/**
 The statuses OVHcloud's schema gives one instance, in the case the schema spells
 them.

 Every value is copied from `OvhInstanceState`
 (`./backend/ovh/types.ts:29-60`), whose own doc names the schema it came from
 (`https://ca.api.ovh.com/v1/cloud.json`, read 2026-11-28).
 */
const OVHCLOUD_INSTANCE_STATUSES: readonly string[] = [
  'ACTIVE',
  'BUILD',
  'BUILDING',
  'DELETED',
  'DELETING',
  'ERROR',
  'HARD_REBOOT',
  'MIGRATING',
  'PASSWORD',
  'PAUSED',
  'REBOOT',
  'REBUILD',
  'RESCUE',
  'RESCUED',
  'RESCUING',
  'RESIZE',
  'RESIZED',
  'RESUMING',
  'REVERT_RESIZE',
  'SHELVED',
  'SHELVED_OFFLOADED',
  'SHELVING',
  'SHUTOFF',
  'SNAPSHOTTING',
  'SOFT_DELETED',
  'STOPPED',
  'SUSPENDED',
  'UNKNOWN',
  'UNRESCUING',
  'UNSHELVING',
  'VERIFY_RESIZE',
];

/**
 The state words an OVHcloud machine's line carries, which are the schema's statuses
 lowercased by the backend that hands them to the printer
 (`./backend/ovh/destroy-and-list.ts:422-423`).

 @example
 ```ts
 OVHCLOUD_LISTING_STATES.includes('hard_reboot'); // true
 ```
 */
export const OVHCLOUD_LISTING_STATES: readonly string[] = OVHCLOUD_INSTANCE_STATUSES
  .map(function lowercased(status,) {
    return status.toLowerCase();
  },);

/**
 The state words a Hetzner machine's line carries, which the backend hands to the
 printer as the provider answered them
 (`./backend/hetzner/destroy-and-list.ts:267`).

 They are the `status` enum of a server in Hetzner Cloud's own OpenAPI document
 (`https://docs.hetzner.cloud/cloud.spec.json`, read 2026-12-08), under the servers
 list's `status` property, field for field.

 @example
 ```ts
 HETZNER_LISTING_STATES.includes('rebuilding'); // true
 ```
 */
export const HETZNER_LISTING_STATES: readonly string[] = [
  'running',
  'initializing',
  'starting',
  'stopping',
  'off',
  'deleting',
  'migrating',
  'rebuilding',
  'unknown',
];

//endregion The state words each backend's printer can write

//region The whole set a line is read by

/**
 Every state word, or two-word state, a line of any backend's listing can carry
 after its machine's label.

 @example
 ```ts
 LISTING_STATES.has('in shutdown'); // true
 LISTING_STATES.has('in');          // false: no printer writes that word alone
 ```
 */
export const LISTING_STATES: ReadonlySet<string> = new Set([
  ...LIBVIRT_LISTING_STATES,
  ...OVHCLOUD_LISTING_STATES,
  ...HETZNER_LISTING_STATES,
]);

//endregion The whole set a line is read by

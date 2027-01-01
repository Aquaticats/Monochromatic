/**
 What tells a CachyOS machine at Google Cloud apart from the Ubuntu ones: the
 account `gcloud compute ssh` logs in as, and the label that records it.

 cloud-init's Google data source takes a key from the `ssh-keys` metadata only
 when the name before it is `cloudinit` or the image's default user
 (`_parse_public_keys` in cloud-init's `DataSourceGCE.py`), and CachyOS Server
 Edition's default user is `cachyos`
 (`mkosi.extra/etc/cloud/cloud.cfg.d/99-cachyos.cfg` in CachyOS/Server-Edition).
 A key for `ubuntu` would be ignored there, so the machine carries a label that
 every later command reads the account from.

 @module
 */

import { GCLOUD_GUEST_ACCOUNT, } from './config.ts';

//region Constants

/**
 Login account of CachyOS Server Edition.
 */
export const GCLOUD_CACHYOS_GUEST_ACCOUNT: string = 'cachyos';

/**
 Label key naming the login account of a machine whose account is not Ubuntu's.
 */
const GUEST_ACCOUNT_LABEL_KEY = 'mvm-guest-account';

/**
 Label a CachyOS machine carries, in the `key=value` form of `--labels`.
 */
export const GCLOUD_CACHYOS_ACCOUNT_LABEL: string = `${GUEST_ACCOUNT_LABEL_KEY}=${GCLOUD_CACHYOS_GUEST_ACCOUNT}`;

//endregion Constants

//region Reading labels

/**
 Whether a `--labels` value names a CachyOS machine.

 @param labels - comma-separated label list of a create

 @returns whether the list carries the CachyOS account label

 @example
 ```ts
 labelListNamesCachyos('mvm=true,mvm-guest-account=cachyos'); // true
 ```
 */
export function labelListNamesCachyos(labels: string,): boolean {
  return labels.split(',',)
    .includes(GCLOUD_CACHYOS_ACCOUNT_LABEL,);
}

/**
 The account one machine is logged into, read from the labels its listing record
 holds. Any value but CachyOS's reads as the Ubuntu account.

 @param labels - labels of the machine

 @returns the login account

 @example
 ```ts
 gcloudGuestAccountOf({ 'mvm-guest-account': 'cachyos' }); // 'cachyos'
 gcloudGuestAccountOf({ mvm: 'true' }); // 'ubuntu'
 ```
 */
export function gcloudGuestAccountOf(labels: Readonly<Record<string, string>>,): string {
  return (labels[GUEST_ACCOUNT_LABEL_KEY] === GCLOUD_CACHYOS_GUEST_ACCOUNT)
    ? GCLOUD_CACHYOS_GUEST_ACCOUNT
    : GCLOUD_GUEST_ACCOUNT;
}

//endregion Reading labels

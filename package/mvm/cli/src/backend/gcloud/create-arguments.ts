/**
 Building the argument vectors for one `gcloud compute instances create` call and
 the labels every mvm machine carries.

 The create passes `--no-service-account --no-scopes` so the guest receives no
 project credential, places only the host's public key in the instance metadata
 for the fixed `ubuntu` account, and either asks for no external address on the
 IAP route or leaves the ephemeral external address for the `external-ip` route.

 @module
 */

import {
  GCLOUD_BOOT_DISK_SIZE_GB,
  GCLOUD_DEFAULT_IMAGE_FAMILY,
  GCLOUD_DEFAULT_IMAGE_PROJECT,
  GCLOUD_GUEST_ACCOUNT,
  type GcloudNetworkRoute,
} from './config.ts';
import { customNeedsExtensions, } from './create-size-line.ts';
import type {
  GcloudCreateAttempt,
  GcloudProvisioningModel,
} from './create-size.ts';

//region Constants

/**
 Label key and value every mvm Google Cloud machine carries, matching the other
 cloud backends' `mvm=true`.
 */
const MVM_LABELS = 'mvm=true';

/**
 Label key naming the round's two-letter prefix and hyphen when the machine name
 has the round shape.
 */
const ROUND_LABEL_KEY = 'mvm-round';

/**
 Length of the round prefix a machine's label carries: two lowercase letters
 and the hyphen, the first three characters of a round-shaped name.
 */
const ROUND_PREFIX_LENGTH = 3;

//endregion Constants

//region Labels

/**
 Whether `c` is a lowercase ASCII letter.

 @param c - character to inspect

 @returns whether `c` is `a` to `z`

 @example
 ```ts
 isLowerLetter('a'); // true
 isLowerLetter('A'); // false
 ```
 */
function isLowerLetter(c: string,): boolean {
  return (c >= 'a') && (c <= 'z');
}

/**
 The round prefix a machine name carries, or empty text when the name has no
 round shape: two lowercase letters and a hyphen, then the rest of the name.

 @param name - VM name without the mvm- prefix

 @returns the first three characters when the name has the round shape, else `''`

 @example
 ```ts
 roundPrefixOf('qd-03'); // 'qd-'
 roundPrefixOf('dev'); // ''
 ```
 */
export function roundPrefixOf(name: string,): string {
  if (name.length < ROUND_PREFIX_LENGTH)
    return '';
  if ((!isLowerLetter(name.charAt(0,))) || (!isLowerLetter(name.charAt(1,))))
    return '';
  if (name.charAt(2,) !== '-')
    return '';
  return name.slice(
    0,
    ROUND_PREFIX_LENGTH,
  );
}

/**
 The `--labels` value one machine carries: `mvm=true` and, when the name has the
 round shape, `mvm-round=<first three characters>`.

 @param name - VM name without the mvm- prefix

 @returns the comma-separated label list

 @example
 ```ts
 gcloudLabelsOf('qd-03'); // 'mvm=true,mvm-round=qd-'
 gcloudLabelsOf('dev'); // 'mvm=true'
 ```
 */
export function gcloudLabelsOf(name: string,): string {
  /**
   Round prefix the name carries, or empty text.
   */
  const prefix = roundPrefixOf(name,);
  return (prefix === '') ? MVM_LABELS : `${MVM_LABELS},${ROUND_LABEL_KEY}=${prefix}`;
}

//endregion Labels

//region Create arguments

/**
 Whether a create from a comma-containing metadata value is safe: the public key
 line carries no comma, which the `--metadata` flag uses to separate entries.

 @param publicKey - trimmed public key line

 @returns whether the line can go into `--metadata`

 @example
 ```ts
 metadataKeyIsSafe('ssh-ed25519 AAAAC3NzaC1lZDI1NTE5 mvm'); // true
 ```
 */
function metadataKeyIsSafe(publicKey: string,): boolean {
  return (!publicKey.includes(',',)) && (!publicKey.includes('\n',));
}

/**
 The metadata flag carrying the host's public key for the fixed guest account.

 @param publicKey - trimmed public key line

 @returns the `--metadata=` argument

 @throws Error when the public key line carries a comma or newline, which the
 metadata flag cannot carry

 @example
 ```ts
 gcloudMetadataArg('ssh-ed25519 AAAAC3NzaC1lZDI1NTE5 mvm');
 ```
 */
export function gcloudMetadataArg(publicKey: string,): string {
  if (!metadataKeyIsSafe(publicKey,)) {
    throw new Error(
      'the host SSH public key cannot go into --metadata as one entry: it carries a comma or a newline, and the flag separates metadata entries with commas',
    );
  }
  return `--metadata=ssh-keys=${GCLOUD_GUEST_ACCOUNT}:${publicKey}`;
}

/**
 The image arguments one fresh create passes: the default Ubuntu 24.04 family
 from `ubuntu-os-cloud` when no image was named or `ubuntu` was, a full image
 reference unchanged when it carries a slash, or an image name in
 `ubuntu-os-cloud` otherwise.

 @param image - image the caller named, if any

 @returns the image flags

 @example
 ```ts
 gcloudImageArgs(); // ['--image-family=ubuntu-2404-lts-amd64', '--image-project=ubuntu-os-cloud']
 ```
 */
export function gcloudImageArgs(image?: string,): readonly string[] {
  if ((image === undefined) || (image === '')
    || (image === 'ubuntu')) {
    return [
      `--image-family=${GCLOUD_DEFAULT_IMAGE_FAMILY}`,
      `--image-project=${GCLOUD_DEFAULT_IMAGE_PROJECT}`,
    ];
  }
  if (image.includes('/',)) {
    return [`--image=${image}`,];
  }
  return [
    `--image=${image}`,
    `--image-project=${GCLOUD_DEFAULT_IMAGE_PROJECT}`,
  ];
}

/**
 The network flags one create passes: the default network and subnet, the
 `mvm-ssh` target tag, and no external address on the IAP route; the
 `external-ip` route leaves Compute Engine's ephemeral external address in place.

 @param route - the network route the backend uses

 @returns the network flags

 @example
 ```ts
 gcloudNetworkArgs('iap-nat'); // ['--network=default', '--subnet=default', '--no-address', '--tags=mvm-ssh']
 ```
 */
export function gcloudNetworkArgs(route: GcloudNetworkRoute,): readonly string[] {
  return [
    '--network=default',
    '--subnet=default',
    ...((route === 'iap-nat') ? ['--no-address',] : []),
    '--tags=mvm-ssh',
  ];
}

/**
 The machine-type flags one create passes: `--machine-type` for a predefined or
 named type, or the custom dimensions plus `--custom-extensions` when the ratio
 needs it.

 @param attempt - the attempt being made

 @returns the machine-type flags

 @example
 ```ts
 gcloudMachineTypeArgs(attempt);
 ```
 */
export function gcloudMachineTypeArgs(attempt: GcloudCreateAttempt,): readonly string[] {
  if (attempt.custom === undefined)
    return [`--machine-type=${attempt.machineType}`,];
  /**
   Custom dimensions the create asks for.
   */
  const { custom, } = attempt;
  return [
    `--custom-cpu=${String(custom.vcpus,)}`,
    `--custom-memory=${String(custom.memoryGiB,)}GB`,
    `--custom-vm-type=${custom.vmType}`,
    ...((customNeedsExtensions(custom,)) ? ['--custom-extensions',] : []),
  ];
}

/**
 The provisioning flags one create passes: spot with the delete termination
 action, or the standard model with no termination action.

 @param model - provisioning model being asked for

 @returns the provisioning flags

 @example
 ```ts
 gcloudProvisioningArgs('SPOT'); // ['--provisioning-model=SPOT', '--instance-termination-action=DELETE']
 ```
 */
export function gcloudProvisioningArgs(model: GcloudProvisioningModel,): readonly string[] {
  if (model === 'STANDARD')
    return ['--provisioning-model=STANDARD',];
  return [
    '--provisioning-model=SPOT',
    '--instance-termination-action=DELETE',
  ];
}

/**
 The complete `gcloud compute instances create` arguments after the full machine
 name: machine type, image or snapshot, boot disk, credential-less service
 account, network route, labels, metadata, provisioning model, zone and project.

 @param attempt - zone and type attempt being made

 @param image - image the caller named, if any

 @param labels - label list the machine carries

 @param model - provisioning model being asked for

 @param projectArgs - `--project=` argument when the caller named the project

 @param publicKey - trimmed host public key line

 @param route - the network route the backend uses

 @param snapshot - snapshot name a clone boots from, or omitted for a fresh image

 @returns the words after `gcloud compute instances create <fullName>`

 @example
 ```ts
 const args = gcloudCreateArgs({ attempt, labels: 'mvm=true', model: 'SPOT', projectArgs: [], publicKey, route: 'iap-nat' });
 ```
 */
export function gcloudCreateArgs({
  attempt,
  image,
  labels,
  model,
  projectArgs,
  publicKey,
  route,
  snapshot,
}: {
  readonly attempt: GcloudCreateAttempt;
  readonly image?: string;
  readonly labels: string;
  readonly model: GcloudProvisioningModel;
  readonly projectArgs: readonly string[];
  readonly publicKey: string;
  readonly route: GcloudNetworkRoute;
  readonly snapshot?: string;
},): readonly string[] {
  return [
    ...gcloudMachineTypeArgs(attempt,),
    ...((snapshot === undefined)
      ? gcloudImageArgs(image,)
      : [`--source-snapshot=${snapshot}`,]),
    ...((snapshot === undefined)
      ? [`--boot-disk-size=${String(GCLOUD_BOOT_DISK_SIZE_GB,)}GB`,]
      : []),
    `--boot-disk-type=${attempt.bootDiskType}`,
    '--no-service-account',
    '--no-scopes',
    ...gcloudNetworkArgs(route,),
    `--labels=${labels}`,
    gcloudMetadataArg(publicKey,),
    ...gcloudProvisioningArgs(model,),
    `--zone=${attempt.zone}`,
    ...projectArgs,
  ];
}

//endregion Create arguments

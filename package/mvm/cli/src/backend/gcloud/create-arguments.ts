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
  GCLOUD_PLAIN_IMAGE_NAME,
  type GcloudNetworkRoute,
} from './config.ts';
import {
  GCLOUD_CACHYOS_GUEST_ACCOUNT,
  labelListNamesCachyos,
} from './cachyos-guest.ts';
import {
  OPEN_KVM_RULE,
  OPEN_KVM_RULE_PATH,
} from '../kvm-device-open-to-every-account.ts';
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

/**
 Fewest random hexadecimal digits after `-e` that name a machine, so a word
 ending in `-e` and a short piece of text is not taken for a random suffix.
 */
const ROUND_LABEL_MIN_RANDOM_HEX_DIGITS = 3;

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
 Label value naming the round or the work words a machine name carries: the old
 two-letter prefix and hyphen for a round-shaped name, else the words before a
 trailing `-e<hex>` suffix.

 @param name - VM name without the mvm- prefix

 @returns the label value, or empty text when the name holds neither

 @example
 ```ts
 roundLabelOf('qd-03'); // 'qd-'
 roundLabelOf('memory-rented-e0123'); // 'memory-rented'
 ```
 */
export function roundLabelOf(name: string,): string {
  /**
   Old round-shaped prefix, when the name begins two letters and a hyphen.
   */
  const prefix = roundPrefixOf(name,);
  if (prefix !== '')
    return prefix;
  /**
   Where the trailing random suffix `-e<hex>` starts, or -1 when none does.
   */
  const suffixAt = name.lastIndexOf('-e',);
  if (suffixAt <= 0)
    return '';
  /**
   Characters after the suffix marker.
   */
  const digits = name.slice(suffixAt + 2,);
  if (digits.length < ROUND_LABEL_MIN_RANDOM_HEX_DIGITS)
    return '';
  for (const character of digits) {
    if (!'0123456789abcdef'.includes(character,))
      return '';
  }
  return name.slice(
    0,
    suffixAt,
  );
}

/**
 The `--labels` value one machine carries: `mvm=true` and, when the name has the
 round shape or descriptive words, `mvm-round=<the round prefix or words>`.

 @param name - VM name without the mvm- prefix

 @returns the comma-separated label list

 @example
 ```ts
 gcloudLabelsOf('qd-03'); // 'mvm=true,mvm-round=qd-'
 gcloudLabelsOf('memory-rented-e0123'); // 'mvm=true,mvm-round=memory-rented'
 gcloudLabelsOf('dev'); // 'mvm=true'
 ```
 */
export function gcloudLabelsOf(name: string,): string {
  /**
   Label value naming the round or the work words, or empty text.
   */
  const label = roundLabelOf(name,);
  return (label === '') ? MVM_LABELS : `${MVM_LABELS},${ROUND_LABEL_KEY}=${label}`;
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
 What separates the metadata entries of one flag that also carries a guest's setup, whose text has newlines and may
 have commas. The flag takes another separator than the comma when its value begins with that separator between two
 carets (`gcloud topic escaping`).
 */
const METADATA_ENTRY_SEPARATOR = '|||';

/**
 The setup text that gives a guest its short name.

 Google Cloud hands a machine its internal domain name as its host name, and the guest uses the whole of it where it
 fits into the kernel's 64 characters. So `mvm-a` called itself by the full domain name while a machine with a long
 name called itself by the short one, and a caller that checks which machine it reached was refused on the first.

 Only a name in `/etc/hostname` outranks the one the network hands out. Google's Ubuntu images tell cloud-init not to
 write that file, and then the first lease replaces the name seconds after cloud-init set it, so the text asks for the
 file.

 @param guestName - the name the guest calls itself, as every other provider's guest does

 @returns the lines of the cloud-init text

 @example
 ```ts
 guestNameSetup('mvm-dev-01');
 ```
 */
function guestNameSetup(guestName: string,): readonly string[] {
  return [
    '#cloud-config',
    'preserve_hostname: false',
    'prefer_fqdn_over_hostname: false',
    'create_hostname_file: true',
    `hostname: ${guestName}`,
  ];
}

/**
 The setup lines that let the account mvm logs in as open `/dev/kvm`, before the
 first login.
 */
const OPEN_KVM_SETUP: readonly string[] = [
  'bootcmd:',
  '  - |',
  `    echo '${OPEN_KVM_RULE}' > ${OPEN_KVM_RULE_PATH}`,
  '    udevadm control --reload',
  '    udevadm trigger --name-match=kvm || true',
];

/**
 The metadata flag carrying the host's public key for the fixed guest account, and the guest's own name where the
 caller gives one.

 @param publicKey - trimmed public key line

 @param guestName - the name the guest is to call itself, or omitted for the one the network hands it

 @param account - account the key is for, the image's default user

 @param openKvm - whether the guest's login account is to open `/dev/kvm`; only a guest that is named gets a setup

 @returns the `--metadata=` argument

 @throws Error when the public key line carries a comma or newline, which the
 metadata flag cannot carry

 @example
 ```ts
 gcloudMetadataArg({ publicKey: 'ssh-ed25519 AAAAC3NzaC1lZDI1NTE5 mvm', guestName: 'mvm-dev-01' });
 ```
 */
export function gcloudMetadataArg({
  account = GCLOUD_GUEST_ACCOUNT,
  guestName,
  openKvm = false,
  publicKey,
}: {
  readonly account?: string;
  readonly guestName?: string;
  readonly openKvm?: boolean;
  readonly publicKey: string;
},): string {
  if (!metadataKeyIsSafe(publicKey,)) {
    throw new Error(
      'the host SSH public key cannot go into --metadata as one entry: it carries a comma or a newline, and the flag separates metadata entries with commas',
    );
  }
  /**
   The entry every machine has.
   */
  const key = `ssh-keys=${account}:${publicKey}`;
  if (guestName === undefined)
    return `--metadata=${key}`;
  return `--metadata=^${METADATA_ENTRY_SEPARATOR}^${
    [
      key,
      `user-data=${
        [
          ...guestNameSetup(guestName,),
          ...(openKvm ? OPEN_KVM_SETUP : []),
          '',
        ].join('\n',)
      }`,
    ].join(METADATA_ENTRY_SEPARATOR,)
  }`;
}

/**
 The image arguments one fresh create passes: the default Ubuntu 26.04 family
 from `ubuntu-os-cloud` when no image was named or `ubuntu` was, a full image
 reference unchanged when it carries a slash, or an image name in
 `ubuntu-os-cloud` otherwise.

 @param image - image the caller named, if any

 @returns the image flags

 @example
 ```ts
 gcloudImageArgs(); // ['--image-family=ubuntu-2604-lts-amd64', '--image-project=ubuntu-os-cloud']
 ```
 */
export function gcloudImageArgs({
  image,
  imageProject,
}: {
  readonly image?: string;
  readonly imageProject?: string;
} = {},): readonly string[] {
  if (imageProject !== undefined) {
    if ((image === undefined) || (image === '')) {
      throw new Error('a project image needs an image name beside its project',);
    }
    return [
      `--image=${image}`,
      `--image-project=${imageProject}`,
    ];
  }
  if ((image === undefined) || (image === '')
    || (image === 'ubuntu')
    || (image === GCLOUD_PLAIN_IMAGE_NAME)) {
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
 needs it, and `--enable-nested-virtualization` for a job that needs KVM.

 @param attempt - the attempt being made

 @returns the machine-type flags

 @example
 ```ts
 gcloudMachineTypeArgs(attempt);
 ```
 */
export function gcloudMachineTypeArgs(attempt: GcloudCreateAttempt,): readonly string[] {
  /**
   Asks for a guest that can start virtual machines of its own. Google Cloud
   takes this flag for a machine type without the feature too and makes a machine
   without `/dev/kvm`, so the plan holds only types that have it.
   */
  const nested = (attempt.nestedVirtualization === true) ? ['--enable-nested-virtualization',] : [];
  /**
   The graphics card the machine attaches, when the job needs one.
   */
  const accelerator = (attempt.graphicsCard === undefined)
    ? []
    : [`--accelerator=type=${attempt.graphicsCard
      .type},count=${String(attempt.graphicsCard
        .count,)}`,];
  if (attempt.custom === undefined) {
    return [
      `--machine-type=${attempt.machineType}`,
      ...accelerator,
      ...nested,
    ];
  }
  /**
   Custom dimensions the create asks for.
   */
  const { custom, } = attempt;
  return [
    `--custom-cpu=${String(custom.vcpus,)}`,
    `--custom-memory=${String(custom.memoryGiB,)}GB`,
    `--custom-vm-type=${custom.vmType}`,
    ...((customNeedsExtensions(custom,)) ? ['--custom-extensions',] : []),
    ...accelerator,
    ...nested,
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
 The provisioning flags one create that names how long the machine may run
 passes: either model with the delete termination action and the run-time limit,
 since Google Cloud requires the action on a standard machine and defaults a
 spot machine to stop.

 @param deleteAfter - how long Google Cloud lets the machine run before deleting it

 @param model - provisioning model being asked for

 @returns the provisioning flags

 @example
 ```ts
 gcloudBoundedProvisioningArgs({ deleteAfter: '5m', model: 'STANDARD' }); // ['--provisioning-model=STANDARD', '--instance-termination-action=DELETE', '--max-run-duration=5m']
 ```
 */
export function gcloudBoundedProvisioningArgs({
  deleteAfter,
  model,
}: {
  readonly deleteAfter: string;
  readonly model: GcloudProvisioningModel;
},): readonly string[] {
  return [
    `--provisioning-model=${model}`,
    '--instance-termination-action=DELETE',
    `--max-run-duration=${deleteAfter}`,
  ];
}

/**
 The host-maintenance flag a compatible machine needs: a machine with a graphics
 card cannot live-migrate, so Google Cloud's default `MIGRATE` is refused and
 standard machines must say `TERMINATE` (Google's host-maintenance-policy guide,
 read 2026-12-25; spot machines already default to and only allow `TERMINATE`).

 @param attempt - attempt whose machine may carry a graphics card

 @param model - provisioning model being asked for

 @returns the maintenance policy flag, or none when the default fits

 @example
 ```ts
 gcloudMaintenanceArgs({ attempt, model: 'STANDARD' }); // ['--maintenance-policy=TERMINATE'] for a card
 ```
 */
export function gcloudMaintenanceArgs({
  attempt,
  model,
}: {
  readonly attempt: GcloudCreateAttempt;
  readonly model: GcloudProvisioningModel;
},): readonly string[] {
  if ((attempt.graphicsCard === undefined) || (model !== 'STANDARD'))
    return [];
  return ['--maintenance-policy=TERMINATE',];
}

/**
 The complete `gcloud compute instances create` command after `gcloud`: the full
 machine name, which the guest also calls itself, machine type, image or snapshot, boot disk, credential-less service
 account, network route, labels, metadata, provisioning model, zone and project.

 @param attempt - zone and type attempt being made

 @param deleteAfter - how long Google Cloud lets the machine run before deleting it, or omitted

 @param fullName - the machine's name with mvm's prefix

 @param image - image the caller named, if any

 @param labels - label list the machine carries

 @param model - provisioning model being asked for

 @param projectArgs - `--project=` argument when the caller named the project

 @param publicKey - trimmed host public key line

 @param route - the network route the backend uses

 @param snapshot - snapshot name a clone boots from, or omitted for a fresh image

 @returns the words after `gcloud`

 @example
 ```ts
 const args = gcloudCreateArgs({ attempt, fullName: 'mvm-dev-01', labels: 'mvm=true', model: 'SPOT', projectArgs: [], publicKey, route: 'iap-nat' });
 ```
 */
export function gcloudCreateArgs({
  attempt,
  bootDiskGb = GCLOUD_BOOT_DISK_SIZE_GB,
  deleteAfter,
  fullName,
  image,
  imageProject,
  labels,
  model,
  projectArgs,
  publicKey,
  route,
  snapshot,
}: {
  readonly attempt: GcloudCreateAttempt;
  readonly bootDiskGb?: number;
  readonly deleteAfter?: string;
  readonly fullName: string;
  readonly image?: string;
  readonly imageProject?: string;
  readonly labels: string;
  readonly model: GcloudProvisioningModel;
  readonly projectArgs: readonly string[];
  readonly publicKey: string;
  readonly route: GcloudNetworkRoute;
  readonly snapshot?: string;
},): readonly string[] {
  return [
    'compute',
    'instances',
    'create',
    fullName,
    ...gcloudMachineTypeArgs(attempt,),
    ...((snapshot === undefined)
      ? gcloudImageArgs({
        ...((image === undefined) ? {} : { image, }),
        ...((imageProject === undefined) ? {} : { imageProject, }),
      },)
      : [`--source-snapshot=${snapshot}`,]),
    ...((snapshot === undefined)
      ? [`--boot-disk-size=${String(bootDiskGb,)}GB`,]
      : []),
    `--boot-disk-type=${attempt.bootDiskType}`,
    '--no-service-account',
    '--no-scopes',
    ...gcloudNetworkArgs(route,),
    `--labels=${labels}`,
    gcloudMetadataArg({
      ...(labelListNamesCachyos(labels,) ? { account: GCLOUD_CACHYOS_GUEST_ACCOUNT, } : {}),
      guestName: fullName,
      openKvm: attempt.nestedVirtualization === true,
      publicKey,
    },),
    ...((deleteAfter === undefined)
      ? gcloudProvisioningArgs(model,)
      : gcloudBoundedProvisioningArgs({
        deleteAfter,
        model,
      },)),
    ...gcloudMaintenanceArgs({
      attempt,
      model,
    },),
    `--zone=${attempt.zone}`,
    ...projectArgs,
  ];
}

//endregion Create arguments

/**
 Turning one gcloud compute instances create into its Compute Engine REST
 insert body.

 @module
 */

import {
  KEY_VALUE_SEPARATOR,
  LIST_SEPARATOR,
  parseLabels,
  sizeGbOf,
  durationSeconds
} from './gcloud-https-write-flags.ts';
import { metadataItems } from './gcloud-https-write-metadata.ts';
import type { GcloudHttpsWriteTranslation } from './gcloud-https-write-plan-types.ts';
import type { ParsedFlags } from './gcloud-https-write-flags.ts';

import { GCLOUD_DEFAULT_IMAGE_PROJECT, } from './config.ts';

/**
 The Compute Engine source image URL one create boots, or empty text when the
 arguments name none.

 @param values - parsed flag values

 @returns image reference

 @example
 ```ts
 sourceImageOf(values);
 ```
 */
export function sourceImageOf(values: ReadonlyMap<string, string>,): string {
  /**
   Explicit image word.
   */
  const image = values.get('image',) ?? '';
  /**
   Image project, defaulting to the public image project.
   */
  const project = values.get('image-project',) ?? GCLOUD_DEFAULT_IMAGE_PROJECT;
  if (image !== '') {
    if (image.includes('/',)) return image;
    return `projects/${project}/global/images/${image}`;
  }
  /**
   Image family word.
   */
  const family = values.get('image-family',) ?? '';
  if (family === '') return '';
  return `projects/${project}/global/images/family/${family}`;
}

/**
 One attached disk read from `--disk`.

 @param word - `--disk` value

 @returns the disk, or why the form is not translated

 @example
 ```ts
 parseAttachedDisks('name=mvm-wt,boot=yes,auto-delete=no');
 ```
 */
export function parseAttachedDisks(word: string,): {
  readonly disk?: {
    readonly autoDelete: boolean;
    readonly boot: boolean;
    readonly deviceName: string;
    readonly name: string
  };
  readonly reason?: string
} {
  if (word === '')
    return {};
  /**
   Name of the attached disk.
   */
  const name = { value: '', };
  /**
   Whether the disk is the boot disk.
   */
  const boot = { value: false, };
  /**
   Whether the disk goes with the instance.
   */
  const autoDelete = { value: false, };
  /**
   Device name the disk is attached as, when named.
   */
  const deviceName = { value: '', };
  for (const part of word.split(LIST_SEPARATOR,)) {
    /**
     Position of the value separator.
     */
    const equals = part.indexOf(KEY_VALUE_SEPARATOR,);
    /**
     Key of this part.
     */
    const key = (equals === (-1)) ? part : part.slice(
      0,
      equals,
    );
    /**
     Value of this part.
     */
    const value = (equals === (-1)) ? '' : part.slice(equals + 1,);
    if (key === 'name')
      name.value = value;
    else if ((key === 'boot') && ((value === 'yes') || (value === 'no')))
      boot.value = value === 'yes';
    else if ((key === 'auto-delete') && ((value === 'yes') || (value === 'no')))
      autoDelete.value = value === 'yes';
    else if (key === 'device-name')
      deviceName.value = value;
    else {
      return { reason: `the --disk word of the instance create carries ${key}, which this HTTPS path does not translate`, };
    }
  }
  if (name.value === '') {
    return { reason: 'the --disk word of the instance create names no disk this HTTPS path translates', };
  }
  return {
    disk: {
      autoDelete: autoDelete.value,
      boot: boot.value,
      deviceName: deviceName.value,
      name: name.value,
    },
  };
}

/**
 Turns an instance create into its REST plan.

 @param project - configured project

 @param parsed - parsed flags

 @returns the translation

 @example
 ```ts
 translateInstanceCreate({ name: 'mvm-a', parsed, project: 'blue-example-project' });
 ```
 */
export function translateInstanceCreate({
  parsed,
  project,
}: {
  readonly parsed: Extract<ParsedFlags, { readonly kind: 'parsed'; }>;
  readonly project: string;
},): GcloudHttpsWriteTranslation {
  /**
   Name of the instance to create.
   */
  const {name} = parsed;
  /**
   Zone the instance stands in.
   */
  const zone = parsed.values
    .get('zone',)
    ?? '';
  if (zone === '') {
    return {
      kind: 'fallback',
      reason: 'the instance create names no zone this HTTPS path can use',
    };
  }
  /**
   Machine type asked for.
   */
  const machineType = parsed.values
    .get('machine-type',)
    ?? '';
  if (machineType === '') {
    return {
      kind: 'fallback',
      reason: 'the instance create asks no machine type this HTTPS path translates',
    };
  }
  /**
   Attached disk word, empty when the create initializes its own boot disk.
   */
  const diskWord = parsed.values
    .get('disk',)
    ?? '';
  /**
   Parsed attached disk, when one is named.
   */
  const attached = parseAttachedDisks(diskWord,);
  if (attached.reason !== undefined) {
    return {
      kind: 'fallback',
      reason: attached.reason,
    };
  }
  /**
   Source image a boot disk is initialized from, or empty.
   */
  const sourceImage = sourceImageOf(parsed.values,);
  /**
   Snapshot a boot disk is restored from, or empty.
   */
  const sourceSnapshot = parsed.values
    .get('source-snapshot',)
    ?? '';
  if ((attached.disk === undefined) && (sourceImage === '')
    && (sourceSnapshot === '')) {
    return {
      kind: 'fallback',
      reason: 'the instance create attaches no disk this HTTPS path translates',
    };
  }
  /**
   Boot disk size in gibibytes, when asked.
   */
  const bootDiskSize = sizeGbOf(parsed.values
    .get('boot-disk-size',)
    ?? '',);
  /**
   Boot disk type, when asked.
   */
  const bootDiskType = parsed.values
    .get('boot-disk-type',)
    ?? '';
  /**
   Provisioning model asked for.
   */
  const model = parsed.values
    .get('provisioning-model',)
    ?? '';
  if (model === '') {
    return {
      kind: 'fallback',
      reason: 'the instance create asks no provisioning model this HTTPS path translates',
    };
  }
  /**
   Termination action asked for.
   */
  const terminationAction = parsed.values
    .get('instance-termination-action',)
    ?? '';
  /**
   Duration word the create asks for, empty when none.
   */
  const durationWord = parsed.values
    .get('max-run-duration',)
    ?? '';
  /**
   Longest run asked for, converted to the API duration.
   */
  const maxRunDuration = (durationWord === '') ? '' : durationSeconds(durationWord,);
  if ((durationWord !== '') && (maxRunDuration === '')) {
    return {
      kind: 'fallback',
      reason: 'the instance create carries a --max-run-duration this HTTPS path does not translate',
    };
  }
  /**
   Host maintenance policy asked for.
   */
  const maintenance = parsed.values
    .get('maintenance-policy',)
    ?? '';
  /**
   Network name.
   */
  const network = parsed.values
    .get('network',)
    ?? 'default';
  /**
   Subnet name.
   */
  const subnet = parsed.values
    .get('subnet',)
    ?? 'default';
  /**
   Region of the zone.
   */
  const region = zone.slice(
    0,
    -2,
  );
  /**
   Tag list.
   */
  const tags = (parsed.values
    .get('tags',)
    ?? '')
    .split(LIST_SEPARATOR,)
    .filter(function nonEmpty(tag,) {
      return tag !== '';
    },);
  /**
   Disks the instance is created with.
   */
  const disks = (attached.disk === undefined)
    ? [{
      autoDelete: true,
      boot: true,
      initializeParams: {
        ...((sourceImage === '') ? {} : { sourceImage, }),
        ...((sourceSnapshot === '') ? {} : { sourceSnapshot: `projects/${project}/global/snapshots/${sourceSnapshot}`, }),
        ...((bootDiskSize === '') ? {} : { diskSizeGb: bootDiskSize, }),
        ...((bootDiskType === '') ? {} : { diskType: `projects/${project}/zones/${zone}/diskTypes/${bootDiskType}`, }),
      },
    },]
    : [{
      autoDelete: attached.disk
        .autoDelete,
      boot: attached.disk
        .boot,
      ...((attached.disk
        .deviceName
        === '') ? {} : { deviceName: attached.disk
          .deviceName, }),
      source: `projects/${project}/zones/${zone}/disks/${attached.disk
        .name}`,
    },];
  return {
    kind: 'write',
    label: 'compute.instances.create',
    write: {
      body: {
        disks,
        labels: parseLabels(parsed.values
          .get('labels',)
          ?? '',),
        machineType: `projects/${project}/zones/${zone}/machineTypes/${machineType}`,
        metadata: { items: metadataItems(parsed.values
          .get('metadata',)
          ?? '',), },
        name,
        networkInterfaces: [{
          ...(parsed.booleans
            .has('no-address',)
            ? {}
            : { accessConfigs: [{
              name: 'External NAT',
              type: 'ONE_TO_ONE_NAT',
            },], }),
          network: `projects/${project}/global/networks/${network}`,
          subnetwork: `projects/${project}/regions/${region}/subnetworks/${subnet}`,
        },],
        scheduling: {
          ...((terminationAction === '') ? {} : { instanceTerminationAction: terminationAction, }),
          ...((maxRunDuration === '') ? {} : { maxRunDuration, }),
          ...((maintenance === '') ? {} : { onHostMaintenance: maintenance, }),
          provisioningModel: model,
          ...((terminationAction === 'DELETE') ? { automaticRestart: false, } : {}),
        },
        ...(parsed.booleans
          .has('no-service-account',) ? { serviceAccounts: [], } : {}),
        ...((tags.length === 0) ? {} : { tags: { items: tags, }, }),
      },
      kind: 'insert-instance',
      name,
      zone,
    },
  };
}

/**
 Translates one gcloud compute write argument vector.

 @param args - gcloud words after the executable

 @param project - configured project id

 @returns the translated write, or why it stays with gcloud

 @example
 ```ts
 translateGcloudHttpsWrite({ args: ['compute', 'disks', 'delete', 'mvm-a', '--zone=us-central1-a'], project: 'blue-example-project' });
 ```
 */
